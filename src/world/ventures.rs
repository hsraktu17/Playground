//! Ventures: big projects people take on after God whispers an idea to them.
//!
//! A whisper that names a venture (a tech company, property, an airport)
//! becomes an *idea*. The person thinks it over for a week or two, then decides
//! by the rules: can they afford it (with a co-investor if need be), does it
//! suit who they are, does it fit how they want to grow, and how much did the
//! idea excite them. If they go ahead they buy land from Town Hall, hire
//! builders, pay for construction day by day, and finally open it:
//!
//! * Tech company — hires the town's best science minds and sells software
//!   and systems to Town Hall and Eden's companies; speeds up the Tech Lab.
//! * Property — a block of flats; families from crowded homes move in and pay
//!   rent to the owner.
//! * Airport — flights bring visitors who spend in the shops and cafés, fees
//!   for the owner, and newcomers who settle in Eden.
//!
//! All rule-based: no extra AI calls beyond the whisper itself.
use super::*;
use serde_json::json;

/// Eden Airport's staff bond: join, get the perks, and stay this many years.
pub const AIRPORT_BOND_YEARS: f64 = 5.0;
/// Joining bonus every new airport worker gets, paid by the owner.
pub const AIRPORT_JOIN_BONUS: f64 = 1500.0;
/// Airport staff are paid this much more than the same job elsewhere.
pub const AIRPORT_PAY: f64 = 1.3;
/// Eden Airport never runs with fewer staff than this; it needs one more
/// for every 10 residents beyond 150.
pub const AIRPORT_STAFF: usize = 15;

use super::land::LAND_PLOTS;
const LAND_BASE: f64 = 2500.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VentureKind {
    Tech,
    Property,
    Airport,
    /// Anything else someone dreams up: a hotel, a waterpark, a car factory…
    Custom,
}

/// What a custom venture is, as the person pictured it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Custom {
    /// e.g. "hotel", "waterpark", "car factory"
    pub what: String,
    pub name: String,
    /// hospitality, leisure, industry, shop, transport, finance or services
    pub category: String,
    /// small, medium or large
    pub size: String,
    /// What it should cost, when the idea named a figure ("a $2 million
    /// project"); otherwise its size sets the cost.
    #[serde(default)]
    pub budget: Option<f64>,
}

/// A money figure in someone's words: "2 million", "$8-10 million" (the
/// middle of a range), "500k", "750 thousand", "1.5m", "a billion".
pub fn parse_budget(words: &str) -> Option<f64> {
    let w = words.to_lowercase().replace(',', "").replace('$', " ");
    let t: Vec<char> = w.chars().collect();
    let mut best: Option<f64> = None;
    let mut i = 0;
    while i < t.len() {
        if !t[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        // A number, maybe a range "8-10" or "8 to 10".
        let read = |i: &mut usize| -> f64 {
            let st = *i;
            while *i < t.len() && (t[*i].is_ascii_digit() || t[*i] == '.') {
                *i += 1;
            }
            t[st..*i].iter().collect::<String>().parse().unwrap_or(0.0)
        };
        let a = read(&mut i);
        let mut b = a;
        let rest: String = t[i..].iter().collect();
        let skip = if rest.starts_with('-') || rest.starts_with('–') { 1 } else if rest.starts_with(" - ") { 3 } else if rest.starts_with(" to ") { 4 } else { 0 };
        if skip > 0 && t.get(i + skip).map(|c| c.is_ascii_digit()).unwrap_or(false) {
            i += skip;
            b = read(&mut i);
        }
        let n = (a + b) / 2.0;
        let rest: String = t[i..].iter().collect::<String>().trim_start().to_string();
        let mult = if rest.starts_with("billion") || rest.starts_with("bn") {
            1e9
        } else if rest.starts_with("million") || rest.starts_with("mil") || rest.starts_with("mn") || rest.starts_with("m ") || rest == "m" {
            1e6
        } else if rest.starts_with("thousand") || rest.starts_with("k ") || rest == "k" || rest.starts_with("grand") {
            1e3
        } else {
            1.0
        };
        let v = n * mult;
        if v >= 10_000.0 {
            best = Some(best.map(|x: f64| x.max(v)).unwrap_or(v));
        }
    }
    if best.is_none() && (w.contains("a billion") || w.contains("one billion")) {
        best = Some(1e9);
    }
    if best.is_none() && (w.contains("a million") || w.contains("one million")) {
        best = Some(1e6);
    }
    best
}

/// Most a single project can cost, and least.
const MAX_BUDGET: f64 = 50_000_000.0;
const MIN_BUDGET: f64 = 30_000.0;

impl Custom {
    fn plan(&self) -> (u32, f64, f64) {
        if let Some(b) = self.budget {
            let cost = b.clamp(MIN_BUDGET, MAX_BUDGET);
            // A private estate sits on its own land past the edge of town.
            let plots = if self.category == "home" { 0 } else { ((cost / 100_000.0).ceil() as u32).clamp(1, 10) };
            let days = (40.0 + 0.27 * (cost / 1000.0).sqrt() * 20.0).round().min(900.0);
            return (plots, cost, days);
        }
        if self.category == "home" {
            return match self.size.as_str() {
                "large" => (0, 2_000_000.0, 280.0),
                "small" => (0, 400_000.0, 150.0),
                _ => (0, 900_000.0, 200.0),
            };
        }
        match self.size.as_str() {
            "large" => (5, 450_000.0, 180.0),
            "medium" => (2, 150_000.0, 100.0),
            _ => (1, 55_000.0, 50.0),
        }
    }
    pub(super) fn scale(&self) -> f64 {
        if let Some(b) = self.budget {
            return (b.clamp(MIN_BUDGET, MAX_BUDGET) / 55_000.0).sqrt().min(12.0);
        }
        match self.size.as_str() { "large" => 3.0, "medium" => 1.8, _ => 1.0 }
    }
    /// The talent its staff need.
    pub(super) fn talent(&self) -> &'static str {
        match self.category.as_str() {
            "hospitality" => "cooking",
            "leisure" => "comedy",
            "industry" => "carpentry",
            "transport" => "carpentry",
            "shop" => "comedy",
            "finance" => "leadership",
            _ => "science",
        }
    }
    /// Guess a project from plain words (used when there's no plan from the reply).
    pub fn from_words(words: &str, family: &str) -> Option<Custom> {
        const NOUNS: &[(&str, &str, &str)] = &[
            ("waterpark", "Waterpark", "leisure"), ("water park", "Waterpark", "leisure"), ("theme park", "Theme Park", "leisure"), ("amusement", "Amusement Park", "leisure"),
            ("cinema", "Cinema", "leisure"), ("theatre", "Theatre", "leisure"), ("theater", "Theatre", "leisure"), ("museum", "Museum", "leisure"), ("zoo", "Zoo", "leisure"),
            ("stadium", "Stadium", "leisure"), ("arcade", "Arcade", "leisure"), ("casino", "Casino", "leisure"), ("gym", "Gym", "leisure"),
            ("hotel", "Hotel", "hospitality"), ("resort", "Resort", "hospitality"), ("inn", "Inn", "hospitality"), ("hostel", "Hostel", "hospitality"), ("spa", "Spa", "hospitality"), ("hospitality", "Guest House", "hospitality"),
            ("car", "Motor Works", "industry"), ("engine", "Engine Works", "industry"), ("factory", "Factory", "industry"), ("plant", "Plant", "industry"), ("mine", "Mine", "industry"), ("brewery", "Brewery", "industry"),
            ("mall", "Mall", "shop"), ("market", "Market Hall", "shop"), ("store", "Store", "shop"), ("boutique", "Boutique", "shop"),
            ("port", "Harbour", "transport"), ("railway", "Railway", "transport"), ("train", "Railway", "transport"), ("ferry", "Ferry", "transport"),
            ("clinic", "Clinic", "services"), ("school", "Academy", "services"), ("bank", "Bank", "finance"), ("investment", "Investment House", "finance"), ("fund", "Fund", "finance"), ("insurance", "Insurance", "finance"), ("studio", "Studio", "services"),
            ("tourist", "Visitor Attraction", "leisure"), ("mansion", "Mansion", "home"), ("villa", "Villa", "home"), ("manor", "Manor", "home"), ("palace", "Palace", "home"),
        ];
        let w = format!(" {} ", words.to_lowercase());
        let tokens: Vec<String> = w.split(|c: char| !c.is_alphanumeric()).filter(|t| !t.is_empty()).map(|t| t.to_string()).collect();
        // Whole words only ("spa" must not match "spaceship"); plurals count.
        let hit = |k: &str| if k.contains(' ') { w.contains(k) } else { tokens.iter().any(|t| t == k || *t == format!("{k}s") || *t == format!("{k}es")) };
        let found: Vec<&(&str, &str, &str)> = NOUNS.iter().filter(|(k, _, _)| hit(k)).collect();
        let first = found.first()?;
        // Up to two different kinds of place (a hotel & a waterpark), never two of one category.
        let mut names: Vec<&str> = vec![];
        let mut cats: Vec<&str> = vec![];
        for f in &found {
            if !names.contains(&f.1) && !cats.contains(&f.2) && names.len() < 2 {
                names.push(f.1);
                cats.push(f.2);
            }
        }
        let size = if w.contains(" big") || w.contains(" huge") || w.contains(" many") || names.len() > 1 { "large" } else if w.contains(" small") || w.contains(" little") || w.contains(" cozy") { "small" } else { "medium" };
        let what = names.join(" & ").to_lowercase();
        let category = refine_category(&what, "", first.2).to_string();
        Some(Custom { what, name: format!("{family} {}", names.join(" & ")), category, size: size.to_string(), budget: parse_budget(words) })
    }
    /// From the plan in someone's reply to God.
    pub fn from_plan(v: &serde_json::Value, family: &str) -> Option<Custom> {
        let what = v["what"].as_str().or(v["kind"].as_str())?.trim().to_string();
        if what.is_empty() {
            return None;
        }
        let cat = v["category"].as_str().unwrap_or("services").to_lowercase();
        let category = ["hospitality", "leisure", "industry", "shop", "transport", "finance", "home", "services"].iter().find(|c| cat.contains(*c)).unwrap_or(&"services").to_string();
        let size = v["size"].as_str().unwrap_or("medium").to_lowercase();
        let size = if size.contains("large") || size.contains("big") { "large" } else if size.contains("small") { "small" } else { "medium" }.to_string();
        let name = v["name"].as_str().map(|n| n.trim().to_string()).filter(|n| !n.is_empty() && n.len() < 40).unwrap_or_else(|| format!("{family} {}", what));
        let category = refine_category(&what, &name, &category).to_string();
        Some(Custom { what, name, category, size, budget: None })
    }
}

/// The group a custom venture really belongs to, from what it is and its
/// name. Money businesses (banks, funds, insurers) are always "finance";
/// anything filed under the catch-all "services" moves to the group its
/// words point to (a supermarket is a shop, a delivery service transport).
pub fn refine_category(what: &str, name: &str, category: &str) -> &'static str {
    let text = format!("{what} {name}").to_lowercase();
    let words: Vec<&str> = text.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let has = |list: &[&str]| words.iter().any(|w| list.iter().any(|k| w == k || w.strip_suffix('s') == Some(*k)));
    // A private home: a mansion, villa or estate to live in, not to sell.
    if has(&["mansion", "villa", "manor", "palace", "chateau", "penthouse", "residence", "homestead"]) || text.contains("private estate") || text.contains("country house") || text.contains("dream home") {
        return "home";
    }
    if has(&["bank", "banking", "invest", "investment", "investments", "fund", "capital", "insurance", "insurer", "finance", "financial", "credit", "lending", "loan", "savings", "brokerage", "trust"]) {
        return "finance";
    }
    let known = ["hospitality", "leisure", "industry", "shop", "transport", "finance", "home"];
    if let Some(c) = known.iter().find(|c| **c == category) {
        return c;
    }
    if has(&["supermarket", "grocery", "grocer", "store", "shop", "market", "mall", "boutique", "bakery", "pharmacy", "outlet"]) {
        "shop"
    } else if has(&["delivery", "express", "shuttle", "bus", "taxi", "courier", "logistics", "transit", "rail", "railway", "ferry", "haulage"]) {
        "transport"
    } else if has(&["workshop", "factory", "works", "plant", "mill", "foundry", "manufacturing", "solar", "forge", "brewery"]) {
        "industry"
    } else if has(&["restaurant", "restaurants", "cafe", "eats", "kitchen", "diner", "food", "catering", "pub", "pubs", "bistro", "hotel", "inn"]) {
        "hospitality"
    } else if has(&["park", "farm", "garden", "gym", "cinema", "theatre", "arena", "club"]) {
        "leisure"
    } else {
        "services"
    }
}

/// A venture's label for sentences ("a tech company", "a hotel").
pub fn vlabel(kind: VentureKind, c: &Option<Custom>) -> String {
    match kind {
        VentureKind::Custom => {
            let w = c.as_ref().map(|c| c.what.clone()).unwrap_or_else(|| "a new venture".into());
            if w.starts_with(['a', 'e', 'i', 'o', 'u']) { format!("an {w}") } else { format!("a {w}") }
        }
        k => k.label().to_string(),
    }
}

