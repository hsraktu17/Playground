//! Farms: the open country north of town, along both banks of the Danube.
//!
//! * Once Eden is big enough, now and then a well-off resident buys farmland
//!   and starts a farm: wheat, barley, maize, sunflowers, potatoes, paprika,
//!   an orchard, a vineyard, lavender, or a dairy herd. They pay for the land,
//!   the seed and the machines, and hire farm hands through the Farmers' Co-op.
//! * The year turns the fields: ploughed and sown in spring, growing through
//!   the summer, harvested when the crop is ripe (summer or autumn), fallow in
//!   winter. Rain helps, a dry summer hurts, and short-handed farms bring in
//!   less. The dairy milks all year round.
//! * The harvest goes into the barn and is sold day by day: first to Eden's
//!   shops (local produce makes food a little cheaper), the surplus abroad
//!   through the Port of Eden on days the ships are in, or by rail to other
//!   towns at a lower price before the port opens. Stored crops slowly spoil.
//! * The owner takes the takings and pays the hands; the town gets its
//!   customs on whatever goes out by sea.
//!
//! All rule-based.

use super::*;
use serde_json::json;

/// Anyone with this much can buy a smallholding, from the town's first days.
const SMALLHOLDER_WEALTH: f64 = 1_000.0;
const FIRST_HOMESTEAD: f64 = 300.0;
const FOUND_EVERY_DAYS: f64 = 10.0;
const MAX_FARMS: usize = 16;
pub const CO_OP: &str = "Eden Farmers' Co-op";
/// About what a shop or workshop pays its staff, so hands don't leave the fields for the first counter job.
const HAND_PAY: f64 = 15.0;

/// (crop, kind, unit, yield per acre per harvest, home price per unit, harvest season)
const CROPS: &[(&str, &str, &str, f64, f64, &str)] = &[
    ("wheat", "grain", "tonnes", 3.2, 190.0, "summer"),
    ("barley", "grain", "tonnes", 3.0, 170.0, "summer"),
    ("maize", "grain", "tonnes", 6.5, 160.0, "autumn"),
    ("sunflowers", "oilseed", "tonnes", 2.2, 420.0, "autumn"),
    ("potatoes", "vegetables", "tonnes", 18.0, 140.0, "autumn"),
    ("paprika", "vegetables", "tonnes", 7.0, 900.0, "autumn"),
    ("apples", "fruit", "tonnes", 9.0, 520.0, "autumn"),
    ("grapes", "fruit", "tonnes", 4.0, 950.0, "autumn"),
    ("lavender", "flowers", "bundles", 400.0, 3.5, "summer"),
    ("milk", "dairy", "litres", 9.0, 0.55, "all year"),
];
const FARM_WORDS: &[&str] = &["Farm", "Fields", "Acres", "Meadows", "Estate", "Homestead"];

