//! The world: rule-based life simulation. The rule layer runs every tick for
//! free; LLM "thinking" is the expensive exception, requested only for
//! meaningful moments (conversations, confessions, proposals, pitches, prayers).

use crate::brain::{REPLY_SCHEMA, Reply};
use crate::db::DbMsg;
use crate::model::*;
use crate::names;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::mpsc::Sender;
use std::time::Instant;

mod alimony;
mod bank;
mod career;
mod civic;
mod partyfound;
mod railway;
mod mountains;
mod court;
mod custody;
mod emotion;
mod family;
mod intimacy;
mod leisure;
mod life;
mod market;
mod products;
mod politics;
mod police;
mod education;
mod rehab;
mod growth;
mod ledger;
mod finance;
mod stake;
mod perks;
mod cars;
mod carmakers;
mod estate;
mod investors;
mod land;
mod youthgrant;
mod hiring;
mod layoffs;
pub mod wealth;
mod school;
mod interior;
mod techlab;
mod growthplan;
mod seaport;
mod farms;
mod schoollife;
pub use school::letter as school_letter;
mod stock;
mod mergers;
mod ventures;
mod vops;
mod airportbuy;
mod airportplan;
mod techmerge;
mod esop;
mod jealousy;
mod transit;
mod mill;
mod pbank;
mod inherit;
mod techprod;
mod labstaff;
mod psyche;
mod restaurants;
mod research;
mod dreams;
mod shopping;
mod utilities;
mod services;
mod landprice;
pub use emotion::emoji;
pub use career::rank_pay_mult;
pub use products::Product;
pub use bank::{Bank, BASE_LOAN_RATE, SAVINGS_RATE};
#[allow(unused_imports)]
use bank::Loan;
pub use civic::{policy_label, sale_price as civic_sale_price, Civic};
pub use leisure::WEEKDAYS;
pub use restaurants::CUISINES;
pub use research::{ResearchJob, Stage, Tech};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// 1.0 = real time (70 real hours = 70 years). Higher = faster.
    pub time_scale: f64,
    pub tick_secs: f64,
    pub llm_enabled: bool,
    pub llm_concurrency: usize,
    pub llm_calls_per_hour: usize,
    /// Real seconds an agent must wait between LLM conversations.
    pub llm_cooldown_secs: f64,
    /// Hard stop on total tokens (input+output) across the world's lifetime.
    pub token_budget: i64,
    pub max_population: usize,
    pub seed_population: usize,
    /// Bench only: no births while this many are alive (None = no cap).
    pub birth_cap: Option<usize>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            time_scale: 1.0,
            tick_secs: 2.0,
            llm_enabled: true,
            llm_concurrency: 2,
            llm_calls_per_hour: 60,
            llm_cooldown_secs: 180.0,
            token_budget: 3_000_000,
            max_population: 40,
            seed_population: 6,
            birth_cap: None,
        }
    }
}

/// A conversation the runtime should run through the brain.
#[derive(Debug, Clone)]
pub struct ConvoJob {
    pub a: AgentId,
    pub b: AgentId,
    pub place: u32,
    pub system_a: String,
    pub prompt_a: String,
    pub system_b: String,
    /// Prompt for B; `{A_SAID}` and `{A_INTENT}` are filled once A has spoken.
    pub prompt_b_template: String,
    pub tier_a: Tier,
    pub cap_a: Capability,
    pub tier_b: Tier,
    pub cap_b: Capability,
}

#[derive(Debug, Clone)]
pub struct WhisperJob {
    pub agent: AgentId,
    pub message: String,
    pub system: String,
    pub prompt: String,
    pub tier: Tier,
    pub cap: Capability,
}

pub enum Job {
    Convo(ConvoJob),
    Whisper(WhisperJob),
    Research(ResearchJob),
    /// A resident daydreaming up a new kind of business (see dreams.rs).
    Dream(WhisperJob),
}

pub enum JobResult {
    Convo { job: ConvoJob, a: Option<Reply>, b: Option<Reply>, tokens: i64 },
    Whisper { job: WhisperJob, reply: Option<Reply>, tokens: i64 },
    Research { job: ResearchJob, reply: Option<Reply>, tokens: i64 },
    Dream { job: WhisperJob, reply: Option<Reply>, tokens: i64 },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SpawnRequest {
    pub name: Option<String>,
    pub gender: Option<Gender>,
    pub tier: Option<Tier>,
    pub capability: Option<Capability>,
    pub age: Option<f64>,
    pub backstory: Option<String>,
}

pub struct World {
    pub cfg: Config,
    pub year: f64,
    pub agents: BTreeMap<AgentId, Agent>,
    pub rels: HashMap<(AgentId, AgentId), Relationship>,
    pub places: Vec<Place>,
    pub businesses: BTreeMap<u64, Business>,
    pub next_agent: AgentId,
    pub next_event: u64,
    pub next_business: u64,
    pub paused: bool,
    pub feed: VecDeque<Event>,
    pub db: Sender<DbMsg>,
    pub llm_in_flight: usize,
    pub llm_window: VecDeque<Instant>,
    /// Daily snapshots of everyone's income, spending and worth (last 31 days, not saved).
    pub wealth_days: VecDeque<wealth::Snapshot>,
    /// Everyone's social influence, worked out once per Eden day (day, map).
    pub influence_cache: std::cell::RefCell<Option<(i64, HashMap<AgentId, f64>)>>,
    pub tokens_used: i64,
    pub dirty_rels: HashSet<(AgentId, AgentId)>,
    pub ticks: u64,
    pub projects: BTreeMap<u64, Project>,
    pub next_project: u64,
    pub tech: Tech,
    pub store_revenue: BTreeMap<u32, f64>,
    pub products: BTreeMap<u64, Product>,
    pub next_product: u64,
    pub civic: Civic,
    pub bank: Bank,
}

/// Daily pay comes from the job, not the mind: the hospital and lab pay most,
/// shops and the cafe least. Seniority (years worked) and diligence
/// (conscientiousness) move it; which model runs you does not.
pub fn job_base(kind: Option<PlaceKind>) -> f64 {
    match kind {
        Some(PlaceKind::Hospital) => 125.0,
        Some(PlaceKind::Bank) => 110.0,
        Some(PlaceKind::ResearchLab) => 145.0,
        Some(PlaceKind::Office) => 105.0,
        Some(PlaceKind::Workshop) => 100.0,
        Some(PlaceKind::Supermarket) | Some(PlaceKind::Cafe) => 90.0,
        _ => 85.0,
    }
}

pub fn job_pay(kind: Option<PlaceKind>, a: &Agent) -> f64 {
    let seniority = (a.age_years - ADULT_AGE).clamp(0.0, 25.0) * 1.6;
    let diligence = 0.85 + 0.3 * a.traits.conscientiousness as f64;
    (job_base(kind) + seniority) * diligence
}

/// Raise mood with diminishing returns: the happier you are, the less a
/// small pleasure adds. Negative deltas apply in full.
pub fn lift(mood: f32, delta: f32) -> f32 {
    if delta > 0.0 { (mood + delta * (1.0 - mood)).min(1.0) } else { (mood + delta).max(0.0) }
}

fn key(a: AgentId, b: AgentId) -> (AgentId, AgentId) {
    if a < b { (a, b) } else { (b, a) }
}

fn chance(p: f64) -> bool {
    rand::random_bool(p.clamp(0.0, 1.0))
}

fn rf(lo: f32, hi: f32) -> f32 {
    rand::random_range(lo..hi)
}

fn pick<T: Copy>(v: &[T]) -> T {
    v[rand::random_range(0..v.len())]
}

pub fn default_places() -> Vec<Place> {
    use PlaceKind::*;
    let list = [
        ("Maple Apartments", Home),
        ("Oak Row Houses", Home),
        ("Riverside Flats", Home),
        ("Hilltop Cottages", Home),
        ("FreshMart Supermarket", Supermarket),
        ("Corner Grocery", Supermarket),
        ("Eden Research Lab", ResearchLab),
        ("Town Hall Offices", Office),
        ("Old Mill Workshop", Workshop),
        ("Central Park", Park),
        ("Lakeside Park", Park),
        ("Bean & Leaf Cafe", Cafe),
        ("Eden General Hospital", Hospital),
        ("Little Chapel", Chapel),
        ("Eden School", Office),
        ("Quiet Hill Cemetery", Cemetery),
        ("The Crooked Pint", Pub),
        ("Eden Sports Ground", Sports),
    ];
    list.iter()
        .enumerate()
        .map(|(i, (n, k))| Place { id: i as u32, name: n.to_string(), kind: *k })
        .collect()
}

/// Rarity table for a new mind. Opus is very rare.
pub fn roll_tier() -> Tier {
    let r: f64 = rand::random();
    if r < 0.02 {
        Tier::Opus
    } else if r < 0.32 {
        Tier::Sonnet
    } else {
        Tier::Haiku
    }
}

pub fn roll_capability() -> Capability {
    let r: f64 = rand::random();
    if r < 0.6 {
        Capability::Low
    } else if r < 0.95 {
        Capability::Medium
    } else {
        Capability::High
    }
}

fn roll_traits() -> Traits {
    Traits {
        openness: rf(0.0, 1.0),
        conscientiousness: rf(0.0, 1.0),
        extraversion: rf(0.0, 1.0),
        agreeableness: rf(0.0, 1.0),
        neuroticism: rf(0.0, 1.0),
    }
}

fn roll_lifespan() -> f64 {
    // Most reach old age; nobody passes 70.
    let base: f64 = rand::random_range(52.0..MAX_AGE_YEARS);
    base.min(MAX_AGE_YEARS)
}

impl World {
    pub fn new(cfg: Config, db: Sender<DbMsg>) -> Self {
        Self {
            cfg,
            year: 0.0,
            agents: BTreeMap::new(),
            rels: HashMap::new(),
            places: default_places(),
            businesses: BTreeMap::new(),
            next_agent: 1,
            next_event: 1,
            next_business: 1,
            paused: false,
            feed: VecDeque::new(),
            db,
            llm_in_flight: 0,
            llm_window: VecDeque::new(),
            wealth_days: VecDeque::new(),
            influence_cache: std::cell::RefCell::new(None),
            tokens_used: 0,
            dirty_rels: HashSet::new(),
            ticks: 0,
            projects: BTreeMap::new(),
            next_project: 1,
            tech: Tech::default(),
            store_revenue: BTreeMap::new(),
            products: BTreeMap::new(),
            next_product: 1,
            civic: Civic::default(),
            bank: Bank::default(),
        }
    }