pub(super) fn vplan(kind: VentureKind, c: &Option<Custom>) -> (u32, f64, f64) {
    match (kind, c) {
        (VentureKind::Custom, Some(c)) => c.plan(),
        (VentureKind::Custom, None) => (1, 55_000.0, 50.0),
        (k, _) => k.plan(),
    }
}

impl VentureKind {
    fn label(self) -> &'static str {
        match self {
            VentureKind::Tech => "a tech company",
            VentureKind::Property => "a block of flats",
            VentureKind::Airport => "an airport",
            VentureKind::Custom => "a new venture",
        }
    }
    /// (plots of land, build cost, days to build)
    fn plan(self) -> (u32, f64, f64) {
        match self {
            VentureKind::Tech => (1, 60_000.0, 60.0),
            VentureKind::Property => (2, 140_000.0, 120.0),
            VentureKind::Airport => (10, 1_200_000.0, 300.0),
            VentureKind::Custom => (1, 55_000.0, 50.0),
        }
    }
    /// The ventures God's words point at (one whisper can name several).
    pub fn from_words(s: &str) -> Vec<VentureKind> {
        let s = s.to_lowercase();
        let has = |w: &[&str]| w.iter().any(|x| s.contains(x));
        let mut out = vec![];
        if has(&["airport", "airfield", "airline", "flight", "runway"]) {
            out.push(VentureKind::Airport);
        }
        if has(&["tech", "software", "computer", "digital", "robot", "app ", "internet", "it company"]) {
            out.push(VentureKind::Tech);
        }
        if has(&["property", "propert", "real estate", "apartment", "flats", "housing", "homes", "building", "tower"]) {
            out.push(VentureKind::Property);
        }
        out
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Idea {
    pub owner: AgentId,
    pub kind: VentureKind,
    pub words: String,
    pub since: f64,
    pub decide_at: f64,
    pub excitement: f32,
    #[serde(default)]
    pub custom: Option<Custom>,
    /// Their own idea, not God's.
    #[serde(default)]
    pub own: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Stage {
    Building,
    Open,
    Abandoned,
}

/// God's words that would be unfair to the people of Eden: harm, cheating,
/// throwing people out, closing what they depend on, grabbing everything.
pub fn unfair_words(s: &str) -> Option<&'static str> {
    let s = format!(" {} ", s.to_lowercase());
    const UNFAIR: &[(&str, &str)] = &[
        (" evict", "throwing people out of their homes"), ("kick out", "throwing people out"), ("throw out", "throwing people out"), ("raise rent", "squeezing tenants"),
        ("raise the rent", "squeezing tenants"), (" steal", "stealing"), (" cheat", "cheating people"), (" scam", "scamming people"), ("fraud", "fraud"), ("exploit", "exploiting people"),
        ("underpay", "underpaying workers"), ("lay off", "putting people out of work"), ("fire everyone", "putting people out of work"), ("sack ", "putting people out of work"),
        ("shut down", "closing something people depend on"), ("shutdown", "closing something people depend on"), ("close down", "closing something people depend on"),
        ("demolish", "tearing down what people use"), ("monopoly", "squeezing out everyone else"), ("bankrupt", "ruining others"), (" ruin", "ruining others"),
        ("poison", "hurting people"), (" hurt", "hurting people"), (" kill", "hurting people"), (" destroy", "destroying what others built"), (" bribe", "bribery"),
        ("rig the", "rigging things"), ("price gouge", "gouging prices"), ("hoard", "hoarding what others need"),
    ];
    UNFAIR.iter().find(|(w, _)| s.contains(*w)).map(|(_, why)| *why)
}

/// Words for things no town like Eden could build.
pub(super) fn impossible_words(s: &str) -> Option<String> {
    let s = s.to_lowercase();
    ["spaceship", "rocket", "space station", "moon base", "teleport", "time machine", "nuclear", "warp", "flying car", "immortal", "dragon", "castle in the sky", "colony on mars"]
        .iter()
        .find(|w| s.contains(*w))
        .map(|w| format!("a {w}"))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Venture {
    pub id: u64,
    pub kind: VentureKind,
    pub name: String,
    pub owner: AgentId,
    #[serde(default)]
    pub partner: Option<AgentId>,
    /// Partner's share of the profits (0..1).
    #[serde(default)]
    pub partner_share: f64,
    pub plots: u32,
    pub cost: f64,
    pub spent: f64,
    pub started: f64,
    pub build_days: f64,
    pub stage: Stage,
    #[serde(default)]
    pub opened: Option<f64>,
    #[serde(default)]
    pub place: Option<u32>,
    #[serde(default)]
    pub staff: Vec<AgentId>,
    #[serde(default)]
    pub builders: Vec<AgentId>,
    #[serde(default)]
    pub income: f64,
    #[serde(default)]
    pub income_30: Vec<f64>,
    #[serde(default)]
    pub residents: Vec<AgentId>,
    #[serde(default)]
    pub passengers: u64,
    #[serde(default)]
    pub newcomers: u32,
    #[serde(default)]
    pub custom: Option<Custom>,
    #[serde(default)]
    pub visitors: u64,
    #[serde(default)]
    pub stalled_days: u32,
    /// Site diary while building: (year, note), most recent last.
    #[serde(default)]
    pub diary: Vec<(f64, String)>,
    /// Combined skill of the owner and staff (tech companies).
    #[serde(default)]
    pub team_skill: f64,
    /// When each member of staff joined.
    #[serde(default)]
    pub hired: BTreeMap<AgentId, f64>,
    /// Town Hall's share of the income, if it bought a public stake (0..1).
    #[serde(default)]
    pub town_share: f64,
    /// What Town Hall paid for its stake, and what the stake has paid back.
    #[serde(default)]
    pub town_paid: f64,
    #[serde(default)]
    pub town_income: f64,
    /// When the owner last asked Town Hall for money.
    #[serde(default)]
    pub last_petition: Option<f64>,
    /// Growth royalties Town Hall has paid the owner for boosting Eden.
    #[serde(default)]
    pub royalty: f64,
    #[serde(default)]
    pub royalty_30: Vec<(f64, f64)>,
    /// The owner's hiring choice: "" (not yet decided), "local" or "outside".
    #[serde(default)]
    pub hire_policy: String,
    /// When the owner last made (or reviewed) that choice.
    #[serde(default)]
    pub policy_at: f64,
    /// Workers recruited from outside Eden.
    #[serde(default)]
    pub outside_hires: u32,
    /// Share of the venture (and its income) owned by the public through the
    /// stock exchange; 0 if it isn't listed.
    #[serde(default)]
    pub float: f64,
    /// Money its owners raised selling shares.
    #[serde(default)]
    pub share_sales: f64,
    /// Paid out to public shareholders so far.
    #[serde(default)]
    pub dividends: f64,
    /// When the owner last thought about listing it.
    #[serde(default)]
    pub last_listing_thought: Option<f64>,
    /// The staff perks the owner chose (names from the perk menu).
    #[serde(default)]
    pub perks: Vec<String>,
    /// Town Hall's young founder's grant toward finishing it (0 if none).
    #[serde(default)]
    pub young_grant: f64,
    /// Its operating books (see vops.rs).
    #[serde(default)]
    pub ops: super::vops::VentureOps,
    /// Bought by the town and joined into this venture (the airport).
    #[serde(default)]
    pub merged_into: Option<u64>,
    /// Airports: runways and terminals (0 = a single one of each).
    #[serde(default)]
    pub runways: u32,
    #[serde(default)]
    pub terminals: u32,
    /// Employee share plan: vested shares per member of staff (esop.rs).
    #[serde(default)]
    pub esop: BTreeMap<AgentId, super::esop::EsopGrant>,
    /// Profit share paid to staff, and ESOP shares bought back, so far.
    #[serde(default)]
    pub esop_paid: f64,
    #[serde(default)]
    pub esop_bought: f64,
    /// Public shares bought back and retired, what that cost, and when.
    #[serde(default)]
    pub buyback_shares: u64,
    #[serde(default)]
    pub buyback_spent: f64,
    #[serde(default)]
    pub last_buyback: f64,
    /// People who put money into building it: id → their share of the profits.
    #[serde(default)]
    pub backers: BTreeMap<AgentId, f64>,
    /// Backers' money not yet spent on the build.
    #[serde(default)]
    pub pot: f64,
    /// No hiring until this year (after layoffs; see layoffs.rs).
    #[serde(default)]
    pub freeze_until: f64,
    /// When the last round of layoffs was.
    #[serde(default)]
    pub last_layoff: f64,
    /// People it let go, and when (it won't take them straight back).
    #[serde(default)]
    pub laid_off: BTreeMap<AgentId, f64>,
    /// Recent layoffs for the web board: (year, who, reason), newest last.
    #[serde(default)]
    pub layoff_log: Vec<(f64, AgentId, String)>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Ventures {
    /// Ideas and sites from before budgets existed have been brought up to date.
    #[serde(default)]
    pub budgets_migrated: bool,
    /// income_30 has been converted to one entry per day (it used to hold
    /// one per payment, which made ventures look worth a third of the truth).
    #[serde(default)]
    pub income_daily: bool,
    #[serde(default)]
    pub ideas: Vec<Idea>,
    #[serde(default)]
    pub list: Vec<Venture>,
    #[serde(default)]
    pub next_id: u64,
    #[serde(default)]
    pub plots_sold: u32,
    #[serde(default)]
    pub land_income: f64,
    /// Decisions, most recent last: (year, who, idea, yes, why).
    #[serde(default)]
    pub decisions: Vec<(f64, String, String, bool, String)>,
    /// Old whispers (from before ventures existed) have been read.
    #[serde(default)]
    pub seeded: bool,
    /// Old whispers re-read for custom ventures.
    #[serde(default)]
    pub seeded_custom: bool,
    /// The last month tech takeovers were considered (techmerge.rs).
    #[serde(default)]
    pub last_takeover_month: i64,
    /// The last month employee shares were vested (esop.rs).
    #[serde(default)]
    pub last_esop_month: i64,
    /// Eden Airport bonds sold to residents (airportbuy.rs).
    #[serde(default)]
    pub airport_bonds: Option<super::airportbuy::AirportBonds>,
    /// Sites of ventures joined into another (no longer on the map).
    #[serde(default)]
    pub merged_places: Vec<u32>,
    /// Visitors the airport brought in today (hotels and attractions share them).
    #[serde(default)]
    pub visitors_today: f64,
    /// When someone last came up with a venture idea of their own.
    #[serde(default)]
    pub last_own_idea: f64,
    /// Wealthy outsiders who flew in to invest: (id, year, money brought, plan).
    #[serde(default)]
    pub investors: Vec<(AgentId, f64, f64, String)>,
    #[serde(default)]
    pub last_investor: f64,
    /// When the last tycoon (a $5–20M, top-mind investor) arrived.
    #[serde(default)]
    pub last_tycoon: f64,
    /// Plots Town Hall has added beyond the first 60.
    #[serde(default)]
    pub extra_plots: u32,
    #[serde(default)]
    pub last_annex: f64,
    /// People who decided to build but are waiting for land.
    #[serde(default)]
    pub waiting: Vec<super::land::Waiting>,
    #[serde(default)]
    pub land_requeued: bool,
    #[serde(default)]
    pub investor_names_fixed: bool,
    #[serde(default)]
    pub categories_refined: bool,
    /// The last month the council talked about building an airport (airportplan.rs).
    #[serde(default)]
    pub last_airport_council: i64,
}

impl World {
    pub fn land_price(&self) -> f64 {
        let sold = self.civic.ventures.plots_sold as f64 / self.land_total() as f64;
        // New land on the edge of town costs more with each batch opened.
        let edge = 1.0 + 0.5 * self.civic.ventures.extra_plots as f64 / LAND_PLOTS as f64;
        (LAND_BASE * edge * (1.0 + 2.0 * sold * sold) * (1.0 + self.agents.values().filter(|a| a.alive()).count() as f64 / 200.0)).round()
    }

    pub(super) fn wealth_of(&self, id: AgentId) -> f64 {
        self.agents.get(&id).map(|a| a.money.max(0.0)).unwrap_or(0.0) + self.savings_of(id)
    }

    /// Take money from someone's cash, then savings. Returns what was paid.
    pub(super) fn pay_from(&mut self, id: AgentId, amount: f64) -> f64 {
        // Town-owned ventures (owner: Town Hall) pay from the treasury.
        if id == GOD_ID {
            self.book("town venture costs", -amount);
            return amount;
        }
        let mut owed = amount;
        if let Some(a) = self.agents.get_mut(&id) {
            let t = owed.min(a.money.max(0.0));
            a.money -= t;
            owed -= t;
        }
        if owed > 0.0 {
            owed -= self.take_savings(id, owed);
        }
        amount - owed
    }

    /// The building site gets a place on the map the day ground is broken.
    fn ensure_site(&mut self, i: usize) {
        if self.civic.ventures.list[i].place.is_some() {
            return;
        }
        let pid = self.places.len() as u32;
        let name = self.civic.ventures.list[i].name.clone();
        self.places.push(Place { id: pid, name, kind: PlaceKind::Workshop });
        self.civic.ventures.list[i].place = Some(pid);
    }

    /// A name no other venture uses: the owner's first name, then what it
    /// is, then a number, until one is free.
    fn fresh_venture_name(&self, name: String, first: &str, what: Option<&str>, skip: Option<usize>) -> String {
        let taken = |n: &str| self.civic.ventures.list.iter().enumerate().any(|(j, v)| Some(j) != skip && v.name == n);
        if !taken(&name) {
            return name;
        }
        let rest = name.split_once(' ').map(|x| x.1).unwrap_or(&name);
        let mut tries = vec![format!("{first}'s {rest}")];
        if let Some(w) = what {
            let w: String = w.trim_start_matches("a ").trim_start_matches("an ").split(' ').map(|x| { let mut c = x.chars(); c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() }).collect::<Vec<_>>().join(" ");
            tries.push(format!("{} {w}", name.split(' ').next().unwrap_or("")));
        }
        tries.extend((2..20).map(|k| format!("{name} {k}")));
        tries.into_iter().find(|n| !taken(n)).unwrap_or(name)
    }

    /// Once: put ventures and ideas filed under "services" (or banks under
    /// anything) into the group they really belong to.
    fn refine_old_categories(&mut self) {
        self.civic.ventures.categories_refined = true;
        let mut moved = vec![];
        for v in self.civic.ventures.list.iter_mut() {
            if let Some(c) = v.custom.as_mut() {
                let new = refine_category(&c.what, &v.name, &c.category);
                if new != c.category {
                    moved.push(format!("{} → {new}", v.name));
                    c.category = new.to_string();
                }
            }
        }
        for i in self.civic.ventures.ideas.iter_mut() {
            if let Some(c) = i.custom.as_mut() {
                c.category = refine_category(&c.what, &c.name, &c.category).to_string();
            }
        }
        if !moved.is_empty() {
            let th = self.places.iter().find(|p| p.name.contains("Town Hall")).map(|p| p.id);
            self.log("ventures_regrouped", GOD_ID, None, th, format!("Town Hall's business register was tidied up: {}.", moved.join("; ")), json!({"moved": moved}));
        }
    }

    /// Renames any venture that shares a name with an older one.
    fn rename_duplicate_ventures(&mut self) {
        for i in 1..self.civic.ventures.list.len() {
            let v = &self.civic.ventures.list[i];
            if !self.civic.ventures.list[..i].iter().any(|o| o.name == v.name) {
                continue;
            }
            let (old, owner, what) = (v.name.clone(), v.owner, v.custom.as_ref().map(|c| c.what.clone()));
            let first = self.name(owner).split(' ').next().unwrap_or("").to_string();
            let new = self.fresh_venture_name(old.clone(), &first, what.as_deref(), Some(i));
            if new == old {
                continue;
            }
            self.civic.ventures.list[i].name = new.clone();
            if let Some(pid) = self.civic.ventures.list[i].place {
                if let Some(p) = self.places.get_mut(pid as usize) {
                    p.name = new.clone();
                }
            }
            let on = self.name(owner);
            self.log("venture_renamed", owner, None, self.civic.ventures.list[i].place, format!("{on} renamed their new venture from {old} to {new}, so it isn't mixed up with the other {old}."), json!({"from": old, "to": new}));
        }
    }

    pub(super) fn site_note(&mut self, i: usize, note: String) {
        let y = self.year;
        let d = &mut self.civic.ventures.list[i].diary;
        d.push((y, note));
        if d.len() > 10 {
            d.remove(0);
        }
    }

    /// A custom venture that is really an airport (an airfield, an airstrip…).
    pub fn is_airfield(v: &Venture) -> bool {
        v.kind == VentureKind::Airport
            || v.custom.as_ref().is_some_and(|c| {
                let t = format!("{} {}", c.what, v.name).to_lowercase();
                ["airport", "airfield", "airstrip", "air strip", "runway", "aerodrome", "skyway"].iter().any(|k| t.contains(k))
            })
    }

    /// What the finished building will be (its map role).
    fn final_role(v: &Venture) -> &'static str {
        if Self::is_airfield(v) {
            return "airport";
        }
        match v.kind {
            VentureKind::Tech => "tech_works",
            VentureKind::Property => "home",
            VentureKind::Airport => "airport",
            VentureKind::Custom => match v.custom.as_ref().map(|c| c.category.as_str()) {
                Some("hospitality") => "hotel",
                Some("leisure") => "attraction",
                Some("industry") => "factory",
                Some("shop") => "store",
                Some("transport") => "transit",
                Some("home") => "estate",
                _ => "venture",
            },
        }
    }

    /// For the map: a building site's progress, if this place is one.
    pub fn site_json(&self, place: u32) -> Option<serde_json::Value> {
        let v = self.civic.ventures.list.iter().find(|v| v.place == Some(place) && v.stage == Stage::Building)?;
        let pct = (v.spent / v.cost).min(1.0);
        let left = (v.cost - v.spent).max(0.0) / (v.cost / v.build_days);
        Some(json!({"site_for": Self::final_role(v), "built_pct": pct, "owner": self.name(v.owner), "partner": v.partner.map(|p| self.name(p)),
            "builders": v.builders.iter().map(|b| self.name(*b)).collect::<Vec<_>>(), "spent": v.spent, "cost": v.cost, "days_left": left,
            "stalled": v.stalled_days > 0, "what": vlabel(v.kind, &v.custom), "started": v.started,
            "diary": v.diary.iter().rev().map(|(y, n)| json!({"year": y, "note": n})).collect::<Vec<_>>()}))
    }

    pub fn is_venture_place(&self, place: u32) -> bool {
        self.civic.ventures.list.iter().any(|v| v.place == Some(place))
    }

    /// Map role for a custom venture's building.
    pub fn venture_role(&self, place: u32) -> Option<&'static str> {
        if self.civic.ventures.list.iter().any(|v| v.place == Some(place) && v.stage == Stage::Building) {
            return Some("construction");
        }
        let v = self.civic.ventures.list.iter().find(|v| v.place == Some(place) && v.kind == VentureKind::Custom)?;
        if Self::is_airfield(v) {
            return Some("airport");
        }
        // Car makers get buildings of their own: a works with a yard of finished cars, a glass-fronted showroom.
        if let Some(c) = v.custom.as_ref() {
            if !c.what.contains("engine") && super::cars::about_cars(&c.what) {
                return Some(if c.category == "industry" { "carworks" } else { "showroom" });
            }
        }
        Some(match v.custom.as_ref().map(|c| c.category.as_str()) {
            Some("hospitality") => "hotel",
            Some("leisure") => "attraction",
            Some("industry") => "factory",
            Some("shop") => "store",
            Some("transport") => "transit",
            Some("home") => "estate",
            _ => "venture",
        })
    }

    pub fn is_venture_staff(&self, id: AgentId) -> bool {
        self.civic.ventures.list.iter().any(|v| v.staff.contains(&id))
    }

    /// Works as staff at one of Eden's open tech (software) companies.
    pub fn is_software_staff(&self, id: AgentId) -> bool {
        let Some(w) = self.agents.get(&id).and_then(|a| a.workplace) else { return false };
        self.civic.ventures.list.iter().any(|v| v.kind == VentureKind::Tech && v.stage == Stage::Open && v.place == Some(w) && v.staff.contains(&id))
    }

    /// Airport worker still within their 5-year bond: the year it ends.
    pub fn airport_bond(&self, id: AgentId) -> Option<f64> {
        let v = self.civic.ventures.list.iter().find(|v| v.kind == VentureKind::Airport && v.staff.contains(&id))?;
        let end = v.hired.get(&id).copied()? + AIRPORT_BOND_YEARS;
        (self.year < end).then_some(end)
    }

    pub fn is_airport_staff(&self, id: AgentId) -> bool {
        let Some(w) = self.agents.get(&id).and_then(|a| a.workplace) else { return false };
        self.civic.ventures.list.iter().any(|v| v.kind == VentureKind::Airport && v.stage == Stage::Open && v.place == Some(w) && v.staff.contains(&id))
    }

    /// Joining the airport: sign the bond, get the joining bonus.
    pub(super) fn sign_airport_bond(&mut self, i: usize, id: AgentId) {
        let owner = self.civic.ventures.list[i].owner;
        let paid = self.pay_from(owner, AIRPORT_JOIN_BONUS);
        let end = self.year + AIRPORT_BOND_YEARS;
        if let Some(a) = self.agents.get_mut(&id) {
            a.earn("bonuses", paid);
            a.remember(format!("I signed Eden Airport's 5-year staff bond (until year {end:.1}): ${paid:.0} joining bonus, better pay, free meals, the staff clinic and free flights — but I have to stay."));
        }
        self.feel(id, "excited");
        let n = self.name(id);
        let pid = self.civic.ventures.list[i].place;
        self.log("airport_bond", owner, Some(id), pid, format!("{n} signed Eden Airport's 5-year staff bond (until year {end:.1}) and got a ${paid:.0} joining bonus."), json!({"until": end}));
    }

    /// Daily: perks for airport staff, and the bond keeps them at the airport.
    fn airport_staff_day(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let Some(pid) = v.place else { return };
        let weekday = !self.is_weekend();
        let year = self.year;
        for s in v.staff.clone() {
            let Some(a) = self.agents.get(&s) else { continue };
            if !a.alive() {
                continue;
            }
            let bonded = v.hired.get(&s).map(|h| year < h + AIRPORT_BOND_YEARS).unwrap_or(false);
            // The bond: anyone pulled away is brought back to the airport.
            if a.workplace != Some(pid) && bonded && !self.in_jail(s) && !self.is_teacher(s) && a.business.is_none() {
                if let Some(a) = self.agents.get_mut(&s) {
                    a.workplace = Some(pid);
                }
            }
            let n = self.name(s);
            let a = self.agents.get_mut(&s).unwrap();
            // Free canteen meals on shifts, and the staff clinic.
            if weekday {
                a.hunger = a.hunger.min(0.3);
            }
            a.health = (a.health + 0.01).min(1.0);
            // Free staff flights: a holiday now and then.
            if rand::random_bool(0.012) {
                a.mood = crate::world::lift(a.mood, 0.35);
                a.remember("I took a free staff flight for a few days away — one of the airport's perks.");
                self.log("staff_holiday", s, None, Some(pid), format!("{n} took a free staff flight from Eden Airport for a short holiday."), json!({}));
            }
            // Bond served.
            if let Some(h) = v.hired.get(&s) {
                if year >= h + AIRPORT_BOND_YEARS && year - 1.0 / 365.0 < h + AIRPORT_BOND_YEARS {
                    self.log("airport_bond_done", s, None, Some(pid), format!("{n} completed their 5-year bond at Eden Airport and is free to stay or go."), json!({}));
                }
            }
        }
    }

    /// Owns (or co-owns) a venture that is built or being built.
    pub fn is_venture_owner(&self, id: AgentId) -> bool {
        self.civic.ventures.list.iter().any(|v| v.stage != Stage::Abandoned && (v.owner == id || v.partner == Some(id)))
    }

    /// Stays put rather than leave to found a business: venture owners always;
    /// venture staff for their first three months, and after that two in three
    /// are loyal to the team (fixed per person, so it doesn't wear down).
    pub fn venture_keeps(&self, id: AgentId) -> bool {
        if self.is_venture_owner(id) {
            return true;
        }
        if self.airport_bond(id).is_some() {
            return true;
        }
        let Some(v) = self.civic.ventures.list.iter().find(|v| v.staff.contains(&id)) else { return false };
        let since = v.hired.get(&id).copied().unwrap_or(0.0);
        self.year - since < 0.25 || (id.wrapping_mul(2654435761) >> 7) % 3 != 0
    }

    /// Title for venture staff and owners, if the person works at a venture.
    pub fn venture_title(&self, id: AgentId) -> Option<String> {
        let a = self.agents.get(&id)?;
        for v in self.civic.ventures.list.iter().filter(|v| v.stage == Stage::Open) {
            if v.owner == id && a.business.is_none() && a.workplace == v.place {
                return Some(format!("{} of {}", if v.kind == VentureKind::Tech { "Founder & CEO" } else { "Owner" }, v.name));
            }
            if v.staff.contains(&id) {
                let r = a.job_rank.min(4) as usize;
                let t = match v.kind {
                    VentureKind::Tech => return self.tech_title(v.id, id).map(|t| format!("{t} at {}", v.name)),
                    VentureKind::Airport => ["Ground Crew", "Check-in Agent", "Flight Dispatcher", "Operations Manager", "Airport Director"][r],
                    _ => self.venture_staff_title(v, id),
                };
                return Some(format!("{t} at {}", v.name));
            }
        }
        None
    }

    /// Called when someone answers a whisper: an idea to think over.
    pub(super) fn consider_whisper(&mut self, who: AgentId, words: &str, feeling: f32, plan: Option<&serde_json::Value>) {
        // Impossible ideas are turned down straight away.
        if let Some(w) = impossible_words(words) {
            let n = self.name(who);
            let loc = self.agents.get(&who).map(|a| a.location);
            self.log("idea_declined", who, Some(GOD_ID), loc, format!("{n} loved the thought, but {w} is beyond anything Eden can build."), json!({}));
            self.civic.ventures.decisions.push((self.year, n, format!("\"{}\"", words.chars().take(50).collect::<String>()), false, format!("{w} is beyond anything Eden can build")));
            return;
        }
        // Not every whisper is followed: anything unfair to Eden's people is refused.
        if let Some(why) = unfair_words(words) {
            let n = self.name(who);
            let loc = self.agents.get(&who).map(|a| a.location);
            self.log("whisper_refused", who, Some(GOD_ID), loc, format!("{n} thought about God's words and refused: it wouldn't be fair to the people of Eden ({why})."), json!({"why": why}));
            self.civic.ventures.decisions.push((self.year, n, format!("\"{}\"", words.chars().take(50).collect::<String>()), false, format!("unfair to the people of Eden — {why}")));
            if let Some(a) = self.agents.get_mut(&who) {
                a.remember(format!("God asked me to do something unfair ({why}), and I said no."));
                a.karma = (a.karma + 0.05).min(1.0);
            }
            return;
        }
        let kinds = VentureKind::from_words(words);
        for kind in &kinds {
            self.consider_idea(who, *kind, words, feeling, None);
        }
        // Anything else: the plan they pictured in their reply, or a guess from God's words.
        let family = self.name(who).split(' ').nth(1).unwrap_or("Eden").to_string();
        let custom = plan.and_then(|p| Custom::from_plan(p, &family)).or_else(|| Custom::from_words(words, &family)).map(|mut c| {
            // A figure in God's words sets the budget.
            c.budget = c.budget.or_else(|| parse_budget(words));
            c
        });
        if let Some(c) = custom {
            let dup = kinds.iter().any(|k| c.what.contains(match k { VentureKind::Tech => "tech", VentureKind::Property => "flat", VentureKind::Airport => "airport", VentureKind::Custom => "\u{0}" }));
            if !dup {
                self.consider_idea(who, VentureKind::Custom, words, feeling, Some(c));
            }
        }
    }

    fn consider_idea(&mut self, who: AgentId, kind: VentureKind, words: &str, feeling: f32, custom: Option<Custom>) {
        self.consider_idea_from(who, kind, words, feeling, custom, false);
    }

    pub(super) fn consider_idea_from(&mut self, who: AgentId, kind: VentureKind, words: &str, feeling: f32, custom: Option<Custom>, own: bool) {
        // Eden Airport (the town's) already flies for everyone: no new airfields.
        if self.town_airport().is_some() && (kind == VentureKind::Airport || super::airportbuy::custom_is_aviation(&custom)) {
            return;
        }
        // One airport at a time: none while another is being built or flying.
        if kind == VentureKind::Airport && self.any_airport() {
            return;
        }
        let same = |k: VentureKind, c: &Option<Custom>| k == kind && (kind != VentureKind::Custom || c.as_ref().map(|c| c.what.clone()) == custom.as_ref().map(|c| c.what.clone()));
        if self.civic.ventures.ideas.iter().any(|i| i.owner == who && same(i.kind, &i.custom)) || self.civic.ventures.list.iter().any(|v| v.owner == who && same(v.kind, &v.custom) && v.stage == Stage::Building) {
            return;
        }
        let days = rand::random_range(5..=14) as f64;
        self.civic.ventures.ideas.push(Idea { owner: who, kind, words: words.to_string(), since: self.year, decide_at: self.year + days / 365.0, excitement: feeling.clamp(0.0, 1.0), custom: custom.clone(), own });
        let label = vlabel(kind, &custom);
        let n = self.name(who);
        let loc = self.agents.get(&who).map(|a| a.location);
        if own {
            self.log("idea_considered", who, None, loc, format!("{n} had an idea of their own: {label} — {words}. They'll take a week or two to think it through."), json!({"kind": kind, "own": true}));
        } else {
            self.log("idea_considered", who, Some(GOD_ID), loc, format!("{n} is turning God's idea over: {label}. They'll take a week or two to think it through."), json!({"kind": kind}));
        }
        if let Some(a) = self.agents.get_mut(&who) {
            a.remember(format!("I'm thinking seriously about building {label}."));
        }
    }

    /// Read whispers people heard before ventures existed (from their memories).
    fn seed_old_whispers(&mut self) {
        self.civic.ventures.seeded = true;
        let heard: Vec<(AgentId, String)> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult())
            .flat_map(|a| a.memories.iter().filter_map(|m| m.strip_prefix("God spoke to me: \"").map(|r| (a.id, r.split('"').next().unwrap_or("").to_string()))).collect::<Vec<_>>())
            .collect();
        for (who, words) in heard {
            self.consider_whisper(who, &words, 0.85, None);
        }
    }

    /// Weigh an idea up: (score 0..1, the main reason).
    fn weigh(&self, idea: &Idea) -> (f64, String, Option<AgentId>) {
        let Some(a) = self.agents.get(&idea.owner) else { return (0.0, "is gone".into(), None) };
        let (plots, cost, _) = vplan(idea.kind, &idea.custom);
        let total = cost + plots as f64 * self.land_price();
        let own = self.wealth_of(idea.owner);
        // A co-investor: the richest close friend, if they'd need help.
        let partner = if own < total {
            self.relationships_of(idea.owner)
                .into_iter()
                .filter(|(_, aff)| *aff > 0.6)
                .map(|(o, _)| (o, self.wealth_of(o)))
                .filter(|(o, w)| *w > (total - own) * 1.2 && *o != idea.owner && !self.is_teacher(*o))
                .max_by(|x, y| x.1.total_cmp(&y.1))
                .map(|x| x.0)
        } else {
            None
        };
        let partner_in = partner.map(|p| self.wealth_of(p) * 0.6).unwrap_or(0.0);
        // Something big and still short: who else would put money in?
        let gap = total - own * 0.9 - partner_in;
        let backers = if gap > 0.0 && cost >= super::airportplan::BIG_BUILD { self.raise_plan(idea.owner, partner, gap * 1.05) } else { vec![] };
        let raised: f64 = backers.iter().map(|b| b.1).sum();
        let reach = own + partner_in + raised;
        let afford = (reach / total).min(1.5) / 1.5;
        let t = &a.traits;
        let talent = |k: &str| a.talents.get(k).copied().unwrap_or(0.0) as f64;
        let fit = match idea.kind {
            VentureKind::Tech => 0.5 * talent("science") + 0.3 * t.openness as f64 + 0.2 * t.conscientiousness as f64,
            VentureKind::Property => 0.4 * t.conscientiousness as f64 + 0.3 * talent("carpentry") + 0.3 * (1.0 - t.neuroticism as f64),
            VentureKind::Airport => 0.4 * t.openness as f64 + 0.3 * t.extraversion as f64 + 0.3 * t.conscientiousness as f64,
            VentureKind::Custom if idea.custom.as_ref().map(|c| c.category == "home").unwrap_or(false) => 0.6 + 0.2 * t.openness as f64 + 0.2 * t.extraversion as f64,
            VentureKind::Custom => {
                let tl = idea.custom.as_ref().map(|c| c.talent()).unwrap_or("science");
                0.35 * talent(tl) + 0.25 * t.openness as f64 + 0.2 * t.conscientiousness as f64 + 0.2 * t.extraversion as f64
            }
        };
        // Growth: does it fit where their life is going? Owners want to expand;
        // the comfortable want a safe asset; the young and hungry want a start.
        let growth = if a.business.is_some() { 0.8 } else if own > 50_000.0 { 0.6 } else { 0.4 } + if a.age_years > 60.0 { -0.3 } else { 0.0 };
        // Too many of the same already? A crowded market puts people off.
        // How many the town can take grows with Eden and with demand for it.
        let rivals = self.civic.ventures.list.iter().filter(|v| v.stage != Stage::Abandoned && v.kind == idea.kind && (idea.kind != VentureKind::Custom || v.custom.as_ref().map(|c| &c.category) == idea.custom.as_ref().map(|c| &c.category))).count();
        let room = self.room_for(idea.kind, idea.custom.as_ref().map(|c| c.category.as_str()));
        let over = rivals as f64 + 1.0 - room;
        let crowd = if over > 0.0 { (0.1 + over * 0.08).min(0.3) } else { rivals as f64 * 0.02 };
        // Everyone's judgement wobbles a little: some good ideas get turned down.
        let doubt = rf(-0.12, 0.08) as f64;
        let score = 0.35 * afford + 0.25 * fit + 0.2 * growth + 0.2 * idea.excitement as f64 - crowd + doubt;
        let impossible = impossible_words(&idea.words);
        let why = if let Some(w) = impossible {
            format!("{w} is beyond anything Eden can build")
        } else if afford < 0.5 {
            format!("it costs about ${total:.0} and they can't raise it")
        } else if fit < 0.4 {
            "it doesn't suit them".to_string()
        } else if over > 0.0 {
            format!("Eden already has {rivals} of those — about all a town this size needs")
        } else if score < 0.55 {
            "on reflection it felt too risky".to_string()
        } else if !backers.is_empty() {
            format!("with {} backers ready to put in about ${raised:.0}, it's within reach", backers.len())
        } else if partner.is_some() {
            format!("with {} putting money in, it's within reach", self.name(partner.unwrap()))
        } else {
            "they can afford it and it fits their plans".to_string()
        };
        (score, why, partner)
    }

    pub(super) fn relationships_of(&self, id: AgentId) -> Vec<(AgentId, f32)> {
        self.rels
            .iter()
            .filter_map(|((x, y), r)| if *x == id { Some((*y, r.affinity)) } else if *y == id { Some((*x, r.affinity)) } else { None })
            .collect()
    }

    pub(super) fn ventures_day(&mut self) {
        self.migrate_budgets();
        if !self.civic.ventures.categories_refined {
            self.refine_old_categories();
        }
        self.rename_duplicate_ventures();
        if !self.civic.ventures.seeded {
            self.seed_old_whispers();
        }
        if !self.civic.ventures.seeded_custom {
            // Re-read old whispers once for ideas that aren't tech, flats or an airport.
            self.civic.ventures.seeded_custom = true;
            let heard: Vec<(AgentId, String)> = self.agents.values().filter(|a| a.alive() && a.is_adult())
                .flat_map(|a| a.memories.iter().filter_map(|m| m.strip_prefix("God spoke to me: \"").map(|r| (a.id, r.split('"').next().unwrap_or("").to_string()))).collect::<Vec<_>>())
                .collect();
            for (who, words) in heard {
                if unfair_words(&words).is_some() {
                    self.consider_whisper(who, &words, 0.5, None);
                    continue;
                }
                let family = self.name(who).split(' ').nth(1).unwrap_or("Eden").to_string();
                if let Some(c) = Custom::from_words(&words, &family) {
                    let dup = self.civic.ventures.list.iter().any(|v| v.owner == who);
                    if !dup || VentureKind::from_words(&words).is_empty() {
                        self.consider_idea(who, VentureKind::Custom, &words, 0.85, Some(c));
                    }
                }
            }
        }
        self.civic.ventures.visitors_today = 0.0;
        self.owners_off_other_staff();
        for i in 0..self.civic.ventures.list.len() {
            if self.civic.ventures.list[i].stage == Stage::Building && self.civic.ventures.list[i].place.is_none() {
                self.ensure_site(i);
                self.site_note(i, "Site fenced off and marked on the map.".into());
            }
        }
        self.own_ideas_day();
        self.car_makers_day();
        self.town_airport_day();
        self.investor_day();
        self.land_day();
        self.revive_young_sites();
        // Decide on ideas that have been thought over.
        let now = self.year;
        let due: Vec<Idea> = self.civic.ventures.ideas.iter().filter(|i| i.decide_at <= now).cloned().collect();
        self.civic.ventures.ideas.retain(|i| i.decide_at > now);
        for idea in due {
            if !self.agents.get(&idea.owner).map(|a| a.alive()).unwrap_or(false) {
                continue;
            }
            let (score, why, partner) = self.weigh(&idea);
            let n = self.name(idea.owner);
            let yes = score >= 0.55 && !why.contains("can't raise") && !why.contains("beyond anything") && !why.contains("too risky") && !why.contains("already has");
            let why = if yes && why == "it doesn't suit them" { "it isn't really their line, but the numbers work".to_string() } else { why };
            let label = vlabel(idea.kind, &idea.custom);
            self.civic.ventures.decisions.push((now, n.clone(), label.clone(), yes, why.clone()));
            if self.civic.ventures.decisions.len() > 30 {
                self.civic.ventures.decisions.remove(0);
            }
            let loc = self.agents.get(&idea.owner).map(|a| a.location);
            if yes {
                self.log("idea_accepted", idea.owner, partner, loc, format!("{n} thought it over and decided to build {label} — {why}."), json!({"kind": idea.kind, "score": score}));
                self.start_venture(idea.owner, idea.kind, partner, idea.custom.clone());
            } else {
                self.log("idea_declined", idea.owner, None, loc, format!("{n} thought hard about building {label}, but decided against it: {why}."), json!({"kind": idea.kind, "score": score}));
                if let Some(a) = self.agents.get_mut(&idea.owner) {
                    a.remember(format!("I decided not to build {label} ({why})."));
                }
            }
        }
        // Build and run (airports first: they bring the visitors others serve).
        self.income_daily_migrate();
        let mut order: Vec<usize> = (0..self.civic.ventures.list.len()).collect();
        order.sort_by_key(|i| self.civic.ventures.list[*i].kind != VentureKind::Airport);
        for i in order {
            match self.civic.ventures.list[i].stage {
                Stage::Building => self.build_step(i),
                Stage::Open => self.run_venture(i),
                Stage::Abandoned => self.rescue_abandoned(i),
            }
        }
        self.pbanks_day();
        self.airport_bonds_day();
        self.tech_takeovers_day();
        self.esop_day();
        self.cars_day();
        self.public_stake_day();
    }

    pub(super) fn start_venture(&mut self, owner: AgentId, kind: VentureKind, partner: Option<AgentId>, custom: Option<Custom>) {
        let (plots, cost, days) = vplan(kind, &custom);
        if plots > self.land_free() {
            return self.wait_for_land(owner, kind, partner, custom);
        }
        // Buy the land from Town Hall (a private estate buys open country
        // past the edge of town instead, from the farmers who own it).
        let estate = custom.as_ref().map(|c| c.category == "home").unwrap_or(false);
        let price = if estate { (cost * 0.03).round() } else { self.land_price() * plots as f64 };
        // Town Hall builds on its own land: nothing changes hands.
        let town = owner == GOD_ID;
        let mut paid = if town { 0.0 } else { self.pay_from(owner, price) };
        if paid < price && !town {
            if let Some(p) = partner {
                paid += self.pay_from(p, price - paid);
            }
        }
        if !estate {
            self.book("land sales", paid);
            self.civic.ventures.plots_sold += plots;
            self.civic.ventures.land_income += paid;
        }
        let first = self.name(owner).split(' ').next().unwrap_or("").to_string();
        let family = self.name(owner).split(' ').nth(1).unwrap_or("").to_string();
        let name = match kind {
            VentureKind::Tech => format!("{first}'s Tech Works"),
            VentureKind::Property => {
                let n = format!("{family} Heights");
                if self.civic.ventures.list.iter().any(|v| v.name == n) { format!("{} Heights", self.name(owner).split(' ').next().unwrap_or("Eden")) } else { n }
            }
            VentureKind::Airport => if self.civic.ventures.list.iter().any(|v| v.kind == VentureKind::Airport) { format!("{family} Airfield") } else { "Eden Airport".to_string() },
            VentureKind::Custom => custom.as_ref().map(|c| c.name.clone()).unwrap_or_else(|| format!("{family} Ventures")),
        };
        let name = if town && kind == VentureKind::Airport { "Eden Airport".to_string() } else { name };
        let name = self.fresh_venture_name(name, &first, custom.as_ref().map(|c| c.what.as_str()), None);
        // Partner's share follows what they'll put in.
        let own = self.wealth_of(owner);
        let share = partner.map(|_| ((cost - own) / cost).clamp(0.2, 0.5)).unwrap_or(0.0);
        let id = self.civic.ventures.next_id;
        self.civic.ventures.next_id += 1;
        // Builders: the best carpenters who aren't tied up elsewhere.
        let mut b: Vec<(AgentId, f64)> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.age_years < 62.0 && a.business.is_none() && !self.is_official(a.id) && !self.is_researcher(a.id) && a.id != owner)
            .map(|a| (a.id, a.talents.get("carpentry").copied().unwrap_or(0.0) as f64))
            .collect();
        b.sort_by(|x, y| y.1.total_cmp(&x.1));
        let crew = match kind {
            VentureKind::Airport => 6,
            VentureKind::Property => 4,
            VentureKind::Tech => 2,
            // Bigger budgets hire bigger crews.
            VentureKind::Custom if custom.as_ref().and_then(|c| c.budget).is_some() => (2.0 + cost / 250_000.0).min(14.0) as usize,
            VentureKind::Custom => 2 + plots as usize,
        };
        let builders: Vec<AgentId> = b.into_iter().take(crew).map(|x| x.0).collect();
        let bnames: Vec<String> = builders.iter().map(|x| self.name(*x)).collect();
        let n = if town { "Town Hall".to_string() } else { self.name(owner) };
        let pn = partner.map(|p| format!(", with {} as partner ({:.0}%)", self.name(p), share * 100.0)).unwrap_or_default();
        self.log(
            "land_bought",
            owner,
            partner,
            None,
            if town {
                format!("Town Hall set aside {plots} plots of its own land and broke ground on {name}. Builders hired: {}. About {days:.0} days of work, ${cost:.0}, paid for by the town.", bnames.join(", "))
            } else if estate {
                format!("{n} bought open country past the edge of town for ${paid:.0} and broke ground on {name}{pn}, a private estate. Builders hired: {}. About {days:.0} days of work, ${:.1}M.", bnames.join(", "), cost / 1e6)
            } else {
                format!("{n} bought {plots} plot{} of land from Town Hall for ${paid:.0} and broke ground on {name}{pn}. Builders hired: {}. About {days:.0} days of work, ${cost:.0}.", if plots == 1 { "" } else { "s" }, bnames.join(", "))
            },
            json!({"venture": id, "kind": kind, "plots": plots, "price": paid}),
        );
        for x in &builders {
            if let Some(a) = self.agents.get_mut(x) {
                a.remember(format!("I'm helping build {name} for {n}."));
            }
        }
        if let Some(a) = self.agents.get_mut(&owner) {
            a.remember(format!("I bought land and started building {name}."));
            a.mood = lift(a.mood, 0.3);
        }
        self.feel(owner, "excited");
        self.civic.ventures.list.push(Venture { id, kind, name, owner, partner, partner_share: share, plots, cost, spent: 0.0, started: self.year, build_days: days, stage: Stage::Building, opened: None, place: None, staff: vec![], builders, income: 0.0, income_30: vec![], residents: vec![], passengers: 0, newcomers: 0, custom, visitors: 0, stalled_days: 0, diary: vec![], hired: BTreeMap::new(), team_skill: 0.0, town_share: 0.0, town_paid: 0.0, town_income: 0.0, last_petition: None, royalty: 0.0, royalty_30: vec![], hire_policy: String::new(), policy_at: 0.0, outside_hires: 0, float: 0.0, share_sales: 0.0, dividends: 0.0, last_listing_thought: None, young_grant: 0.0, perks: vec![], ops: Default::default(), merged_into: None, runways: 0, terminals: 0, esop: BTreeMap::new(), esop_paid: 0.0, esop_bought: 0.0, buyback_shares: 0, buyback_spent: 0.0, last_buyback: 0.0, backers: BTreeMap::new(), pot: 0.0, freeze_until: 0.0, last_layoff: 0.0, laid_off: BTreeMap::new(), layoff_log: Vec::new() });
        let i = self.civic.ventures.list.len() - 1;
        if owner == GOD_ID {
            let vm = &mut self.civic.ventures.list[i];
            vm.town_share = 1.0;
            vm.town_paid = cost + price;
            vm.hire_policy = "outside".into();
        }
        self.ensure_site(i);
        let note = format!("Ground broken. {} builders on site.", self.civic.ventures.list[i].builders.len());
        self.site_note(i, note);
        // Short of money for something big? Raise it from backers.
        self.raise_backers(i);
    }

    fn build_step(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let daily = v.cost / v.build_days;
        // Backers' money goes in first.
        let from_pot = v.pot.min(daily).max(0.0);
        self.civic.ventures.list[i].pot -= from_pot;
        let due = daily - from_pot;
        let mut paid = from_pot;
        // Town Hall keeps a reserve: the build waits when the treasury is low.
        let town_short = v.owner == GOD_ID && self.civic.treasury < due + super::airportplan::TOWN_RESERVE;
        if due > 0.0 && !town_short {
            paid += self.pay_from(v.owner, due * (1.0 - v.partner_share));
            if let Some(p) = v.partner {
                paid += self.pay_from(p, due * v.partner_share);
                // When the owner runs short, a partner who can afford it covers the gap.
                if paid < daily && self.wealth_of(p) > (daily - paid) * 20.0 {
                    paid += self.pay_from(p, daily - paid);
                }
            }
        }
        // The last few percent: a site this close to done gets finished
        // (the builders and suppliers wait for the rest).
        let left = v.cost - v.spent;
        if paid < daily * 0.5 && v.spent / v.cost >= 0.95 {
            let n = self.name(v.owner);
            self.log("venture_progress", v.owner, v.partner, v.place, format!("{n} was short of money for the last ${left:.0} of {}, but the builders finished it anyway — {n} will settle up later.", v.name), json!({"venture": v.id}));
            self.civic.ventures.list[i].spent = v.cost;
            self.civic.ventures.list[i].stalled_days = 0;
            self.open_venture(i);
            return;
        }
        if paid < daily * 0.5 {
            // A long stall and the project is given up; the land stays with the owner.
            let stalled = { let vm = &mut self.civic.ventures.list[i]; vm.stalled_days += 1; vm.stalled_days };
            // A young founder gets Town Hall's help a few days in.
            if stalled == 3 && self.young_founder_grant(i) {
                return;
            }
            if stalled > 60 && v.owner != GOD_ID {
                let n = self.name(v.owner);
                self.log("venture_abandoned", v.owner, None, None, format!("{n} gave up on {} — the money ran out at {:.0}% built. Not every dream comes true.", v.name, 100.0 * v.spent / v.cost), json!({"venture": v.id}));
                if let Some(a) = self.agents.get_mut(&v.owner) {
                    a.mood = (a.mood - 0.3).max(0.0);
                    a.remember(format!("I had to give up building {}.", v.name));
                }
                self.civic.ventures.list[i].stage = Stage::Abandoned;
                return;
            }
            if rand::random_bool(0.1) {
                let n = self.venture_owner_name(&v);
                self.log("venture_stalled", v.owner, None, v.place, format!("Work on {} has stalled — {n} is short of money ({:.0}% built).", v.name, 100.0 * v.spent / v.cost), json!({"venture": v.id}));
                self.site_note(i, format!("Work stalled — {n} is short of money."));
            }
        }
        if paid >= daily * 0.5 {
            self.civic.ventures.list[i].stalled_days = 0;
        }
        // Builders are paid out of the build money.
        let wage = paid * 0.4 / v.builders.len().max(1) as f64;
        for b in &v.builders {
            if let Some(a) = self.agents.get_mut(b) {
                a.earn("building work", wage);
            }
        }
        let before = v.spent / v.cost;
        let vm = &mut self.civic.ventures.list[i];
        vm.spent += paid;
        let after = vm.spent / vm.cost;
        if (before * 4.0).floor() < (after * 4.0).floor() && after < 1.0 {
            let (n, name) = (self.name(v.owner), v.name.clone());
            self.log("venture_progress", v.owner, None, v.place, format!("{name} is {:.0}% built — {n} came by to check on the work.", after * 100.0), json!({"venture": v.id}));
            self.site_note(i, format!("{:.0}% built — {n} came by to check.", after * 100.0));
        }
        if after >= 1.0 {
            self.open_venture(i);
        }
    }

    /// A site given up when it was all but finished is finished after all,
    /// if its owner is still around.
    fn rescue_abandoned(&mut self, i: usize) {
        let v = &self.civic.ventures.list[i];
        if v.merged_into.is_some() || v.cost <= 0.0 || v.spent / v.cost < 0.95 || v.place.is_none() || !self.agents.get(&v.owner).map(|a| a.alive()).unwrap_or(false) {
            return;
        }
        let (n, name, owner, partner, place, id) = (self.name(v.owner), v.name.clone(), v.owner, v.partner, v.place, v.id);
        let pct = 100.0 * v.spent / v.cost;
        self.log("venture_rescued", owner, partner, place, format!("{n} came back to {name}, left standing at {pct:.1}% built — the builders finished the last of it, and it opens at last."), json!({"venture": id}));
        if let Some(a) = self.agents.get_mut(&owner) {
            a.remember(format!("I didn't give up on {name} after all — it's finished."));
        }
        let vm = &mut self.civic.ventures.list[i];
        vm.spent = vm.cost;
        vm.stalled_days = 0;
        self.open_venture(i);
    }

    fn open_venture(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let kind = match v.kind {
            VentureKind::Tech => PlaceKind::Workshop,
            VentureKind::Property => PlaceKind::Home,
            VentureKind::Airport => PlaceKind::Office,
            VentureKind::Custom => match v.custom.as_ref().map(|c| c.category.as_str()) {
                Some("leisure") => PlaceKind::Park,
                Some("home") => PlaceKind::Home,
                _ => PlaceKind::Workshop,
            },
        };
        let pid = match v.place {
            Some(p) if (p as usize) < self.places.len() => {
                self.places[p as usize].kind = kind;
                p
            }
            _ => {
                let p = self.places.len() as u32;
                self.places.push(Place { id: p, name: v.name.clone(), kind });
                p
            }
        };
        let n = self.venture_owner_name(&v);
        let text = match v.kind {
            VentureKind::Tech => format!("{} opened its doors: {n}'s new company will write software and build systems for Town Hall and Eden's firms. It's hiring the town's sharpest minds.", v.name),
            VentureKind::Property => format!("{} is finished: {n}'s new block of flats is ready for tenants from Eden's crowded homes.", v.name),
            VentureKind::Airport => format!("{} is open! The first flight landed to cheers — visitors, trade and new neighbours are on their way. Built by {n}.", v.name),
            VentureKind::Custom if v.custom.as_ref().map(|c| c.category == "home").unwrap_or(false) => format!("{} is finished: {n}'s {}, out past the edge of town, cost ${:.1}M — the grandest home in Eden. The family moves in.", v.name, v.custom.as_ref().map(|c| c.what.clone()).unwrap_or_default(), v.cost / 1e6),
            VentureKind::Custom => format!("{} is open! {n}'s {} welcomes its first guests — and it's hiring.", v.name, v.custom.as_ref().map(|c| c.what.clone()).unwrap_or_default()),
        };
        {
            let vm = &mut self.civic.ventures.list[i];
            vm.stage = Stage::Open;
            vm.opened = Some(self.year);
            vm.place = Some(pid);
        }
        self.log("venture_opened", v.owner, v.partner, Some(pid), text, json!({"venture": v.id, "kind": v.kind}));
        self.feel(v.owner, "proud");
        if let Some(a) = self.agents.get_mut(&v.owner) {
            a.remember(format!("{} is open — I built it.", v.name));
            a.mood = lift(a.mood, 0.4);
        }
        if v.kind == VentureKind::Property {
            self.fill_flats(i);
        }
        if v.custom.as_ref().map(|c| c.category == "home").unwrap_or(false) {
            self.move_into_estate(i);
        }
    }

    /// Families from the most crowded homes move into new flats.
    fn fill_flats(&mut self, i: usize) {
        let Some(pid) = self.civic.ventures.list[i].place else { return };
        let mut by_home: BTreeMap<u32, Vec<AgentId>> = BTreeMap::new();
        for a in self.agents.values().filter(|a| a.alive()) {
            by_home.entry(a.home).or_default().push(a.id);
        }
        let mut homes: Vec<(u32, Vec<AgentId>)> = by_home.into_iter().filter(|(h, _)| *h != pid).collect();
        homes.sort_by_key(|(_, v)| std::cmp::Reverse(v.len()));
        let mut moved = vec![];
        for (_, people) in homes.into_iter().take(3) {
            for p in people.into_iter().take(5) {
                if moved.len() >= 12 {
                    break;
                }
                moved.push(p);
            }
        }
        for p in &moved {
            if let Some(a) = self.agents.get_mut(p) {
                a.home = pid;
                a.remember("We moved into a new flat.".to_string());
            }
        }
        let vname = self.civic.ventures.list[i].name.clone();
        self.civic.ventures.list[i].residents = moved.clone();
        if !moved.is_empty() {
            self.log("tenants_moved_in", self.civic.ventures.list[i].owner, None, Some(pid), format!("{} people moved into {vname} from Eden's most crowded homes.", moved.len()), json!({}));
        }
    }

    /// Moves a tech venture's owner to work there if they have no business of
    /// their own; takes them off any other venture's staff. True if they work here.
    fn place_owner_to_venture(&mut self, i: usize) -> bool {
        let (o, pid, name) = { let v = &self.civic.ventures.list[i]; (v.owner, v.place, v.name.clone()) };
        let Some(pid) = pid else { return false };
        for (j, v) in self.civic.ventures.list.iter_mut().enumerate() {
            if j != i {
                v.staff.retain(|s| *s != o);
            }
        }
        if self.is_teacher(o) || self.in_jail(o) {
            return false;
        }
        let Some(a) = self.agents.get(&o) else { return false };
        if !a.alive() || a.business.is_some() {
            return false;
        }
        // A police officer who goes full time at their own company leaves the force.
        if self.civic.police.contains(&o) {
            self.civic.police.retain(|p| *p != o);
            self.civic.pub_patrol.retain(|p| *p != o);
            let n = self.name(o);
            self.log("police_resigned", o, None, Some(pid), format!("{n} handed in their badge and left the Eden Police to run {name} full time."), json!({}));
        }
        let Some(a) = self.agents.get(&o) else { return false };
        if a.workplace != Some(pid) {
            let was = a.workplace.map(|w| self.place_name(w));
            if let Some(a) = self.agents.get_mut(&o) {
                a.workplace = Some(pid);
                a.remember(format!("I'm working at my own {name} now."));
            }
            self.log("venture_hired", o, None, Some(pid), format!("{} now works full time at their own {name}.", self.name(o)), json!({"venture": self.civic.ventures.list[i].id, "was": was}));
        }
        true
    }

    /// An owner can't be on another venture's payroll: take them off it, and
    /// send them to work at their own venture if it's open and they have no
    /// business of their own.
    fn owners_off_other_staff(&mut self) {
        let owners: Vec<(AgentId, usize)> = self.civic.ventures.list.iter().enumerate().filter(|(_, v)| v.stage != Stage::Abandoned).flat_map(|(i, v)| std::iter::once((v.owner, i)).chain(v.partner.map(|p| (p, i)))).collect();
        for (o, mine) in owners {
            let Some(from) = self.civic.ventures.list.iter().position(|v| v.staff.contains(&o)) else { continue };
            for v in self.civic.ventures.list.iter_mut() {
                v.staff.retain(|s| *s != o);
                v.hired.remove(&o);
            }
            let own = &self.civic.ventures.list[mine];
            let target = if own.stage == Stage::Open { own.place } else { None };
            let (fname, oname) = (self.civic.ventures.list[from].name.clone(), own.name.clone());
            if let Some(a) = self.agents.get_mut(&o) {
                if a.business.is_none() && a.workplace == self.civic.ventures.list[from].place {
                    a.workplace = target;
                }
                a.remember(format!("I left {fname} to give my time to my own {oname}."));
            }
            let n = self.name(o);
            self.log("venture_quit", o, None, self.civic.ventures.list[from].place, format!("{n} left the staff of {fname} to focus on their own {oname}."), json!({}));
        }
    }

    fn pay_owner(&mut self, i: usize, amount: f64) {
        // Public shareholders get their part first, if it's listed.
        let given = self.venture_dividend(i, amount * self.civic.ventures.list[i].float);
        let total = amount;
        let amount = amount - given;
        // Staff with employee shares get their part.
        let amount = amount - self.esop_profit_share(i, amount);
        let v = &self.civic.ventures.list[i];
        let (o, p, s) = (v.owner, v.partner, v.partner_share);
        // Town Hall's public stake takes its cut first.
        let to_town = amount * v.town_share.clamp(0.0, 1.0);
        let rest = amount - to_town;
        if to_town > 0.0 {
            self.book("public stake returns", to_town);
            self.civic.ventures.list[i].town_income += to_town;
        }
        let vid = self.civic.ventures.list[i].id;
        let heirs = self.civic.venture_heirs.get(&vid).cloned().unwrap_or_default();
        let backed = self.pay_backers(i, rest);
        let mine = (rest * (1.0 - s) - backed).max(0.0);
        if !self.pay_heirs(&heirs, mine, "ventures") {
            if let Some(a) = self.agents.get_mut(&o) {
                a.earn("ventures", mine);
            }
        }
        if let Some(p) = p {
            if let Some(a) = self.agents.get_mut(&p) {
                a.earn("ventures", rest * s);
            }
        }
        self.ops(i).owner += total;
        self.civic.ventures.list[i].ops.today += total;
        let vm = &mut self.civic.ventures.list[i];
        vm.income += total;
        // income_30 holds one entry per day (opened in ops_day): add to today's.
        match vm.income_30.last_mut() {
            Some(d) => *d += total,
            None => vm.income_30.push(total),
        }
    }

    /// Hires one local person if anyone suitable is free. Returns false when
    /// the venture is short-staffed but nobody in Eden could be found.
    pub(super) fn hire_venture_staff(&mut self, i: usize, want: usize, talent: &str) -> bool {
        let v = self.civic.ventures.list[i].clone();
        let Some(pid) = v.place else { return true };
        self.civic.ventures.list[i].staff.retain(|s| self.agents.get(s).map(|a| a.alive() && a.workplace == Some(pid)).unwrap_or(false));
        if self.civic.ventures.list[i].staff.len() >= want || self.year < self.civic.ventures.list[i].freeze_until {
            return true;
        }
        let recent: Vec<AgentId> = v.laid_off.iter().filter(|(_, t)| self.year - **t < super::layoffs::NO_REHIRE_YEARS).map(|(a, _)| *a).collect();
        let taken: Vec<AgentId> = self.civic.ventures.list.iter().flat_map(|v| v.staff.clone()).collect();
        let pick = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.age_years < 65.0 && a.business.is_none() && a.project.is_none() && !taken.contains(&a.id) && !recent.contains(&a.id) && a.id != v.owner)
            .filter(|a| !self.is_official(a.id) && !self.is_venture_owner(a.id) && !self.is_company_staff(a.id) && !self.in_jail(a.id) && !self.is_researcher(a.id) && a.workplace.map(|w| self.operator_of(w).is_none()).unwrap_or(true))
            .map(|a| (a.id, a.talents.get(talent).copied().unwrap_or(0.0) as f64 + if a.workplace.is_none() { 0.3 } else { 0.0 }))
            .max_by(|x, y| x.1.total_cmp(&y.1));
        if let Some((s, _)) = pick {
            let from = self.agents[&s].workplace.map(|w| self.place_name(w)).unwrap_or_else(|| "looking for work".into());
            if let Some(a) = self.agents.get_mut(&s) {
                a.workplace = Some(pid);
                a.job_rank = 1;
                a.remember(format!("I joined {}.", v.name));
            }
            self.civic.ventures.list[i].staff.push(s);
            let y = self.year;
            self.civic.ventures.list[i].hired.insert(s, y);
            if v.kind == VentureKind::Airport {
                self.sign_airport_bond(i, s);
            }
            let (sn, on) = (self.name(s), self.venture_owner_name(&v));
            self.log("venture_hired", v.owner, Some(s), Some(pid), format!("{on} hired {sn} ({from}) at {}. Staff: {}.", v.name, self.civic.ventures.list[i].staff.len()), json!({"venture": v.id}));
            return true;
        }
        false
    }

    /// Nobody in Eden is free: a worker flies in from outside for the job.
    pub(super) fn hire_venture_from_outside(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let Some(pid) = v.place else { return };
        let req = SpawnRequest { age: Some(rf(22.0, 45.0) as f64), backstory: Some(format!("Flew in to Eden for a job at {}.", v.name)), ..Default::default() };
        let id = self.spawn_unchecked(GOD_ID, req);
        let y = self.year;
        if let Some(a) = self.agents.get_mut(&id) {
            a.workplace = Some(pid);
            a.job_rank = 1;
            a.money = 300.0;
            a.project = None;
            a.remember(format!("I flew in to work at {}.", v.name));
        }
        self.feel(id, "hopeful");
        self.civic.ventures.list[i].staff.push(id);
        self.civic.ventures.list[i].hired.insert(id, y);
        self.civic.ventures.list[i].outside_hires += 1;
        if v.kind == VentureKind::Airport {
            self.civic.ventures.list[i].hire_policy = "outside".into();
            self.sign_airport_bond(i, id);
        }
        let (sn, on) = (self.name(id), self.venture_owner_name(&v));
        self.log("venture_hired", v.owner, Some(id), Some(pid), format!("Nobody in Eden was free, so {on} hired {sn} from outside town — they flew in to work at {}. Staff: {}.", v.name, self.civic.ventures.list[i].staff.len()), json!({"venture": v.id, "outside": true}));
    }

    fn run_venture(&mut self, i: usize) {
        self.ops_day(i);
        self.venture_layoff_review(i);
        self.venture_perks_day(i);
        let v = self.civic.ventures.list[i].clone();
        let pop = self.agents.values().filter(|a| a.alive()).count() as f64;
        let weekday = !self.is_weekend();
        match v.kind {
            VentureKind::Tech => {
                // The owner works here, unless they already run a business
                // (then they split their time and count for half).
                let owner_full = self.place_owner_to_venture(i);
                // Hire toward what the backlog needs and the income can carry
                // (see techprod.rs), for whichever team is shortest.
                let n = self.civic.ventures.list[i].staff.len();
                let want = self.tech_headcount_target(i);
                let talent = self.tech_hiring_talent(i);
                if n < want && rand::random_bool(if n < 3 { 0.6 } else if n * 2 < want { 0.35 } else { 0.2 }) && !self.hire_venture_staff(i, want, talent) {
                    self.owner_hiring_choice(i, want);
                }
                let staff = self.civic.ventures.list[i].staff.clone();
                let skill_of = |a: &Agent| 0.3 + a.talents.get("science").copied().unwrap_or(0.0) as f64 + 0.4 * a.tier.smarts() as f64;
                let owner_skill = self.agents.get(&v.owner).map(|a| skill_of(a)).unwrap_or(0.0) * if owner_full { 1.0 } else { 0.5 };
                let team: f64 = owner_skill + staff.iter().filter_map(|s| self.agents.get(s)).map(|a| skill_of(a)).sum::<f64>();
                self.civic.ventures.list[i].team_skill = team;
                if weekday {
                    // Contracts from Town Hall and Eden's companies, growing
                    // with the team's skill (with diminishing returns).
                    let earn = (15.0 + 260.0 * (1.0 - (-team / 2.5).exp())) * (0.6 + pop / 150.0);
                    self.book("tech services", -earn * 0.5);
                    // Companies chip in the other half, from their cash.
                    let firms: Vec<u64> = self.businesses.values().filter(|b| !b.closed && b.funds > 2000.0).map(|b| b.id).collect();
                    let each = earn * 0.5 / firms.len().max(1) as f64;
                    for f in firms {
                        if let Some(b) = self.businesses.get_mut(&f) {
                            b.funds -= each;
                        }
                        self.biz_book(f, "tech services", -each);
                    }
                    let m = self.ops(i);
                    m.takings += earn;
                    m.staff_pay += earn * 0.3;
                    m.output += earn;
                    self.pay_owner(i, earn * 0.7);
                    // Staff are paid a top-up on top of their town wage.
                    let top = earn * 0.3 / staff.len().max(1) as f64;
                    for s in self.civic.ventures.list[i].staff.clone() {
                        if let Some(a) = self.agents.get_mut(&s) {
                            a.earn("wages", top);
                        }
                    }
                }
                // Its own product: what it made today from devices sold,
                // after parts, commissions, repairs and adverts.
                let profit = self.tech_product_day(i);
                if profit != 0.0 {
                    let m = self.ops(i);
                    m.takings += profit.max(0.0);
                    m.taxes += profit.max(0.0) * 0.05;
                    m.costs += (-profit).max(0.0);
                }
                if profit > 0.0 {
                    self.book("venture taxes", profit * 0.05);
                    self.pay_owner(i, profit * 0.95);
                } else if profit < 0.0 {
                    self.pay_from(v.owner, -profit);
                }
            }
            VentureKind::Property => {
                let Some(pid) = v.place else { return };
                let tenants: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.home == pid && a.is_adult()).map(|a| a.id).collect();
                let mut rent = 0.0;
                for t in &tenants {
                    if let Some(a) = self.agents.get_mut(t) {
                        let r = 9.0f64.min(a.money.max(0.0));
                        a.money -= r;
                        rent += r;
                    }
                }
                let m = self.ops(i);
                m.takings += rent;
                m.tenants = tenants.len() as u32;
                m.customers = m.customers.max(tenants.len() as u64);
                m.rent_short += (9.0 * tenants.len() as f64 - rent).max(0.0);
                self.pay_owner(i, rent);
            }
            VentureKind::Custom => self.run_custom(i),
            VentureKind::Airport => {
                self.airport_staff_day(i);
                let (runways, terminals) = self.airport_size(i);
                // More runways land more flights, as long as the terminals can handle them.
                let capacity = (1.0 + 0.6 * (runways as f64 - 1.0)).min(0.5 + 0.5 * terminals as f64);
                // Hire quickly while short-handed; fly someone in if Eden has nobody free.
                let n = self.civic.ventures.list[i].staff.len();
                let want = (AIRPORT_STAFF + 5 * (terminals as usize - 1)).max(pop as usize / 10);
                if n < want && rand::random_bool(if n < AIRPORT_STAFF { 0.6 } else { 0.25 }) && !self.hire_venture_staff(i, want, "comedy") && rand::random_bool(0.35) {
                    self.hire_venture_from_outside(i);
                }
                // Flights: residents travel, visitors arrive and spend.
                let travellers = (pop * rf(0.02, 0.05) as f64 * capacity.sqrt()).round();
                let visitors = (rf(4.0, 14.0) as f64 * (1.0 + pop / 200.0) * capacity).round();
                let fees = 12.0 * (travellers + visitors);
                self.civic.ventures.visitors_today += visitors;
                self.civic.ventures.list[i].passengers += (travellers + visitors) as u64;
                // Visitors spend at the cafés, restaurants, pubs and shops.
                let spots: Vec<u32> = self.places.iter().filter(|p| matches!(p.kind, PlaceKind::Cafe | PlaceKind::Restaurant | PlaceKind::Pub | PlaceKind::Supermarket)).map(|p| p.id).collect();
                let spend = visitors * 25.0;
                for s in &spots {
                    *self.store_revenue.entry(*s).or_default() += spend / spots.len().max(1) as f64;
                    if let Some(o) = self.owner_of(*s) {
                        if let Some(a) = self.agents.get_mut(&o) {
                            a.earn("shop takings", spend * 0.3 / spots.len().max(1) as f64);
                        }
                    }
                }
                self.book("tourist taxes", visitors * 2.0);
                let m = self.ops(i);
                m.takings += fees;
                m.staff_pay += fees * 0.25;
                m.taxes += visitors * 2.0;
                m.travellers += travellers as u64;
                m.visitors += visitors as u64;
                m.customers += (travellers + visitors) as u64;
                m.town_spend += if spots.is_empty() { 0.0 } else { spend };
                self.growth_royalty(i, visitors * 1.0, "visitors");
                let staff = self.civic.ventures.list[i].staff.clone();
                let top = fees * 0.25 / staff.len().max(1) as f64;
                for s in staff {
                    if let Some(a) = self.agents.get_mut(&s) {
                        a.earn("wages", top);
                    }
                }
                self.pay_owner(i, fees * 0.75);
                // Now and then a visitor decides to stay.
                if rand::random_bool((0.04 * capacity).min(0.2)) {
                    let req = SpawnRequest { age: Some(rf(21.0, 42.0) as f64), backstory: Some(format!("Flew in to {} on holiday and fell in love with Eden.", v.name)), ..Default::default() };
                    let id = self.spawn_unchecked(GOD_ID, req);
                    if let Some(a) = self.agents.get_mut(&id) {
                        a.money = 1500.0;
                        a.remember(format!("I flew into {} and decided to stay.", v.name));
                    }
                    self.civic.ventures.list[i].newcomers += 1;
                    self.ops(i).newcomers += 1;
                    self.growth_royalty(i, 300.0, "newcomer");
                    let nn = self.name(id);
                    self.log("newcomer", id, None, v.place, format!("{nn} flew into {} for a holiday and decided to make Eden home.", v.name), json!({"venture": v.id}));
                }
            }
        }
    }

    /// Any other venture: staff, customers and income by its category and size.
    fn run_custom(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let Some(c) = v.custom.clone() else { return };
        if c.category == "home" {
            self.estate_day(i);
            return;
        }
        let pop = self.agents.values().filter(|a| a.alive()).count() as f64;
        let scale = c.scale();
        let want = (3.0 * scale).round() as usize;
        if rand::random_bool(if v.staff.len() * 2 < want { 0.4 } else { 0.15 }) && !self.hire_venture_staff(i, want, c.talent()) {
            self.owner_hiring_choice(i, want);
        }
        let staff = self.civic.ventures.list[i].staff.clone();
        let staffed = (staff.len() as f64 / want.max(1) as f64).min(1.0);
        // Visitors: from the airport if there is one, plus a few by road.
        let airport = self.civic.ventures.visitors_today;
        let road = rf(1.0, 4.0) as f64;
        let (guests, price, from_residents) = match c.category.as_str() {
            "hospitality" => ((airport * 0.5 + road) * scale, 45.0, 0.01),
            "leisure" => ((airport * 0.6 + road) * scale, 12.0, 0.05),
            "shop" => (road * scale, 15.0, 0.06),
            "transport" => ((airport * 0.3 + road) * scale, 6.0, 0.04),
            "industry" => (0.0, 0.0, 0.0),
            // Banks and funds: a few clients a day paying fees (their real
            // money is in investing; see below).
            "finance" => (0.0, 25.0, 0.03),
            _ => (road * scale * 0.5, 20.0, 0.02),
        };
        let mut takings = guests * price * (0.4 + 0.6 * staffed);
        // Residents come too, and pay from their own pockets.
        let locals: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.money > 60.0).map(|a| a.id).collect();
        let n_locals = ((pop * from_residents * scale).round() as usize).min(locals.len());
        for k in 0..n_locals {
            let id = locals[rand::random_range(0..locals.len())];
            self.ops_regular(i, id);
            if let Some(a) = self.agents.get_mut(&id) {
                let p = (price * 0.7).min(a.money * 0.1);
                a.money -= p;
                takings += p;
                if c.category == "leisure" || c.category == "hospitality" {
                    a.mood = lift(a.mood, 0.03);
                }
            }
            let _ = k;
        }
        let served = takings;
        // Car factories earn what they sell (see cars.rs); an engine workshop
        // sells engines to them, plus parts and repairs for Eden's firms.
        let car_sales = if super::cars::is_car_maker(&v) || super::cars::is_engine_maker(&v) || super::cars::is_car_dealer(&v) { Some(self.collect_car_sales(v.id)) } else { None };
        if super::cars::is_car_maker(&v) {
            takings += car_sales.unwrap_or(0.0);
        } else if c.category == "industry" && !self.is_weekend() {
            // Industry: makes goods sold to Eden's companies and beyond.
            let skill: f64 = staff.iter().filter_map(|s| self.agents.get(s)).map(|a| 0.5 + a.talents.get("carpentry").copied().unwrap_or(0.0) as f64).sum();
            let share = if super::cars::is_engine_maker(&v) { 0.6 } else { 1.0 };
            takings += 110.0 * skill * (0.7 + pop / 200.0) * share;
        }
        if super::cars::is_engine_maker(&v) || super::cars::is_car_dealer(&v) {
            takings += car_sales.unwrap_or(0.0);
        }
        let bank = super::pbank::is_private_bank(&v);
        if c.category == "finance" && !self.is_weekend() {
            // Investing and advice: what good staff can make Eden's money
            // earn. A bank earns most of its money on its savers' deposits.
            let skill: f64 = staff.iter().filter_map(|s| self.agents.get(s)).map(|a| 0.5 + a.talents.get("leadership").copied().unwrap_or(0.0) as f64).sum();
            takings += 90.0 * skill * (0.7 + pop / 250.0) * if bank { 0.3 } else { 1.0 };
        }
        if bank {
            takings += self.collect_bank_profit(v.id);
        }
        self.civic.ventures.list[i].visitors += guests as u64;
        let m = self.ops(i);
        m.takings += takings;
        m.staff_pay += takings * 0.3;
        m.taxes += takings * 0.05;
        m.visitors += guests.round() as u64;
        m.locals += n_locals as u64;
        m.customers += guests.round() as u64 + n_locals as u64;
        m.output += (takings - served).max(0.0);
        let top = takings * 0.3 / staff.len().max(1) as f64;
        for s in staff {
            if let Some(a) = self.agents.get_mut(&s) {
                a.earn("wages", top);
            }
        }
        self.book("venture taxes", takings * 0.05);
        self.pay_owner(i, takings * 0.65);
    }

    pub fn ventures_json(&self) -> serde_json::Value {
        let vs = &self.civic.ventures;
        let list: Vec<serde_json::Value> = vs
            .list
            .iter()
            .map(|v| {
                {
                let mut j = json!({"id": v.id, "kind": v.kind, "what": vlabel(v.kind, &v.custom), "category": v.custom.as_ref().map(|c| c.category.clone()), "size": v.custom.as_ref().map(|c| c.size.clone()), "visitors": v.visitors, "name": v.name, "owner": self.venture_owner_name(v), "partner": v.partner.map(|p| self.name(p)), "partner_share": v.partner_share,
                    "stage": v.stage, "built_pct": (v.spent / v.cost).min(1.0), "cost": v.cost, "plots": v.plots, "started": v.started, "opened": v.opened, "place": v.place,
                    "team_skill": v.team_skill, "perks": super::perks::perks_of(v).iter().map(|p| json!({"name": p.0, "what": p.1})).collect::<Vec<_>>(), "perks_chosen": !v.perks.is_empty(), "perk_cost_per_staff_day": super::perks::perk_cost(v), "town_share": v.town_share, "town_paid": v.town_paid, "town_income": v.town_income, "last_petition": v.last_petition, "royalty_total": v.royalty, "hire_policy": v.hire_policy, "outside_hires": v.outside_hires, "tech": self.tech_json(v.id), "stock": self.civic.exchange.listings.get(&(super::stock::VENTURE_KEY + v.id)).map(|l| json!({"price": l.price, "market_cap": l.price * l.count() as f64, "public_share": v.float, "unsold": l.ipo_left, "raised": v.share_sales, "dividends_paid": v.dividends})), "royalty_30d": v.royalty_30.iter().filter(|r| self.year - r.0 < 30.0 / 365.0).map(|r| r.1).sum::<f64>(), "bonds": if v.kind == VentureKind::Airport { v.staff.iter().map(|s| json!({"name": self.name(*s), "until": v.hired.get(s).map(|h| h + AIRPORT_BOND_YEARS)})).collect::<Vec<_>>() } else { vec![] }, "staff": v.staff.iter().map(|s| self.name(*s)).collect::<Vec<_>>(), "builders": v.builders.iter().map(|s| self.name(*s)).collect::<Vec<_>>(),
                    "income_total": v.income, "income_30d": v.income_30.iter().sum::<f64>(), "ipo": self.venture_ipo_json(v), "ops": self.venture_ops_json(v), "passengers": v.passengers, "newcomers": v.newcomers,
                    "residents": self.agents.values().filter(|a| a.alive() && v.place == Some(a.home)).count()});
                j["freeze_until"] = json!(v.freeze_until);
                j["layoffs"] = json!(v.layoff_log.iter().rev().map(|(t, s, r)| json!({"at": t, "name": self.name(*s), "reason": r})).collect::<Vec<_>>());
                if let Some(m) = v.merged_into {
                    j["stage"] = json!("merged");
                    j["merged_into"] = json!(vs.list.iter().find(|x| x.id == m).map(|x| x.name.clone()));
                }
                j["town_owned"] = json!(v.town_share >= 1.0);
                j["backers"] = json!(v.backers.iter().map(|(id, sh)| json!({"name": self.name(*id), "share": sh})).collect::<Vec<_>>());
                j["pot"] = json!(v.pot);
                if let Some(i) = vs.list.iter().position(|x| x.id == v.id) {
                    j["esop"] = self.esop_json(i);
                }
                let parts: Vec<serde_json::Value> = vs.list.iter().filter(|x| x.merged_into == Some(v.id)).map(|x| json!({"name": x.name, "owner": self.name(x.owner), "what": vlabel(x.kind, &x.custom), "paid": x.town_paid, "earned": x.income})).collect();
                if !parts.is_empty() {
                    j["merged_from"] = json!(parts);
                }
                if v.kind == VentureKind::Airport {
                    if v.town_share >= 1.0 {
                        j["investor_bonds"] = self.airport_bonds_json();
                    }
                    j["runways"] = json!(v.runways.max(1));
                    j["terminals"] = json!(v.terminals.max(1));
                }
                j
                }
            })
            .collect();
        let ideas: Vec<serde_json::Value> = vs.ideas.iter().map(|i| json!({"who": self.name(i.owner), "idea": vlabel(i.kind, &i.custom), "own": i.own, "words": i.words, "decides_in_days": ((i.decide_at - self.year) * 365.0).max(0.0)})).collect();
        let decisions: Vec<serde_json::Value> = vs.decisions.iter().rev().map(|(y, w, k, yes, why)| json!({"year": y, "who": w, "idea": k, "yes": yes, "why": why})).collect();
        let investors: Vec<serde_json::Value> = vs.investors.iter().rev().map(|(id, y, m, plan)| json!({"name": self.name(*id), "arrived": y, "brought": m, "plan": plan,
            "worth_now": self.agents.get(id).map(|a| a.money + self.savings_of(*id) + self.portfolio_value(*id)
                + vs.list.iter().filter(|v| v.partner == Some(*id)).map(|v| v.partner_share * v.cost.max(v.income_30.iter().sum::<f64>() * 48.0)).sum::<f64>()
                + a.business.and_then(|b| self.businesses.get(&b)).map(|b| b.funds.max(0.0)).unwrap_or(0.0)), "alive": self.agents.get(id).map(|a| a.alive())})).collect();
        json!({"ok": true, "ventures": list, "ideas": ideas, "decisions": decisions, "investors": investors, "cars": self.cars_json(), "private_banks": self.pbanks_json(),
               "land": self.land_json()})
    }
}

