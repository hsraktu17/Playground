//! The Eden Growth Plan: Town Hall spends heavily, every day, on research,
//! city development and families, to grow the town. All rule-based.
//!
//! - Research: grants to everyone at the Research Lab and the Tech Lab, a
//!   bigger Tech Lab, and faster work at both benches.
//! - City: road repairs, new family homes when houses get crowded, street
//!   trees and lamps that lift everyone's mood a little.
//! - Families: a baby bonus at every birth, extra child benefit, date-night
//!   vouchers for couples, and more help making the choice to have children.
//!   Intimacy is still only ever between two consenting adults; the plan
//!   only makes couples more likely to want it and to want a family.
//! - Young newcomers: Town Hall invites young people (18–24) from abroad,
//!   paying their move and a starter grant, so Eden gets younger.
//! - School: smaller classes, a teacher's bonus, and the best teacher Eden
//!   has brought in on day one.

use super::*;
use serde_json::{Value, json};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GrowthPlan {
    #[serde(default)]
    pub active: bool,
    #[serde(default)]
    pub since: f64,
    /// Money spent so far, by line.
    #[serde(default)]
    pub spent: BTreeMap<String, f64>,
    #[serde(default)]
    pub housing_fund: f64,
    #[serde(default)]
    pub homes_built: u32,
    #[serde(default)]
    pub baby_bonuses: u32,
    #[serde(default)]
    pub births_since: u32,
    #[serde(default)]
    pub population_at_start: usize,
    /// Saved up toward the next young newcomer's move.
    #[serde(default)]
    pub youth_fund: f64,
    #[serde(default)]
    pub youth_invited: u32,
    #[serde(default)]
    pub last_youth: f64,
    /// The one Fable mind has been invited.
    #[serde(default)]
    pub fable_invited: bool,
    /// Borrowed money set aside for the plan (it sits in the treasury).
    #[serde(default)]
    pub fund: f64,
    /// What Town Hall still owes the bank for the plan.
    #[serde(default)]
    pub loan_balance: f64,
    #[serde(default)]
    pub loan_borrowed: f64,
    #[serde(default)]
    pub loan_daily: f64,
    #[serde(default)]
    pub loan_last_draw: f64,
    #[serde(default)]
    pub loan_missed: u32,
}

/// The treasury never goes below this because of the plan.
const RESERVE: f64 = 150_000.0;
/// Share of the treasury above the reserve spent each day.
const DAILY_SHARE: f64 = 0.004;
const DAILY_CAP: f64 = 6_000.0;
/// The growth loan: Town Hall borrows from Eden Savings Bank to fund the plan.
const LOAN_DRAW: f64 = 60_000.0;
/// Borrow again when the plan's fund falls below this.
const LOAN_REFILL_BELOW: f64 = 15_000.0;
/// The most Town Hall may owe the bank for the plan.
const LOAN_CAP: f64 = 500_000.0;
const LOAN_RATE: f64 = 0.05;
/// Growth loans are repaid over ten years.
const LOAN_TERM_DAYS: f64 = 3650.0;
/// The plan spends at most this much of its borrowed fund a day.
const FUND_DAILY: f64 = 1_500.0;
pub const BABY_BONUS: f64 = 2_000.0;
const HOME_COST: f64 = 20_000.0;
const TEACHER_BONUS: f64 = 30.0; // per teacher per day
const CROWDED: f64 = 16.0; // residents per home building (flats and terraces hold many)
/// Town Hall pays this for each young newcomer: travel, a room, a start.
const YOUTH_GRANT: f64 = 5_000.0;
/// ...of which they get this much to start life with.
const YOUTH_START: f64 = 1_500.0;
/// At most one young newcomer this often.
const YOUTH_GAP_DAYS: f64 = 14.0;
const COUNTRIES: &[&str] = &["Brazil", "Kenya", "Japan", "Poland", "Mexico", "Vietnam", "Nigeria", "Portugal", "Indonesia", "Ghana", "Chile", "Turkey", "the Philippines", "Morocco", "Peru", "South Korea", "Egypt", "Ukraine", "Colombia", "Ethiopia"];
const DREAMS: &[(&str, &str)] = &[
    ("science", "came to study and work at Eden's labs"),
    ("cooking", "came to cook and maybe open a little place one day"),
    ("carpentry", "came to build things in a town that's still growing"),
    ("storytelling", "came to teach and write"),
    ("comedy", "came to make people laugh and see the world"),
    ("music", "came for the music and a fresh start"),
    ("leadership", "came to start a business where land is still cheap"),
];
const HOME_NAMES: &[&str] = &["Linden Court", "Rosemary Mews", "Canal Row", "Orchard Close", "Bell Lane Houses", "Juniper Terrace", "Willow Yard", "Chestnut Square", "Mill Lane Cottages", "Lantern Row"];