    pub fn restore(&mut self, snap: crate::db::Snapshot) {
        self.year = snap.world.get("year").and_then(|v| v.parse().ok()).unwrap_or(0.0);
        self.tokens_used = snap.world.get("tokens_used").and_then(|v| v.parse().ok()).unwrap_or(0);
        if let Some(p) = snap.world.get("places").and_then(|v| serde_json::from_str(v).ok()) {
            self.places = p;
        }
        for a in snap.agents {
            self.next_agent = self.next_agent.max(a.id + 1);
            self.agents.insert(a.id, a);
        }
        for r in snap.relationships {
            self.rels.insert(key(r.a, r.b), r);
        }
        for b in snap.businesses {
            self.next_business = self.next_business.max(b.id + 1);
            self.businesses.insert(b.id, b);
        }
        self.next_event = snap.max_event_id + 1;
        if let Some(p) = snap.world.get("projects").and_then(|v| serde_json::from_str::<BTreeMap<u64, Project>>(v).ok()) {
            self.projects = p;
        }
        if let Some(t) = snap.world.get("tech").and_then(|v| serde_json::from_str(v).ok()) {
            self.tech = t;
        }
        self.next_project = self.projects.keys().max().map(|k| k + 1).unwrap_or(1);
        self.clear_awaiting();
        if let Some(r) = snap.world.get("store_revenue").and_then(|v| serde_json::from_str(v).ok()) {
            self.store_revenue = r;
        }
        if let Some(p) = snap.world.get("products").and_then(|v| serde_json::from_str::<BTreeMap<u64, Product>>(v).ok()) {
            self.products = p;
        }
        self.next_product = self.products.keys().max().map(|k| k + 1).unwrap_or(1);
        if let Some(c) = snap.world.get("civic").and_then(|v| serde_json::from_str::<Civic>(v).ok()) {
            self.civic = c;
        }
        if !self.civic.cycles_seeded {
            // Women who lived before cycles existed start on different days.
            for a in self.agents.values_mut().filter(|a| a.gender == Gender::Female) {
                a.cycle_day = rand::random_range(0..28);
            }
            self.civic.cycles_seeded = true;
        }
        if let Some(b) = snap.world.get("bank").and_then(|v| serde_json::from_str::<Bank>(v).ok()) {
            self.bank = b;
        }
        self.ensure_pub();
        self.ensure_place("Eden Sports Ground", PlaceKind::Sports);
        self.ensure_bank();
        self.ensure_products();
        let ids: Vec<AgentId> = self.agents.keys().copied().collect();
        for id in ids {
            self.init_talents(id);
        }
    }

    pub fn is_new(&self) -> bool {
        self.agents.is_empty()
    }

    // ---------- logging ----------

    pub fn log(&mut self, kind: &str, actor: AgentId, target: Option<AgentId>, place: Option<u32>, text: String, data: serde_json::Value) {
        let e = Event {
            id: self.next_event,
            world_year: self.year,
            real_ts: chrono::Local::now().to_rfc3339(),
            kind: kind.into(),
            actor,
            target,
            place,
            text,
            data,
        };
        self.next_event += 1;
        {
            let _t = crate::db::metrics::tick_timer();
            let _ = self.db.send(DbMsg::Event(e.clone()));
        }
        let data = e.data.clone();
        self.feed.push_back(e);
        if self.feed.len() > 400 {
            self.feed.pop_front();
        }
        self.react(kind, actor, target);
        self.karma_for(kind, actor, target, &data);
        self.civic_react(kind, actor);
        self.grudge_for(kind, actor, target, &data);
        self.jealousy_react(kind, actor, target, &data);
        self.court_react(kind, actor, target, &data);
    }

    fn name(&self, id: AgentId) -> String {
        if id == GOD_ID {
            return "God".into();
        }
        self.agents.get(&id).map(|a| a.name.clone()).unwrap_or_else(|| format!("#{id}"))
    }

    fn place_name(&self, id: u32) -> String {
        self.places.get(id as usize).map(|p| p.name.clone()).unwrap_or_default()
    }

    fn place_of(&self, kind: PlaceKind) -> u32 {
        let v: Vec<u32> = self.places.iter().filter(|p| p.kind == kind).map(|p| p.id).collect();
        if v.is_empty() { 0 } else { pick(&v) }
    }

    pub fn persist_all(&mut self) {
        let _t = crate::db::metrics::tick_timer();
        for a in self.agents.values() {
            let _ = self.db.send(DbMsg::Agent(Box::new(a.clone())));
        }
        for r in self.rels.values() {
            let _ = self.db.send(DbMsg::Relationship(r.clone()));
        }
        self.dirty_rels.clear();
        for b in self.businesses.values() {
            let _ = self.db.send(DbMsg::Business(b.clone()));
        }
        self.persist_world();
    }

    fn persist_world(&self) {
        let _t = crate::db::metrics::tick_timer();
        let _ = self.db.send(DbMsg::World("year".into(), self.year.to_string()));
        let _ = self.db.send(DbMsg::World("tokens_used".into(), self.tokens_used.to_string()));
        let _ = self.db.send(DbMsg::World("places".into(), serde_json::to_string(&self.places).unwrap_or_default()));
        self.persist_research();
        self.persist_shops();
        self.persist_products();
        self.persist_civic();
        self.persist_bank();
    }

    // ---------- creation ----------

    pub fn genesis(&mut self) {
        self.log("genesis", GOD_ID, None, None, "In the beginning, God created the town of Eden.".into(), serde_json::json!({}));
        for _ in 0..self.cfg.seed_population {
            let age = rand::random_range(20.0..36.0);
            self.spawn(GOD_ID, SpawnRequest { age: Some(age), ..Default::default() });
        }
        self.ensure_bank();
    }

    /// Pick the gender the town is short of (Opus minds go to whichever
    /// gender has fewer of them), so neither side dominates.
    pub fn balanced_gender(&self, tier: Tier, lean: f64) -> Gender {
        let count = |g: Gender, opus: bool| self.agents.values().filter(|a| a.alive() && a.gender == g && (!opus || a.tier >= Tier::Opus)).count();
        let coin = || if rand::random_bool(0.5) { Gender::Male } else { Gender::Female };
        let short = |m: usize, f: usize| if m == f { None } else if m < f { Some(Gender::Male) } else { Some(Gender::Female) };
        if tier == Tier::Opus {
            if let Some(g) = short(count(Gender::Male, true), count(Gender::Female, true)) {
                return g;
            }
        }
        match short(count(Gender::Male, false), count(Gender::Female, false)) {
            Some(g) if chance(lean) => g,
            _ => coin(),
        }
    }

    pub fn alive_count(&self) -> usize {
        self.agents.values().filter(|a| a.alive()).count()
    }

    pub fn spawn(&mut self, creator: AgentId, req: SpawnRequest) -> Option<AgentId> {
        // The cap limits souls God makes; children born in Eden always arrive.
        if creator == GOD_ID && self.alive_count() >= self.cfg.max_population {
            self.log("spawn_refused", creator, None, None, "The world is full; no new soul could be made.".into(), serde_json::json!({}));
            return None;
        }
        Some(self.spawn_unchecked(creator, req))
    }

    /// A first name (and family name, unless given) that no living person in
    /// Eden already has, so two children never share a name.
    pub(super) fn unique_name(&self, gender: Gender, family: Option<&str>) -> String {
        let mut name = String::new();
        for _ in 0..60 {
            name = format!("{} {}", names::first(gender), family.unwrap_or_else(|| names::family()));
            if !self.agents.values().any(|a| a.alive() && a.name == name) {
                break;
            }
        }
        name
    }

    /// Make a new soul regardless of the population cap (hires from outside).
    pub(super) fn spawn_unchecked(&mut self, creator: AgentId, req: SpawnRequest) -> AgentId {
        let tier = req.tier.unwrap_or_else(roll_tier);
        let gender = req.gender.unwrap_or_else(|| self.balanced_gender(tier, 0.8));
        let capability = req.capability.unwrap_or_else(roll_capability);
        let name = req.name.unwrap_or_else(|| self.unique_name(gender, None));
        let age = req.age.unwrap_or(18.0);
        let id = self.next_agent;
        self.next_agent += 1;
        let homes: Vec<u32> = self.places.iter().filter(|p| p.kind == PlaceKind::Home).map(|p| p.id).collect();
        let home = homes[(id as usize) % homes.len()];
        let mut a = Agent {
            id,
            name: name.clone(),
            gender,
            tier,
            capability,
            traits: roll_traits(),
            backstory: req.backstory.unwrap_or_else(|| names::backstory().to_string()),
            age_years: age,
            lifespan_years: roll_lifespan().max(age + 1.0).min(MAX_AGE_YEARS),
            status: Status::Alive,
            health: 1.0,
            mood: 0.6,
            money: 200.0,
            hunger: 0.2,
            energy: 0.8,
            social: 0.5,
            location: home,
            home,
            workplace: None,
            activity: Activity::Resting,
            partner: None,
            spouse: None,
            business: None,
            parents: vec![],
            children: vec![],
            created_by: creator,
            generation: 0,
            heartbreaks: 0,
            cause_of_death: None,
            memories: vec![],
            last_llm_at: -1e9,
            last_business_closed: -1e9,
            project: None,
            inventory: BTreeMap::new(),
            fav_store: None,
            spending: BTreeMap::new(),
            income: BTreeMap::new(),
            trips: 0,
            emotion: "calm".into(),
            emotion_year: -1e9,
            last_cry: -1e9,
            affair: None,
            karma: 0.0,
            job_rank: 0,
            merit: 0.0,
            plan: None,
            pet: None,
            last_pub: -1e9,
            promotions: 0,
            talents: BTreeMap::new(),
            last_meal_out: -1,
            grudges: BTreeMap::new(),
            jealousy: BTreeMap::new(),
            crisis_until: -1.0,
            had_crisis: false,
            pcod: None,
            pregnant_since: None,
            baby_father: None,
            pregnancy_known: false,
            cycle_day: rand::random_range(0..28),
            period_late: 0,
            late_cycles: 0,
            jailed_until: 0.0,
            busy: false,
        };
        if a.is_adult() {
            a.workplace = Some(self.assign_job(&a));
        }
        a.remember(if creator == GOD_ID { "I was created by God and placed in Eden." } else { "I was born." });
        let text = format!(
            "God breathed life into {name}, a {gender} {tier} soul ({capability} capability), aged {age:.0}."
        );
        self.agents.insert(id, a.clone());
        self.init_talents(id);
        let a = self.agents[&id].clone();
        self.log(
            "creation",
            creator,
            Some(id),
            Some(home),
            text,
            serde_json::json!({"tier": tier, "capability": capability, "gender": gender, "age": age}),
        );
        if tier == Tier::Opus {
            self.log("omen", GOD_ID, Some(id), None, format!("A rare light shines: {name} is an Opus mind."), serde_json::json!({}));
        }
        let _ = self.db.send(DbMsg::Agent(Box::new(a)));
        id
    }