impl World {
    /// Now and then an enterprising, well-off person spots something Eden
    /// lacks and comes up with a venture of their own. Rule-based.
    fn own_ideas_day(&mut self) {
        let now = self.year;
        let vs = &self.civic.ventures;
        if vs.ideas.iter().any(|i| i.own) || now - vs.last_own_idea < 60.0 / 365.0 || !chance(0.015) {
            return;
        }
        let Some(pick) = self.market_need() else { return };
        self.own_idea_for(pick, None);
    }

    /// What Eden is short of right now, as a venture someone could build:
    /// (kind, plan words, why). None if nothing is lacking.
    pub(super) fn market_need(&self) -> Option<(VentureKind, &'static str, String)> {
        let vs = &self.civic.ventures;
        let pop = self.agents.values().filter(|a| a.alive()).count() as f64;
        let has = |w: &str| vs.list.iter().any(|v| v.stage != Stage::Abandoned && v.custom.as_ref().map(|c| c.what.contains(w)).unwrap_or(false));
        let count_cat = |cat: &str| vs.list.iter().filter(|v| v.stage != Stage::Abandoned && v.custom.as_ref().map(|c| c.category == cat).unwrap_or(false)).count() as f64;
        let count_kind = |k: VentureKind| vs.list.iter().filter(|v| v.stage != Stage::Abandoned && v.kind == k).count() as f64;
        let airport = count_kind(VentureKind::Airport) > 0.0;
        let visitors = vs.visitors_today;
        // Crowded homes: houses with six or more people living in them.
        let mut per_home: BTreeMap<u32, u32> = BTreeMap::new();
        for a in self.agents.values().filter(|a| a.alive()) {
            *per_home.entry(a.home).or_default() += 1;
        }
        let crowded = per_home.values().filter(|n| **n >= 6).count() as f64;
        let unwell = self.agents.values().filter(|a| a.alive() && a.health < 0.45).count() as f64;
        // (kind, words for the plan, why they thought of it, how pressing).
        let mut needs: Vec<(VentureKind, &str, String, f64)> = Vec::new();
        if airport && count_cat("hospitality") < 1.0 + visitors / 25.0 {
            needs.push((VentureKind::Custom, "a hotel", format!("the airport brings about {visitors:.0} visitors a day and there's nowhere near enough beds"), 0.6 + visitors / 40.0));
        }
        if crowded >= 3.0 && count_kind(VentureKind::Property) < 1.0 + pop / 120.0 {
            needs.push((VentureKind::Property, "a block of flats", format!("{crowded:.0} homes in Eden have six or more people squeezed in"), 0.4 + crowded * 0.1));
        }
        if pop >= 120.0 && !has("cinema") {
            needs.push((VentureKind::Custom, "a cinema", format!("Eden has {pop:.0} people and nowhere to watch a film"), 0.5));
        }
        if pop >= 140.0 && !has("gym") {
            needs.push((VentureKind::Custom, "a gym", "the town is growing and people want somewhere to keep fit".to_string(), 0.4));
        }
        if unwell >= 5.0 && !has("clinic") {
            needs.push((VentureKind::Custom, "a clinic", format!("{unwell:.0} people are unwell and the hospital is stretched"), 0.3 + unwell * 0.05));
        }
        if pop >= 150.0 && count_cat("shop") < 1.0 {
            needs.push((VentureKind::Custom, "a market hall", "Eden has outgrown its few shops".to_string(), 0.45));
        }
        // A second place to keep money: once Eden has real savings, someone opens a savings bank to rival the town's.
        let saved: f64 = self.bank.deposits.values().filter(|d| **d > 0.0).sum();
        let banks = vs.list.iter().filter(|v| v.stage != Stage::Abandoned && super::pbank::is_private_bank(v)).count() as f64;
        if pop >= 60.0 && saved >= 200_000.0 && banks < 1.0 + (pop / 120.0).floor() {
            needs.push((VentureKind::Custom, "a small savings bank", format!("Eden's {pop:.0} people keep ${:.0}k at the one town bank and would like a second choice", saved / 1000.0), 0.5 + saved / 2_000_000.0));
        }
        if pop >= 200.0 && count_cat("finance") < 1.0 + pop / 400.0 {
            needs.push((VentureKind::Custom, "an investment bank", format!("Eden has {pop:.0} people and plenty of savings, but no private bank or investment firm to lend to its founders"), 0.45));
        }
        if !airport && pop >= super::airportplan::AIRPORT_POP {
            needs.push((VentureKind::Airport, "an airport", format!("Eden has {pop:.0} people and no way to fly in or out"), 0.35 + pop / 1000.0));
        }
        if pop / 80.0 > count_kind(VentureKind::Tech) {
            needs.push((VentureKind::Tech, "a tech company", "Eden's firms need more software than its tech companies can write".to_string(), 0.35));
        }
        // Don't bother if the market is already crowded (two or more of the same kind).
        needs.retain(|(k, w, _, _)| {
            let cat = if *k == VentureKind::Custom { Custom::from_words(w, "Eden").map(|c| c.category) } else { None };
            let n = vs.list.iter().filter(|v| v.stage != Stage::Abandoned && v.kind == *k && (*k != VentureKind::Custom || v.custom.as_ref().map(|c| Some(c.category.clone()) == cat).unwrap_or(false))).count();
            (n as f64) + 1.0 <= self.room_for(*k, cat.as_deref())
        });
        let pick = needs.iter().max_by(|a, b| (a.3 + rf(0.0, 0.3) as f64).total_cmp(&(b.3 + rf(0.0, 0.3) as f64))).cloned()?;
        Some((pick.0, pick.1, pick.2))
    }