fn crop(name: &str) -> (&'static str, &'static str, &'static str, f64, f64, &'static str) {
    *CROPS.iter().find(|c| c.0 == name).unwrap_or(&CROPS[0])
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Farm {
    pub id: u32,
    pub name: String,
    pub owner: AgentId,
    pub crop: String,
    pub acres: f64,
    pub founded: f64,
    #[serde(default)]
    pub hands: Vec<AgentId>,
    /// 0..1 through the growing season.
    #[serde(default)]
    pub growth: f64,
    /// The calendar year of the last harvest (no second crop the same year).
    #[serde(default)]
    pub harvested_in: i64,
    /// In the barn, waiting to be sold.
    #[serde(default)]
    pub stock: f64,
    #[serde(default)]
    pub harvested: f64,
    #[serde(default)]
    pub sold_home: f64,
    #[serde(default)]
    pub exported: f64,
    #[serde(default)]
    pub railed: f64,
    #[serde(default)]
    pub revenue: f64,
    #[serde(default)]
    pub last_harvest: f64,
    #[serde(default)]
    pub last_yield: f64,
    /// Where on the farmland it lies (the web city lays fields out by this).
    #[serde(default)]
    pub slot: u32,
    #[serde(default)]
    pub closed: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Farms {
    #[serde(default)]
    pub list: Vec<Farm>,
    #[serde(default)]
    pub last_founded: f64,
    #[serde(default)]
    pub next_id: u32,
    /// A dry spell this summer (fewer, smaller harvests).
    #[serde(default)]
    pub drought: bool,
    #[serde(default)]
    pub drought_year: i64,
}

impl World {
    fn farms_open(&self) -> usize {
        self.civic.farms.list.iter().filter(|f| !f.closed).count()
    }

    /// Food from Eden's own fields costs a little less in the shops.
    pub(super) fn farm_food_mult(&self) -> f64 {
        (1.0 - 0.012 * self.farms_open() as f64).max(0.88)
    }

    /// What a farm's fields look like today.
    fn farm_stage(&self, f: &Farm) -> &'static str {
        let c = crop(&f.crop);
        let season = self.season();
        if c.5 == "all year" {
            return "grazing";
        }
        if f.harvested_in == self.year.floor() as i64 {
            return if season == "winter" { "fallow" } else { "harvested" };
        }
        match season {
            "winter" => "fallow",
            _ if f.growth < 0.08 => "ploughing",
            _ if f.growth < 0.85 => "growing",
            _ => "ripe",
        }
    }

    /// Daily, from transit_day.
    pub(super) fn farms_day(&mut self) {
        let pop = self.alive_count();
        let year = self.year;
        let season = self.season();
        // A dry summer, decided at the start of each summer.
        let cal = year.floor() as i64;
        if season == "summer" && self.civic.farms.drought_year != cal {
            self.civic.farms.drought_year = cal;
            self.civic.farms.drought = chance(0.2);
            if self.civic.farms.drought && self.farms_open() > 0 {
                let at = self.works(CO_OP);
                self.log("farm_drought", GOD_ID, None, at, "A dry summer: no rain for weeks, and the farmers north of town are watching their crops wilt.".to_string(), json!({}));
            }
        }
        if season != "summer" {
            self.civic.farms.drought = false;
        }
        self.found_farm(pop);
        let port = self.port_open();
        let ships_in = port && self.civic.port.ships_today > 0;
        let rail = self.rail_open();
        let n_open = self.farms_open().max(1) as f64;
        // Eden eats about this much of each kind of produce a day, shared between the farms that grow it.
        let rainy = self.is_rainy();
        let co_op = self.works(CO_OP);
        for i in 0..self.civic.farms.list.len() {
            if self.civic.farms.list[i].closed {
                continue;
            }
            let f = self.civic.farms.list[i].clone();
            if !self.agents.get(&f.owner).map(|a| a.alive()).unwrap_or(false) {
                // The farm passes to the Co-op; it keeps going without an owner to pay.
            }
            let (cname, kind, unit, per_acre, price, harvest_season) = crop(&f.crop);
            // ---- hands ----
            let need = ((f.acres / 18.0).ceil() as usize).clamp(if f.acres < 10.0 { 1 } else { 2 }, 8);
            let hands = if let Some(s) = co_op { self.crew_of(f.hands.clone(), need, s, CO_OP, "farm_hired", "farm hand") } else { f.hands.clone() };
            // The owner works the fields too, when they are free to.
            let owner_works = self.agents.get(&f.owner).map(|a| a.alive() && !self.in_jail(f.owner) && a.workplace.is_none() && a.project.is_none()).unwrap_or(false);
            let staffed = ((hands.len() + owner_works as usize) as f64 / need as f64).min(1.0);
            let mut wages = 0.0;
            for h in &hands {
                if let Some(a) = self.agents.get_mut(h) {
                    a.earn("farm wages", HAND_PAY);
                    wages += HAND_PAY;
                }
            }
            // ---- the fields ----
            let mut growth = f.growth;
            let mut harvested_in = f.harvested_in;
            let mut got = 0.0;
            if harvest_season == "all year" {
                got = f.acres * per_acre * staffed * rf(0.85, 1.1) as f64 * if season == "winter" { 0.7 } else { 1.0 };
            } else if season != "winter" && harvested_in != cal {
                let rate = if self.civic.farms.drought { 0.6 } else if rainy { 1.25 } else { 1.0 };
                growth = (growth + rate / 150.0).min(1.0);
                let ripe_now = season == harvest_season || (harvest_season == "summer" && season == "autumn");
                if growth >= 1.0 && ripe_now {
                    let weather = if self.civic.farms.drought { rf(0.45, 0.75) as f64 } else { rf(0.85, 1.2) as f64 };
                    got = f.acres * per_acre * weather * (0.4 + 0.6 * staffed);
                    harvested_in = cal;
                    growth = 0.0;
                    let at = co_op;
                    let good = if weather > 1.05 { "a bumper crop" } else if weather < 0.8 { "a poor crop" } else { "a fair crop" };
                    let owner = self.name(f.owner);
                    self.log(
                        "harvest",
                        f.owner,
                        None,
                        at,
                        match hands.len() {
                            0 => format!("Harvest at {}: {owner} brought in {got:.0} {unit} of {cname} with the Co-op's machines and no hands to help — {good}.", f.name),
                            1 => format!("Harvest at {}: {owner} and one hand brought in {got:.0} {unit} of {cname} — {good}.", f.name),
                            n => format!("Harvest at {}: {owner} and {n} hands brought in {got:.0} {unit} of {cname} — {good}.", f.name),
                        },
                        json!({"farm": f.id, "crop": cname, "amount": got, "unit": unit}),
                    );
                    if let Some(a) = self.agents.get_mut(&f.owner) {
                        a.remember(format!("We brought in the {cname} at {}: {got:.0} {unit}.", f.name));
                    }
                }
            }
            // ---- selling ----
            let mut stock = f.stock + got;
            let mut takings = 0.0;
            // Eden's shops take a share every day.
            let home_cap = (pop as f64 * 0.9 / price.max(0.1) / n_open) * rf(0.7, 1.3) as f64;
            let home = stock.min(home_cap.max(0.0));
            stock -= home;
            takings += home * price;
            // The rest goes abroad on ship days, or by rail to other towns.
            let mut exported = 0.0;
            let mut railed = 0.0;
            let mut cut = 0.0;
            if stock > 0.5 && ships_in {
                let lot = (stock * rf(0.15, 0.35) as f64).max(stock.min(1.0));
                let value = lot * price * 0.9;
                cut = self.port_export(cname, &f.name, lot.round().max(1.0) as u32, unit, value);
                stock -= lot;
                exported = lot;
                takings += value - cut;
            } else if stock > 0.5 && !port && rail && chance(0.3) {
                let lot = stock * rf(0.1, 0.2) as f64;
                stock -= lot;
                railed = lot;
                takings += lot * price * 0.6;
            }
            stock *= if kind == "dairy" { 0.9 } else if kind == "fruit" || kind == "vegetables" || kind == "flowers" { 0.995 } else { 0.999 };
            // ---- the owner's books ----
            let upkeep = f.acres * 1.2;
            let net = takings - wages - upkeep;
            if net >= 0.0 {
                if let Some(a) = self.agents.get_mut(&f.owner) {
                    a.earn("farm income", net);
                }
            } else {
                self.pay_from(f.owner, -net);
            }
            let fm = &mut self.civic.farms.list[i];
            fm.hands = hands;
            fm.growth = growth;
            fm.harvested_in = harvested_in;
            fm.stock = stock;
            fm.harvested += got;
            if got > 0.0 && harvest_season != "all year" {
                fm.last_harvest = year;
                fm.last_yield = got;
            }
            fm.sold_home += home;
            fm.exported += exported;
            fm.railed += railed;
            fm.revenue += takings;
            let _ = cut;
        }
    }

    fn found_farm(&mut self, pop: usize) {
        let fs = &self.civic.farms;
        if pop == 0 || (!fs.list.is_empty() && self.year - fs.last_founded < FOUND_EVERY_DAYS / 365.0) || self.farms_open() >= (pop / 40 + 1).clamp(1, MAX_FARMS) {
            return;
        }
        // Eden's first farm: whoever can scrape a few hundred together rents three acres to start.
        let first = fs.list.is_empty();
        let owners: Vec<AgentId> = fs.list.iter().filter(|f| !f.closed).map(|f| f.owner).collect();
        let pool: Vec<AgentId> = self
            .agents
            .values()
            .filter(|a| a.status == Status::Alive && !a.busy && a.is_adult() && (25.0..68.0).contains(&a.age_years))
            .filter(|a| !owners.contains(&a.id) && !self.is_official(a.id) && !self.in_jail(a.id) && a.business.is_none())
            .filter(|a| self.wealth_of(a.id) >= if first { FIRST_HOMESTEAD } else { SMALLHOLDER_WEALTH })
            .map(|a| a.id)
            .collect();
        self.civic.farms.last_founded = self.year;
        if pool.is_empty() {
            return;
        }
        let who = if first { *pool.iter().max_by(|a, b| self.wealth_of(**a).total_cmp(&self.wealth_of(**b))).unwrap() } else { pool[rand::random_range(0..pool.len())] };
        // Something the farmland doesn't grow much of yet.
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for f in self.civic.farms.list.iter().filter(|f| !f.closed) {
            *counts.entry(crop(&f.crop).0).or_default() += 1;
        }
        let least = CROPS.iter().map(|c| counts.get(c.0).copied().unwrap_or(0)).min().unwrap_or(0);
        let choices: Vec<&str> = CROPS.iter().filter(|c| counts.get(c.0).copied().unwrap_or(0) == least).map(|c| c.0).collect();
        let cname = choices[rand::random_range(0..choices.len())];
        let wealth = self.wealth_of(who);
        // The well-off buy a proper farm; everyone else starts with a smallholding of a few acres.
        let (acres, cost) = if first && wealth < SMALLHOLDER_WEALTH {
            (3.0, (wealth * 0.8).min(760.0).round())
        } else if wealth >= 30_000.0 {
            let acres = ((wealth * 0.4 - 15_000.0) / 260.0).clamp(25.0, 160.0).round();
            (acres, 15_000.0 + acres * 260.0)
        } else {
            let acres = ((wealth * 0.6 - 400.0) / 120.0).clamp(3.0, 24.0).round();
            (acres, 400.0 + acres * 120.0)
        };
        if wealth < cost * 1.2 || self.pay_from(who, cost) < cost * 0.999 {
            return;
        }
        if self.ensure_named(CO_OP, PlaceKind::Workshop, "The Eden Farmers' Co-op opens a yard by the north road: seed, a weighbridge, tractors for hire, and a noticeboard of farms that need hands.") {
            // first farm: the co-op's yard opens too
        }
        let n = self.name(who);
        let family = n.split(' ').nth(1).unwrap_or("Eden").to_string();
        let crop_word = match cname { "grapes" => "Vineyard", "apples" => "Orchard", "milk" => "Dairy", "lavender" => "Lavender Fields", _ => pick(FARM_WORDS) };
        let name = format!("{family} {crop_word}");
        let name = if self.civic.farms.list.iter().any(|f| f.name == name) { format!("{} {crop_word}", n.split(' ').next().unwrap_or(&family)) } else { name };
        let fs = &mut self.civic.farms;
        let id = fs.next_id;
        fs.next_id += 1;
        let slot = (0..64u32).find(|s| !fs.list.iter().any(|f| !f.closed && f.slot == *s)).unwrap_or(id);
        fs.list.push(Farm { id, name: name.clone(), owner: who, crop: cname.into(), acres, founded: self.year, slot, ..Default::default() });
        let what = match cname { "milk" => "a dairy herd".to_string(), "grapes" => "vines".to_string(), "apples" => "apple trees".to_string(), c => c.to_string() };
        let at = self.works(CO_OP);
        self.log(
            "farm_founded",
            who,
            None,
            at,
            format!("{n} bought {acres:.0} acres of farmland north of town for ${cost:.0} and started {name}: {what}. Whatever Eden doesn't eat can go abroad."),
            json!({"farm": id, "crop": cname, "acres": acres, "cost": cost}),
        );
        if let Some(a) = self.agents.get_mut(&who) {
            a.remember(format!("I bought land and started {name} — {what}."));
        }
        self.feel(who, "proud");
    }

    pub fn farms_json(&self) -> serde_json::Value {
        let fs = &self.civic.farms;
        let list: Vec<serde_json::Value> = fs
            .list
            .iter()
            .filter(|f| !f.closed)
            .map(|f| {
                let c = crop(&f.crop);
                json!({
                    "id": f.id, "name": f.name, "owner": self.name(f.owner), "owner_id": f.owner, "crop": c.0, "kind": c.1, "unit": c.2,
                    "acres": f.acres, "founded": f.founded, "hands": f.hands.len(), "stage": self.farm_stage(f), "growth": f.growth,
                    "stock": f.stock, "harvested": f.harvested, "sold_home": f.sold_home, "exported": f.exported, "railed": f.railed,
                    "revenue": f.revenue, "last_harvest": f.last_harvest, "last_yield": f.last_yield, "slot": f.slot, "harvest_season": c.5,
                    "price": c.4,
                })
            })
            .collect();
        json!({"list": list, "drought": fs.drought, "food_prices": -(1.0 - self.farm_food_mult()), "season": self.season(), "starts_at_population": 0, "smallholding_from": SMALLHOLDER_WEALTH})
    }
}