    fn lab_full(&self) -> bool {
        let lab = self.place_of(PlaceKind::ResearchLab);
        let adults = self.agents.values().filter(|x| x.alive() && x.is_adult()).count().max(1);
        let at_lab = self.agents.values().filter(|x| x.alive() && x.workplace == Some(lab)).count();
        at_lab as f64 >= 0.4 * adults as f64
    }

    fn assign_job(&self, a: &Agent) -> u32 {
        self.town_job(a)
    }

    // ---------- relationships ----------

    pub fn rel(&mut self, a: AgentId, b: AgentId) -> &mut Relationship {
        let k = key(a, b);
        self.dirty_rels.insert(k);
        self.rels.entry(k).or_insert(Relationship {
            a: k.0,
            b: k.1,
            affinity: 0.0,
            romance: 0.0,
            trust: 0.3,
            bond: Bond::Stranger,
            interactions: 0,
            since_year: 0.0,
        })
    }

    fn is_family(&self, a: AgentId, b: AgentId) -> bool {
        let (Some(x), Some(y)) = (self.agents.get(&a), self.agents.get(&b)) else { return false };
        x.parents.contains(&b)
            || y.parents.contains(&a)
            || x.parents.iter().any(|p| y.parents.contains(p))
    }

    fn can_romance(&self, a: AgentId, b: AgentId) -> bool {
        let (Some(x), Some(y)) = (self.agents.get(&a), self.agents.get(&b)) else { return false };
        x.is_adult() && y.is_adult() && !self.is_family(a, b) && (x.age_years - y.age_years).abs() < 15.0
    }

    fn upgrade_friendship(&mut self, a: AgentId, b: AgentId) {
        let place = self.agents.get(&a).map(|x| x.location);
        let r = self.rel(a, b);
        let old = r.bond;
        let new = match r.bond {
            Bond::Stranger if r.interactions >= 1 => Bond::Acquaintance,
            Bond::Acquaintance if r.affinity > 0.4 => Bond::Friend,
            Bond::Friend if r.affinity > 0.75 && r.trust > 0.6 => Bond::BestFriend,
            Bond::Acquaintance | Bond::Friend if r.affinity < -0.5 => Bond::Rival,
            b => b,
        };
        if new != old {
            r.bond = new;
            let (na, nb) = (self.name(a), self.name(b));
            let label = serde_json::to_value(new).unwrap().as_str().unwrap_or("").replace('_', " ");
            self.log("bond", a, Some(b), place, format!("{na} and {nb} are now {label}s."), serde_json::json!({"from": old, "to": new}));
            if matches!(new, Bond::Friend | Bond::BestFriend) {
                if let Some(x) = self.agents.get_mut(&a) { x.remember(format!("I became {label}s with {nb}.")); }
                if let Some(x) = self.agents.get_mut(&b) { x.remember(format!("I became {label}s with {na}.")); }
            }
        }
    }

    // ---------- tick ----------

    /// Advance the world by `dt` real seconds. Returns LLM jobs to run.
    pub fn tick(&mut self, dt: f64) -> Vec<Job> {
        if self.paused {
            return vec![];
        }
        self.ticks += 1;
        let dy_total = dt * self.cfg.time_scale / SECS_PER_YEAR; // years this tick
        // Sub-step so fast-forward never skips meals: at most 6 sim hours per step.
        let steps = ((dy_total * 365.0 * 4.0).ceil() as usize).clamp(1, 4000);
        let dy = dy_total / steps as f64;
        let dd = (dy * 365.0) as f32;
        let ids: Vec<AgentId> = self.agents.keys().copied().collect();
        let mut jobs = Vec::new();
        // A due daydream gets the next free thinking slot, ahead of chit-chat.
        self.dream_tick(&mut jobs);
        for s in 0..steps {
            self.year += dy;
            let hour = (self.year * 365.0 * 24.0) % 24.0;
            let last = s + 1 == steps;
            for id in &ids {
                self.live(*id, dy, dd, hour, last, &mut jobs);
            }
            self.run_businesses(dd);
            self.products_tick(dd);
            self.life_tick(self.year - dy, dy, hour);
            // Encounters happen every sim step so love has time to grow at any speed.
            jobs.extend(self.encounters());
            self.weddings();
        }
        self.births(dy_total);
        self.drain_lab_ai(&mut jobs);

        if self.ticks % 15 == 0 {
            let _t = crate::db::metrics::tick_timer();
            for a in self.agents.values().filter(|a| a.alive()) {
                let _ = self.db.send(DbMsg::Agent(Box::new(a.clone())));
            }
            let dirty: Vec<_> = self.dirty_rels.drain().collect();
            for k in dirty {
                if let Some(r) = self.rels.get(&k) {
                    let _ = self.db.send(DbMsg::Relationship(r.clone()));
                }
            }
            self.persist_world();
        }
        jobs
    }