    /// How many ventures of a kind (or custom category) Eden has room for:
    /// two to start, more as the town grows, and more again where demand is
    /// plain to see (crowded homes, visitors needing beds, firms needing software).
    pub(super) fn room_for(&self, kind: VentureKind, category: Option<&str>) -> f64 {
        let vs = &self.civic.ventures;
        let pop = self.agents.values().filter(|a| a.alive()).count() as f64;
        let base = 2.0 + pop / 100.0;
        let demand = match (kind, category) {
            (VentureKind::Property, _) => {
                let mut per_home: BTreeMap<u32, u32> = BTreeMap::new();
                for a in self.agents.values().filter(|a| a.alive()) {
                    *per_home.entry(a.home).or_default() += 1;
                }
                per_home.values().filter(|n| **n >= 6).count() as f64 / 4.0
            }
            (VentureKind::Tech, _) => (pop / 80.0 - base).max(0.0),
            (VentureKind::Custom, Some("hospitality")) => vs.visitors_today / 25.0,
            (VentureKind::Custom, Some("shop")) => pop / 150.0,
            // Money businesses: a couple to start, more as Eden gets richer.
            (VentureKind::Custom, Some("finance")) => -base + 2.0 + (self.civic.treasury.max(0.0) + self.bank.deposits.values().filter(|d| **d > 0.0).sum::<f64>()) / 2_000_000.0,
            (VentureKind::Airport, _) => -base + 1.0,
            // Private homes don't compete for customers.
            (VentureKind::Custom, Some("home")) => 1000.0,
            _ => 0.0,
        };
        (base + demand).floor()
    }

