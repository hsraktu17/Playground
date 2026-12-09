//! Tech companies: a tech company runs several product lines (phones,
//! laptops, tablets, watches, earbuds, consoles, office software), sells them
//! to Eden and beyond, advertises them, and looks after the people who bought
//! them. Rule-based.
//!
//! Work flows through three teams, like a real company:
//! * **Business** studies the market — sales, complaints, what nobody in Eden
//!   makes yet — and raises requirements: a new product line, the next model,
//!   a feature customers keep asking for, a reliability fix.
//! * **Product** turns each requirement into a spec engineers can build.
//! * **Engineering** is split into one squad per product and builds the specs;
//!   when a spec is built it ships.
//!
//! Sales reps (paid a commission on every sale they close) and customer
//! support sit alongside. The company grows its headcount toward what its
//! backlog needs, as far as its income can carry; the owner covers business
//! and product work themselves until there's someone to do it.

use super::ventures::{Stage, VentureKind};
use super::*;
use serde_json::json;

/// Everything a tech company can make: (kind, price, what it does, running
/// cost as a share of price, sort). A "device" is bought once and upgraded
/// to new models; an "app" is a monthly subscription for residents; "b2b"
/// software is a monthly subscription for people who run a business. For
/// apps and b2b the price is per month.
const CATALOG: &[(&str, f64, &str, f64, &str)] = &[
    ("Phone", 240.0, "keeps them in touch", 0.45, "device"),
    ("Laptop", 420.0, "makes work quicker", 0.45, "device"),
    ("Tablet", 180.0, "for reading and games", 0.45, "device"),
    ("Watch", 120.0, "tracks their health", 0.45, "device"),
    ("Earbuds", 90.0, "music wherever they go", 0.4, "device"),
    ("Console", 320.0, "games night with friends", 0.5, "device"),
    ("Food Delivery App", 6.0, "orders dinner from Eden's cafe and restaurants to the door", 0.15, "app"),
    ("Ticket Booking App", 4.0, "books seats for festivals, matches and flights", 0.1, "app"),
    ("Ride Hailing App", 5.0, "a lift across town at the tap of a button", 0.2, "app"),
    ("Dating App", 8.0, "meets someone new in Eden", 0.05, "app"),
    ("Banking App", 3.0, "their money, on their phone", 0.05, "app"),
    ("Telehealth App", 7.0, "a doctor's advice without the waiting room", 0.2, "app"),
    ("Learning App", 5.0, "lessons whenever they have ten minutes", 0.05, "app"),
    ("Maps App", 2.0, "never lost on the lake road again", 0.05, "app"),
    ("Office Suite", 25.0, "runs the paperwork of a small business", 0.05, "b2b"),
    ("Shop Till System", 40.0, "rings up sales and keeps count of the stock", 0.05, "b2b"),
];

/// "device", "app" or "b2b".
fn sort_of(kind: &str) -> &'static str {
    CATALOG.iter().find(|d| d.0 == kind).map(|d| d.4).unwrap_or("device")
}

/// A product line's name: "Omar Phone", "OmarEats", "Omar Office".
fn line_name(brand: &str, kind: &str) -> String {
    let b = brand;
    match kind {
        "Food Delivery App" => format!("{b}Eats"),
        "Ticket Booking App" => format!("{b}Tix"),
        "Ride Hailing App" => format!("{b}Ride"),
        "Dating App" => format!("{b}Match"),
        "Banking App" => format!("{b}Pay"),
        "Telehealth App" => format!("{b}Health"),
        "Learning App" => format!("{b}Learn"),
        "Maps App" => format!("{b}Maps"),
        "Office Suite" => format!("{b} Office"),
        "Shop Till System" => format!("{b} Till"),
        k => format!("{b} {k}"),
    }
}

/// A model's full name: "Omar Phone 3" for a device, "OmarEats v3" for software.
fn model_name(line: &str, kind: &str, generation: u32) -> String {
    if sort_of(kind) == "device" { format!("{line} {generation}") } else { format!("{line} v{generation}") }
}
/// What a sales rep earns on each sale they close.
const COMMISSION: f64 = 0.08;
/// How many problems one support person sorts out a day.
const SUPPORT_CAP: f64 = 3.0;
const REPAIR_COST: f64 = 20.0;
/// No tech company grows past this many staff.
const MAX_STAFF: usize = 120;
/// Headcounts worth announcing.
const MILESTONES: [usize; 5] = [10, 25, 50, 75, 100];

pub const ROLES: [&str; 5] = ["business", "product", "engineer", "sales", "support"];

fn device(kind: &str) -> (f64, &'static str, f64) {
    CATALOG.iter().find(|d| d.0 == kind).map(|d| (d.1, d.2, d.3)).unwrap_or((150.0, "", 0.45))
}