    fn live(&mut self, id: AgentId, dy: f64, dd: f32, hour: f64, log_activity: bool, jobs: &mut Vec<Job>) {
        let Some(a) = self.agents.get(&id) else { return };
        if a.status != Status::Alive {
            return;
        }
        // --- aging & death ---
        let age_before = a.age_years;
        let new_age = age_before + dy;
        let lifespan = a.lifespan_years;
        let became_adult = age_before < ADULT_AGE && new_age >= ADULT_AGE;
        {
            let a = self.agents.get_mut(&id).unwrap();
            a.age_years = new_age;
        }
        if new_age >= lifespan {
            self.die(id, "old age");
            return;
        }
        if new_age.floor() > age_before.floor() && new_age >= 1.0 {
            self.birthday(id, new_age.floor() as u32);
        }
        if became_adult {
            let a = self.agents.get(&id).unwrap().clone();
            let job = self.assign_job(&a);
            let jn = self.place_name(job);
            let a = self.agents.get_mut(&id).unwrap();
            a.workplace = Some(job);
            a.job_rank = 0;
            a.remember(format!("I came of age and started working at {jn}."));
            let n = a.name.clone();
            self.log("coming_of_age", id, None, Some(job), format!("{n} came of age and started working at {jn}."), serde_json::json!({}));
        }

        // --- accidents (more likely with age) ---
        let a = self.agents.get(&id).unwrap();
        let p_acc = (0.04 + a.age_years * 0.0015) * dy * (1.0 - 0.5 * a.karma as f64) * self.street_risk(id);
        if chance(p_acc) {
            let severity = rf(0.15, 0.8) * self.tech.accident_mult();
            let fatal = chance((0.03 + a.age_years / 70.0 * 0.07) * self.tech.fatal_mult()) && severity > 0.6;
            let what = pick(&[
                "slipped on the stairs", "was hit by a cart", "fell off a ladder", "had a kitchen fire", "fell into the lake", "was hurt in a storm",
                "burned their hand cooking", "was stung by a swarm of bees in the park", "twisted an ankle on the cobblestones",
                "slipped on spilled tea at the cafe", "was bitten by a neighbour's dog", "cut their hand on broken glass", "fell off a bicycle",
            ]);
            let name = a.name.clone();
            let loc = a.location;
            self.log("accident", id, None, Some(loc), format!("{name} {what}."), serde_json::json!({"severity": severity, "fatal": fatal}));
            if fatal {
                self.die(id, &format!("accident: {what}"));
                return;
            }
            let hosp = self.place_of(PlaceKind::Hospital);
            let a = self.agents.get_mut(&id).unwrap();
            a.health = (a.health - severity).max(0.05);
            a.mood = (a.mood - severity * 0.5).max(0.0);
            a.location = hosp;
            a.activity = Activity::Recovering;
            a.remember(format!("I {what} and ended up in hospital."));
        }

        // --- needs ---
        // How tiring the commute is: on foot, by bike, bus or metro, and the state of the roads.
        let bike = self.commute_fatigue(id);
        let job_kind = self.agents[&id].workplace.and_then(|w| self.places.get(w as usize)).map(|p| p.kind);
        let (hunger_mult, heal_mult) = (self.tech.hunger_mult(), self.tech.heal_mult());
        let mood_target = self.mood_target(id);
        let plan = self.active_plan(id, hour);
        let weekend = self.is_weekend() || self.on_leave(id);
        let dine_at = if self.agents[&id].is_adult() && self.agents[&id].last_meal_out != self.day_number() && chance(if weekend { 0.12 } else { 0.05 }) {
            self.pick_restaurant(id)
        } else {
            None
        };
        let pub_p = {
            let t = &self.agents[&id].traits;
            (0.03 + 0.12 * t.extraversion as f64 + 0.1 * (1.0 - t.conscientiousness as f64) - 0.08 * self.agents[&id].mood as f64).clamp(0.01, 0.2) * self.pub_mult()
        };
        let (wage_mult, fatigue_mult) = (self.tech.wage_mult(), self.tech.fatigue_mult());
        let uni = self.is_student(id).then(|| self.university());
        let degree = self.degree_mult(id) * self.teacher_pay_mult(id);
        let jail = self.jail();
        // A sick officer is off the beat until they recover.
        let patrol = self.on_pub_patrol(id) && self.agents[&id].health >= 0.35;
        let pub_place = self.place_of(PlaceKind::Pub);
        let rehab = self.in_rehab(id).then(|| self.recovery_centre()).flatten();
        let sober_mult = if self.is_sober(id) { 0.3 } else { 1.0 };
        let pub_p = pub_p * sober_mult;
        // Hobby scientists spend some evenings and weekends at the lab.
        let hobby_lab = self.lab_day_for(id, weekend, hour as f64).then(|| self.place_of(PlaceKind::ResearchLab));
        let a = self.agents.get_mut(&id).unwrap();
        a.hunger = (a.hunger + 0.35 * hunger_mult * dd).min(1.0);
        a.social = (a.social - 0.15 * dd).max(0.0);
        if a.hunger >= 1.0 {
            a.health = (a.health - 0.02 * dd).max(0.0);
        }
        // Mood is pulled toward where this life actually is (see mood_target);
        // treats and good moments lift it for a while, then it settles back.
        a.mood = (a.mood + (mood_target - a.mood) * (0.15 * dd).min(0.5)).clamp(0.0, 1.0);
        if a.health <= 0.0 {
            self.die(id, "starvation and illness");
            return;
        }

        // --- choose activity ---
        let child = !a.is_adult();
        let (next_place, next_act) = if a.jailed_until > self.year {
            // In Eden Jail: no work, no pub, no plans —
            // but the town feeds its prisoners and sees to the sick ones.
            if a.health < 0.6 {
                a.health = (a.health + 0.06 * dd).min(1.0);
            }
            let j = jail;
            if a.hunger > 0.5 { (j, Activity::Eating) } else if !(7.0..23.0).contains(&hour) { (j, Activity::Sleeping) } else { (j, Activity::Resting) }
        } else if let Some(r) = rehab {
            // In the recovery centre: meals, sleep, group sessions; no pub.
            if a.hunger > 0.5 { (r, Activity::Eating) } else if !(7.0..23.0).contains(&hour) { (r, Activity::Sleeping) } else { (r, Activity::Recovering) }
        } else if a.activity == Activity::Recovering && a.health < 0.7 {
            a.health = (a.health + 0.08 * heal_mult * dd).min(1.0);
            (a.location, Activity::Recovering)
        } else if patrol && !(2.0..10.0).contains(&hour) {
            // The pub beat: on duty from late morning until the small hours.
            if a.hunger > 0.6 { a.hunger = (a.hunger - 0.5).max(0.0); }
            (pub_place, Activity::Working)
        } else if patrol {
            (a.home, Activity::Sleeping)
        } else if !(7.0..23.0).contains(&hour) {
            (a.home, Activity::Sleeping)
        } else if a.health < 0.35 {
            (self.place_of_static(PlaceKind::Hospital), Activity::Recovering)
        } else if a.hunger > 0.6 && !a.is_adult() {
            // Children are fed at home by their family.
            (a.home, Activity::Eating)
        } else if a.hunger > 0.6 {
            if a.money >= 8.0 {
                (self.choose_store(id), Activity::Shopping)
            } else {
                (a.home, Activity::Eating)
            }
        } else if child {
            if a.age_years < 3.0 {
                (if hour < 15.0 { a.home } else { self.place_of_static(PlaceKind::Park) }, Activity::Playing)
            } else if a.age_years < 6.0 {
                // Nursery at Eden School on weekday mornings.
                if !weekend && (9.0..13.0).contains(&hour) {
                    (self.school(), Activity::Studying)
                } else {
                    (if hour < 15.0 { a.home } else { self.place_of_static(PlaceKind::Park) }, Activity::Playing)
                }
            } else if !weekend && (8.0..15.0).contains(&hour) {
                (self.school(), Activity::Studying)
            } else {
                (self.place_of_static(PlaceKind::Park), Activity::Playing)
            }
        } else if let Some(u) = uni.filter(|_| !weekend && (9.0..15.0).contains(&hour) && a.energy > 0.15) {
            // Lectures at Eden University.
            (u, Activity::Studying)
        } else if !weekend && (9.0..17.0).contains(&hour) && a.workplace.is_some() && a.energy > 0.2 {
            let w = a.workplace.unwrap();
            let lab = self.places.get(w as usize).map(|p| p.kind == PlaceKind::ResearchLab).unwrap_or(false);
            (w, if lab { Activity::Researching } else { Activity::Working })
        } else if let Some(l) = hobby_lab.filter(|_| a.energy > 0.35 && a.health > 0.5) {
            (l, Activity::Researching)
        } else if let Some(p) = plan {
            (p, Activity::Socializing)
        } else if let Some(r) = dine_at.filter(|_| (18.0..21.0).contains(&hour)) {
            (r, Activity::Eating)
        } else if hour >= 18.0 && a.age_years >= 21.0 && chance(pub_p * if weekend { 1.6 } else { 1.0 }) {
            (self.place_of_static(PlaceKind::Pub), Activity::Socializing)
        } else if a.social < 0.45 || a.traits.extraversion > 0.6 {
            let k = if rand::random_bool(0.5) { PlaceKind::Park } else { PlaceKind::Cafe };
            (self.place_of_static(k), Activity::Socializing)
        } else if weekend && rand::random_bool(0.4) {
            // Weekend chilling: a lazy stroll, the sports ground, or a lie-in.
            let k = pick(&[PlaceKind::Park, PlaceKind::Sports, PlaceKind::Home]);
            if k == PlaceKind::Home { (a.home, Activity::Resting) } else { (self.place_of_static(k), Activity::Strolling) }
        } else if rand::random_bool(0.3) {
            (self.place_of_static(PlaceKind::Park), Activity::Strolling)
        } else {
            (a.home, Activity::Resting)
        };

        // --- apply activity effects ---
        let a = self.agents.get_mut(&id).unwrap();
        let changed = a.activity != next_act || a.location != next_place;
        a.location = next_place;
        a.activity = next_act;
        match next_act {
            Activity::Sleeping => a.energy = (a.energy + 0.9 * dd).min(1.0),
            Activity::Shopping => {}
            Activity::Eating => a.hunger = (a.hunger - 0.5).max(0.0),
            Activity::Working | Activity::Researching => {
                a.energy = (a.energy - 0.4 * fatigue_mult * bike * dd).max(0.0);
                // Hobby research is unpaid.
                let wage = if a.business.is_some() || (next_act == Activity::Researching && a.workplace != Some(next_place)) { 0.0 } else { job_pay(job_kind, a) * career::rank_pay_mult(a.job_rank) * wage_mult * degree };
                a.earn("wages", wage * dd as f64);
            }
            Activity::Socializing | Activity::Strolling | Activity::Playing => {
                a.energy = (a.energy - 0.1 * dd).max(0.0);
                a.mood = lift(a.mood, 0.05 * dd);
            }
            Activity::Resting => a.energy = (a.energy + 0.3 * dd).min(1.0),
            Activity::Studying => a.energy = (a.energy - 0.2 * dd).max(0.0),
            Activity::Recovering => {}
        }
        let (name, act) = (a.name.clone(), a.activity);
        if changed && log_activity {
            let pn = self.place_name(next_place);
            self.log("activity", id, None, Some(next_place), format!("{name} is {act} at {pn}."), serde_json::json!({"activity": act}));
        }
        if next_act == Activity::Researching {
            self.research_step(id, dd, jobs);
        }
        if changed && next_act == Activity::Socializing && self.places.get(next_place as usize).map(|p| p.kind == PlaceKind::Cafe).unwrap_or(false) {
            let cost = (rf(3.0, 9.0) as f64).min(self.agents[&id].money.max(0.0));
            if let Some(a) = self.agents.get_mut(&id) {
                a.money -= cost;
                *a.spending.entry("cafe".into()).or_default() += cost;
            }
            *self.store_revenue.entry(next_place).or_default() += cost;
            self.till(next_place, cost);
        }
        if next_act == Activity::Eating && self.places.get(next_place as usize).map(|p| p.kind == PlaceKind::Restaurant).unwrap_or(false) {
            self.dine(id, next_place);
        }
        self.emotion_tick(id, dy);
        if matches!(next_act, Activity::Working | Activity::Researching) {
            self.work_merit(id, dd);
        }
        if next_act == Activity::Shopping && (changed || self.agents[&id].hunger > 0.6) {
            self.shop(id, next_place);
        }
    }

    fn place_of_static(&self, k: PlaceKind) -> u32 {
        self.place_of(k)
    }

    fn school(&self) -> u32 {
        self.places.iter().find(|p| p.name.contains("School")).map(|p| p.id).unwrap_or(0)
    }

    pub fn die(&mut self, id: AgentId, cause: &str) {
        let cem = self.place_of(PlaceKind::Cemetery);
        let Some(a) = self.agents.get_mut(&id) else { return };
        if a.status == Status::Dead {
            return;
        }
        a.status = Status::Dead;
        a.cause_of_death = Some(cause.into());
        a.location = cem;
        a.busy = false;
        let (name, age, spouse, children, parents, partner) =
            (a.name.clone(), a.age_years, a.spouse, a.children.clone(), a.parents.clone(), a.partner);
        let snapshot = a.clone();
        let _ = self.db.send(DbMsg::Agent(Box::new(snapshot)));
        self.log("death", id, None, Some(cem), format!("{name} died at {age:.0} ({cause})."), serde_json::json!({"cause": cause, "age": age}));
        let mut mourners: Vec<AgentId> = children.into_iter().chain(parents).collect();
        mourners.extend(spouse);
        mourners.extend(partner);
        mourners.sort();
        mourners.dedup();
        for m in mourners {
            if let Some(x) = self.agents.get_mut(&m) {
                if x.alive() {
                    x.mood = (x.mood - 0.4).max(0.0);
                    x.remember(format!("{name} died. I miss them."));
                    if x.spouse == Some(id) { x.spouse = None; }
                    if x.partner == Some(id) { x.partner = None; }
                    let mn = x.name.clone();
                    self.log("grief", m, Some(id), None, format!("{mn} grieves for {name}."), serde_json::json!({}));
                }
            }
        }
        self.settle_estate(id);
        self.end_dead_romances();
        if let Some(b) = self.agents.get(&id).and_then(|a| a.business) {
            if let Some(bz) = self.businesses.get_mut(&b) {
                bz.founders.retain(|f| *f != id);
            }
        }
    }