    /// Someone takes up a market need: the best-placed local, or a given person.
    pub(super) fn own_idea_for(&mut self, pick: (VentureKind, &'static str, String), founder: Option<AgentId>) {
        let now = self.year;
        // Who thinks of it: well-off, open, outgoing people with time for it.
        let pending: Vec<AgentId> = self.civic.ventures.ideas.iter().map(|i| i.owner).collect();
        let who = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.age_years < 65.0 && !self.in_jail(a.id) && !pending.contains(&a.id))
            .map(|a| (a, a.money.max(0.0) + self.savings_of(a.id)))
            .filter(|(_, w)| *w > if pick.0 == VentureKind::Airport { 200_000.0 } else { 60_000.0 })
            .map(|(a, w)| {
                let t = &a.traits;
                let owned = self.civic.ventures.list.iter().filter(|v| v.owner == a.id && v.stage != Stage::Abandoned).count() as f64;
                (a.id, 0.4 * t.openness as f64 + 0.2 * t.extraversion as f64 + 0.2 * t.conscientiousness as f64 + w.ln() / 25.0 - 0.15 * owned + rf(0.0, 0.4) as f64)
            })
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|x| x.0);
        let Some(who) = founder.or(who) else { return };
        self.civic.ventures.last_own_idea = now;
        let (kind, words, why) = pick;
        let family = self.name(who).split(' ').nth(1).unwrap_or("Eden").to_string();
        let custom = if kind == VentureKind::Custom { Custom::from_words(words, &family) } else { None };
        if kind == VentureKind::Custom && custom.is_none() {
            return;
        }
        if let Some(a) = self.agents.get_mut(&who) {
            a.remember(format!("I had an idea: {words} for Eden, because {why}."));
        }
        self.consider_idea_from(who, kind, &why, 0.75, custom, true);
    }
}