/// Things customers ask for, per device.
fn features(kind: &str) -> &'static [&'static str] {
    match kind {
        "Phone" => &["a brighter screen", "longer battery life", "a better camera", "faster charging", "water resistance", "a family plan app"],
        "Laptop" => &["a lighter body", "a sharper display", "a faster chip", "a backlit keyboard", "all-day battery"],
        "Tablet" => &["a stylus", "a night reading mode", "longer battery life", "more storage", "a kids' mode"],
        "Watch" => &["sleep tracking", "a heart-rate alarm", "a week-long battery", "a step-challenge app", "fall detection"],
        "Earbuds" => &["noise cancelling", "a longer battery", "a better fit", "a find-my-earbuds chime"],
        "Console" => &["online play", "a quieter fan", "a new controller", "a party-games pack"],
        "Food Delivery App" => &["live order tracking", "group orders", "late-night delivery", "a loyalty programme", "restaurant reviews"],
        "Ticket Booking App" => &["seat maps", "festival passes", "last-minute deals", "airport check-in", "QR tickets"],
        "Ride Hailing App" => &["shared rides", "scheduled pickups", "driver ratings", "a bike option"],
        "Dating App" => &["video dates", "compatibility quizzes", "safety check-ins", "an events mode"],
        "Banking App" => &["instant transfers", "savings goals", "spending insights", "bill splitting"],
        "Telehealth App" => &["prescription refills", "a symptom checker", "night-time doctors", "family accounts"],
        "Learning App" => &["daily streaks", "exam prep", "a kids' corner", "live tutors"],
        "Maps App" => &["live traffic", "bus times", "walking routes", "offline maps"],
        "Shop Till System" => &["stock alerts", "card payments", "staff rotas", "sales reports"],
        _ => &["shared calendars", "invoicing", "a payroll module", "stock-taking", "customer lists"],
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TechProduct {
    pub id: u32,
    pub device: String,
    pub model: String,
    pub generation: u32,
    pub price: f64,
    /// 0.5..2: how good the current model is.
    pub quality: f64,
    /// "development" until it first ships, then "on_sale".
    pub status: String,
    pub launched: f64,
    /// Who owns one, and which generation.
    pub owners: BTreeMap<AgentId, u32>,
    /// Problems waiting for support.
    pub tickets: f64,
    pub sold: u64,
    pub exported: u64,
    pub revenue: f64,
    pub month_units: u64,
    pub month_revenue: f64,
    /// Lift from advertising, fading day by day.
    pub ad_boost: f64,
    /// Features shipped on this line.
    pub features: Vec<String>,
}

/// One piece of work moving through the company.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Requirement {
    pub id: u32,
    pub product: u32,
    /// "new_product", "next_model", "feature" or "fix".
    pub kind: String,
    pub title: String,
    /// Why the business team asked for it.
    pub why: String,
    /// "spec" (with the product team), "build" (with engineering) or "done".
    pub stage: String,
    pub spec_need: f64,
    pub spec_done: f64,
    pub build_need: f64,
    pub build_done: f64,
    pub created: f64,
    #[serde(default)]
    pub done_at: Option<f64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TechLine {
    // The first product, from before companies had several. Moved into
    // `products` the first time the company is touched; kept for old saves.
    pub device: String,
    pub model: String,
    pub generation: u32,
    pub price: f64,
    pub quality: f64,
    /// 0.2..1.5: what people say about the company.
    pub reputation: f64,
    pub rd: f64,
    pub ad_boost: f64,
    /// Staff roles: one of ROLES.
    pub roles: BTreeMap<AgentId, String>,
    pub owners: BTreeMap<AgentId, u32>,
    pub tickets: f64,
    pub sold: u64,
    pub exported: u64,
    pub revenue: f64,
    pub commissions: f64,
    pub ad_spend: f64,
    pub fixed: u64,
    pub unhappy: u64,
    pub month_units: u64,
    pub month_revenue: f64,
    /// This month: units closed by each rep.
    pub month_by_rep: BTreeMap<AgentId, u64>,
    pub pending: f64,
    pub launched: f64,
    /// The leadership team: title -> who holds it (the owner is CEO).
    #[serde(default)]
    pub execs: BTreeMap<String, AgentId>,
    #[serde(default)]
    pub products: Vec<TechProduct>,
    /// Open work, plus the last few things shipped.
    #[serde(default)]
    pub reqs: Vec<Requirement>,
    #[serde(default)]
    pub next_id: u32,
    /// The business team's market insight, toward the next requirement.
    #[serde(default)]
    pub insight: f64,
    /// Which product each engineer's squad works on.
    #[serde(default)]
    pub squads: BTreeMap<AgentId, u32>,
    /// The headcount the company is growing toward.
    #[serde(default)]
    pub target: usize,
    #[serde(default)]
    pub last_month_revenue: f64,
    #[serde(default)]
    pub peak_staff: usize,
}

impl TechLine {
    fn on_sale(&self) -> impl Iterator<Item = &TechProduct> {
        self.products.iter().filter(|p| p.status == "on_sale")
    }

    fn product(&self, id: u32) -> Option<&TechProduct> {
        self.products.iter().find(|p| p.id == id)
    }

    fn product_mut(&mut self, id: u32) -> Option<&mut TechProduct> {
        self.products.iter_mut().find(|p| p.id == id)
    }

    /// The best-selling product on sale.
    fn flagship(&self) -> Option<&TechProduct> {
        self.on_sale().max_by(|a, b| (a.sold + a.exported).cmp(&(b.sold + b.exported)).then(b.id.cmp(&a.id)))
    }

    fn open_reqs(&self) -> impl Iterator<Item = &Requirement> {
        self.reqs.iter().filter(|r| r.stage != "done")
    }

    /// Engineering work still to do on open requirements.
    fn backlog(&self) -> f64 {
        self.open_reqs().map(|r| (r.build_need - r.build_done).max(0.0)).sum()
    }

    fn count(&self, role: &str) -> usize {
        self.roles.values().filter(|r| r.as_str() == role).count()
    }

    fn members(&self, role: &str) -> Vec<AgentId> {
        self.roles.iter().filter(|(_, r)| r.as_str() == role).map(|(s, _)| *s).collect()
    }

    /// Old single-product save: move it into the product list, keeping its
    /// history and the engineers' progress toward the next model.
    fn migrate(&mut self) {
        if !self.products.is_empty() || self.device.is_empty() {
            return;
        }
        let p = TechProduct {
            id: 0,
            device: self.device.clone(),
            model: self.model.clone(),
            generation: self.generation.max(1),
            price: self.price,
            quality: self.quality,
            status: "on_sale".into(),
            launched: self.launched,
            owners: std::mem::take(&mut self.owners),
            tickets: self.tickets,
            sold: self.sold,
            exported: self.exported,
            revenue: self.revenue,
            month_units: self.month_units,
            month_revenue: self.month_revenue,
            ad_boost: self.ad_boost,
            features: vec![],
        };
        let next = format!("{} {}", brand_of(&p.model), p.generation + 1);
        self.reqs.push(Requirement {
            id: 1,
            product: 0,
            kind: "next_model".into(),
            title: format!("the {next}"),
            why: "the next model was already on the engineers' benches".into(),
            stage: "build".into(),
            spec_need: 0.5,
            spec_done: 0.5,
            build_need: 1.6,
            build_done: self.rd.min(1.6),
            created: self.launched,
            done_at: None,
        });
        self.products.push(p);
        self.next_id = 2;
        self.tickets = 0.0;
    }
}

/// "Omar Tablet 3" -> "Omar Tablet".
fn brand_of(model: &str) -> String {
    model.rsplit_once(' ').map(|x| x.0.to_string()).unwrap_or_else(|| model.to_string())
}

/// An engineer's title by rank.
pub const ENGINEER_LADDER: [&str; 5] = ["Intern", "SDE 1", "SDE 2", "SDE 3", "Staff Engineer"];
pub const SALES_LADDER: [&str; 5] = ["Sales Rep", "Account Executive", "Senior Account Executive", "Sales Manager", "Head of Sales"];
pub const SUPPORT_LADDER: [&str; 5] = ["Support Agent", "Support Specialist", "Senior Support Specialist", "Support Lead", "Head of Customer Care"];
pub const PRODUCT_LADDER: [&str; 5] = ["Associate Product Manager", "Product Manager", "Senior Product Manager", "Group Product Manager", "Head of Product"];
pub const BUSINESS_LADDER: [&str; 5] = ["Business Analyst", "Senior Business Analyst", "Strategy Manager", "Director of Strategy", "Head of Business"];

fn tal(a: &Agent, k: &str) -> f64 {
    a.talents.get(k).copied().unwrap_or(0.0) as f64
}

/// How well someone suits a role.
fn fit(a: &Agent, role: &str) -> f64 {
    let t = &a.traits;
    match role {
        "engineer" => tal(a, "science") + 0.3 * t.conscientiousness as f64,
        "sales" => 0.6 * t.extraversion as f64 + tal(a, "selling") + 0.3 * tal(a, "storytelling"),
        "support" => 0.6 * t.agreeableness as f64 + 0.5 * tal(a, "healing") + 0.2 * t.conscientiousness as f64,
        "product" => 0.5 * t.openness as f64 + 0.3 * tal(a, "storytelling") + 0.3 * tal(a, "science") + 0.3 * t.conscientiousness as f64,
        _ => tal(a, "leadership") + 0.4 * tal(a, "selling") + 0.3 * t.openness as f64,
    }
}

/// What a person brings to their team's work each day.
fn power(a: &Agent, role: &str) -> f64 {
    let k = match role {
        "engineer" => tal(a, "science"),
        "sales" => tal(a, "selling").max(tal(a, "storytelling")),
        "product" => 0.5 * (tal(a, "storytelling") + tal(a, "science")),
        "business" => tal(a, "leadership").max(tal(a, "selling")),
        _ => tal(a, "healing"),
    };
    0.4 + k + 0.1 * a.job_rank as f64
}

/// The talent to hire for a role.
fn role_talent(role: &str) -> &'static str {
    match role {
        "sales" => "selling",
        "support" => "healing",
        "product" => "storytelling",
        "business" => "leadership",
        _ => "science",
    }
}

/// How many of each role a team of `n` should have.
fn role_targets(n: usize, on_sale: usize) -> BTreeMap<&'static str, usize> {
    let r = |x: f64| x.round() as usize;
    // Small teams are mostly engineers; the owner covers business and product.
    let business = if n >= 8 { r(n as f64 / 12.0).max(1) } else { 0 };
    let product = if n >= 4 { r(n as f64 / 7.0).max(1) } else { 0 };
    let sales = if n >= 3 { (on_sale.max(1) + n / 15).min((n / 4).max(1)) } else { 0 };
    let support = if n >= 6 { r(n as f64 / 10.0).max(1) } else { 0 };
    let engineer = n.saturating_sub(business + product + sales + support);
    BTreeMap::from([("business", business), ("product", product), ("engineer", engineer), ("sales", sales), ("support", support)])
}