    // ---------- families ----------

    fn births(&mut self, dy: f64) {
        if self.cfg.birth_cap.is_some_and(|cap| self.alive_count() >= cap) {
            return;
        }
        // Married couples, and any couple (married or not) who decided together
        // to try for a child. Unmarried couples only have children by choice.
        let fertile = |w: &World, m: AgentId, d: AgentId| {
            let (Some(x), Some(y)) = (w.agents.get(&m), w.agents.get(&d)) else { return false };
            x.status == Status::Alive && y.status == Status::Alive && x.gender == Gender::Female && y.gender == Gender::Male && (18.0..45.0).contains(&x.age_years)
        };
        let mut couples: Vec<(AgentId, AgentId, bool, bool)> = Vec::new();
        for r in self.rels.values() {
            if !matches!(r.bond, Bond::Dating | Bond::Engaged | Bond::Married) {
                continue;
            }
            let (m, d) = if self.agents.get(&r.a).map(|a| a.gender == Gender::Female).unwrap_or(false) { (r.a, r.b) } else { (r.b, r.a) };
            if !fertile(self, m, d) {
                continue;
            }
            // Married couples only conceive if they share nights (by consent).
            let married = r.bond == Bond::Married && self.civic.firsts.contains(&(r.a.min(r.b), r.a.max(r.b), "night".to_string()));
            let trying = self.wants_child(m, d);
            if married || trying {
                couples.push((m, d, married, trying));
            }
        }
        for (mom, dad, married, trying) in couples {
            let kids = self.agents[&mom].children.len();
            let plan = self.plan_on();
            let rate = if trying { if plan { 1.3 } else { 0.9 } } else if married { if plan { 0.4 } else { 0.25 } } else { 0.0 };
            if kids >= if plan { 6 } else { 4 } || !chance(rate * dy / (1.0 + kids as f64)) {
                continue;
            }
            if self.agents[&mom].pregnant_since.is_some() {
                continue;
            }
            let _ = married;
            self.conceive(mom, dad);
            if self.agents[&mom].pregnant_since.is_some() {
                // Pregnant: they stop trying for now.
                self.civic.trying.remove(&key(mom, dad));
            }
        }
    }

    fn birth(&mut self, mom: AgentId, dad: AgentId) {
        let (m, d) = (self.agents[&mom].clone(), self.agents[&dad].clone());
        // Inherit: mostly the base roll, nudged up by smarter parents. Opus stays rare.
        let best = m.tier.max(d.tier);
        let tier = match best {
            Tier::Opus | Tier::Fable if chance(0.10) => Tier::Opus,
            Tier::Opus | Tier::Fable | Tier::Sonnet if chance(0.45) => Tier::Sonnet,
            _ => roll_tier(),
        };
        let gender = self.balanced_gender(tier, 0.6);
        let family = d.name.split_whitespace().last().unwrap_or("").to_string();
        let name = self.unique_name(gender, Some(&family));
        let Some(id) = self.spawn(mom, SpawnRequest { name: Some(name.clone()), gender: Some(gender), tier: Some(tier), age: Some(0.0), ..Default::default() }) else { return };
        let hosp = self.place_of(PlaceKind::Hospital);
        let gen_ = m.generation.max(d.generation) + 1;
        if let Some(c) = self.agents.get_mut(&id) {
            c.parents = vec![mom, dad];
            c.home = m.home;
            c.location = m.home;
            c.generation = gen_;
            c.traits = Traits {
                openness: ((m.traits.openness + d.traits.openness) / 2.0 + rf(-0.2, 0.2)).clamp(0.0, 1.0),
                conscientiousness: ((m.traits.conscientiousness + d.traits.conscientiousness) / 2.0 + rf(-0.2, 0.2)).clamp(0.0, 1.0),
                extraversion: ((m.traits.extraversion + d.traits.extraversion) / 2.0 + rf(-0.2, 0.2)).clamp(0.0, 1.0),
                agreeableness: ((m.traits.agreeableness + d.traits.agreeableness) / 2.0 + rf(-0.2, 0.2)).clamp(0.0, 1.0),
                neuroticism: ((m.traits.neuroticism + d.traits.neuroticism) / 2.0 + rf(-0.2, 0.2)).clamp(0.0, 1.0),
            };
            c.memories = vec![format!("I was born to {} and {}.", m.name, d.name)];
        }
        for p in [mom, dad] {
            if let Some(x) = self.agents.get_mut(&p) {
                x.children.push(id);
                x.mood = (x.mood + 0.4).min(1.0);
                x.remember(format!("Our child {name} was born!"));
            }
            let r = self.rel(p, id);
            r.bond = Bond::Family;
            r.affinity = 0.8;
            r.trust = 0.9;
        }
        self.log("birth", mom, Some(id), Some(hosp), format!("{} and {} welcomed a baby: {name} ({tier}).", m.name, d.name), serde_json::json!({"tier": tier, "gender": gender, "father": dad}));
        self.plan_baby_bonus(mom);
        self.custody_for_newborn(mom, dad, id);
        if m.spouse != Some(dad) && mom != dad {
            self.log("unwed_parents", mom, Some(dad), Some(hosp), format!("{} and {} became parents without marrying — their choice, together.", m.name, d.name), serde_json::json!({}));
        }
    }

    fn weddings(&mut self) {
        let ready: Vec<(AgentId, AgentId)> = self
            .rels
            .values()
            .filter(|r| r.bond == Bond::Engaged && self.year - r.since_year > 0.25)
            .map(|r| (r.a, r.b))
            .collect();
        for (a, b) in ready {
            let both_alive = [a, b].iter().all(|x| self.agents.get(x).map(|y| y.status == Status::Alive).unwrap_or(false));
            if !both_alive {
                continue;
            }
            self.marry(a, b);
        }
    }

    fn marry(&mut self, a: AgentId, b: AgentId) {
        let chapel = self.place_of(PlaceKind::Chapel);
        let year = self.year;
        let r = self.rel(a, b);
        r.bond = Bond::Married;
        r.since_year = year;
        let home = self.agents[&a].home;
        let (na, nb) = (self.name(a), self.name(b));
        for (x, other) in [(a, &nb), (b, &na)] {
            if let Some(ag) = self.agents.get_mut(&x) {
                ag.spouse = Some(if x == a { b } else { a });
                ag.partner = ag.spouse;
                ag.home = home;
                ag.mood = 1.0;
                ag.remember(format!("I married {other} at the Little Chapel."));
            }
        }
        self.log("wedding", a, Some(b), Some(chapel), format!("{na} and {nb} got married at the Little Chapel!"), serde_json::json!({}));
    }

    fn heartbreak(&mut self, who: AgentId, by: AgentId, why: &str) {
        let byn = self.name(by);
        if let Some(x) = self.agents.get_mut(&who) {
            x.heartbreaks += 1;
            x.mood = (x.mood - 0.45).max(0.0);
            x.remember(format!("{byn} broke my heart ({why})."));
            let n = x.name.clone();
            let loc = x.location;
            self.log("heartbreak", who, Some(by), Some(loc), format!("{n} is heartbroken: {why}."), serde_json::json!({"why": why}));
        }
    }

    fn break_up(&mut self, initiator: AgentId, other: AgentId) {
        let year = self.year;
        let r = self.rel(initiator, other);
        let was = r.bond;
        let married_since = r.since_year;
        if !matches!(was, Bond::Dating | Bond::Engaged | Bond::Married) {
            return;
        }
        r.bond = Bond::Ex;
        r.romance *= 0.3;
        r.affinity -= 0.3;
        r.since_year = year;
        for x in [initiator, other] {
            if let Some(a) = self.agents.get_mut(&x) {
                a.partner = None;
                a.spouse = None;
            }
        }
        let (ni, no) = (self.name(initiator), self.name(other));
        let kind = if was == Bond::Married { "divorce" } else { "breakup" };
        self.log(kind, initiator, Some(other), None, format!("{ni} and {no} split up ({kind})."), serde_json::json!({"was": was}));
        self.heartbreak(other, initiator, if was == Bond::Married { "divorce" } else { "a breakup" });
        if was == Bond::Married {
            self.settle_divorce(initiator, other, married_since);
        }
        self.settle_custody(initiator, other);
    }

    // ---------- business ----------

    fn found_business(&mut self, founders: Vec<AgentId>, name: String, idea: String) {
        let year = self.year;
        if founders.iter().any(|f| self.agents.get(f).map(|a| a.business.is_some() || !a.is_adult() || year - a.last_business_closed < 3.0).unwrap_or(true)) {
            return;
        }
        // A manager Town Hall appointed keeps that job instead.
        if founders.iter().any(|f| self.civic.business_managers.values().any(|m| m == f)) {
            return;
        }
        // Teachers stay at the school rather than leave to start a business.
        if founders.iter().any(|f| self.is_teacher(*f) || self.venture_keeps(*f)) {
            return;
        }
        let place_id = self.places.len() as u32;
        self.places.push(Place { id: place_id, name: name.clone(), kind: PlaceKind::Workshop });
        let id = self.next_business;
        self.next_business += 1;
        let mut funds = 0.0;
        for f in &founders {
            if let Some(a) = self.agents.get_mut(f) {
                let invest = (a.money * 0.5).max(0.0);
                a.money -= invest;
                funds += invest;
                a.business = Some(id);
                a.workplace = Some(place_id);
                a.mood = (a.mood + 0.3).min(1.0);
                a.remember(format!("I co-founded {name}: {idea}"));
            }
        }
        let grant = self.startup_grant();
        funds += grant;
        let b = Business { id, name: name.clone(), pitch: idea.clone(), founders: founders.clone(), funds, place: place_id, founded_year: self.year, closed: false };
        let names: Vec<String> = founders.iter().map(|f| self.name(*f)).collect();
        self.log("business_founded", founders[0], founders.get(1).copied(), Some(place_id), format!("{} founded {name}: {idea}{}", names.join(" & "), if grant > 0.0 { format!(" (with a ${grant:.0} town grant)") } else { String::new() }), serde_json::json!({"business_id": id, "funds": funds, "grant": grant}));
        let _ = self.db.send(DbMsg::Business(b.clone()));
        self.businesses.insert(id, b);
        if self.civic.land.opened {
            self.site_business(place_id, id);
        }
    }