impl World {
    pub fn plan_on(&self) -> bool {
        self.civic.growth_plan.active
    }

    /// How much the plan can spend today.
    fn plan_budget(&self) -> f64 {
        if !self.plan_on() {
            return 0.0;
        }
        let fund = self.plan_fund_today();
        if self.austerity() {
            return fund;
        }
        let own = self.civic.treasury - self.civic.growth_plan.fund;
        (((own - RESERVE).max(0.0) * DAILY_SHARE) + fund).min(DAILY_CAP)
    }

    /// Today's draw on the borrowed fund.
    fn plan_fund_today(&self) -> f64 {
        self.civic.growth_plan.fund.min(FUND_DAILY).min(self.civic.treasury.max(0.0))
    }

    /// The plan has money to spend: a treasury above the reserve, or a bank loan.
    fn plan_funded(&self) -> bool {
        self.plan_on() && (self.civic.treasury - self.civic.growth_plan.fund > RESERVE || self.civic.growth_plan.fund >= 1_000.0)
    }

    /// Research benches work this much faster while the plan funds them.
    pub(super) fn plan_research_mult(&self) -> f32 {
        if self.plan_funded() { 1.6 } else { 1.0 }
    }

    /// Once a day: repay the growth loan, and borrow more when the plan's
    /// fund runs low and the treasury can't pay for the plan itself.
    fn plan_loan_day(&mut self) {
        let place = self.bank_place();
        let mayor = self.civic.mayor.unwrap_or(GOD_ID);
        // Borrowed money is in the treasury; if town bills ate it, it's gone.
        let t = self.civic.treasury.max(0.0);
        let gp = &mut self.civic.growth_plan;
        gp.fund = gp.fund.min(t);
        // Repay.
        if gp.loan_balance > 0.0 {
            let interest = gp.loan_balance * LOAN_RATE / 365.0;
            let due = gp.loan_daily.min(gp.loan_balance + interest);
            if self.civic.treasury - self.civic.growth_plan.fund >= due + 200.0 {
                self.book("growth loan repayment", -due);
                let gp = &mut self.civic.growth_plan;
                gp.loan_balance = (gp.loan_balance + interest - due).max(0.0);
                gp.loan_missed = 0;
                self.bank.equity += interest;
                self.bank.interest_earned += interest;
                if self.civic.growth_plan.loan_balance < 1.0 {
                    let b = self.civic.growth_plan.loan_borrowed;
                    self.civic.growth_plan.loan_balance = 0.0;
                    self.log("plan_loan_repaid", mayor, None, place, format!("Town Hall paid off the Growth Plan loan from Eden Savings Bank (${b:.0} borrowed in all)."), json!({"borrowed": b}));
                }
            } else {
                let gp = &mut self.civic.growth_plan;
                gp.loan_balance += interest;
                gp.loan_missed += 1;
                if gp.loan_missed % 30 == 0 {
                    let bal = gp.loan_balance;
                    self.log("plan_loan_missed", mayor, None, place, format!("Town Hall is behind on the Growth Plan loan: ${bal:.0} owed to Eden Savings Bank."), json!({"balance": bal}));
                }
            }
        }
        // Borrow.
        let gp = &self.civic.growth_plan;
        let own = self.civic.treasury - gp.fund;
        if !gp.active || !self.bank.open || gp.fund >= LOAN_REFILL_BELOW || own > RESERVE + 20_000.0 || self.year - gp.loan_last_draw < 30.0 / 365.0 || gp.loan_missed > 0 {
            return;
        }
        let amount = LOAN_DRAW.min(LOAN_CAP - gp.loan_balance).min(self.bank.reserves() * 0.1).floor();
        if amount < 5_000.0 {
            return;
        }
        self.book("growth loan", amount);
        let year = self.year;
        let gp = &mut self.civic.growth_plan;
        gp.fund += amount;
        gp.loan_balance += amount;
        gp.loan_borrowed += amount;
        gp.loan_last_draw = year;
        gp.loan_daily = gp.loan_balance * (1.0 + LOAN_RATE * LOAN_TERM_DAYS / 365.0 / 2.0) / LOAN_TERM_DAYS;
        let (bal, daily) = (gp.loan_balance, gp.loan_daily);
        let who = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        self.log(
            "plan_loan",
            mayor,
            None,
            place,
            format!("{who} borrowed ${amount:.0} from Eden Savings Bank for the Growth Plan — research, homes, families and newcomers. Town Hall owes ${bal:.0} on it at {:.0}%, repaying ${daily:.0} a day over ten years.", LOAN_RATE * 100.0),
            json!({"amount": amount, "balance": bal, "daily": daily}),
        );
    }