impl World {
    fn tech_line_for(&mut self, i: usize) -> &mut TechLine {
        let v = self.civic.ventures.list[i].clone();
        if !self.civic.tech.contains_key(&v.id) {
            let words = v.custom.as_ref().map(|c| format!("{} {}", c.what, c.name)).unwrap_or_default().to_lowercase();
            let pick = CATALOG.iter().position(|d| words.contains(&d.0.to_lowercase()) || (d.0 == "Phone" && words.contains("mobile"))).unwrap_or((v.id as usize + v.owner as usize) % 4);
            let (kind, price, _, _, _) = CATALOG[pick];
            let brand = v.name.split_whitespace().next().unwrap_or("Eden").trim_end_matches("'s").to_string();
            let p = TechProduct { id: 0, device: kind.into(), model: model_name(&line_name(&brand, kind), kind, 1), generation: 1, price, quality: 1.0, status: "on_sale".into(), launched: self.year, ..Default::default() };
            let line = TechLine { reputation: 0.8, launched: self.year, products: vec![p.clone()], next_id: 1, ..Default::default() };
            let on = self.name(v.owner);
            self.civic.tech.insert(v.id, line);
            self.log("tech_launch", v.owner, None, v.place, format!("{} launched its first product: the {}, ${price:.0} — designed and built in Eden by {on}'s team.", v.name, p.model), json!({"venture": v.id, "device": kind, "price": price}));
        }
        let t = self.civic.tech.get_mut(&v.id).unwrap();
        t.migrate();
        t
    }

    /// Who does what. Roles stick: newcomers join the team that's shortest,
    /// and at most a couple of people a day move to rebalance the teams.
    fn assign_tech_roles(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let staff: Vec<AgentId> = v.staff.iter().copied().filter(|s| self.agents.get(s).map(|a| a.alive()).unwrap_or(false)).collect();
        let line = self.tech_line_for(i).clone();
        let mut roles = line.roles.clone();
        roles.retain(|s, _| staff.contains(s));
        let targets = role_targets(staff.len(), line.on_sale().count());
        let count = |roles: &BTreeMap<AgentId, String>, r: &str| roles.values().filter(|x| x.as_str() == r).count();
        let shortest = |roles: &BTreeMap<AgentId, String>| ROLES.iter().copied().max_by_key(|r| (targets[r] as i64 - count(roles, r) as i64, *r == "engineer")).unwrap_or("engineer");
        for s in &staff {
            if !roles.contains_key(s) {
                let r = shortest(&roles);
                roles.insert(*s, r.to_string());
            }
        }
        for _ in 0..2 {
            let under = ROLES.iter().copied().filter(|r| count(&roles, r) < targets[r]).max_by_key(|r| targets[r] - count(&roles, r));
            let over = ROLES.iter().copied().filter(|r| count(&roles, r) > targets[r]).max_by_key(|r| count(&roles, r) - targets[r]);
            let (Some(under), Some(over)) = (under, over) else { break };
            let best = roles
                .iter()
                .filter(|(_, r)| r.as_str() == over)
                .filter_map(|(s, _)| self.agents.get(s).map(|a| (*s, fit(a, under) - fit(a, over))))
                .max_by(|a, b| a.1.total_cmp(&b.1))
                .map(|x| x.0);
            let Some(b) = best else { break };
            roles.insert(b, under.to_string());
        }
        let changed: Vec<(AgentId, String)> = roles.iter().filter(|(s, r)| line.roles.get(s) != Some(r)).map(|(s, r)| (*s, r.clone())).collect();
        self.tech_line_for(i).roles = roles;
        self.assign_squads(i);
        self.appoint_tech_execs(i);
        for (s, r) in changed {
            let job = match r.as_str() {
                "sales" => "a sales rep (8% commission on every sale)",
                "support" => "customer support",
                "product" => "a product manager, turning what the business team asks for into specs the engineers build",
                "business" => "on the business team, working out what Eden wants us to make next",
                _ => "an engineer",
            };
            if let Some(a) = self.agents.get_mut(&s) {
                a.remember(format!("At {} I work as {job}.", v.name));
            }
        }
    }

    /// One engineering squad per product: engineers go where the work is,
    /// with a skeleton crew keeping every product on sale running.
    fn assign_squads(&mut self, i: usize) {
        let vid = self.civic.ventures.list[i].id;
        let t = self.civic.tech.get_mut(&vid).unwrap();
        let engineers = t.members("engineer");
        let live: Vec<u32> = t.products.iter().map(|p| p.id).collect();
        let mut squads = t.squads.clone();
        squads.retain(|s, p| engineers.contains(s) && live.contains(p));
        if live.is_empty() {
            t.squads = squads;
            return;
        }
        let weight: BTreeMap<u32, f64> = live
            .iter()
            .map(|p| {
                let work: f64 = t.open_reqs().filter(|r| r.product == *p).map(|r| (r.build_need - r.build_done).max(0.0)).sum();
                let base = if t.product(*p).map(|x| x.status == "on_sale").unwrap_or(false) { 0.4 } else { 1.0 };
                (*p, base + work)
            })
            .collect();
        let total: f64 = weight.values().sum::<f64>().max(1e-9);
        let n = engineers.len() as f64;
        let want = |p: u32| n * weight[&p] / total;
        let have = |sq: &BTreeMap<AgentId, u32>, p: u32| sq.values().filter(|x| **x == p).count() as f64;
        for e in &engineers {
            if !squads.contains_key(e) {
                let p = live.iter().copied().max_by(|a, b| (want(*a) - have(&squads, *a)).total_cmp(&(want(*b) - have(&squads, *b)))).unwrap();
                squads.insert(*e, p);
            }
        }
        // One move a day from the most overstaffed squad to the neediest.
        let over = live.iter().copied().max_by(|a, b| (have(&squads, *a) - want(*a)).total_cmp(&(have(&squads, *b) - want(*b)))).unwrap();
        let under = live.iter().copied().max_by(|a, b| (want(*a) - have(&squads, *a)).total_cmp(&(want(*b) - have(&squads, *b)))).unwrap();
        if over != under && have(&squads, over) - want(over) >= 0.75 && want(under) - have(&squads, under) >= 0.75 {
            if let Some(e) = squads.iter().find(|(_, p)| **p == over).map(|(e, _)| *e) {
                squads.insert(e, under);
            }
        }
        // Nobody leaves a product with work still on the bench empty-handed.
        let busy: Vec<u32> = live.iter().copied().filter(|p| t.open_reqs().any(|r| r.product == *p && r.stage == "build")).collect();
        for p in busy {
            if have(&squads, p) >= 1.0 {
                continue;
            }
            let donor = live.iter().copied().filter(|q| *q != p && have(&squads, *q) >= 2.0).max_by(|a, b| (have(&squads, *a) - want(*a)).total_cmp(&(have(&squads, *b) - want(*b))));
            if let Some(e) = donor.and_then(|d| squads.iter().find(|(_, q)| **q == d).map(|(e, _)| *e)) {
                squads.insert(e, p);
            }
        }
        t.squads = squads;
    }