    fn run_businesses(&mut self, dd: f32) {
        let ids: Vec<u64> = self.businesses.iter().filter(|(_, b)| !b.closed).map(|(i, _)| *i).collect();
        for id in ids {
            let b = self.businesses[&id].clone();
            let founders: Vec<Agent> = b.founders.iter().filter_map(|f| self.agents.get(f)).filter(|a| a.status == Status::Alive).cloned().collect();
            if founders.is_empty() {
                // Run by Town Hall for child heirs: it stays open.
                let held = self.civic.business_heirs.get(&id).map(|h| h.iter().any(|x| self.agents.get(x).map(|a| a.alive()).unwrap_or(false))).unwrap_or(false);
                if !held {
                    self.close_business(id, "all founders are gone");
                }
                continue;
            }
            if self.is_product_business(id) {
                continue; // earns from real sales, see products.rs
            }
            let talent: f64 = founders.iter().map(|a| (a.tier.smarts() + a.capability.bonus() + a.traits.conscientiousness * 0.3) as f64).sum();
            let luck: f64 = rand::random_range(-0.7..1.5);
            let revenue = (talent * 80.0 * luck) * dd as f64;
            let salary = 45.0 * founders.len() as f64 * dd as f64;
            let bz = self.businesses.get_mut(&id).unwrap();
            bz.funds += revenue - salary;
            let funds = bz.funds;
            for f in &founders {
                if let Some(a) = self.agents.get_mut(&f.id) {
                    a.earn("business salary", salary / founders.len() as f64);
                }
                self.biz_paid(id, f.id, salary / founders.len() as f64);
            }
            self.biz_book(id, "trade", revenue);
            self.biz_book(id, "owner pay", -salary);
            if funds < -1500.0 {
                self.close_business(id, "bankruptcy");
                for f in &founders {
                    if let Some(a) = self.agents.get_mut(&f.id) {
                        a.mood = (a.mood - 0.4).max(0.0);
                    }
                }
            }
        }
    }

    pub(super) fn close_business_pub(&mut self, id: u64, why: &str) {
        self.close_business(id, why)
    }

    fn close_business(&mut self, id: u64, why: &str) {
        let Some(b) = self.businesses.get_mut(&id) else { return };
        b.closed = true;
        let b = b.clone();
        for f in &b.founders {
            let job = self.place_of(PlaceKind::Office);
            if let Some(a) = self.agents.get_mut(f) {
                a.business = None;
                a.last_business_closed = self.year;
                a.workplace = Some(job);
                a.job_rank = 0;
                a.remember(format!("My business {} closed ({why}).", b.name));
            }
        }
        let _ = self.db.send(DbMsg::Business(b.clone()));
        self.log("business_closed", b.founders.first().copied().unwrap_or(GOD_ID), None, Some(b.place), format!("{} closed ({why}).", b.name), serde_json::json!({"business_id": id}));
    }

    // ---------- encounters ----------

    pub fn llm_available(&mut self) -> bool {
        let now = Instant::now();
        while self.llm_window.front().map(|t| now.duration_since(*t).as_secs() > 3600).unwrap_or(false) {
            self.llm_window.pop_front();
        }
        self.cfg.llm_enabled
            && !self.paused
            && self.llm_in_flight < self.cfg.llm_concurrency
            && self.llm_window.len() + 2 <= self.cfg.llm_calls_per_hour
            && self.tokens_used < self.cfg.token_budget
    }

    fn cooldown_years(&self) -> f64 {
        self.cfg.llm_cooldown_secs * self.cfg.time_scale / SECS_PER_YEAR
    }

    fn encounters(&mut self) -> Vec<Job> {
        let mut by_place: HashMap<u32, Vec<AgentId>> = HashMap::new();
        for a in self.agents.values() {
            if a.status == Status::Alive && !a.busy && a.activity != Activity::Sleeping {
                by_place.entry(a.location).or_default().push(a.id);
            }
        }
        let mut jobs = Vec::new();
        let mut used: HashSet<AgentId> = HashSet::new();
        for (place, ids) in by_place {
            if ids.len() < 2 {
                continue;
            }
            for i in 0..ids.len() {
                for j in (i + 1)..ids.len() {
                    let (a, b) = (ids[i], ids[j]);
                    if used.contains(&a) || used.contains(&b) {
                        continue;
                    }
                    let ex = (self.agents[&a].traits.extraversion + self.agents[&b].traits.extraversion) as f64 / 2.0;
                    if !chance(0.03 + 0.12 * ex) {
                        continue;
                    }
                    used.insert(a);
                    used.insert(b);
                    let (meaningful, is_new) = {
                        let r = self.rel(a, b);
                        (r.romance > 0.3 || r.affinity > 0.35 || matches!(r.bond, Bond::Dating | Bond::Engaged | Bond::Married | Bond::BestFriend), r.interactions < 2)
                    };
                    let cd = self.cooldown_years();
                    let cooled = self.year - self.agents[&a].last_llm_at > cd && self.year - self.agents[&b].last_llm_at > cd;
                    let want_llm = cooled && chance(if meaningful || is_new { 0.35 } else { 0.1 });
                    if want_llm && self.llm_available() {
                        jobs.push(Job::Convo(self.make_convo(a, b, place)));
                    } else {
                        self.small_talk(a, b, place);
                    }
                }
            }
        }
        jobs
    }

    fn compatibility(&self, a: AgentId, b: AgentId) -> f32 {
        let (x, y) = (&self.agents[&a].traits, &self.agents[&b].traits);
        let diff = (x.openness - y.openness).abs() + (x.conscientiousness - y.conscientiousness).abs() + (x.extraversion - y.extraversion).abs();
        let warmth = (x.agreeableness + y.agreeableness) / 2.0 - (x.neuroticism + y.neuroticism) / 4.0;
        (0.5 - diff / 3.0) * 0.6 + warmth * 0.6 - 0.1
    }

    /// Cheap rule-based interaction: no tokens, still logged.
    fn small_talk(&mut self, a: AgentId, b: AgentId, place: u32) {
        let comp = self.compatibility(a, b);
        let romantic = self.can_romance(a, b);
        let opposite = self.agents[&a].gender != self.agents[&b].gender;
        let delta = comp * rf(0.02, 0.12) + rf(-0.03, 0.03);
        let (bond, romance, affinity) = {
            let r = self.rel(a, b);
            r.interactions += 1;
            r.affinity = (r.affinity + delta).clamp(-1.0, 1.0);
            r.trust = (r.trust + delta * 0.5).clamp(0.0, 1.0);
            if romantic && matches!(r.bond, Bond::Acquaintance | Bond::Friend | Bond::BestFriend | Bond::Dating | Bond::Engaged) {
                r.romance = (r.romance + rf(0.0, 0.12) * if opposite { 1.0 } else { 0.2 } * (comp + 0.3).max(0.0)).clamp(0.0, 1.0);
            }
            (r.bond, r.romance, r.affinity)
        };
        for x in [a, b] {
            if let Some(ag) = self.agents.get_mut(&x) {
                ag.social = (ag.social + 0.3).min(1.0);
            }
        }
        let topic = pick(&["the weather", "work", "the god", "groceries", "their dreams", "the lab's latest news", "old memories", "the park's flowers"]);
        let (na, nb) = (self.name(a), self.name(b));
        self.log("small_talk", a, Some(b), Some(place), format!("{na} and {nb} chatted about {topic}."), serde_json::json!({"affinity_delta": delta, "topic": topic}));
        self.upgrade_friendship(a, b);
        self.banter(a, b, place, topic);
        self.maybe_teach(a, b, place);
        if romantic {
            self.maybe_affair(a, b, place, romance);
            self.tender_moment(a, b, place);
        }

        // Life still moves without tokens: rule-based milestones, rarer than LLM ones.
        let single = |w: &World, x: AgentId| w.agents[&x].partner.is_none() && w.agents[&x].spouse.is_none();
        if romantic && romance > 0.55 && matches!(bond, Bond::Friend | Bond::BestFriend | Bond::Acquaintance) && single(self, a) && single(self, b) && chance(0.15) {
            self.apply_intent(a, b, "confess_love", None, Some(romance > 0.6 && affinity > 0.2), place);
        } else if bond == Bond::Dating && romance > 0.75 && chance(0.08) {
            self.apply_intent(a, b, "propose", None, Some(affinity > 0.3), place);
        } else if matches!(bond, Bond::Dating | Bond::Married | Bond::Engaged) && affinity < -0.2 && chance(0.2) {
            self.apply_intent(a, b, "break_up", None, None, place);
        } else if matches!(bond, Bond::Friend | Bond::BestFriend) && affinity > 0.5 && chance(0.004) {
            let name = format!("{} & {} Co.", na.split(' ').next().unwrap_or(""), nb.split(' ').next().unwrap_or(""));
            let idea = pick(&["a bakery", "a repair shop", "a tea house", "a tutoring service", "a flower stall", "a robotics workshop"]).to_string();
            self.apply_intent(a, b, "pitch_business", Some((name, idea)), Some(true), place);
        }
    }

