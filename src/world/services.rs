//! Public works, part two: the bin lorries, the fire brigade and the air.
//!
//! - Waste: the town makes rubbish every day; Eden Waste Depot's lorries take
//!   it to the landfill. When the round cannot keep up, quarters are missed
//!   (in the same order the lights go out), rubbish piles up in the street,
//!   rats come, and a full landfill pit has to be replaced.
//! - Fire: kitchens, workshops and candles in a blackout catch fire now and
//!   then; more in a dry summer and where rubbish has piled up. The brigade
//!   puts most out quickly, if it has its crew, a working engine and water in
//!   the hydrants; otherwise a fire burns a building out and may spread.
//! - Air: smoke from the power station, the works, the highway past town,
//!   chimneys in winter and any fire, measured as an AQI. Rain and wind clear
//!   it; bad air makes the old and young ill, and Town Hall fits scrubbers to
//!   the power station when it stays bad.

use super::utilities::{SHED, Utility};
use super::*;
use serde_json::json;

pub const WASTE_DEPOT: &str = "Eden Waste Depot";
pub const FIRE_STATION: &str = "Eden Fire Station";
/// The highway that runs past the east side of town, out by the works and the airport fields.
pub const HIGHWAY: &str = "the M0 highway";

/// What a unit of rubbish costs to have collected, and what it costs to haul and to tip.
const WASTE_RATE: f64 = 0.12;
const HAULING: f64 = 0.03;
const TIPPING: f64 = 0.02;
/// What a unit of daily round costs in lorries.
const LORRY_BUILD: f64 = 12.0;
/// Units a landfill pit holds, and what a new one costs.
const LANDFILL: f64 = 300_000.0;
const PIT_COST: f64 = 6000.0;
const BIN_CREW: usize = 3;
const FIRE_CREW: usize = 4;
const STATION_COST: f64 = 8000.0;
const ENGINE_COST: f64 = 5000.0;
const FIRE_UPKEEP: f64 = 4.0;
const SCRUBBER_COST: f64 = 9000.0;
const CHIEF_PAY: f64 = 9.0;
const HAND_PAY: f64 = 6.0;
/// Quarters beside the highway, where its fumes are worst.
pub const ROADSIDE: [usize; 3] = [6, 8, 14];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Waste {
    /// The department: capacity is units a day the lorries can collect.
    #[serde(default)]
    pub board: Utility,
    /// Rubbish lying uncollected in each quarter, in units.
    #[serde(default)]
    pub piles: Vec<f64>,
    /// What each quarter puts out a day.
    #[serde(default)]
    pub daily: Vec<f64>,
    /// How full the landfill pit is, 0..1.
    #[serde(default)]
    pub landfill: f64,
    #[serde(default)]
    pub pits: u32,
    #[serde(default)]
    pub collected: f64,
    /// Quarters where it has piled up past three days' worth.
    #[serde(default)]
    pub piling: Vec<usize>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Fire {
    pub place: u32,
    pub started: f64,
    /// When the last smoke clears.
    pub out: f64,
    pub severity: f64,
    pub contained: bool,
    pub damage: f64,
    pub injured: u32,
    pub why: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Brigade {
    #[serde(default)]
    pub founded: Option<f64>,
    #[serde(default)]
    pub staff: Vec<AgentId>,
    /// The fire engine's condition, 0..1.
    #[serde(default)]
    pub engine: f64,
    #[serde(default)]
    pub engines: u32,
    #[serde(default)]
    pub fires: u32,
    #[serde(default)]
    pub saved: u32,
    #[serde(default)]
    pub lost: u32,
    #[serde(default)]
    pub damage: f64,
    #[serde(default)]
    pub injured: u32,
    /// The last fires, newest last (the ones still smoking are drawn burning).
    #[serde(default)]
    pub log: Vec<Fire>,
    #[serde(default)]
    pub last_warning: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Air {
    /// Today's air quality index (0 good … 300+ hazardous).
    #[serde(default)]
    pub aqi: f64,
    /// Where today's smoke came from, in AQI points.
    #[serde(default)]
    pub sources: BTreeMap<String, f64>,
    /// Vehicles a day on the highway.
    #[serde(default)]
    pub highway_traffic: f64,
    /// Days running the air has been unhealthy.
    #[serde(default)]
    pub bad_days: u32,
    #[serde(default)]
    pub worst: f64,
    /// Scrubbers fitted to the power station's chimneys (each cuts its smoke by 40%).
    #[serde(default)]
    pub scrubbers: u32,
    #[serde(default)]
    pub last_warning: f64,
    #[serde(default)]
    pub history: Vec<(f64, f64)>,
}

/// The Danube's winter ice.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Ice {
    /// 0 (open water) to 1 (thick enough for a fair).
    #[serde(default)]
    pub thickness: f64,
    #[serde(default)]
    pub frozen: bool,
    /// Who went skating today.
    #[serde(default)]
    pub skaters: Vec<AgentId>,
    #[serde(default)]
    pub skated_total: u64,
    #[serde(default)]
    pub winters_frozen: u32,
    #[serde(default)]
    pub falls: u32,
    #[serde(default)]
    pub through_ice: u32,
}

/// Ice thick enough to cover the river, and thick enough to be safe on.
const ICE_COVER: f64 = 0.3;
const ICE_SAFE: f64 = 0.55;

/// AQI in a word, by the usual bands.
pub fn aqi_band(a: f64) -> &'static str {
    match a {
        a if a <= 50.0 => "good",
        a if a <= 100.0 => "moderate",
        a if a <= 150.0 => "unhealthy for some",
        a if a <= 200.0 => "unhealthy",
        a if a <= 300.0 => "very unhealthy",
        _ => "hazardous",
    }
}

/// Rubbish a place puts out a day before the people in it.
fn rubbish_of(role: &str) -> f64 {
    match role {
        "home" => 0.3,
        "restaurant" | "cafe" | "pub" | "hotel" => 5.0,
        "shop" | "store" => 4.0,
        "hospital" => 6.0,
        "company" | "factory" | "mill" | "venture" | "tech_works" => 2.0,
        "park" | "sports" | "attraction" | "cruise" => 1.5,
        "construction" => 3.0,
        "power" | "water" | "sewer" | "waste" | "cemetery" => 0.0,
        _ => 1.0,
    }
}

/// How likely a place is to catch fire on an ordinary day.
fn fire_base(role: &str) -> f64 {
    match role {
        "restaurant" | "cafe" | "pub" | "hotel" => 0.00035, // kitchens
        "company" | "factory" | "mill" | "tech_works" | "venture" | "construction" => 0.0002,
        "shop" | "store" => 0.00014,
        "home" => 0.0001,
        "park" | "cemetery" | "water" | "sewer" | "cruise" | "fire" => 0.0,
        _ => 0.00007,
    }
}

impl World {
    fn by_mayor(&self) -> String {
        self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into())
    }

    /// Bills for a public service: businesses pay from their funds, households share theirs between the adults.
    fn charge(&mut self, dues: Vec<(u32, f64)>) -> f64 {
        let mut homes: BTreeMap<u32, Vec<AgentId>> = BTreeMap::new();
        for a in self.agents.values().filter(|a| a.status != Status::Dead && a.is_adult()) {
            homes.entry(a.home).or_default().push(a.id);
        }
        let biz: BTreeMap<u32, u64> = self.businesses.values().filter(|b| !b.closed).map(|b| (b.place, b.id)).collect();
        let mut total = 0.0;
        for (p, due) in dues {
            if let Some(b) = biz.get(&p).and_then(|id| self.businesses.get_mut(id)) {
                b.funds -= due;
                total += due;
            } else if let Some(payers) = homes.get(&p).filter(|_| self.place_role(p) == "home") {
                let each = due / payers.len() as f64;
                for id in payers {
                    if let Some(a) = self.agents.get_mut(id) {
                        let paid = each.min(a.money.max(0.0));
                        a.money -= paid;
                        total += paid;
                    }
                }
            }
        }
        total
    }

    fn pay_crew(&mut self, crew: &[AgentId], line: &str) {
        for (i, p) in crew.iter().enumerate() {
            let amt = if i == 0 { CHIEF_PAY } else { HAND_PAY };
            self.book(line, -amt);
            if let Some(a) = self.agents.get_mut(p) {
                a.earn("wages", amt);
            }
        }
    }

    /// Rubbish each place puts out today.
    fn waste_loads(&self) -> BTreeMap<u32, f64> {
        let mut people: BTreeMap<u32, f64> = BTreeMap::new();
        for a in self.agents.values().filter(|a| a.alive()) {
            *people.entry(a.home).or_default() += 1.0;
            if let Some(w) = a.workplace.filter(|w| *w != a.home) {
                *people.entry(w).or_default() += 0.3;
            }
        }
        self.places
            .iter()
            .filter(|p| !self.civic.ventures.merged_places.contains(&p.id))
            .map(|p| {
                let r = self.place_role(p.id);
                let base = rubbish_of(r);
                (p.id, if base == 0.0 && r != "home" { 0.0 } else { base + people.get(&p.id).copied().unwrap_or(0.0) })
            })
            .collect()
    }

    /// Days of uncollected rubbish lying in a place's quarter.
    pub fn rubbish_days(&self, place: u32, quarters: &BTreeMap<u32, usize>) -> f64 {
        let w = &self.civic.utilities.waste;
        let Some(q) = quarters.get(&place).copied() else { return 0.0 };
        let (pile, day) = (w.piles.get(q).copied().unwrap_or(0.0), w.daily.get(q).copied().unwrap_or(0.0));
        if day > 0.0 { pile / day } else { 0.0 }
    }

    pub fn burning(&self, place: u32) -> Option<&super::services::Fire> {
        self.civic.utilities.fire.log.iter().rev().find(|f| f.place == place && f.out > self.year)
    }

    /// The Waste Department's day: the round, the landfill, and what is left in the street.
    pub(super) fn waste_day(&mut self) {
        let by = self.by_mayor();
        let loads = self.waste_loads();
        let demand: f64 = loads.values().sum();
        let n = crate::quarters::NAMES.len();
        if self.civic.utilities.waste.board.founded.is_none() {
            if self.civic.utilities.water.founded.map(|f| self.year - f < 7.0 / 365.0).unwrap_or(true) {
                return;
            }
            self.ensure_named(WASTE_DEPOT, PlaceKind::Office, "Eden Waste Depot is built out past the sewage works, by the landfill: a yard of bin lorries, a weighbridge and a recycling shed.");
            let cap = (demand * 1.3 / 10.0).ceil() * 10.0;
            let cost = cap * LORRY_BUILD * 0.25 + PIT_COST;
            self.book("waste department works", -cost);
            let w = &mut self.civic.utilities.waste;
            w.board = Utility { founded: Some(self.year), capacity: cap, condition: 0.92, maintenance: 1.0, ..Default::default() };
            w.pits = 1;
            let depot = self.works(WASTE_DEPOT).unwrap_or(0);
            self.log("waste_founded", GOD_ID, self.civic.mayor, Some(depot), format!("{by} founds the Eden Waste Department: bin lorries that can collect {cap:.0} units of rubbish a day (the town puts out {demand:.0}) and a landfill pit out of town, paid for by a charge of ${WASTE_RATE:.2} a unit."), json!({"capacity": cap, "demand": demand, "cost": cost}));
        }
        let Some(depot) = self.works(WASTE_DEPOT) else { return };
        let crew = std::mem::take(&mut self.civic.utilities.waste.board.staff);
        let crew = self.crew_of(crew, BIN_CREW, depot, WASTE_DEPOT, "waste_hired", "bin lorry driver");
        self.civic.utilities.waste.board.staff = crew.clone();
        let hands = crew.len() as f64 / BIN_CREW as f64;

        let share = self.upkeep_share();
        let (cap, mut cond) = (self.civic.utilities.waste.board.capacity, self.civic.utilities.waste.board.condition);
        cond = (cond + 0.0008 * share * (0.4 + 0.6 * hands) - 0.0008).clamp(0.05, 1.0);
        self.book("waste department upkeep", -cap * 0.01 * share);
        let full = self.civic.utilities.waste.landfill >= 1.0;
        let supply = cap * (0.55 + 0.45 * cond) * (0.5 + 0.5 * hands) * if full { 0.6 } else { 1.0 };

        // The round: everything owed in each quarter, today's and what was missed before.
        let quarters = self.quarter_map();
        let mut day = vec![0.0; n];
        for (p, l) in &loads {
            day[quarters.get(p).copied().unwrap_or(7)] += l;
        }
        let mut piles = std::mem::take(&mut self.civic.utilities.waste.piles);
        piles.resize(n, 0.0);
        // First today's bins, everywhere the lorries can reach; a quarter is missed only when
        // today's rubbish there can't be taken.
        let mut need: f64 = day.iter().sum();
        let mut missed: Vec<usize> = vec![];
        for q in SHED {
            if need <= supply {
                break;
            }
            if day[q] > 0.0 {
                missed.push(q);
                need -= day[q];
            }
        }
        let mut collected = need.max(0.0);
        // Then the spare rounds work through what piled up before, biggest heaps first. (Adding a
        // whole backlog to one day's round meant a quarter missed once could never be cleared.)
        let mut spare = (supply - collected).max(0.0);
        let mut backlog: Vec<usize> = (0..n).filter(|q| !missed.contains(q) && piles[*q] > 0.0).collect();
        backlog.sort_by(|a, b| piles[*b].total_cmp(&piles[*a]));
        for q in backlog {
            let take = piles[q].min(spare);
            piles[q] -= take;
            spare -= take;
            collected += take;
        }
        for q in 0..n {
            if missed.contains(&q) {
                piles[q] = (piles[q] + day[q]).min(day[q] * 60.0);
            }
        }
        let dues: Vec<(u32, f64)> = loads.iter().filter(|(p, _)| !missed.contains(&quarters.get(*p).copied().unwrap_or(7))).map(|(p, l)| (*p, l * WASTE_RATE)).collect();
        let bills = self.charge(dues);
        self.book("waste collection charges", bills);
        self.book("waste department hauling", -collected * HAULING);
        self.book("waste department tipping", -collected * TIPPING);
        self.pay_crew(&crew, "waste department wages");

        // Rubbish in the street: three days' worth and people notice; a week and the rats come.
        let piling: Vec<usize> = (0..n).filter(|q| day[*q] > 0.0 && piles[*q] > day[*q] * 3.0).collect();
        let ratty: Vec<usize> = piling.iter().copied().filter(|q| piles[*q] > day[*q] * 7.0).collect();
        if !piling.is_empty() {
            let ids: Vec<(AgentId, bool)> = self.agents.values().filter(|a| a.status == Status::Alive).filter_map(|a| quarters.get(&a.home).filter(|q| piling.contains(q)).map(|q| (a.id, ratty.contains(q)))).collect();
            for (id, rats) in ids {
                if let Some(a) = self.agents.get_mut(&id) {
                    a.mood = lift(a.mood, -0.015);
                }
                if rats && chance(0.002) {
                    let (name, home) = (self.name(id), self.agents[&id].home);
                    if let Some(a) = self.agents.get_mut(&id) {
                        a.health = (a.health - 0.15).max(0.05);
                        a.remember("I fell ill: there are rats in the rubbish on our street.");
                    }
                    self.log("illness", id, None, Some(home), format!("{name} fell ill from the rats in the rubbish piled on the street."), json!({"severity": 0.15, "cause": "rubbish"}));
                }
            }
        }
        let before = self.civic.utilities.waste.piling.clone();
        if !piling.is_empty() && piling != before {
            let names: Vec<&str> = piling.iter().map(|q| crate::quarters::NAMES[*q]).collect();
            let why = if full { "the landfill is full and the lorries drive half-empty to a pit miles away".to_string() } else if hands < 1.0 { "the depot is short of drivers".to_string() } else { format!("the lorries can collect {supply:.0} units a day and the town puts out {demand:.0}") };
            self.log("rubbish_piling", GOD_ID, None, Some(depot), format!("Rubbish is piling up in {}: {why}.", names.join(", ")), json!({"quarters": piling, "full": full}));
        } else if piling.is_empty() && !before.is_empty() {
            self.log("rubbish_cleared", GOD_ID, None, Some(depot), "The streets are clear of rubbish again.".into(), json!({}));
        }

        let mut w = std::mem::take(&mut self.civic.utilities.waste);
        w.piles = piles;
        w.daily = day;
        w.piling = piling;
        w.collected += collected;
        w.landfill += collected / LANDFILL;
        let rich = |me: &World, cost: f64| me.can_fund_essential(cost);
        // A full pit: Town Hall digs a new one, when it can pay.
        if w.landfill > 0.9 {
            if rich(self, PIT_COST) {
                w.landfill = 0.0;
                w.pits += 1;
                self.book("waste department works", -PIT_COST);
                self.log("landfill_opened", GOD_ID, self.civic.mayor, Some(depot), format!("{by} opened a new landfill pit for ${PIT_COST:.0}: the old one is full and has been grassed over."), json!({"pits": w.pits}));
            } else if self.year - w.board.last_warning > 30.0 / 365.0 {
                w.board.last_warning = self.year;
                self.log("landfill_full", GOD_ID, self.civic.mayor, Some(depot), format!("Eden's landfill is nearly full and Town Hall cannot afford the ${PIT_COST:.0} for a new pit."), json!({"fill": w.landfill}));
            }
        }
        let b = &mut w.board;
        b.condition = cond;
        b.maintenance = share;
        b.demand = demand;
        b.served = collected;
        b.dark = missed;
        if !b.dark.is_empty() {
            b.outage_days += 1;
        }
        b.strained = if demand > supply * 0.9 { b.strained + 1 } else { 0 };
        b.history.push((self.year, demand, supply));
        if b.history.len() > 180 {
            b.history.remove(0);
        }
        if b.strained >= 30 {
            let add = (b.capacity * 0.4 / 10.0).ceil() * 10.0;
            let cost = add * LORRY_BUILD;
            if rich(self, cost) {
                b.capacity += add;
                b.condition = (b.condition + 0.15).min(1.0);
                b.strained = 0;
                b.expansions += 1;
                let cap = b.capacity;
                self.book("waste department works", -cost);
                self.log("waste_expanded", GOD_ID, self.civic.mayor, Some(depot), format!("{by} bought new bin lorries for ${cost:.0}: the round can now collect {cap:.0} units a day."), json!({"added": add, "cost": cost}));
            } else if self.year - b.last_warning > 30.0 / 365.0 {
                b.last_warning = self.year;
                self.log("waste_short", GOD_ID, self.civic.mayor, Some(depot), format!("The bin lorries cannot keep up and Town Hall cannot afford the ${cost:.0} for more. Expect rubbish in the streets."), json!({"cost": cost}));
            }
        }
        self.civic.utilities.waste = w;
    }

    /// Workshops left empty when their business closes are pulled down, so the
    /// works quarters hold only working companies (the hidden places list is the
    /// one merged ventures already use: off every map, out of every count).
    pub(super) fn clear_vacant_premises(&mut self) {
        let open: HashSet<u32> = self.businesses.values().filter(|b| !b.closed).map(|b| b.place).collect();
        let used: HashSet<u32> = self.civic.ventures.list.iter().filter_map(|v| v.place).collect();
        let mut gone: Vec<(u32, String)> = vec![];
        for b in self.businesses.values().filter(|b| b.closed) {
            let p = b.place;
            let Some(place) = self.places.get(p as usize) else { continue };
            if place.kind == PlaceKind::Workshop && !open.contains(&p) && !used.contains(&p) && !self.civic.ventures.merged_places.contains(&p) && !gone.iter().any(|(g, _)| *g == p) {
                gone.push((p, b.name.clone()));
            }
        }
        if gone.is_empty() {
            return;
        }
        for (p, _) in &gone {
            self.civic.ventures.merged_places.push(*p);
        }
        let ids: Vec<u32> = gone.iter().map(|(p, _)| *p).collect();
        for a in self.agents.values_mut() {
            if a.workplace.is_some_and(|w| ids.contains(&w)) {
                a.workplace = None;
            }
            if ids.contains(&a.location) {
                a.location = a.home;
            }
        }
        let names: Vec<&str> = gone.iter().map(|(_, n)| n.as_str()).collect();
        let text = if names.len() == 1 { format!("The empty workshop where {} used to trade has been pulled down.", names[0]) } else { format!("{} empty workshops were pulled down, where {} used to trade.", names.len(), names.join(", ")) };
        self.log("premises_cleared", GOD_ID, None, None, text, json!({"places": ids}));
    }

    /// How likely a place is to catch fire today, and the likeliest cause.
    fn fire_risk(&self, place: u32, quarters: &BTreeMap<u32, usize>) -> (f64, &'static str) {
        let role = self.place_role(place);
        let mut p = fire_base(role);
        let mut why = match role {
            "restaurant" | "cafe" | "pub" | "hotel" => "a kitchen fire",
            "home" => "a chip pan left on the stove",
            "construction" => "a welding spark on the site",
            "company" | "factory" | "mill" | "tech_works" | "venture" => "faulty wiring in the workshop",
            _ => "an electrical fault",
        };
        if self.season() == "summer" && !self.is_rainy() {
            p *= 1.8;
        }
        if self.is_rainy() {
            p *= 0.5;
        }
        if self.blacked_out(place, quarters) {
            p *= 1.6;
            why = "candles during the blackout";
        }
        if self.rubbish_days(place, quarters) > 3.0 {
            p *= 1.6;
            if chance(0.5) {
                why = "rubbish piled against the wall";
            }
        }
        (p, why)
    }

    /// The fire brigade's day, and the day's fires.
    pub(super) fn fire_day(&mut self) {
        let by = self.by_mayor();
        if self.civic.utilities.fire.founded.is_none() && self.civic.utilities.waste.board.founded.map(|f| self.year - f >= 7.0 / 365.0).unwrap_or(false) {
            self.ensure_named(FIRE_STATION, PlaceKind::Office, "Eden Fire Station opens in the civic quarter: a red-brick engine house with a hose tower and a bell.");
            self.book("fire brigade station", -STATION_COST);
            let b = &mut self.civic.utilities.fire;
            b.founded = Some(self.year);
            b.engine = 0.95;
            b.engines = 1;
            let st = self.works(FIRE_STATION);
            self.log("fire_founded", GOD_ID, self.civic.mayor, st, format!("{by} founds the Eden Fire Brigade: a fire station with an engine and a crew of {FIRE_CREW}, paid for out of the town's taxes."), json!({"cost": STATION_COST}));
        }
        let tight = self.austerity();
        if let (Some(st), Some(_)) = (self.works(FIRE_STATION), self.civic.utilities.fire.founded) {
            let crew = std::mem::take(&mut self.civic.utilities.fire.staff);
            let crew = self.crew_of(crew, FIRE_CREW, st, FIRE_STATION, "fire_hired", "firefighter");
            self.civic.utilities.fire.staff = crew.clone();
            self.pay_crew(&crew, "fire brigade wages");
            self.book("fire brigade upkeep", -FIRE_UPKEEP * if tight { 0.4 } else { 1.0 });
            let engine = self.civic.utilities.fire.engine - 0.0006 * if tight { 1.6 } else { 1.0 };
            self.civic.utilities.fire.engine = engine.max(0.05);
            if engine < 0.35 {
                if self.civic.treasury > ENGINE_COST * 1.5 && !tight {
                    let b = &mut self.civic.utilities.fire;
                    b.engine = 0.95;
                    b.engines += 1;
                    self.book("fire brigade engine", -ENGINE_COST);
                    self.log("fire_engine", GOD_ID, self.civic.mayor, Some(st), format!("{by} bought Eden Fire Brigade a new fire engine for ${ENGINE_COST:.0}."), json!({}));
                } else if self.year - self.civic.utilities.fire.last_warning > 30.0 / 365.0 {
                    self.civic.utilities.fire.last_warning = self.year;
                    self.log("fire_short", GOD_ID, self.civic.mayor, Some(st), format!("Eden's fire engine is worn out and Town Hall cannot afford the ${ENGINE_COST:.0} for a new one."), json!({}));
                }
            }
        }

        // Today's fires: every building has its own small chance; never more than two at once.
        let quarters = self.quarter_map();
        let mut lit = 0;
        let ids: Vec<u32> = self.places.iter().filter(|p| !self.civic.ventures.merged_places.contains(&p.id)).map(|p| p.id).collect();
        for p in ids {
            if lit >= 2 || self.burning(p).is_some() {
                continue;
            }
            let (risk, why) = self.fire_risk(p, &quarters);
            if risk > 0.0 && chance(risk) {
                lit += 1;
                self.ignite(p, why, &quarters, true);
            }
        }
        let b = &mut self.civic.utilities.fire;
        if b.log.len() > 60 {
            let cut = b.log.len() - 60;
            b.log.drain(..cut);
        }
    }

    fn ignite(&mut self, place: u32, why: &str, quarters: &BTreeMap<u32, usize>, may_spread: bool) {
        let pname = self.places[place as usize].name.clone();
        let q = quarters.get(&place).copied().unwrap_or(7);
        let b = &self.civic.utilities.fire;
        let brigade = b.founded.is_some() && !b.staff.is_empty();
        let chief = b.staff.first().copied();
        let hydrants = !self.dried_up(place, quarters);
        let far = matches!(q, 6 | 10 | 14);
        let eff = if brigade { (b.staff.len() as f64 / FIRE_CREW as f64) * (0.5 + 0.5 * b.engine) * if hydrants { 1.0 } else { 0.45 } * if far { 0.8 } else { 1.0 } } else { 0.0 };
        let contained = chance(eff * 0.92);
        let sev = if contained { rf(0.03, 0.1) as f64 } else if brigade { rf(0.2, 0.45) as f64 } else { rf(0.35, 0.7) as f64 };

        // The damage: a business's stock and premises, a family's belongings, or the town's repair bill.
        let mut damage = 0.0;
        let mut owner: Option<String> = None;
        for b in self.businesses.values_mut().filter(|b| b.place == place && !b.closed) {
            let l = (b.funds.max(0.0) * sev * 0.25 + 400.0 * sev).min(20_000.0);
            b.funds -= l;
            damage += l;
            owner = Some(b.name.clone());
        }
        let home = self.place_role(place) == "home";
        let family: Vec<AgentId> = self.agents.values().filter(|a| a.status == Status::Alive && a.home == place).map(|a| a.id).collect();
        if home {
            for id in &family {
                if let Some(a) = self.agents.get_mut(id) {
                    let l = (a.money.max(0.0) * sev * 0.2).min(1500.0);
                    a.money -= l;
                    damage += l;
                    a.mood = lift(a.mood, -(sev as f32) * 0.6);
                    a.remember(format!("Our home caught fire ({why}). {}", if contained { "The brigade put it out before it spread." } else { "We lost almost everything." }));
                }
                self.feel(*id, if contained { "scared" } else { "sad" });
            }
        } else if owner.is_none() {
            let l = sev * 4000.0;
            self.book("fire repairs", -l);
            damage += l;
        }
        // Whoever was inside.
        let inside: Vec<AgentId> = self.agents.values().filter(|a| a.status == Status::Alive && a.location == place).map(|a| a.id).collect();
        let mut injured = 0;
        for id in inside {
            if chance(sev * 0.5) {
                injured += 1;
                if let Some(a) = self.agents.get_mut(&id) {
                    a.health = (a.health - 0.12 - sev as f32 * 0.3).max(0.05);
                    a.remember(format!("I was hurt in the fire at {pname}."));
                }
                self.feel(id, "scared");
            }
        }

        let year = self.year;
        let b = &mut self.civic.utilities.fire;
        b.fires += 1;
        if contained {
            b.saved += 1;
        } else {
            b.lost += 1;
        }
        b.damage += damage;
        b.injured += injured;
        b.log.push(Fire { place, started: year, out: year + if contained { 0.4 } else { 2.0 } / 365.0, severity: sev, contained, damage, injured, why: why.to_string() });
        let hurt = if injured > 0 { format!(" {injured} {} hurt.", if injured == 1 { "person was" } else { "people were" }) } else { String::new() };
        let what = owner.filter(|o| *o != pname).map(|o| format!("{o}'s premises at {pname}")).unwrap_or(pname.clone());
        let text = if contained {
            let c = chief.map(|c| format!(" under Chief {}", self.name(c))).unwrap_or_default();
            format!("Fire at {what}: {why}. The fire brigade{c} put it out in minutes. Damage ${damage:.0}.{hurt}")
        } else if brigade {
            format!("{what} burned out: {why}, and the brigade could not save it{}. Damage ${damage:.0}.{hurt}", if !hydrants { " — the hydrants were dry" } else if far { ", out on the edge of town" } else { "" })
        } else {
            format!("{what} burned down: {why}, and Eden has no fire brigade to put it out. Damage ${damage:.0}.{hurt}")
        };
        self.log(if contained { "fire" } else { "fire_major" }, GOD_ID, chief, Some(place), text, json!({"contained": contained, "severity": sev, "damage": damage, "injured": injured, "why": why}));
        if contained {
            if let Some(c) = chief {
                self.feel(c, "proud");
            }
        }
        // A fire nobody stops jumps to the building next door.
        if may_spread && !contained && chance(if brigade { 0.15 } else { 0.4 }) {
            let next: Vec<u32> = quarters.iter().filter(|(p, qq)| **qq == q && **p != place && fire_base(self.place_role(**p)) > 0.0 && self.burning(**p).is_none()).map(|(p, _)| *p).collect();
            if !next.is_empty() {
                let n = next[rand::random_range(0..next.len())];
                self.ignite(n, "sparks from the fire next door", quarters, false);
            }
        }
    }

    /// Today's air: what every source puts up, what the weather clears, and what bad air does.
    pub(super) fn air_day(&mut self) {
        let alive = self.agents.values().filter(|a| a.alive()).count() as f64;
        let mut src: BTreeMap<String, f64> = BTreeMap::new();
        let scrub = 0.6f64.powi(self.civic.utilities.air.scrubbers as i32);
        src.insert("power station".into(), self.civic.utilities.power.served * 0.015 * scrub);
        let works = self.businesses.values().filter(|b| !b.closed).count() as f64 + self.civic.ventures.list.iter().filter(|v| v.place.is_some()).count() as f64;
        src.insert("factories and workshops".into(), works.sqrt() * 1.5);
        // Through traffic on the highway grows with the town, the airport and the trade it brings.
        let airport = self.places.iter().any(|p| self.place_role(p.id) == "airport");
        let traffic = 1500.0 + alive * 20.0 + works * 15.0 + if airport { 1500.0 } else { 0.0 };
        src.insert(HIGHWAY.into(), traffic / 800.0);
        src.insert("town traffic".into(), alive.sqrt() * 0.6 + self.civic.transit.buses as f64 * 0.3);
        if self.season() == "winter" {
            src.insert("chimneys".into(), alive.sqrt() * 1.5);
        }
        let smoke: f64 = self.civic.utilities.fire.log.iter().filter(|f| f.out > self.year).map(|f| 15.0 + 60.0 * f.severity).sum();
        if smoke > 0.0 {
            src.insert("fires".into(), smoke);
        }
        let rubbish: f64 = self.civic.utilities.waste.piles.iter().sum();
        if rubbish > 50.0 {
            src.insert("rubbish burned in the street".into(), (rubbish * 0.01).min(25.0));
        }
        let made: f64 = src.values().sum();
        // Rain washes the air; wind blows it off; still summer days hold it.
        let weather = if self.is_rainy() { 0.5 } else { rf(0.75, 1.3) as f64 } * if self.season() == "summer" { 1.1 } else { 1.0 };
        let a = &mut self.civic.utilities.air;
        a.aqi = a.aqi * 0.5 + made * weather * 0.5;
        if a.history.is_empty() {
            a.aqi = made * weather;
        }
        a.sources = src;
        a.highway_traffic = traffic;
        a.worst = a.worst.max(a.aqi);
        a.history.push((self.year, a.aqi));
        if a.history.len() > 180 {
            a.history.remove(0);
        }
        let aqi = a.aqi;
        let was_bad = a.bad_days > 0;
        a.bad_days = if aqi > 100.0 { a.bad_days + 1 } else { 0 };
        let bad_days = a.bad_days;
        if aqi > 100.0 && !was_bad {
            self.log("smog", GOD_ID, None, None, format!("Smog over Eden: the air quality index is {aqi:.0} ({}). The old, the young and anyone living by {HIGHWAY} should stay in.", aqi_band(aqi)), json!({"aqi": aqi}));
        } else if aqi <= 100.0 && was_bad {
            self.log("air_clear", GOD_ID, None, None, format!("The smog has lifted: the air quality index is back to {aqi:.0}."), json!({"aqi": aqi}));
        }
        // Bad air: coughs for the old and the young, worst by the highway; very bad air gets to everyone.
        if aqi > 100.0 {
            let quarters = self.quarter_map();
            let ids: Vec<(AgentId, f64)> = self
                .agents
                .values()
                .filter(|a| a.status == Status::Alive)
                .map(|a| {
                    let frail = a.age_years > 65.0 || a.age_years < 8.0;
                    let road = quarters.get(&a.home).map(|q| ROADSIDE.contains(q)).unwrap_or(false);
                    let p = (aqi - 100.0) / 100.0 * 0.004 * if frail { 2.5 } else { 0.5 } * if road { 1.5 } else { 1.0 };
                    (a.id, p)
                })
                .collect();
            for (id, p) in ids {
                if chance(p) {
                    let (name, home) = (self.name(id), self.agents[&id].home);
                    if let Some(a) = self.agents.get_mut(&id) {
                        a.health = (a.health - 0.12).max(0.05);
                        a.remember("I could hardly breathe in the smog.");
                    }
                    self.log("illness", id, None, Some(home), format!("{name} was taken ill with the smog (AQI {aqi:.0})."), json!({"severity": 0.12, "cause": "air"}));
                } else if aqi > 150.0 {
                    if let Some(a) = self.agents.get_mut(&id) {
                        a.mood = lift(a.mood, -0.01);
                    }
                }
            }
        }
        // A month of bad air: Town Hall fits scrubbers to the power station's chimneys.
        if bad_days >= 30 {
            let by = self.by_mayor();
            let st = self.power_station();
            if self.civic.treasury > SCRUBBER_COST * 1.5 && !self.austerity() && self.civic.utilities.air.scrubbers < 4 {
                let a = &mut self.civic.utilities.air;
                a.scrubbers += 1;
                a.bad_days = 0;
                self.book("power station scrubbers", -SCRUBBER_COST);
                self.log("scrubbers_fitted", GOD_ID, self.civic.mayor, st, format!("After a month of smog, {by} fitted scrubbers to Eden Power Station's chimneys for ${SCRUBBER_COST:.0}: they cut its smoke by 40%."), json!({"cost": SCRUBBER_COST}));
            } else if self.year - self.civic.utilities.air.last_warning > 30.0 / 365.0 {
                self.civic.utilities.air.last_warning = self.year;
                self.log("smog_warning", GOD_ID, self.civic.mayor, None, format!("A month of smog and nothing more Town Hall can do at the chimneys: the rest is {HIGHWAY}, the works and the town itself."), json!({"aqi": aqi}));
            }
        }
    }

    /// Winter on the Danube: the ice grows on cold days and goes in the thaw; while it holds, Eden goes skating.
    pub(super) fn ice_day(&mut self) {
        let winter = self.season() == "winter";
        let mut t = self.civic.utilities.ice.thickness;
        t += if winter {
            if chance(0.08) { -0.1 } else if self.is_rainy() { 0.03 } else { 0.06 } // a mild spell now and then; snow insulates
        } else {
            -0.2
        };
        t = t.clamp(0.0, 1.0);
        let was = self.civic.utilities.ice.frozen;
        let frozen = t >= ICE_COVER || (was && t > ICE_COVER - 0.1);
        self.civic.utilities.ice.thickness = t;
        self.civic.utilities.ice.frozen = frozen;
        if frozen && !was {
            self.civic.utilities.ice.winters_frozen += 1;
            self.log("river_frozen", GOD_ID, None, None, "The Danube has frozen over from bank to bank. The bolder ones are already testing the ice; once it is thick enough, all Eden will be skating.".into(), json!({"ice": t}));
        } else if !frozen && was {
            self.log("river_thawed", GOD_ID, None, None, "The ice on the Danube has broken up and is floating away downstream. Skating is over for this winter.".into(), json!({}));
        }
        if !frozen {
            self.civic.utilities.ice.skaters.clear();
            return;
        }
        // Who goes: the young and the fit most of all, more at weekends; on thin ice only the daring.
        let safe = t >= ICE_SAFE;
        let weekend = self.is_weekend();
        let picks: Vec<AgentId> = self
            .agents
            .values()
            .filter(|a| a.status == Status::Alive && a.jailed_until <= self.year && a.age_years >= 5.0 && a.age_years < 75.0 && a.health > 0.4)
            .filter(|a| {
                let keen = if a.age_years < 30.0 { 1.5 } else if a.age_years > 55.0 { 0.5 } else { 1.0 };
                let bold = if safe { 1.0 } else { a.traits.openness as f64 * 0.25 };
                chance((if weekend { 0.3 } else { 0.1 }) * keen * bold)
            })
            .map(|a| a.id)
            .collect();
        let brigade = self.civic.utilities.fire.founded.is_some() && !self.civic.utilities.fire.staff.is_empty();
        let chief = self.civic.utilities.fire.staff.first().copied();
        for id in &picks {
            if let Some(a) = self.agents.get_mut(id) {
                a.mood = lift(a.mood, 0.08);
                if chance(0.15) {
                    a.remember("I went skating on the frozen Danube.");
                }
            }
            if chance(0.25) {
                self.feel(*id, "joyful");
            }
            if !safe && chance(0.004) {
                // Through the ice.
                let name = self.name(*id);
                if let Some(a) = self.agents.get_mut(id) {
                    a.health = (a.health - 0.3).max(0.05);
                    a.remember("I went through the ice on the Danube. I thought I would die in that cold.");
                }
                self.feel(*id, "scared");
                self.civic.utilities.ice.through_ice += 1;
                let who = if brigade { chief.map(|c| format!("the fire brigade under Chief {}", self.name(c))).unwrap_or("the fire brigade".into()) } else { "skaters with a ladder".into() };
                self.log("through_ice", *id, chief, None, format!("{name} went through thin ice on the Danube and was pulled out, half-frozen, by {who}."), json!({"ice": t}));
            } else if chance(0.01) {
                let name = self.name(*id);
                if let Some(a) = self.agents.get_mut(id) {
                    a.health = (a.health - 0.08).max(0.05);
                }
                self.civic.utilities.ice.falls += 1;
                if chance(0.3) {
                    self.log("skating_fall", *id, None, None, format!("{name} took a hard fall skating on the Danube and limped home."), json!({}));
                }
            }
        }
        // Couples who skate together grow closer; the day is remembered.
        if weekend && picks.len() >= 10 && chance(0.3) {
            let n = picks.len();
            self.log("skating", GOD_ID, None, None, format!("{n} people are out skating on the frozen Danube{}: hot wine on the bank, children pulling sledges, a game of ice hockey off Margaret Island.", if safe { "" } else { ", though the ice is still thin" }), json!({"skaters": n}));
        }
        let ice = &mut self.civic.utilities.ice;
        ice.skated_total += picks.len() as u64;
        ice.skaters = picks;
    }

    pub fn ice_state(&self) -> serde_json::Value {
        let i = &self.civic.utilities.ice;
        json!({"frozen": i.frozen, "thickness": i.thickness, "safe": i.thickness >= ICE_SAFE, "skaters": i.skaters.len(),
               "names": i.skaters.iter().take(12).map(|a| self.name(*a)).collect::<Vec<_>>(),
               "skated_total": i.skated_total, "winters_frozen": i.winters_frozen, "falls": i.falls, "through_ice": i.through_ice})
    }

    pub fn air_state(&self) -> (f64, &'static str) {
        let a = self.civic.utilities.air.aqi;
        (a, aqi_band(a))
    }

    pub fn services_json(&self) -> serde_json::Value {
        let (income, costs, _, _) = self.books(30);
        let line = |v: &[(String, f64)], k: &str| v.iter().filter(|(n, _)| n.contains(k)).map(|(_, a)| a.abs()).sum::<f64>();
        let crew = |s: &[AgentId], chief: &str, hand: &str| s.iter().enumerate().map(|(i, p)| json!({"name": self.name(*p), "role": if i == 0 { chief } else { hand }, "pay": if i == 0 { CHIEF_PAY } else { HAND_PAY }})).collect::<Vec<_>>();
        let w = &self.civic.utilities.waste;
        let b = &w.board;
        let supply = b.capacity * (0.55 + 0.45 * b.condition.clamp(0.0, 1.0)) * (0.5 + 0.5 * b.staff.len() as f64 / BIN_CREW as f64) * if w.landfill >= 1.0 { 0.6 } else { 1.0 };
        let f = &self.civic.utilities.fire;
        let a = &self.civic.utilities.air;
        let pname = |id: u32| self.places.get(id as usize).map(|p| p.name.clone()).unwrap_or_default();
        json!({
            "waste": {
                "founded": b.founded, "station": self.works(WASTE_DEPOT), "capacity": b.capacity, "supply": supply, "demand": b.demand, "collected": b.served,
                "load": if supply > 0.0 { b.demand / supply } else { 0.0 }, "condition": b.condition, "rate": WASTE_RATE, "missed_days": b.outage_days,
                "strained_days": b.strained, "expansions": b.expansions, "next_expansion_cost": (b.capacity * 0.4 / 10.0).ceil() * 10.0 * LORRY_BUILD,
                "landfill": w.landfill, "pits": w.pits, "collected_total": w.collected, "pit_cost": PIT_COST,
                "staff": crew(&b.staff, "depot chief", "bin lorry driver"), "crew_wanted": BIN_CREW,
                "missed": b.dark.iter().map(|q| crate::quarters::NAMES[*q]).collect::<Vec<_>>(),
                "quarters": (0..crate::quarters::NAMES.len()).filter(|q| w.daily.get(*q).copied().unwrap_or(0.0) > 0.0).map(|q| json!({"name": crate::quarters::NAMES[q], "daily": w.daily[q], "pile": w.piles.get(q).copied().unwrap_or(0.0), "days": w.piles.get(q).copied().unwrap_or(0.0) / w.daily[q], "missed": b.dark.contains(&q)})).collect::<Vec<_>>(),
                "history": b.history.iter().map(|(y, d, s)| json!({"year": y, "demand": d, "supply": s})).collect::<Vec<_>>(),
                "money_30d": {"charges": line(&income, "waste collection"), "hauling": line(&costs, "waste department hauling"), "tipping": line(&costs, "waste department tipping"), "wages": line(&costs, "waste department wages"), "upkeep": line(&costs, "waste department upkeep"), "building": line(&costs, "waste department works")},
            },
            "fire": {
                "founded": f.founded, "station": self.works(FIRE_STATION), "engine": f.engine, "engines": f.engines, "fires": f.fires, "saved": f.saved, "lost": f.lost,
                "damage": f.damage, "injured": f.injured, "staff": crew(&f.staff, "fire chief", "firefighter"), "crew_wanted": FIRE_CREW,
                "burning": f.log.iter().filter(|x| x.out > self.year).map(|x| json!({"place": x.place, "name": pname(x.place), "contained": x.contained})).collect::<Vec<_>>(),
                "recent": f.log.iter().rev().take(25).map(|x| json!({"place": x.place, "name": pname(x.place), "year": x.started, "contained": x.contained, "severity": x.severity, "damage": x.damage, "injured": x.injured, "why": x.why})).collect::<Vec<_>>(),
                "money_30d": {"wages": line(&costs, "fire brigade wages"), "upkeep": line(&costs, "fire brigade upkeep"), "engines": line(&costs, "fire brigade engine"), "repairs": line(&costs, "fire repairs"), "building": line(&costs, "fire brigade station")},
            },
            "air": {
                "aqi": a.aqi, "band": aqi_band(a.aqi), "worst": a.worst, "bad_days": a.bad_days, "scrubbers": a.scrubbers, "scrubber_cost": SCRUBBER_COST,
                "highway": HIGHWAY, "highway_traffic": a.highway_traffic, "roadside": ROADSIDE.iter().map(|q| crate::quarters::NAMES[*q]).collect::<Vec<_>>(),
                "sources": a.sources, "history": a.history.iter().map(|(y, v)| json!({"year": y, "aqi": v})).collect::<Vec<_>>(),
            },
        })
    }
}