    /// The leadership team. CTO (the best engineer, once there are two),
    /// Director of Engineering (four engineers) and VP of Engineering (six);
    /// CPO (two product managers), Chief Business Officer (two on the
    /// business team), COO (a team of five: the best organiser outside
    /// engineering) and CFO (a team of six: the most careful head for money).
    /// Whoever holds a post keeps it while they're still on that team.
    fn appoint_tech_execs(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let t = self.civic.tech[&v.id].clone();
        let engineers = t.members("engineer");
        let staff: Vec<AgentId> = t.roles.keys().copied().collect();
        let eng_score = |w: &World, s: AgentId| w.agents.get(&s).map(|a| a.job_rank as f64 + 2.0 * tal(a, "science")).unwrap_or(0.0);
        let org_score = |w: &World, s: AgentId| w.agents.get(&s).map(|a| a.job_rank as f64 * 0.5 + tal(a, "leadership") + a.traits.conscientiousness as f64 + 0.3 * a.traits.extraversion as f64).unwrap_or(0.0);
        let money_score = |w: &World, s: AgentId| w.agents.get(&s).map(|a| a.job_rank as f64 * 0.5 + 1.5 * a.traits.conscientiousness as f64 + 0.5 * tal(a, "leadership") - 0.5 * a.traits.neuroticism as f64).unwrap_or(0.0);
        let role_score = |w: &World, s: AgentId, r: &str| w.agents.get(&s).map(|a| a.job_rank as f64 + 2.0 * fit(a, r)).unwrap_or(0.0);
        // Posts, in order of seniority: (title, open, who may hold it).
        let posts: Vec<(&str, bool, &str)> = vec![
            ("CTO", engineers.len() >= 2, "engineer"),
            ("VP of Engineering", engineers.len() >= 6, "engineer"),
            ("Director of Engineering", engineers.len() >= 4, "engineer"),
            ("CPO", t.count("product") >= 2, "product"),
            ("Chief Business Officer", t.count("business") >= 2, "business"),
            ("COO", staff.len() >= 5, "not_engineer"),
            ("CFO", staff.len() >= 6, "any"),
        ];
        let allowed = |who: AgentId, pool: &str| match pool {
            "any" => true,
            "not_engineer" => !engineers.contains(&who),
            r => t.roles.get(&who).map(|x| x.as_str() == r).unwrap_or(false),
        };
        let mut execs = t.execs.clone();
        // Drop holders who left, changed team, or whose post no longer exists.
        execs.retain(|title, who| {
            let Some(p) = posts.iter().find(|p| p.0 == title) else { return false };
            p.1 && staff.contains(who) && allowed(*who, p.2)
        });
        let mut appointed: Vec<(String, AgentId)> = Vec::new();
        for (title, open, pool) in &posts {
            if !open || execs.contains_key(*title) {
                continue;
            }
            let taken: Vec<AgentId> = execs.values().copied().collect();
            let best = staff.iter().copied().filter(|s| allowed(*s, pool) && !taken.contains(s)).max_by(|a, b| {
                let sc = |s: AgentId| match *title {
                    "CFO" => money_score(self, s),
                    "COO" => org_score(self, s),
                    "CPO" => role_score(self, s, "product"),
                    "Chief Business Officer" => role_score(self, s, "business"),
                    _ => eng_score(self, s),
                };
                sc(*a).total_cmp(&sc(*b))
            });
            if let Some(b) = best {
                execs.insert(title.to_string(), b);
                appointed.push((title.to_string(), b));
            }
        }
        self.civic.tech.get_mut(&v.id).unwrap().execs = execs;
        for (title, who) in appointed {
            let n = self.name(who);
            let on = self.name(v.owner);
            if let Some(a) = self.agents.get_mut(&who) {
                a.mood = lift(a.mood, 0.2);
                a.remember(format!("{on} named me {title} of {}.", v.name));
            }
            self.log("promotion", who, Some(v.owner), v.place, format!("{on} named {n} {title} of {}.", v.name), json!({"venture": v.id, "title": title}));
            self.feel(who, "proud");
        }
    }

    /// Someone's title at a tech company: CEO for the owner, their exec post
    /// if they hold one, else their team's ladder by rank.
    pub(super) fn tech_title(&self, vid: u64, id: AgentId) -> Option<String> {
        let v = self.civic.ventures.list.iter().find(|v| v.id == vid)?;
        if v.owner == id {
            return Some("Founder & CEO".into());
        }
        let t = self.civic.tech.get(&vid)?;
        if let Some((title, _)) = t.execs.iter().find(|(_, w)| **w == id) {
            return Some(title.clone());
        }
        let r = self.agents.get(&id)?.job_rank.min(4) as usize;
        Some(match t.roles.get(&id).map(|x| x.as_str()) {
            Some("sales") => SALES_LADDER[r],
            Some("support") => SUPPORT_LADDER[r],
            Some("product") => PRODUCT_LADDER[r],
            Some("business") => BUSINESS_LADDER[r],
            _ => ENGINEER_LADDER[r],
        }
        .to_string())
    }

    /// How many people a tech company wants: enough engineers to clear its
    /// backlog in about half a year, with business, product, sales and
    /// support around them — as many as its income can carry.
    pub(super) fn tech_headcount_target(&self, i: usize) -> usize {
        let v = &self.civic.ventures.list[i];
        let Some(t) = self.civic.tech.get(&v.id) else { return 7 };
        // A core crew per product line, plus engineers for the backlog.
        let lines = t.products.len() as f64;
        let engineers = 2.0 * lines + t.backlog() * 2.2;
        let want = 3.0 + lines + engineers / 0.7;
        let income = v.income_30.iter().sum::<f64>().max(t.last_month_revenue);
        let afford = 6.0 + income / 600.0;
        (want.min(afford).round() as usize).clamp(3, MAX_STAFF)
    }