    fn context_for(&self, me: AgentId, other: AgentId, place: u32) -> String {
        let a = &self.agents[&me];
        let o = &self.agents[&other];
        let r = self.rels.get(&key(me, other));
        let bond = r.map(|r| serde_json::to_value(r.bond).unwrap().as_str().unwrap_or("").to_string()).unwrap_or("stranger".into());
        let (aff, rom) = r.map(|r| (r.affinity, r.romance)).unwrap_or((0.0, 0.0));
        let mems = if a.memories.is_empty() { "none yet".into() } else { a.memories.iter().rev().take(6).cloned().collect::<Vec<_>>().join(" | ") };
        format!(
            "Place: {place}. Time: year {year:.1} of Eden.\n\
             Your state: mood {mood:.1}/1, money ${money:.0}, health {health:.1}/1, hunger {hunger:.1}/1.\n\
             Your recent memories: {mems}\n\
             {research}\
             {carrying}\
             {heart}\
             The other person: {other_persona}\n\
             Your relationship with them: {bond} (liking {aff:.2} on -1..1, romantic attraction {rom:.2} on 0..1).",
            place = self.place_name(place),
            year = self.year,
            mood = a.mood,
            money = a.money,
            health = a.health,
            hunger = a.hunger,
            other_persona = o.persona(),
            heart = format!("{}{}{}", self.heart_lines(me, other), self.life_lines(me), format!("{}{}{}", self.psyche_lines(me), self.bank_lines(me), format!("{}{}{}{}", self.alimony_lines(me), self.market_lines(me), self.custody_lines(me), format!("{}{}{}{}", self.court_lines(me), self.politics_lines(me), self.education_lines(me), format!("{}{}{}", self.rehab_lines(me), self.stock_lines(me), format!("{}{}{}", self.car_lines(me), self.transit_lines(me), self.tech_lines(me))))))),
            carrying = {
                let c = self.carrying(me);
                if c.is_empty() { String::new() } else { format!("You are carrying: {}.\n", c.join(", ")) }
            },
            research = match (self.research_line(me), self.research_line(other)) {
                (None, None) => String::new(),
                (mine, theirs) => format!(
                    "Research: {} {}\n",
                    mine.unwrap_or_else(|| if self.is_researcher(me) { "You have no research project right now.".into() } else { String::new() }),
                    theirs.map(|t| format!("(Them: {})", t.replace("You are", "they are"))).unwrap_or_default()
                ),
            },
        )
    }

    fn system_for(&self, id: AgentId) -> String {
        let a = &self.agents[&id];
        format!(
            "You are {persona}\n\
             You live a human life in Eden, a small town with homes, a supermarket, a research lab, offices, a workshop, parks, a cafe, a hospital and a chapel. \
             Eden was made by a god who watches everything. You can make friends, fall in love, marry, have children, start businesses, get hurt and grow old. \
             Stay fully in character as this person. Be natural, specific and brief. Let your personality drive choices; you don't have to be nice. \
             You have real feelings: you can tease, joke, be playful, flirt, sulk, get jealous, cry over what you haven't achieved, even cheat on a partner if that's who you are. \
             Think like a real human, not an assistant: your mood shifts for no clear reason, your body affects how you feel (tiredness, hunger, cramps), \
             you worry about getting older and what you haven't done. You feel empathy and sympathy when others hurt and may comfort or help them; \
             you also hold grudges and can want petty revenge (never violence). Speak in your own voice — soft-spoken, blunt, warm or sharp, as your temperament is.\n\n{REPLY_SCHEMA}",
            persona = a.persona()
        )
    }

    fn make_convo(&mut self, a: AgentId, b: AgentId, place: u32) -> ConvoJob {
        let (na, nb) = (self.name(a), self.name(b));
        let job = ConvoJob {
            a,
            b,
            place,
            system_a: self.system_for(a),
            prompt_a: format!("{}\n\nYou run into {nb}. Start a conversation (or act on how you feel about them).", self.context_for(a, b, place)),
            system_b: self.system_for(b),
            prompt_b_template: format!("{}\n\n{na} says to you: \"{{A_SAID}}\"{{A_INTENT}}\nReply in character.", self.context_for(b, a, place)),
            tier_a: self.agents[&a].tier,
            cap_a: self.agents[&a].capability,
            tier_b: self.agents[&b].tier,
            cap_b: self.agents[&b].capability,
        };
        let year = self.year;
        for x in [a, b] {
            if let Some(ag) = self.agents.get_mut(&x) {
                ag.busy = true;
                ag.last_llm_at = year;
            }
        }
        self.llm_in_flight += 1;
        let now = Instant::now();
        self.llm_window.push_back(now);
        self.llm_window.push_back(now);
        job
    }

    pub fn intent_hint(intent: &str) -> &'static str {
        match intent {
            "confess_love" => "\n(They are confessing romantic love to you. Set \"accept\" true if you feel the same, false if not.)",
            "propose" => "\n(They are proposing marriage. Set \"accept\" true to say yes, false to say no.)",
            "pitch_business" => "\n(They are inviting you to start a business together. Set \"accept\" true to join, false to decline.)",
            "break_up" => "\n(They are breaking up with you.)",
            "flirt" => "\n(They seem to be flirting with you.)",
            "argue" => "\n(They seem to be picking a fight.)",
            "tease" => "\n(They are teasing you.)",
            "joke" => "\n(They are being playful and joking around.)",
            "comfort" => "\n(They are trying to comfort you.)",
            "help" => "\n(They are offering to help you.)",
            "collaborate" => "\n(They are inviting you to work together on research. Set \"accept\" true to join, false to decline.)",
            _ => "",
        }
    }

    pub fn apply(&mut self, res: JobResult) {
        match res {
            JobResult::Convo { job, a, b, tokens } => {
                self.llm_in_flight = self.llm_in_flight.saturating_sub(1);
                self.tokens_used += tokens;
                for x in [job.a, job.b] {
                    if let Some(ag) = self.agents.get_mut(&x) {
                        ag.busy = false;
                    }
                }
                if self.agents.get(&job.a).map(|x| x.status != Status::Alive).unwrap_or(true)
                    || self.agents.get(&job.b).map(|x| x.status != Status::Alive).unwrap_or(true)
                {
                    return;
                }
                self.apply_convo(job, a, b);
            }
            JobResult::Research { job, reply, tokens } => {
                self.llm_in_flight = self.llm_in_flight.saturating_sub(1);
                self.tokens_used += tokens;
                self.apply_research(job, reply);
            }
            JobResult::Dream { job, reply, tokens } => {
                self.llm_in_flight = self.llm_in_flight.saturating_sub(1);
                self.tokens_used += tokens;
                self.apply_dream(job, reply);
            }
            JobResult::Whisper { job, reply, tokens } => {
                self.llm_in_flight = self.llm_in_flight.saturating_sub(1);
                self.tokens_used += tokens;
                if let Some(ag) = self.agents.get_mut(&job.agent) {
                    ag.busy = false;
                }
                let name = self.name(job.agent);
                match reply {
                    Some(r) => {
                        if let Some(ag) = self.agents.get_mut(&job.agent) {
                            ag.remember(format!("God spoke to me: \"{}\". I answered: \"{}\"", job.message, r.say));
                            ag.mood = (ag.mood + r.feeling * 0.2).clamp(0.0, 1.0);
                        }
                        let loc = self.agents.get(&job.agent).map(|a| a.location);
                        self.log("prayer", job.agent, Some(GOD_ID), loc, format!("{name} answers God: \"{}\"", r.say), serde_json::json!({"thought": r.thought, "feeling": r.feeling}));
                        // A whisper that names a venture becomes an idea to think over.
                        self.consider_whisper(job.agent, &job.message, (0.5 + 0.5 * r.feeling).clamp(0.0, 1.0), r.venture.as_ref());
                    }
                    None => self.log("prayer", job.agent, Some(GOD_ID), None, format!("{name} heard God but could not find words."), serde_json::json!({})),
                }
            }
        }
    }

    fn apply_convo(&mut self, job: ConvoJob, ra: Option<Reply>, rb: Option<Reply>) {
        let (a, b, place) = (job.a, job.b, job.place);
        let Some(ra) = ra else {
            self.small_talk(a, b, place);
            return;
        };
        let (na, nb) = (self.name(a), self.name(b));
        let ea = ra.emotion.as_deref().and_then(emotion::normalize).unwrap_or("calm");
        self.log("speech", a, Some(b), Some(place), format!("{na} {} → {nb}: \"{}\"", emoji(ea), ra.say), serde_json::json!({"thought": ra.thought, "feeling": ra.feeling, "intent": ra.intent, "emotion": ea, "model": job.tier_a}));
        self.feel(a, ea);
        let fb = rb.as_ref().map(|r| r.feeling).unwrap_or(0.0);
        if let Some(rb) = &rb {
            let eb = rb.emotion.as_deref().and_then(emotion::normalize).unwrap_or("calm");
            self.log("speech", b, Some(a), Some(place), format!("{nb} {} → {na}: \"{}\"", emoji(eb), rb.say), serde_json::json!({"thought": rb.thought, "feeling": rb.feeling, "intent": rb.intent, "emotion": eb, "accept": rb.accept, "model": job.tier_b}));
            self.feel(b, eb);
            if eb == "crying" {
                self.cry(b, &format!("what {na} said"));
            }
        }
        let romantic = self.can_romance(a, b);
        {
            let r = self.rel(a, b);
            r.interactions += 1;
            r.affinity = (r.affinity + (ra.feeling + fb) * 0.12).clamp(-1.0, 1.0);
            r.trust = (r.trust + (ra.feeling + fb) * 0.05).clamp(0.0, 1.0);
            if romantic && (ra.intent == "flirt" || ra.intent == "confess_love") && fb > 0.2 {
                r.romance = (r.romance + 0.12 * fb).min(1.0);
            }
        }
        for (x, other, said, thought) in [(a, &nb, &ra.say, &ra.thought), (b, &na, &rb.as_ref().map(|r| r.say.clone()).unwrap_or_default(), &rb.as_ref().map(|r| r.thought.clone()).unwrap_or_default())] {
            if let Some(ag) = self.agents.get_mut(&x) {
                ag.social = (ag.social + 0.4).min(1.0);
                if !said.is_empty() {
                    ag.remember(format!("Told {other}: \"{}\" (thought: {})", trunc(said, 90), trunc(thought, 60)));
                }
            }
        }
        self.upgrade_friendship(a, b);
        let biz = ra.business_name.clone().zip(ra.business_idea.clone());
        let accept = rb.as_ref().and_then(|r| r.accept);
        if romantic || !matches!(ra.intent.as_str(), "confess_love" | "propose") {
            self.apply_intent(a, b, &ra.intent.clone(), biz, accept, place);
        }
        if ea == "crying" {
            self.cry(a, &format!("talking with {nb}"));
        }
        // Flirting with someone else while taken, and they like it: an affair.
        if romantic && matches!(ra.intent.as_str(), "flirt" | "confess_love") && fb > 0.2 && self.partner_of(a).is_some_and(|p| p != b) {
            self.start_affair(a, b, place);
        }
        if let Some(rb) = rb {
            if rb.intent == "break_up" {
                self.apply_intent(b, a, "break_up", None, None, place);
            }
        }
    }