    fn plan_spend(&mut self, line: &str, amount: f64) {
        if amount <= 0.0 {
            return;
        }
        self.book(line, -amount);
        *self.civic.growth_plan.spent.entry(line.to_string()).or_default() += amount;
    }

    pub(super) fn growth_plan_day(&mut self) {
        self.plan_loan_day();
        let budget = self.plan_budget();
        if budget < 50.0 {
            return;
        }
        // Today's share of the borrowed fund is released for spending.
        let from_fund = self.plan_fund_today();
        self.civic.growth_plan.fund -= from_fund;
        let (research, city, family, youth) = (budget * 0.35, budget * 0.3, budget * 0.2, budget * 0.15);
        self.invite_youth(youth);

        // ---- Research grants: paid to the people at both labs. ----
        let lab_people: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && (self.is_researcher(a.id) || self.is_tech_staff(a.id))).map(|a| a.id).collect();
        if !lab_people.is_empty() {
            let grant = research * 0.5 / lab_people.len() as f64;
            for id in &lab_people {
                if let Some(a) = self.agents.get_mut(id) {
                    a.earn("town grants", grant);
                    a.mood = lift(a.mood, 0.01);
                }
            }
            self.plan_spend("research grants", research * 0.5);
        }
        self.plan_spend("lab equipment", research * 0.5);

        // ---- City development. ----
        let mut works = city;
        if self.civic.transit.roads_built && self.civic.transit.road_quality < 0.95 {
            let fix = (city * 0.3).min(works);
            self.civic.transit.road_quality = (self.civic.transit.road_quality + fix / 20_000.0).min(1.0);
            self.plan_spend("road repairs", fix);
            works -= fix;
        }
        let homes: Vec<u32> = self.places.iter().filter(|p| p.kind == PlaceKind::Home).map(|p| p.id).collect();
        let alive = self.agents.values().filter(|a| a.alive()).count();
        let crowding = alive as f64 / homes.len().max(1) as f64;
        if crowding > CROWDED {
            let put = works * 0.7;
            self.civic.growth_plan.housing_fund += put;
            self.plan_spend("new housing", put);
            works -= put;
            if self.civic.growth_plan.housing_fund >= HOME_COST {
                self.civic.growth_plan.housing_fund -= HOME_COST;
                self.build_family_home();
            }
        }
        // Street trees and lamps get at most a quarter of the city share;
        // what's left stays in the treasury.
        let works = works.min(city * 0.25);
        if works > 0.0 {
            self.plan_spend("street trees & lamps", works);
            for a in self.agents.values_mut().filter(|a| a.alive()) {
                a.mood = lift(a.mood, 0.002);
            }
        }

        // ---- Families: extra child benefit; the rest pays for vouchers and bonuses. ----
        let carers: Vec<AgentId> = self
            .agents
            .values()
            .filter(|c| c.alive() && !c.is_adult())
            .filter_map(|c| {
                self.civic.custody.iter().find(|x| x.child == c.id).map(|x| x.primary).or_else(|| c.parents.iter().copied().find(|p| self.agents.get(p).map(|a| a.alive()).unwrap_or(false)))
            })
            .collect();
        if !carers.is_empty() {
            let each = (family * 0.6 / carers.len() as f64).min(12.0);
            for c in &carers {
                if let Some(a) = self.agents.get_mut(c) {
                    a.earn("child benefit", each);
                }
            }
            self.plan_spend("extra child benefit", each * carers.len() as f64);
        }