    /// Which talent a tech company is shortest of, to hire for.
    pub(super) fn tech_hiring_talent(&self, i: usize) -> &'static str {
        let v = &self.civic.ventures.list[i];
        let Some(t) = self.civic.tech.get(&v.id) else { return "science" };
        let targets = role_targets(v.staff.len() + 1, t.on_sale().count());
        let short = ROLES.iter().copied().max_by_key(|r| (targets[r] as i64 - t.count(r) as i64, *r == "engineer")).unwrap_or("engineer");
        role_talent(short)
    }

    /// The business team raises one requirement from what it sees.
    fn business_requirement(&mut self, vid: u64, owner: AgentId, place: Option<u32>, vname: &str) {
        let now = self.year;
        let rich = self.wealth_of(owner) > 2500.0;
        let t = self.civic.tech.get(&vid).unwrap().clone();
        let open = |p: u32, kind: &str| t.open_reqs().any(|r| r.product == p && r.kind == kind);
        let engineers = t.count("engineer");
        let live = t.products.len();
        let id = t.next_id;
        let mk = |product: u32, kind: &str, title: String, why: String, spec: f64, build: f64| Requirement { id, product, kind: kind.into(), title, why, stage: "spec".into(), spec_need: spec, spec_done: 0.0, build_need: build, build_done: 0.0, created: now, done_at: None };
        let on_sale: Vec<TechProduct> = t.on_sale().cloned().collect();
        let mut req = None;
        let mut new_product = None;
        // 1. Customers are waiting on support: fix what keeps breaking.
        let fixed_lately = |p: u32| t.reqs.iter().any(|r| r.product == p && r.kind == "fix" && r.done_at.map(|d| now - d < 0.3).unwrap_or(false));
        let support_cap = t.count("support") as f64 * SUPPORT_CAP;
        if let Some(p) = on_sale.iter().filter(|p| p.tickets > 2.0 + support_cap && !open(p.id, "fix") && !fixed_lately(p.id)).max_by(|a, b| a.tickets.total_cmp(&b.tickets)) {
            req = Some(mk(p.id, "fix", format!("{} for the {}", if sort_of(&p.device) == "device" { "a reliability fix" } else { "a bug-fix release" }, p.model), format!("{:.0} customers are waiting on support", p.tickets), 0.1, 0.3));
        }
        // 2. A line that's been out a while needs its next model.
        if req.is_none() {
            if let Some(p) = on_sale.iter().filter(|p| now - p.launched > 0.5 && !open(p.id, "next_model")).max_by_key(|p| p.sold + p.exported) {
                if chance(0.6) {
                    let next = model_name(&brand_of(&p.model), &p.device, p.generation + 1);
                    req = Some(mk(p.id, "next_model", format!("the {next}"), format!("the {} has been out {:.0} months", p.model, (now - p.launched) * 12.0), 0.5, 1.6));
                }
            }
        }
        // 3. Something nobody in Eden makes yet: a new product line.
        // Ready for another line once there are engineers to spare, or once the
        // current products have every feature customers asked for.
        let features_left = on_sale.iter().any(|p| features(&p.device).iter().any(|f| !p.features.iter().any(|x| x == *f)));
        if req.is_none() && rich && live < CATALOG.len() && !t.products.iter().any(|p| p.status == "development") && (engineers >= 3 * live || !features_left || chance(0.25)) {
            let made: Vec<String> = self.civic.tech.values().flat_map(|l| l.products.iter().map(|p| p.device.clone())).collect();
            let ours: Vec<&str> = t.products.iter().map(|p| p.device.as_str()).collect();
            let fresh: Vec<(&str, f64, &str, f64, &str)> = CATALOG.iter().copied().filter(|d| !ours.contains(&d.0)).collect();
            // Prefer what nobody in Eden makes; software is cheaper to start.
            let w: Vec<f64> = fresh.iter().map(|d| (if made.iter().any(|m| m == d.0) { 0.3 } else { 1.0 }) * if d.4 == "device" { 1.0 } else { 1.4 }).collect();
            let total: f64 = w.iter().sum();
            let mut roll = rand::random::<f64>() * total;
            let pickd = fresh.iter().zip(w.iter()).find(|(_, x)| {
                roll -= **x;
                roll <= 0.0
            }).map(|(d, _)| *d).or(fresh.last().copied());
            if let Some((kind, price, what, _, sort)) = pickd {
                let brand = vname.split_whitespace().next().unwrap_or("Eden").trim_end_matches("'s").to_string();
                let model = model_name(&line_name(&brand, kind), kind, 1);
                let gap = match sort { "app" => format!("nobody in Eden has a {} yet", kind.to_lowercase()), "b2b" => format!("Eden's shopkeepers and firms still do it all on paper — no {} in town", kind.to_lowercase()), _ => format!("nobody in Eden makes a {} yet", kind.to_lowercase()) };
                let why = if made.iter().any(|m| m == kind) { format!("Eden's {} users want a better choice", kind.to_lowercase()) } else { gap };
                let (spec, build) = match sort { "app" => (0.8, 2.0), "b2b" => (0.9, 2.5), _ => (1.0, 3.0) };
                let pid = id + 1000;
                new_product = Some(TechProduct { id: pid, device: kind.into(), model: model.clone(), generation: 1, price, quality: 1.0, status: "development".into(), launched: now, ..Default::default() });
                req = Some(mk(pid, "new_product", format!("the {model}"), format!("{why} — {what}"), spec, build));
            }
        }
        // 4. Otherwise: a feature customers keep asking for.
        if req.is_none() {
            if !on_sale.is_empty() {
                let p = &on_sale[rand::random_range(0..on_sale.len())];
                let asked: Vec<&&str> = features(&p.device).iter().filter(|f| !p.features.iter().any(|x| x == **f) && !t.open_reqs().any(|r| r.product == p.id && r.title.contains(**f))).collect();
                if !asked.is_empty() {
                    let f = asked[rand::random_range(0..asked.len())];
                    req = Some(mk(p.id, "feature", format!("{f} for the {}", p.model), format!("sales reps hear customers asking for {f}"), 0.2, 0.45));
                }
            }
        }
        let Some(req) = req else { return };
        let tm = self.civic.tech.get_mut(&vid).unwrap();
        tm.next_id = id + 1;
        if let Some(p) = new_product {
            let (model, kind) = (p.model.clone(), p.device.clone());
            tm.products.push(p);
            tm.reqs.push(req.clone());
            let on = self.name(owner);
            self.log("tech_plan", owner, None, place, format!("{vname}'s business team made the case for a new product line — {}. {on} signed off: the product team is writing the spec for the {model}{}.", req.why, match sort_of(&kind) { "app" => " app", "b2b" => " business software", _ => "" }), json!({"venture": vid, "device": kind}));
        } else {
            tm.reqs.push(req);
        }
    }

    /// A built requirement ships.
    fn ship(&mut self, vid: u64, rid: u32, owner: AgentId, place: Option<u32>, vname: &str) {
        let now = self.year;
        let t = self.civic.tech.get_mut(&vid).unwrap();
        let Some(r) = t.reqs.iter().find(|r| r.id == rid).cloned() else { return };
        let squad = t.squads.values().filter(|p| **p == r.product).count();
        let lines = t.on_sale().count() + 1;
        let Some(p) = t.product_mut(r.product) else { return };
        // (event kind, text, data, proud owner, company reputation gain)
        let (kind, text, data, proud, rep) = match r.kind.as_str() {
            "new_product" => {
                p.status = "on_sale".into();
                p.launched = now;
                let (model, price, what) = (p.model.clone(), p.price, device(&p.device).1);
                let (line, cost) = match sort_of(&p.device) { "app" => ("a new app", format!("${price:.0} a month")), "b2b" => ("new business software", format!("${price:.0} a month per business")), _ => ("a new product line", format!("${price:.0}")) };
                ("tech_launch", format!("{vname} launched {line}: the {model}, {cost} — {what}. A squad of {squad} engineers built it; it's the company's product number {lines}."), json!({"venture": vid, "model": model, "price": price, "new_line": true}), true, 0.0)
            }
            "next_model" => {
                p.generation += 1;
                p.quality = (p.quality + rf(0.08, 0.22) as f64).min(2.0);
                p.price = (p.price * 1.05).round();
                p.launched = now;
                p.model = model_name(&brand_of(&p.model), &p.device, p.generation);
                let (model, price) = (p.model.clone(), p.price);
                let text = if sort_of(&p.device) == "device" {
                    format!("{vname} launched the {model} at ${price:.0}: faster and better made than the last one. Owners of older models are already eyeing it.")
                } else {
                    // Software updates itself for everyone who subscribes.
                    let g = p.generation;
                    for x in p.owners.values_mut() {
                        *x = g;
                    }
                    format!("{vname} released {model}: a big update for its {} subscribers, now ${price:.0} a month for newcomers.", p.owners.len())
                };
                ("tech_launch", text, json!({"venture": vid, "generation": model, "price": price}), true, 0.0)
            }
            "fix" => {
                p.tickets *= 0.5;
                p.quality = (p.quality + 0.03).min(2.0);
                ("tech_fix", format!("{vname} shipped a reliability fix for the {}: fewer breakdowns, and half the support queue cleared.", p.model), json!({"venture": vid}), false, 0.03)
            }
            _ => {
                let f = features(&p.device).iter().find(|f| r.title.starts_with(**f)).map(|f| f.to_string()).unwrap_or_else(|| r.title.clone());
                p.features.push(f.clone());
                p.quality = (p.quality + 0.04).min(2.0);
                p.ad_boost = (p.ad_boost + 0.15).min(1.5);
                ("tech_feature", format!("{vname} shipped {f} for the {}. The business team asked for it, product wrote the spec, and {squad} engineers built it.", p.model), json!({"venture": vid, "feature": f}), false, 0.01)
            }
        };
        t.reputation = (t.reputation + rep).min(1.5);
        if let Some(rm) = t.reqs.iter_mut().find(|x| x.id == rid) {
            rm.stage = "done".into();
            rm.done_at = Some(now);
        }
        // Keep only the last dozen shipped.
        let done: Vec<u32> = t.reqs.iter().filter(|x| x.stage == "done").map(|x| x.id).collect();
        if done.len() > 12 {
            let drop: Vec<u32> = done[..done.len() - 12].to_vec();
            t.reqs.retain(|x| !drop.contains(&x.id));
        }
        self.log(kind, owner, None, place, text, data);
        if proud {
            self.feel(owner, "proud");
        }
    }

    /// Requirements -> specs -> builds -> shipped, one working day.
    fn tech_pipeline_day(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let t = self.civic.tech[&v.id].clone();
        let team_power = |w: &World, role: &str| t.members(role).iter().filter_map(|s| w.agents.get(s)).map(|a| power(a, role)).sum::<f64>();
        let owner = self.agents.get(&v.owner).cloned();
        // Business: market insight builds toward the next requirement. The
        // owner does it themselves while there's no business team.
        let biz = team_power(self, "business") + if t.count("business") == 0 { owner.as_ref().map(|a| 0.5 * power(a, "business")).unwrap_or(0.0) } else { 0.0 };
        let open = t.open_reqs().count();
        let cap = 2 + 2 * t.count("business") + t.products.len();
        let insight = (t.insight + biz / 25.0 * rf(0.6, 1.4) as f64).min(2.0);
        self.civic.tech.get_mut(&v.id).unwrap().insight = insight;
        if insight >= 1.0 && open < cap {
            self.civic.tech.get_mut(&v.id).unwrap().insight -= 1.0;
            self.business_requirement(v.id, v.owner, v.place, &v.name);
        }
        // Product: specs, fixes first, oldest first.
        let pm = team_power(self, "product") + if t.count("product") == 0 { owner.as_ref().map(|a| 0.35 * power(a, "product")).unwrap_or(0.0) } else { 0.0 };
        let mut spec = pm / 20.0;
        let tm = self.civic.tech.get_mut(&v.id).unwrap();
        let mut order: Vec<usize> = (0..tm.reqs.len()).filter(|k| tm.reqs[*k].stage == "spec").collect();
        order.sort_by_key(|k| (tm.reqs[*k].kind != "fix", tm.reqs[*k].id));
        for k in order {
            if spec <= 0.0 {
                break;
            }
            let r = &mut tm.reqs[k];
            let used = spec.min(r.spec_need - r.spec_done);
            r.spec_done += used;
            spec -= used;
            if r.spec_done >= r.spec_need * 0.999 {
                r.stage = "build".into();
            }
        }
        // Engineering: each squad builds its own product's specs.
        let flagship = tm.flagship().map(|p| p.id);
        let squads = tm.squads.clone();
        let products: Vec<u32> = tm.products.iter().map(|p| p.id).collect();
        let mut shipped = Vec::new();
        for p in products {
            let mut cap = squads.iter().filter(|(_, q)| **q == p).filter_map(|(e, _)| self.agents.get(e)).map(|a| power(a, "engineer")).sum::<f64>();
            if Some(p) == flagship {
                cap += owner.as_ref().map(|a| 0.3 + 0.5 * tal(a, "science")).unwrap_or(0.0);
            }
            let mut cap = cap / 260.0;
            let now = self.year;
            let tm = self.civic.tech.get_mut(&v.id).unwrap();
            let launched = tm.product(p).map(|x| x.launched).unwrap_or(0.0);
            let mut order: Vec<usize> = (0..tm.reqs.len()).filter(|k| tm.reqs[*k].stage == "build" && tm.reqs[*k].product == p).collect();
            order.sort_by_key(|k| (tm.reqs[*k].kind != "fix", tm.reqs[*k].id));
            for k in order {
                let r = &mut tm.reqs[k];
                let used = cap.min((r.build_need - r.build_done).max(0.0));
                r.build_done += used;
                cap -= used;
                // A new model waits for its launch window (nine months on).
                let window = r.kind != "next_model" || now - launched > 0.75;
                if r.build_done >= r.build_need * 0.999 && window {
                    shipped.push(r.id);
                }
                if cap <= 0.0 {
                    break;
                }
            }
        }
        for rid in shipped {
            self.ship(v.id, rid, v.owner, v.place, &v.name);
        }
    }

    /// A tech company's day with its products. Returns the day's profit.
    pub(super) fn tech_product_day(&mut self, i: usize) -> f64 {
        let v = self.civic.ventures.list[i].clone();
        if v.kind != VentureKind::Tech || v.stage != Stage::Open {
            return 0.0;
        }
        self.assign_tech_roles(i);
        let target = self.tech_headcount_target(i);
        let weekday = !self.is_weekend();
        let now = self.year;
        let milestone = {
            let t = self.civic.tech.get_mut(&v.id).unwrap();
            t.target = target;
            let n = v.staff.len();
            let mut said = None;
            if n > t.peak_staff {
                let crossed = MILESTONES.iter().copied().filter(|m| t.peak_staff < *m && n >= *m).last();
                t.peak_staff = n;
                if let Some(m) = crossed {
                    let (e, p, b) = (t.count("engineer"), t.count("product"), t.count("business"));
                    let lines = t.on_sale().count();
                    said = Some((m, format!("{} now employs {m} people: {e} engineers, {p} in product, {b} on the business team, the rest in sales and support — {lines} product line{} on sale.", v.name, if lines == 1 { "" } else { "s" })));
                }
            }
            said
        };
        if let Some((m, text)) = milestone {
            self.log("tech_milestone", v.owner, None, v.place, text, json!({"venture": v.id, "staff": m}));
        }
        if weekday {
            self.tech_pipeline_day(i);
        }
        let line = self.civic.tech[&v.id].clone();
        let (engineers, reps, support) = (line.members("engineer"), line.members("sales"), line.members("support"));
        let sell = reps.iter().filter_map(|s| self.agents.get(s)).map(|a| power(a, "sales")).sum::<f64>();
        let on_sale: Vec<TechProduct> = line.on_sale().cloned().collect();
        let lines = on_sale.len().max(1) as f64;
        let sell_each = sell / lines;
        let mut profit = 0.0;

        // Who runs a business here (the buyers of business software).
        let runs_business = |w: &World, id: AgentId| w.agents.get(&id).map(|a| a.business.is_some()).unwrap_or(false) || w.is_venture_owner(id) || w.places.iter().any(|p| w.operator_of(p.id) == Some(id));
        let has_device = |w: &World, id: AgentId| w.civic.tech.values().any(|l| l.products.iter().any(|p| sort_of(&p.device) == "device" && p.owners.contains_key(&id)));
        for t in &on_sale {
            let (_, what, unit_cost) = device(&t.device);
            let sort = sort_of(&t.device);
            // Sales to residents: more with good reps, good ads, a good name.
            let pull = (0.4 + sell_each * 0.5) * (1.0 + t.ad_boost) * line.reputation * t.quality;
            let buyers: Vec<AgentId> = self
                .agents
                .values()
                .filter(|a| a.alive() && a.is_adult() && a.jailed_until <= self.year)
                .filter(|a| if sort == "device" { t.owners.get(&a.id).map(|g| *g + 1 < t.generation).unwrap_or(true) } else { !t.owners.contains_key(&a.id) })
                .map(|a| a.id)
                .collect();
            for b in buyers {
                let wealth = self.wealth_of(b);
                let open = self.agents[&b].traits.openness as f64;
                let p = match sort {
                    "device" => {
                        if wealth < t.price * 3.0 {
                            continue;
                        }
                        let upgrade = t.owners.contains_key(&b);
                        0.0012 * pull * (0.5 + open) * if upgrade { 1.5 } else { 1.0 } * (wealth / (t.price * 20.0)).min(2.0)
                    }
                    "app" => {
                        if wealth < t.price * 12.0 {
                            continue;
                        }
                        // Easier to sign up with a phone or tablet in your pocket.
                        0.003 * pull * (0.5 + open) * if has_device(self, b) { 1.5 } else { 0.5 }
                    }
                    _ => {
                        if wealth < t.price * 6.0 || !runs_business(self, b) {
                            continue;
                        }
                        0.006 * pull * (0.5 + 0.5 * open)
                    }
                };
                if !chance(p) {
                    continue;
                }
                if self.pay_from(b, t.price) < t.price * 0.999 {
                    continue;
                }
                let rep = if reps.is_empty() { None } else { Some(reps[rand::random_range(0..reps.len())]) };
                let commission = if rep.is_some() { t.price * COMMISSION } else { 0.0 };
                if let Some(r) = rep {
                    if let Some(a) = self.agents.get_mut(&r) {
                        a.earn("sales commission", commission);
                    }
                }
                if let Some(a) = self.agents.get_mut(&b) {
                    a.mood = lift(a.mood, if sort == "device" { 0.08 } else { 0.04 });
                    a.remember(match sort {
                        "device" => format!("I bought a {} from {} — {what}.", t.model, v.name),
                        _ => format!("I signed up for {} from {} (${:.0} a month) — it {what}.", t.model, v.name, t.price),
                    });
                }
                let tl = self.civic.tech.get_mut(&v.id).unwrap();
                tl.commissions += commission;
                if let Some(r) = rep {
                    *tl.month_by_rep.entry(r).or_default() += 1;
                }
                let pm = tl.product_mut(t.id).unwrap();
                pm.owners.insert(b, t.generation);
                pm.sold += 1;
                pm.revenue += t.price;
                pm.month_units += 1;
                pm.month_revenue += t.price;
                let n = pm.sold;
                profit += t.price * (1.0 - unit_cost) - commission;
                if n == 1 || n % 50 == 0 {
                    let bn = self.name(b);
                    let verb = if sort == "device" { format!("bought a {}", t.model) } else { format!("signed up for {}", t.model) };
                    let tail = if n == 1 { " — its very first customer".to_string() } else if sort == "device" { format!(": {n} sold in Eden so far") } else { format!(": {n} sign-ups in Eden so far") };
                    self.log("tech_sale", b, None, v.place, format!("{bn} {verb} from {}{tail}.", v.name), json!({"venture": v.id, "sold": n}));
                }
            }
            // Beyond Eden: reps sell abroad and visitors take it home. For
            // software, `exported` counts subscribers abroad.
            if weekday {
                let reach = if sort == "device" { 1.0 } else { 2.0 };
                let ships = if sort == "device" { self.port_export_boost() } else { 1.0 };
                let expect = reach * (0.3 * sell_each + self.civic.ventures.visitors_today / 100.0 / lines) * line.reputation * t.quality * rf(0.5, 1.5) as f64 * ships;
                let n = expect.floor() as u64 + if chance(expect.fract()) { 1 } else { 0 };
                if n > 0 {
                    let price = t.price * 0.85;
                    let rev = n as f64 * price;
                    // Phones, laptops and the rest go out by sea through the port, and pay customs there.
                    let cut = if sort == "device" { self.port_export(&t.model, &v.name, n as u32, "units", rev) } else { 0.0 };
                    profit -= cut;
                    let commission = if reps.is_empty() { 0.0 } else { rev * COMMISSION * 0.5 };
                    for r in &reps {
                        if let Some(a) = self.agents.get_mut(r) {
                            a.earn("sales commission", commission / reps.len() as f64);
                        }
                    }
                    let tl = self.civic.tech.get_mut(&v.id).unwrap();
                    tl.commissions += commission;
                    let pm = tl.product_mut(t.id).unwrap();
                    pm.exported += n;
                    pm.revenue += rev;
                    pm.month_units += n;
                    pm.month_revenue += rev;
                    profit += rev - n as f64 * t.price * unit_cost - commission;
                }
            }
        }

        // Customer support: devices go wrong; support staff fix them, and
        // engineers lend a hand.
        let mut cap = support.len() as f64 * SUPPORT_CAP + 0.3 * engineers.len() as f64;
        let tl = self.civic.tech.get_mut(&v.id).unwrap();
        let mut fixed_total = 0.0;
        for p in tl.products.iter_mut().filter(|p| p.status == "on_sale") {
            let rate = if sort_of(&p.device) == "device" { 0.0012 } else { 0.0004 };
            p.tickets += p.owners.len() as f64 * rate * (2.2 - p.quality);
            let fixed = p.tickets.min(cap).floor();
            p.tickets -= fixed;
            cap -= fixed;
            fixed_total += fixed;
        }
        tl.fixed += fixed_total as u64;
        profit -= fixed_total * REPAIR_COST;
        if fixed_total >= 0.5 {
            tl.reputation = (tl.reputation + 0.002 * fixed_total).min(1.5);
        }
        let waiting: f64 = tl.products.iter().map(|p| p.tickets).sum();
        if waiting > 3.0 {
            tl.reputation = (tl.reputation - 0.004 * waiting).max(0.2);
            if chance(0.08) {
                // Someone gives up waiting and complains.
                let worst = tl.products.iter_mut().max_by(|a, b| a.tickets.total_cmp(&b.tickets)).unwrap();
                worst.tickets -= 1.0;
                let owners: Vec<AgentId> = worst.owners.keys().copied().filter(|o| self.agents.get(o).is_some_and(|a| a.alive() && a.jailed_until <= self.year)).collect();
                let model = worst.model.clone();
                tl.unhappy += 1;
                if let Some(c) = owners.get(rand::random_range(0..owners.len().max(1))).copied() {
                    if let Some(a) = self.agents.get_mut(&c) {
                        a.mood = lift(a.mood, -0.1);
                        a.remember(format!("My {model} broke and {} support never got back to me.", v.name));
                    }
                    let cn = self.name(c);
                    self.log("tech_support", c, None, v.place, format!("{cn} complained all over town: their {model} broke and nobody at {} answered. {:.0} customers are waiting for help.", v.name, waiting), json!({"venture": v.id, "waiting": waiting}));
                    self.feel(c, "frustrated");
                }
            }
        }

        // Advertising, and the month's numbers, on the first of the month.
        let tl = self.civic.tech.get_mut(&v.id).unwrap();
        for p in tl.products.iter_mut() {
            p.ad_boost *= 0.97;
        }
        let month = (now * 12.0).floor();
        let new_month = ((now - 1.0 / 365.0) * 12.0).floor() < month;
        if new_month {
            // Subscriptions renew: some people cancel (fewer if it's good),
            // the rest pay another month. Subscribers abroad churn too.
            let subs: Vec<(u32, f64, f64, String)> = tl.products.iter().filter(|p| p.status == "on_sale" && sort_of(&p.device) != "device").map(|p| (p.id, p.price, p.quality, p.device.clone())).collect();
            let _ = tl;
            for (pid, price, quality, kind) in subs {
                let churn = (0.08 - 0.03 * quality).max(0.01);
                let users: Vec<AgentId> = self.civic.tech[&v.id].product(pid).map(|p| p.owners.keys().copied().collect()).unwrap_or_default();
                let unit_cost = device(&kind).2;
                let mut kept = 0u64;
                let mut gone = Vec::new();
                for u in users {
                    let alive = self.agents.get(&u).map(|a| a.alive()).unwrap_or(false);
                    if !alive || chance(churn) || self.wealth_of(u) < price * 2.0 || self.pay_from(u, price) < price * 0.999 {
                        gone.push(u);
                    } else {
                        kept += 1;
                    }
                }
                let pm = self.civic.tech.get_mut(&v.id).unwrap().product_mut(pid).unwrap();
                for u in gone {
                    pm.owners.remove(&u);
                }
                let abroad_left = (pm.exported as f64 * (1.0 - churn)).round() as u64;
                pm.exported = abroad_left;
                let rev = kept as f64 * price + abroad_left as f64 * price * 0.85;
                pm.revenue += rev;
                pm.month_revenue += rev;
                profit += rev * (1.0 - unit_cost);
            }
            let tl = self.civic.tech.get_mut(&v.id).unwrap();
            let mut spend = 0.0;
            for p in tl.products.iter_mut().filter(|p| p.status == "on_sale") {
                let floor = match (sort_of(&p.device), p.sold + p.exported < 20) { ("device", true) => 400.0, ("device", false) => 150.0, (_, true) => 120.0, _ => 50.0 };
                let budget = (p.month_revenue * 0.06).max(floor);
                p.ad_boost = (p.ad_boost + budget / 1500.0).min(1.5);
                spend += budget;
            }
            tl.ad_spend += spend;
            profit -= spend;
            let units: u64 = tl.products.iter().map(|p| p.month_units).sum();
            let rev: f64 = tl.products.iter().map(|p| p.month_revenue).sum();
            let best = tl.products.iter().filter(|p| p.status == "on_sale").max_by(|a, b| a.month_revenue.total_cmp(&b.month_revenue)).map(|p| (p.model.clone(), p.device.clone()));
            let models: Vec<String> = tl.products.iter().filter(|p| p.status == "on_sale").map(|p| p.model.clone()).collect();
            let top = tl.month_by_rep.iter().max_by_key(|x| x.1).map(|(r, n)| (*r, *n));
            tl.last_month_revenue = rev;
            tl.month_by_rep.clear();
            for p in tl.products.iter_mut() {
                p.month_units = 0;
                p.month_revenue = 0.0;
            }
            if let Some((model, kind)) = best {
                let pitch = match kind.as_str() {
                    "Phone" => "the phone that keeps Eden talking",
                    "Laptop" => "get more done before lunch",
                    "Tablet" => "a whole library in your hands",
                    "Watch" => "know your heart, every step",
                    "Earbuds" => "the lake road, with a soundtrack",
                    "Console" => "games night starts here",
                    "Food Delivery App" => "dinner, without the walk",
                    "Ticket Booking App" => "never miss the festival again",
                    "Ride Hailing App" => "anywhere in Eden in ten minutes",
                    "Dating App" => "someone in Eden is waiting for you",
                    "Banking App" => "your money, in your pocket",
                    "Telehealth App" => "see a doctor from your sofa",
                    "Learning App" => "ten minutes a day, a new you",
                    "Maps App" => "every path in Eden, in your pocket",
                    "Shop Till System" => "count the till in seconds",
                    _ => "the paperwork does itself",
                };
                let medium = pick(&["put up posters on the lake road", "paid the cafe to hand out flyers", "ran an ad in the town newsletter", "set up a stand at the market"]);
                let range = if models.len() > 1 { format!(" and its {} other products", models.len() - 1) } else { String::new() };
                self.log("advert", v.owner, None, v.place, format!("{} {medium} for the {model}{range}: \"{pitch}\" (${spend:.0}).", v.name), json!({"venture": v.id, "cost": spend}));
            }
            if units > 0 {
                let topline = top.map(|(r, n)| format!(" Top seller: {} with {n} sale{}.", self.name(r), if n == 1 { "" } else { "s" })).unwrap_or_default();
                let unit_word = if units == 1 { "unit" } else { "units" };
                let what = if models.len() == 1 { format!("of the {}", models[0]) } else { format!("across {} products", models.len()) };
                self.log("tech_sales", v.owner, None, v.place, format!("{} sold {units} {unit_word} {what} last month, in Eden and abroad, for ${rev:.0}.{topline}", v.name), json!({"venture": v.id, "units": units, "revenue": rev}));
                if let Some((r, n)) = top.filter(|t| t.1 >= 3) {
                    let bonus = 50.0 + 10.0 * n as f64;
                    if let Some(a) = self.agents.get_mut(&r) {
                        a.earn("sales bonus", bonus);
                        a.mood = lift(a.mood, 0.1);
                        a.remember(format!("I was {}'s top seller last month and got a ${bonus:.0} bonus.", v.name));
                    }
                    profit -= bonus;
                }
            }
        }
        profit
    }

    /// "Free device" perk: staff get the company's best seller, latest model.
    pub(super) fn tech_staff_devices(&mut self, vid: u64, staff: &[AgentId]) {
        let Some(t) = self.civic.tech.get_mut(&vid) else { return };
        let Some(id) = t.flagship().map(|p| p.id) else { return };
        let p = t.product_mut(id).unwrap();
        let g = p.generation;
        for s in staff {
            if p.owners.get(s).map(|x| *x < g).unwrap_or(true) {
                p.owners.insert(*s, g);
            }
        }
    }

    pub(super) fn tech_lines(&self, me: AgentId) -> String {
        let mut out = String::new();
        for (vid, t) in &self.civic.tech {
            let name = self.civic.ventures.list.iter().find(|v| v.id == *vid).map(|v| v.name.clone()).unwrap_or_default();
            for p in &t.products {
                if let Some(g) = p.owners.get(&me) {
                    if sort_of(&p.device) == "device" {
                        out.push_str(&format!("You own a {} {g} from {name}{}.\n", brand_of(&p.model), if *g < p.generation { format!(" (the {} is out now)", p.model) } else { String::new() }));
                    } else {
                        out.push_str(&format!("You subscribe to {} from {name} (${:.0} a month): it {}.\n", p.model, p.price, device(&p.device).1));
                    }
                }
            }
            if let Some(r) = t.roles.get(&me) {
                let lines: Vec<String> = t.on_sale().map(|p| p.model.clone()).collect();
                let what = match r.as_str() {
                    "sales" => format!("a sales rep selling {} (you earn 8% on every sale you close)", lines.join(", ")),
                    "support" => format!("in customer support for {}", lines.join(", ")),
                    "product" => {
                        let specs: Vec<String> = t.open_reqs().filter(|r| r.stage == "spec").take(3).map(|r| r.title.clone()).collect();
                        format!("a product manager: you turn the business team's requirements into specs for the engineers{}", if specs.is_empty() { String::new() } else { format!(" (on your desk: {})", specs.join("; ")) })
                    }
                    "business" => format!("on the business team: you study what Eden buys and complains about and decide what {name} should make next"),
                    _ => {
                        let p = t.squads.get(&me).and_then(|p| t.product(*p));
                        match p {
                            Some(p) if p.status == "development" => format!("an engineer in the squad building the new {}, not yet launched", p.model),
                            Some(p) => format!("an engineer in the {} squad", p.model),
                            None => "an engineer".into(),
                        }
                    }
                };
                out.push_str(&format!("At work you are {what}.\n"));
            }
        }
        out
    }

    pub fn tech_json(&self, vid: u64) -> serde_json::Value {
        let Some(t) = self.civic.tech.get(&vid) else { return serde_json::Value::Null };
        let names = |ids: Vec<AgentId>| ids.into_iter().map(|s| self.name(s)).collect::<Vec<_>>();
        let title = |s: AgentId| self.tech_title(vid, s).unwrap_or_default();
        let people = |role: &str| t.members(role).into_iter().map(|s| json!({"name": self.name(s), "title": title(s), "squad": t.squads.get(&s).and_then(|p| t.product(*p)).map(|p| p.model.clone())})).collect::<Vec<_>>();
        let products: Vec<serde_json::Value> = t
            .products
            .iter()
            .map(|p| {
                let squad: Vec<AgentId> = t.squads.iter().filter(|(_, q)| **q == p.id).map(|(e, _)| *e).collect();
                let open: Vec<&Requirement> = t.open_reqs().filter(|r| r.product == p.id).collect();
                json!({"id": p.id, "device": p.device, "sort": sort_of(&p.device), "model": p.model, "subscribers": if sort_of(&p.device) == "device" { 0 } else { p.owners.len() }, "generation": p.generation, "price": p.price, "quality": p.quality, "status": p.status, "launched": p.launched,
                       "sold_in_eden": p.sold, "exported": p.exported, "owners": p.owners.len(), "revenue": p.revenue, "month_revenue": p.month_revenue, "support_waiting": p.tickets,
                       "features": p.features, "squad": names(squad), "open_work": open.len(), "backlog": open.iter().map(|r| (r.build_need - r.build_done).max(0.0)).sum::<f64>()})
            })
            .collect();
        let model_of = |id: u32| t.product(id).map(|p| p.model.clone()).unwrap_or_default();
        let mut reqs: Vec<&Requirement> = t.open_reqs().collect();
        reqs.sort_by_key(|r| (match r.stage.as_str() { "build" => 0, _ => 1 }, r.id));
        let pipeline: Vec<serde_json::Value> = reqs
            .iter()
            .map(|r| json!({"title": r.title, "kind": r.kind, "product": model_of(r.product), "stage": r.stage, "why": r.why, "spec_pct": (r.spec_done / r.spec_need.max(1e-9)).min(1.0), "build_pct": (r.build_done / r.build_need.max(1e-9)).min(1.0), "created": r.created}))
            .collect();
        let shipped: Vec<serde_json::Value> = t.reqs.iter().filter(|r| r.stage == "done").rev().map(|r| json!({"title": r.title, "kind": r.kind, "product": model_of(r.product), "year": r.done_at})).collect();
        let flag = t.flagship();
        let next = flag.and_then(|f| t.open_reqs().find(|r| r.product == f.id && r.kind == "next_model")).map(|r| (r.build_done / r.build_need.max(1e-9)).min(1.0)).unwrap_or(0.0);
        let execs: serde_json::Map<String, serde_json::Value> = t.execs.iter().map(|(k, s)| (k.clone(), json!(self.name(*s)))).collect();
        json!({
            // The best seller, for anything that shows one product.
            "device": flag.map(|p| p.device.clone()), "model": flag.map(|p| p.model.clone()), "generation": flag.map(|p| p.generation), "price": flag.map(|p| p.price), "quality": flag.map(|p| p.quality),
            "next_model_progress": next,
            "reputation": t.reputation,
            "sold_in_eden": t.products.iter().map(|p| p.sold).sum::<u64>(), "exported": t.products.iter().map(|p| p.exported).sum::<u64>(),
            "owners": t.products.iter().map(|p| p.owners.len()).sum::<usize>(), "revenue": t.products.iter().map(|p| p.revenue).sum::<f64>(),
            "commissions": t.commissions, "ad_spend": t.ad_spend, "support_fixed": t.fixed, "support_waiting": t.products.iter().map(|p| p.tickets).sum::<f64>(), "complaints": t.unhappy,
            "engineers": names(t.members("engineer")), "sales": names(t.members("sales")), "support": names(t.members("support")),
            "product_team": names(t.members("product")), "business": names(t.members("business")),
            "teams": {"business": people("business"), "product": people("product"), "engineering": people("engineer"), "sales": people("sales"), "support": people("support")},
            "execs": execs,
            "products": products, "pipeline": pipeline, "shipped": shipped,
            "headcount": t.roles.len(), "target": t.target, "insight": t.insight, "last_month_revenue": t.last_month_revenue,
        })
    }
}