    /// Turn an intention into a life event.
    fn apply_intent(&mut self, a: AgentId, b: AgentId, intent: &str, biz: Option<(String, String)>, accept: Option<bool>, place: u32) {
        let (na, nb) = (self.name(a), self.name(b));
        let year = self.year;
        let bond = self.rel(a, b).bond;
        let free = |w: &World, x: AgentId| w.agents[&x].partner.is_none() && w.agents[&x].spouse.is_none();
        if matches!(intent, "confess_love" | "propose" | "flirt") && self.can_romance(a, b) {
            self.give_gift(a, b, place);
        }
        match intent {
            "confess_love" if !matches!(bond, Bond::Dating | Bond::Engaged | Bond::Married) => {
                if !(free(self, a) && free(self, b)) {
                    return;
                }
                if accept.unwrap_or(false) {
                    let r = self.rel(a, b);
                    r.bond = Bond::Dating;
                    r.romance = r.romance.max(0.6);
                    r.since_year = year;
                    for (x, y) in [(a, b), (b, a)] {
                        let yn = self.name(y);
                        if let Some(ag) = self.agents.get_mut(&x) {
                            ag.partner = Some(y);
                            ag.mood = (ag.mood + 0.4).min(1.0);
                            ag.remember(format!("{yn} and I fell in love."));
                        }
                    }
                    self.log("love", a, Some(b), Some(place), format!("{na} confessed their love to {nb} — and {nb} feels the same! They are now dating."), serde_json::json!({}));
                } else {
                    self.log("rejection", a, Some(b), Some(place), format!("{na} confessed their love to {nb}, but was turned down."), serde_json::json!({}));
                    self.heartbreak(a, b, "unrequited love");
                    self.rel(a, b).romance *= 0.5;
                }
            }
            "propose" if bond == Bond::Dating && self.year - self.rels[&key(a, b)].since_year > 0.3 => {
                if accept.unwrap_or(false) {
                    let r = self.rel(a, b);
                    r.bond = Bond::Engaged;
                    r.since_year = year;
                    self.log("engagement", a, Some(b), Some(place), format!("{na} proposed to {nb} — they said yes! A wedding is coming."), serde_json::json!({}));
                } else {
                    self.log("proposal_declined", a, Some(b), Some(place), format!("{na} proposed to {nb}, who said not yet."), serde_json::json!({}));
                    if let Some(ag) = self.agents.get_mut(&a) {
                        ag.mood = (ag.mood - 0.25).max(0.0);
                    }
                }
            }
            "break_up" => self.break_up(a, b),
            "pitch_business" => {
                let both_adult = self.agents[&a].is_adult() && self.agents[&b].is_adult();
                let free_biz = self.agents[&a].business.is_none() && self.agents[&b].business.is_none();
                if !(both_adult && free_biz) {
                    return;
                }
                let (name, idea) = biz.unwrap_or_else(|| (format!("{} Ventures", na.split(' ').next().unwrap_or("")), "a small shop".into()));
                if accept.unwrap_or(false) {
                    self.found_business(vec![a, b], name, idea);
                } else {
                    self.log("pitch_declined", a, Some(b), Some(place), format!("{na} pitched \"{name}\" ({idea}) to {nb}, who declined."), serde_json::json!({}));
                }
            }
            "collaborate" => self.collaborate(a, b, accept, place),
            "comfort" | "help" => {
                {
                    let r = self.rel(a, b);
                    r.affinity = (r.affinity + 0.08).min(1.0);
                    r.trust = (r.trust + 0.06).min(1.0);
                }
                if let Some(x) = self.agents.get_mut(&b) {
                    x.mood = lift(x.mood, 0.1);
                }
                self.feel(a, "empathetic");
                self.feel(b, "grateful");
                let what = if intent == "comfort" { "comforted" } else { "helped" };
                self.log(if intent == "comfort" { "comfort" } else { "helped" }, a, Some(b), Some(place), format!("{na} {what} {nb}."), serde_json::json!({"llm": true}));
            }
            "tease" | "joke" => {
                let landed = accept.unwrap_or(true);
                let r = self.rel(a, b);
                r.affinity = (r.affinity + if landed { 0.04 } else { -0.03 }).clamp(-1.0, 1.0);
                self.feel(a, if intent == "tease" { "teasing" } else { "playful" });
            }
            "argue" => {
                let r = self.rel(a, b);
                r.affinity = (r.affinity - 0.15).max(-1.0);
                self.log("argument", a, Some(b), Some(place), format!("{na} and {nb} argued."), serde_json::json!({}));
            }
            _ => {}
        }
    }

    // ---------- god powers ----------

    pub fn whisper(&mut self, agent: AgentId, message: String) -> Result<WhisperJob, String> {
        let Some(a) = self.agents.get(&agent) else { return Err("no such agent".into()) };
        if a.status != Status::Alive {
            return Err(format!("{} is {:?}", a.name, a.status));
        }
        if a.busy {
            return Err(format!("{} is busy, try again in a moment", a.name));
        }
        if !self.cfg.llm_enabled || self.paused || self.tokens_used >= self.cfg.token_budget {
            return Err("thinking is disabled right now (paused, llm off, or budget spent)".into());
        }
        let job = WhisperJob {
            agent,
            message: message.clone(),
            system: self.system_for(agent),
            prompt: format!(
                "{}\n\nSuddenly you hear the voice of God, the creator of Eden, speaking only to you: \"{message}\"\nRespond in character. You are your own person: if what God asks would be unfair or harmful to the people of Eden, you may refuse. If God's words suggest building or starting something, also add a key \"venture\" to your JSON: {{\"what\": \"<the kind of place, e.g. hotel, waterpark, car factory>\", \"name\": \"<what you'd call it>\", \"category\": \"<one of: hospitality, leisure, industry, shop, transport, finance, services>\", \"size\": \"<small, medium or large>\"}} — otherwise \"venture\": null.",
                self.context_for_self(agent)
            ),
            tier: a.tier,
            cap: a.capability,
        };
        let n = a.name.clone();
        let loc = a.location;
        self.agents.get_mut(&agent).unwrap().busy = true;
        self.llm_in_flight += 1;
        self.llm_window.push_back(Instant::now());
        self.log("divine_whisper", GOD_ID, Some(agent), Some(loc), format!("God whispered to {n}: \"{message}\""), serde_json::json!({}));
        Ok(job)
    }

    fn context_for_self(&self, me: AgentId) -> String {
        let a = &self.agents[&me];
        let mems = a.memories.iter().rev().take(6).cloned().collect::<Vec<_>>().join(" | ");
        format!("Place: {}. Your mood {:.1}/1, money ${:.0} in hand{}. Recent memories: {mems}", self.place_name(a.location), a.mood, a.money, { let saved = self.savings_of(me); if saved >= 1.0 { format!(", ${saved:.0} saved in the bank (all yours to spend)") } else { String::new() } })
    }

    pub fn smite(&mut self, id: AgentId) -> Result<(), String> {
        match self.agents.get(&id) {
            Some(a) if a.status != Status::Dead => {
                self.die(id, "struck down by God");
                Ok(())
            }
            Some(_) => Err("already dead".into()),
            None => Err("no such agent".into()),
        }
    }

    pub fn bless(&mut self, id: AgentId) -> Result<(), String> {
        let Some(a) = self.agents.get_mut(&id) else { return Err("no such agent".into()) };
        if a.status == Status::Dead {
            return Err("already dead".into());
        }
        a.health = 1.0;
        a.mood = 1.0;
        a.earn("blessings", 500.0);
        a.remember("I felt blessed by God: healthy, happy and a little richer.");
        let (n, loc) = (a.name.clone(), a.location);
        self.log("blessing", GOD_ID, Some(id), Some(loc), format!("God blessed {n}."), serde_json::json!({}));
        Ok(())
    }

    /// Server stop: everyone goes to sleep, no thinking.
    pub fn sleep_all(&mut self) {
        self.paused = true;
        for a in self.agents.values_mut() {
            if a.status == Status::Alive {
                a.status = Status::Asleep;
                a.busy = false;
            }
        }
        self.llm_in_flight = 0;
        self.clear_awaiting();
        self.log("world_sleep", GOD_ID, None, None, "God paused time. All of Eden falls asleep.".into(), serde_json::json!({}));
        self.persist_all();
    }

    pub fn wake_all(&mut self) {
        self.paused = false;
        let mut n = 0;
        for a in self.agents.values_mut() {
            if a.status == Status::Asleep {
                a.status = Status::Alive;
                a.busy = false;
                n += 1;
            }
        }
        self.log("world_wake", GOD_ID, None, None, format!("Time flows again. {n} souls wake up."), serde_json::json!({}));
    }
}

fn trunc(s: &str, n: usize) -> String {
    if s.chars().count() <= n { s.to_string() } else { format!("{}…", s.chars().take(n).collect::<String>()) }
}