        // ---- School: a teacher's bonus. ----
        let teachers = self.teachers();
        for t in &teachers {
            if let Some(a) = self.agents.get_mut(t) {
                a.earn("bonuses", TEACHER_BONUS);
            }
        }
        self.plan_spend("teacher bonuses", TEACHER_BONUS * teachers.len() as f64);

        // A monthly progress report.
        let day = (self.year * 365.0).floor() as i64;
        if day % 30 == 0 {
            let pop = self.agents.values().filter(|a| a.alive()).count();
            let p = &self.civic.growth_plan;
            let start = p.population_at_start;
            let total: f64 = p.spent.values().sum();
            let th = self.places.iter().find(|p| p.name.contains("Town Hall")).map(|p| p.id);
            self.log(
                "growth_plan_report",
                GOD_ID,
                None,
                th,
                format!(
                    "Growth Plan report: Eden has {pop} people (was {start}); {} babies born, {} young newcomers invited, {} new homes built, ${total:.0} spent on research, the city, families and newcomers so far.",
                    p.births_since, p.youth_invited, p.homes_built
                ),
                json!({"population": pop, "spent": total}),
            );
        }
    }

    /// Saves today's share toward the next young newcomer; brings one in
    /// once there's enough and the last arrived a few days ago.
    fn invite_youth(&mut self, share: f64) {
        // Save only what the next invitation needs; the rest stays in the treasury.
        let put = share.min((YOUTH_GRANT - self.civic.growth_plan.youth_fund).max(0.0));
        self.civic.growth_plan.youth_fund += put;
        self.plan_spend("young newcomers", put);
        let now = self.year;
        let p = &self.civic.growth_plan;
        if p.youth_fund < YOUTH_GRANT || (now - p.last_youth) * 365.0 < YOUTH_GAP_DAYS {
            return;
        }
        self.civic.growth_plan.youth_fund -= YOUTH_GRANT;
        self.civic.growth_plan.last_youth = now;
        self.civic.growth_plan.youth_invited += 1;
        // Minds: the first invitation goes to the one Fable mind (the
        // smartest there is, thinking as hard as it can); after that about one
        // in seven is an Opus mind, the rest Haiku.
        let fable = !self.civic.growth_plan.fable_invited && !self.agents.values().any(|a| a.alive() && a.tier == Tier::Fable);
        let (tier, capability) = if fable {
            self.civic.growth_plan.fable_invited = true;
            (Tier::Fable, Capability::High)
        } else if chance(0.15) {
            (Tier::Opus, Capability::Medium)
        } else {
            (Tier::Haiku, Capability::Low)
        };
        let gender = if fable { Gender::Male } else if chance(0.5) { Gender::Female } else { Gender::Male };
        let mut name = String::new();
        for _ in 0..50 {
            name = format!("{} {}", names::first(gender), names::family());
            if !self.agents.values().any(|a| a.name == name) {
                break;
            }
        }
        let from = pick(COUNTRIES);
        let (talent, dream) = DREAMS[rand::random_range(0..DREAMS.len())];
        let age = rf(18.0, 24.9) as f64;
        let req = SpawnRequest {
            name: Some(name.clone()),
            gender: Some(gender),
            tier: Some(tier),
            capability: Some(capability),
            age: Some(age),
            backstory: Some(if fable {
                format!("A prodigy from {from}, the brightest young mind Eden's Growth Plan could find, invited personally; {dream}.")
            } else {
                format!("A young newcomer from {from}, invited by Eden's Growth Plan; {dream}.")
            }),
            ..Default::default()
        };
        let id = self.spawn_unchecked(GOD_ID, req);
        if let Some(a) = self.agents.get_mut(&id) {
            a.money = YOUTH_START;
            a.traits.openness = a.traits.openness.max(0.55);
            if fable {
                a.traits.openness = a.traits.openness.max(0.9);
                a.traits.conscientiousness = a.traits.conscientiousness.max(0.85);
                for t in ["science", "leadership", "storytelling"] {
                    a.talents.insert(t.into(), rf(0.8, 0.95));
                }
            }
            a.mood = lift(a.mood, 0.3);
            let t = a.talents.get(talent).copied().unwrap_or(0.0);
            a.talents.insert(talent.into(), t.max(rf(0.45, 0.75)));
            a.remember(format!("I moved to Eden from {from} at {:.0}: Town Hall paid my way. I {dream}.", age.floor()));
        }
        self.feel(id, "excited");
        let th = self.places.iter().find(|p| p.name.contains("Town Hall")).map(|p| p.id);
        let n = self.civic.growth_plan.youth_invited;
        let mind = match tier { Tier::Fable => " — a Fable mind, the sharpest Eden has ever seen", Tier::Opus => " — an Opus mind", _ => "" };
        self.log("young_newcomer", id, None, th, format!("🧳 {name}, {:.0}, arrived from {from}, invited by the Growth Plan{mind} — {dream}. (Young newcomer #{n}.)", age.floor()), json!({"age": age, "from": from, "talent": talent, "tier": tier}));
    }

    /// The most crowded families move into a newly built home.
    fn build_family_home(&mut self) {
        let n = self.civic.growth_plan.homes_built as usize;
        let base = HOME_NAMES[n % HOME_NAMES.len()];
        let name = if n < HOME_NAMES.len() { base.to_string() } else { format!("{base} {}", n / HOME_NAMES.len() + 1) };
        let id = self.places.len() as u32;
        self.places.push(Place { id, name: name.clone(), kind: PlaceKind::Home });
        self.civic.growth_plan.homes_built += 1;
        // Move whole families (parents and their children) from the fullest homes.
        let mut by_home: BTreeMap<u32, usize> = BTreeMap::new();
        for a in self.agents.values().filter(|a| a.alive()) {
            *by_home.entry(a.home).or_default() += 1;
        }
        let fullest = by_home.iter().max_by_key(|x| *x.1).map(|x| *x.0);
        let mut moved: Vec<AgentId> = vec![];
        if let Some(h) = fullest {
            let parents: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.home == h && a.is_adult() && !a.children.is_empty()).map(|a| a.id).collect();
            for p in parents {
                if moved.len() >= 8 {
                    break;
                }
                let partner = self.agents[&p].spouse.or(self.agents[&p].partner);
                let kids: Vec<AgentId> = self.agents[&p].children.iter().copied().filter(|k| self.agents.get(k).map(|c| c.alive() && !c.is_adult() && c.home == h).unwrap_or(false)).collect();
                for m in std::iter::once(p).chain(partner.filter(|x| self.agents.get(x).map(|a| a.home == h).unwrap_or(false))).chain(kids) {
                    if !moved.contains(&m) {
                        moved.push(m);
                    }
                }
            }
        }
        for m in &moved {
            if let Some(a) = self.agents.get_mut(m) {
                a.home = id;
                a.mood = lift(a.mood, 0.1);
                a.remember(format!("We moved into a new family home at {name}, built by Town Hall."));
            }
        }
        let who: Vec<String> = moved.iter().take(4).map(|m| self.name(*m)).collect();
        let more = if moved.len() > 4 { format!(" and {} more", moved.len() - 4) } else { String::new() };
        let text = if moved.is_empty() {
            format!("Town Hall built new family homes: {name} (${HOME_COST:.0}), ready for Eden's growing families.")
        } else {
            format!("Town Hall built new family homes: {name} (${HOME_COST:.0}). {}{more} moved in.", who.join(", "))
        };
        self.log("new_homes", GOD_ID, None, Some(id), text, json!({"moved": moved.len()}));
    }

    /// Called at every birth while the plan runs.
    pub(super) fn plan_baby_bonus(&mut self, mom: AgentId) {
        if !self.plan_on() {
            return;
        }
        self.civic.growth_plan.births_since += 1;
        if !self.plan_funded() {
            return;
        }
        self.plan_spend("baby bonus", BABY_BONUS);
        self.civic.growth_plan.baby_bonuses += 1;
        if let Some(a) = self.agents.get_mut(&mom) {
            a.earn("town grants", BABY_BONUS);
            a.remember(format!("Town Hall gave us a ${BABY_BONUS:.0} baby bonus."));
        }
    }

    /// Bring in the best teacher Eden has, wherever they work now (but not
    /// owners, officials, councillors or students).
    pub fn hire_best_teacher(&mut self) -> Result<String, String> {
        let sch = self.school_place().ok_or("Eden has no school")?;
        let best = self
            .agents
            .values()
            .filter(|a| a.alive() && a.age_years >= 22.0 && a.age_years < 64.0 && a.jailed_until <= self.year && a.business.is_none() && a.workplace != Some(sch))
            .filter(|a| !self.is_official(a.id) && !self.is_venture_owner(a.id) && !self.is_student(a.id) && !self.civic.politics.council.contains(&a.id) && self.owned_by(a.id).is_empty())
            .filter(|a| a.workplace.map(|w| self.operator_of(w) != Some(a.id)).unwrap_or(true) && !self.is_researcher(a.id) && !self.is_tech_staff(a.id))
            .max_by(|x, y| super::school::teaching_skill(x).total_cmp(&super::school::teaching_skill(y)))
            .map(|a| a.id)
            .ok_or("nobody free to teach")?;
        let from = self.agents[&best].workplace.map(|w| self.place_name(w));
        let skill = super::school::teaching_skill(&self.agents[&best]);
        let style = super::school::teaching_style(&self.agents[&best]);
        if let Some(a) = self.agents.get_mut(&best) {
            a.workplace = Some(sch);
            a.job_rank = a.job_rank.max(2);
            a.remember("Town Hall asked me to teach at Eden School — the best teacher they could find.".to_string());
        }
        self.civic.school.hired += 1;
        self.feel(best, "proud");
        let n = self.name(best);
        let left = from.map(|f| format!(", leaving {f}")).unwrap_or_default();
        let text = format!("Eden School brought in its best possible teacher: {n}{left} — {style} (teaching {}/10, senior teacher).", (skill * 10.0).round());
        self.log("teacher_hired", best, None, Some(sch), text.clone(), json!({"skill": skill, "best": true}));
        Ok(text)
    }

    /// Recruit qualified teachers from outside Eden until the school has
    /// `want` teachers scoring 8/10 or better (the first two aim for 9/10).
    pub fn recruit_top_teachers(&mut self, want: usize) -> Result<Vec<String>, String> {
        let sch = self.school_place().ok_or("Eden has no school")?;
        let strong = |w: &World| w.teachers().iter().filter(|t| w.agents.get(t).map(|a| super::school::teaching_skill(a) >= 0.75).unwrap_or(false)).count();
        let mut out = vec![];
        let mut k = 0;
        while strong(self) < want && k < want + 2 {
            let top = strong(self) < 2;
            let (s, c, ag, o) = if top { (0.97, 0.95, 0.9, 0.95) } else { (0.88, 0.88, 0.82, 0.85) };
            // Each recruit is their own person: vary the profile a little.
            let j = |x: f32| (x + rf(-0.07, 0.07)).clamp(0.0, 1.0);
            let (s, c, ag, o) = (j(s), j(c), j(ag), j(o));
            let gender = if chance(0.5) { Gender::Female } else { Gender::Male };
            let mut name = String::new();
            for _ in 0..50 {
                name = format!("{} {}", names::first(gender), names::family());
                if !self.agents.values().any(|a| a.name == name) {
                    break;
                }
            }
            let req = SpawnRequest {
                name: Some(name),
                gender: Some(gender),
                age: Some(rf(28.0, 50.0) as f64),
                backstory: Some(if top { "An award-winning teacher who moved to Eden to lead its classrooms." } else { "A qualified, experienced teacher who moved to Eden for a post at the school." }.into()),
                ..Default::default()
            };
            let id = self.spawn_unchecked(GOD_ID, req);
            if let Some(a) = self.agents.get_mut(&id) {
                a.talents.insert("storytelling".into(), s);
                a.traits.conscientiousness = c;
                a.traits.agreeableness = ag;
                a.traits.openness = o;
                a.traits.neuroticism = a.traits.neuroticism.min(0.3);
                a.mood = 0.75;
                a.money = 800.0;
                a.workplace = Some(sch);
                a.job_rank = 2;
                a.remember("I came to Eden to teach at Eden School. The children here deserve the best.".to_string());
            }
            self.civic.school.hired += 1;
            self.feel(id, "proud");
            let skill = super::school::teaching_skill(&self.agents[&id]);
            let style = super::school::teaching_style(&self.agents[&id]);
            let n = self.name(id);
            let text = format!("Eden School recruited {n} from outside town: {style} (teaching {}/10, senior teacher).", (skill * 10.0).round());
            self.log("teacher_hired", id, None, Some(sch), text.clone(), json!({"skill": skill, "recruited": true}));
            out.push(text);
            k += 1;
        }
        if out.is_empty() {
            return Err(format!("the school already has {} teachers at 8/10 or better", strong(self)));
        }
        Ok(out)
    }

    /// Let go of teachers below `min` skill; they go back to looking for work
    /// (and keep their savings). Returns what happened.
    pub fn release_weak_teachers(&mut self, min: f32) -> Vec<String> {
        let sch = self.school_place();
        let weak: Vec<AgentId> = self.teachers().into_iter().filter(|t| self.agents.get(t).map(|a| super::school::teaching_skill(a) < min).unwrap_or(false)).collect();
        let mut out = vec![];
        for t in weak {
            let skill = super::school::teaching_skill(&self.agents[&t]);
            if let Some(a) = self.agents.get_mut(&t) {
                a.workplace = None;
                a.job_rank = 0;
                a.remember("The school brought in stronger teachers and let me go. Time to find other work.".to_string());
            }
            for c in self.civic.school.cards.values_mut() {
                if c.teacher == Some(t) {
                    c.teacher = None;
                }
            }
            self.feel(t, "sad");
            let n = self.name(t);
            let text = format!("Eden School let {n} go (teaching {}/10) now that it has stronger teachers; {n} is looking for other work.", (skill * 10.0).round());
            self.log("teacher_released", t, None, sch, text.clone(), json!({"skill": skill}));
            out.push(text);
        }
        out
    }

    pub fn set_growth_plan(&mut self, on: bool) -> String {
        if on == self.plan_on() {
            return if on { "The Growth Plan is already running.".into() } else { "There is no Growth Plan running.".into() };
        }
        let th = self.places.iter().find(|p| p.name.contains("Town Hall")).map(|p| p.id);
        let mayor = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        if on {
            let pop = self.agents.values().filter(|a| a.alive()).count();
            self.civic.growth_plan = GrowthPlan { active: true, since: self.year, population_at_start: pop, ..self.civic.growth_plan.clone() };
            let text = format!(
                "{mayor} launched the Eden Growth Plan: heavy spending on research, new homes and roads, and families — a ${BABY_BONUS:.0} baby bonus, extra child benefit, date-night vouchers, smaller school classes, and invitations to young people (18–24) from abroad to come and live in Eden."
            );
            self.log("growth_plan", GOD_ID, None, th, text.clone(), json!({"active": true}));
            let teacher = self.hire_best_teacher().unwrap_or_else(|e| format!("(no new teacher: {e})"));
            format!("{text}\n{teacher}")
        } else {
            self.civic.growth_plan.active = false;
            let text = format!("{mayor} ended the Eden Growth Plan.");
            self.log("growth_plan", GOD_ID, None, th, text.clone(), json!({"active": false}));
            text
        }
    }

    pub fn growth_plan_json(&self) -> Value {
        let p = &self.civic.growth_plan;
        let pop = self.agents.values().filter(|a| a.alive()).count();
        json!({
            "active": p.active, "since": p.since, "population": pop, "population_at_start": p.population_at_start,
            "births_since": p.births_since, "baby_bonuses": p.baby_bonuses, "homes_built": p.homes_built,
            "housing_fund": p.housing_fund, "youth_invited": p.youth_invited, "youth_fund": p.youth_fund, "spent": p.spent, "spent_total": p.spent.values().sum::<f64>(),
            "budget_today": self.plan_budget(), "reserve": RESERVE,
            "loan": json!({"fund": p.fund, "owed": p.loan_balance, "borrowed": p.loan_borrowed, "daily_repayment": p.loan_daily, "rate": LOAN_RATE, "cap": LOAN_CAP, "missed_days": p.loan_missed}),
            "lab_ai_calls_this_month": self.civic.lab_ai.iter().filter(|(_, m)| **m == (self.year * 12.0).floor() as i64).map(|(k, _)| k.clone()).collect::<Vec<_>>(),
        })
    }
}
