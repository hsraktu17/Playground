//! Getting around Eden. As the town grows, Town Hall builds its transport:
//!
//! * Roads (from 30 people): paved once, then wear out with use. Worn roads mean
//!   potholes, tiring commutes and more accidents; Town Hall repaves them when it
//!   can afford it, and widens them when traffic jams become a daily thing.
//! * Buses (from 70 people): a depot, a fleet sized to the town, drivers hired
//!   from residents, $1 a ride. More buses are added when they get crowded.
//! * The subway (from 100 people, if Town Hall can raise the money): a year of
//!   construction, then the Eden Metro, $2 a ride, quick and safe.
//!
//! Each worker commutes by the best way they can afford: metro, bus, bicycle or
//! on foot. The way they travel changes how tired they get, their mood in
//! traffic, and the risk of an accident on the way.

use super::*;
use serde_json::json;

pub const DEPOT: &str = "Eden Bus Depot";
pub const METRO: &str = "Eden Metro Central Station";
const ROAD_POP: usize = 30;
const BUS_POP: usize = 70;
const METRO_POP: usize = 100;
const ROAD_COST: f64 = 8000.0;
const REPAVE_PER_KM: f64 = 400.0;
const WIDEN_COST: f64 = 10000.0;
const BUS_COST: f64 = 3500.0;
const BUS_SEATS: f64 = 25.0;
const BUS_FARE: f64 = 0.5;
const METRO_COST: f64 = 80000.0;
const METRO_BUILD_DAYS: f64 = 365.0;
const METRO_FARE: f64 = 1.0;
const METRO_UPKEEP: f64 = 60.0;
const DRIVER_PAY: f64 = 6.0;
/// The Danube ferry: cheap boats between the banks, built on its own as soon
/// as the town is big enough, without waiting for the metro.
const FERRY_COST: f64 = 20_000.0;
const FERRY_POP: usize = 30;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Commute {
    #[default]
    Walk,
    Bike,
    Bus,
    Metro,
    Tram,
    Rail,
    Ferry,
}

impl Commute {
    fn label(&self) -> &'static str {
        match self {
            Commute::Walk => "walks",
            Commute::Bike => "cycles",
            Commute::Bus => "takes the bus",
            Commute::Metro => "takes the metro",
            Commute::Tram => "takes the tram",
            Commute::Rail => "takes the HÉV",
            Commute::Ferry => "takes the Danube ferry",
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Transit {
    pub roads_built: bool,
    pub road_km: f64,
    /// 1 = smooth new tarmac, 0 = more pothole than road.
    pub road_quality: f64,
    pub lanes: u32,
    /// Road commuters per unit of capacity (above 1 = jams).
    pub congestion: f64,
    #[serde(default)]
    pub jam_days: u32,
    #[serde(default)]
    pub last_jam_log: f64,
    pub buses: u32,
    pub bus_since: Option<f64>,
    pub drivers: Vec<AgentId>,
    #[serde(default)]
    pub crowded_days: u32,
    /// Metro construction: started when, and how much has been spent.
    pub metro_started: Option<f64>,
    #[serde(default)]
    pub metro_spent: f64,
    pub metro_open: Option<f64>,
    /// How each worker got to work most recently.
    #[serde(default)]
    pub modes: BTreeMap<AgentId, Commute>,
    #[serde(default)]
    pub riders_today: (u32, u32),
    #[serde(default)]
    pub fares_total: f64,
    /// Metro, tram and suburban rail lines (Budapest-style).
    #[serde(default)]
    pub lines: Vec<TransitLine>,
    /// Weekday bus riders, smoothed — sizes the fleet.
    #[serde(default)]
    pub bus_demand: f64,
    /// The mainline railway and Eden Keleti station (railway.rs).
    #[serde(default)]
    pub rail: super::railway::Railway,
    /// Traffic lights and zebra crossings (railway.rs).
    #[serde(default)]
    pub signals: super::railway::Signals,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TransitLine {
    pub id: String,
    pub name: String,
    /// "metro", "tram" or "suburban".
    pub kind: String,
    pub color: String,
    pub stations: Vec<String>,
    /// "planned", "building" or "open".
    pub stage: String,
    pub cost: f64,
    pub build_days: f64,
    #[serde(default)]
    pub spent: f64,
    #[serde(default)]
    pub started: Option<f64>,
    #[serde(default)]
    pub opened: Option<f64>,
    /// Riders a day it can carry comfortably.
    pub capacity: u32,
    #[serde(default)]
    pub riders_today: u32,
    /// Population at which Town Hall will consider building it.
    pub needs_pop: usize,
}

/// Eden's network plan, in the order Town Hall builds it.
fn network_plan() -> Vec<TransitLine> {
    let l = |id: &str, name: &str, kind: &str, color: &str, st: &[&str], cost: f64, days: f64, cap: u32, pop: usize| TransitLine {
        id: id.into(), name: name.into(), kind: kind.into(), color: color.into(), stations: st.iter().map(|x| x.to_string()).collect(), stage: "planned".into(), cost, build_days: days, capacity: cap, needs_pop: pop, ..Default::default()
    };
    vec![
        l("M1", "Millennium Line", "metro", "yellow", &["Founders' Square", "Andrássy Avenue", "Opera", "Oktogon", "Heroes' Square", "City Park"], METRO_COST, METRO_BUILD_DAYS, 150, METRO_POP),
        l("M2", "Danube Line", "metro", "red", &["Castle Hill", "Batthyány Square", "Kossuth Square", "Founders' Square", "Astoria", "Keleti"], 150_000.0, 300.0, 160, 180),
        l("4/6", "Grand Ring Tram", "tram", "yellow", &["Margaret Bridge", "Jászai Mari Square", "Oktogon", "Blaha Lujza Square", "Corvin", "Petőfi Bridge"], 60_000.0, 150.0, 140, 220),
        l("M3", "North–South Line", "metro", "blue", &["Újpest", "Lehel Market", "Founders' Square", "Kálvin Square", "Corvin", "Kőbánya"], 180_000.0, 330.0, 170, 280),
        l("H5", "HÉV Suburban Railway", "suburban", "green", &["Batthyány Square", "Óbuda", "Old Mill Workshop", "Eden Airport"], 120_000.0, 240.0, 120, 320),
        l("D11", "Danube Ferry", "ferry", "cyan", &["Rómaifürdő", "Margaret Island", "Batthyány Square", "Vigadó Square", "Fővám Square", "Csepel"], FERRY_COST, 60.0, 80, FERRY_POP),
        l("M4", "Buda–Pest Line", "metro", "green", &["Buda Villas", "Gellért Hill", "Liberty Bridge", "Fővám Square", "Kálvin Square", "Keleti"], 200_000.0, 360.0, 170, 380),
    ]
}

/// Share of homes within walking distance of a station, by metro lines open.
fn metro_coverage(n: usize) -> f64 {
    [0.0, 0.6, 0.75, 0.86, 0.94][n.min(4)]
}

impl World {
    /// Today's weather: about one day in four is wet.
    pub fn is_rainy(&self) -> bool {
        (self.day_number() as u64).wrapping_mul(2246822519) >> 5 & 3 == 0
    }

    pub fn season(&self) -> &'static str {
        ["winter", "spring", "summer", "autumn"][(((self.year.fract() * 12.0) as usize + 1) / 3) % 4]
    }

    pub fn is_driver(&self, id: AgentId) -> bool {
        self.civic.transit.drivers.contains(&id)
    }

    /// How someone gets to work today.
    fn choose_commute(&self, id: AgentId) -> Commute {
        let t = &self.civic.transit;
        let Some(a) = self.agents.get(&id) else { return Commute::Walk };
        // Each metro line opened brings a station closer to more homes.
        let spot = ((id.wrapping_mul(2654435761) >> 7) % 1000) as f64 / 1000.0;
        let metros = t.lines.iter().filter(|l| l.kind == "metro" && l.stage == "open").count();
        let metros = if metros == 0 && t.metro_open.is_some() { 1 } else { metros };
        if spot < metro_coverage(metros) && a.money > 20.0 {
            return Commute::Metro;
        }
        let open = |k: &str| t.lines.iter().any(|l| l.kind == k && l.stage == "open");
        // The Grand Ring tram serves the inner districts, the HÉV the edge of town.
        let spot2 = ((id.wrapping_mul(97531) >> 5) % 1000) as f64 / 1000.0;
        if open("tram") && spot2 < 0.5 && a.money > 10.0 {
            return Commute::Tram;
        }
        // Riverside homes take the ferry across the Danube on dry days.
        if open("ferry") && (0.5..0.62).contains(&spot2) && a.money > 5.0 && !self.is_rainy() {
            return Commute::Ferry;
        }
        if open("suburban") && spot2 >= 0.62 && a.money > 15.0 {
            return Commute::Rail;
        }
        let bike = self.owns(id, Field::Transport);
        let buses_running = t.buses > 0 && !t.drivers.is_empty();
        // Each person has their own tipping point: traffic, bad roads, rain and age
        // push more of them onto the bus.
        let rainy = self.is_rainy();
        let me = ((id.wrapping_mul(40503) >> 3) % 1000) as f64 / 1000.0;
        let pull = 0.1 + 0.6 * (t.congestion - 0.7).max(0.0) + 0.5 * (1.0 - t.road_quality) + if rainy { 0.25 } else { 0.0 } + if a.age_years >= 50.0 { 0.3 } else { 0.0 };
        if buses_running && a.money > 10.0 && (!bike || me < pull) {
            return Commute::Bus;
        }
        if bike { Commute::Bike } else { Commute::Walk }
    }

    pub fn commute_of(&self, id: AgentId) -> Commute {
        self.civic.transit.modes.get(&id).copied().unwrap_or(if self.owns(id, Field::Transport) { Commute::Bike } else { Commute::Walk })
    }

    /// How tiring the trip to work is, multiplied into work fatigue.
    pub(super) fn commute_fatigue(&self, id: AgentId) -> f32 {
        let t = &self.civic.transit;
        let road = if t.roads_built { 1.0 + 0.25 * (1.0 - t.road_quality) as f32 } else { 1.1 };
        let jam = 1.0 + 0.15 * (t.congestion as f32 - 1.0).max(0.0);
        match self.commute_of(id) {
            Commute::Walk => road,
            Commute::Bike => 0.7 * road * jam.min(1.1),
            Commute::Bus => 0.8 * jam,
            Commute::Metro => 0.6,
            Commute::Tram => 0.75,
            Commute::Rail => 0.65,
            Commute::Ferry => 0.55,
        }
    }

    /// Accident risk on the town's streets, multiplied into the accident chance.
    pub(super) fn street_risk(&self, id: AgentId) -> f64 {
        let t = &self.civic.transit;
        let road = if t.roads_built { 0.8 + 0.6 * (1.0 - t.road_quality) } else { 1.0 };
        let traffic = 1.0 + 0.2 * (t.congestion - 0.8).max(0.0);
        match self.commute_of(id) {
            Commute::Metro | Commute::Rail => 0.7,
            Commute::Ferry => 0.6,
            Commute::Tram => 0.8,
            Commute::Bus => 0.85 * road * self.signal_risk(false),
            Commute::Walk => road * traffic * self.signal_risk(true),
            Commute::Bike => road * traffic * self.signal_risk(false),
        }
    }

    pub(super) fn transit_day(&mut self) {
        let pop = self.alive_count();
        let th = self.town_hall_place();
        let by = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        let places = self.places.len() as f64;
        // --- Roads ---
        if !self.civic.transit.roads_built {
            if pop >= ROAD_POP && self.civic.treasury > ROAD_COST + 2000.0 {
                let km = (places * 0.5).round();
                let road_cost = ROAD_COST * self.works_discount();
                self.book("roads", -road_cost);
                let t = &mut self.civic.transit;
                t.roads_built = true;
                t.road_km = km;
                t.road_quality = 1.0;
                t.lanes = 2;
                self.log("road_built", GOD_ID, self.civic.mayor, th, format!("{by} paved Eden's first proper roads: {km:.0} km of tarmac joining every street, for ${ROAD_COST:.0}. No more mud on the way to work."), json!({"km": km}));
            }
        } else {
            let km_target = (places * 0.5).round();
            if km_target > self.civic.transit.road_km {
                // New places get a road.
                let add = km_target - self.civic.transit.road_km;
                self.book("roads", -add * REPAVE_PER_KM * self.works_discount());
                self.civic.transit.road_km = km_target;
            }
        }
        // Commutes (weekdays): who travels how, and fares.
        let weekday = !self.is_weekend();
        let workers: Vec<AgentId> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.workplace.is_some() && a.jailed_until <= self.year && !self.in_rehab(a.id) && !self.on_pub_patrol(a.id))
            .map(|a| a.id)
            .collect();
        self.network_migrate();
        let (mut road_users, mut bus, mut metro) = (0u32, 0u32, 0u32);
        let mut fares = 0.0;
        let open_metros: Vec<usize> = (0..self.civic.transit.lines.len()).filter(|&i| self.civic.transit.lines[i].kind == "metro" && self.civic.transit.lines[i].stage == "open").collect();
        for l in self.civic.transit.lines.iter_mut() {
            l.riders_today = 0;
        }
        for w in &workers {
            let m = self.choose_commute(*w);
            self.civic.transit.modes.insert(*w, m);
            let line = match m {
                Commute::Metro if !open_metros.is_empty() => Some(open_metros[((*w).wrapping_mul(40503) >> 4) as usize % open_metros.len()]),
                Commute::Tram => self.civic.transit.lines.iter().position(|l| l.kind == "tram" && l.stage == "open"),
                Commute::Rail => self.civic.transit.lines.iter().position(|l| l.kind == "suburban" && l.stage == "open"),
                Commute::Ferry => self.civic.transit.lines.iter().position(|l| l.kind == "ferry" && l.stage == "open"),
                _ => None,
            };
            if let Some(li) = line {
                self.civic.transit.lines[li].riders_today += 1;
            }
            match m {
                Commute::Bus => bus += 1,
                Commute::Metro | Commute::Tram | Commute::Rail | Commute::Ferry => metro += 1,
                _ => road_users += 1,
            }
            if weekday {
                let fare = match m {
                    Commute::Bus | Commute::Tram | Commute::Ferry => BUS_FARE * 2.0,
                    Commute::Metro | Commute::Rail => METRO_FARE * 2.0,
                    _ => 0.0,
                };
                if fare > 0.0 {
                    if let Some(a) = self.agents.get_mut(w) {
                        a.money -= fare;
                        *a.spending.entry("transport".into()).or_default() += fare;
                    }
                    fares += fare;
                }
            }
        }
        self.civic.transit.modes.retain(|k, _| workers.contains(k));
        if fares > 0.0 {
            self.book("transit fares", fares);
            self.civic.transit.fares_total += fares;
        }
        self.civic.transit.riders_today = (bus, metro);
        self.railway_and_signals_day(road_users);
        self.seaport_day();
        self.farms_day();
        if self.civic.transit.roads_built {
            // Buses take up road space too, but move far more people.
            let load = road_users as f64 + 0.15 * bus as f64;
            let cap = self.civic.transit.lanes as f64 * 20.0 * self.signal_flow();
            self.civic.transit.congestion = load / cap;
            let wear = 0.0005 * (0.5 + self.civic.transit.congestion) + 0.0001 * self.civic.transit.buses as f64;
            self.civic.transit.road_quality = (self.civic.transit.road_quality - wear).max(0.0);
            // Traffic jams.
            if self.civic.transit.congestion > 1.0 && weekday {
                self.civic.transit.jam_days += 1;
                if self.year - self.civic.transit.last_jam_log > 30.0 / 365.0 {
                    self.civic.transit.last_jam_log = self.year;
                    self.log("traffic_jam", GOD_ID, None, th, format!("Rush-hour traffic jammed Eden's main road again — {road_users} people trying to fit on {} lanes.", self.civic.transit.lanes), json!({"congestion": self.civic.transit.congestion}));
                }
                // Stuck in traffic sours the morning.
                for w in &workers {
                    if matches!(self.commute_of(*w), Commute::Walk | Commute::Bike) && chance(0.3) {
                        if let Some(a) = self.agents.get_mut(w) {
                            a.mood = (a.mood - 0.02).max(0.0);
                        }
                    }
                }
            } else if self.civic.transit.congestion < 0.8 {
                self.civic.transit.jam_days = self.civic.transit.jam_days.saturating_sub(1);
            }
            if self.civic.transit.jam_days >= 40 && self.civic.treasury > WIDEN_COST + 5000.0 {
                self.book("roads", -WIDEN_COST * self.works_discount());
                self.civic.transit.lanes += 1;
                self.civic.transit.jam_days = 0;
                let l = self.civic.transit.lanes;
                self.log("road_widened", GOD_ID, self.civic.mayor, th, format!("{by} widened the main road to {l} lanes for ${WIDEN_COST:.0} after weeks of traffic jams."), json!({"lanes": l}));
            }
            // Repaving.
            let q = self.civic.transit.road_quality;
            if q < 0.55 {
                let cost = REPAVE_PER_KM * self.civic.transit.road_km * self.works_discount();
                if self.civic.treasury > cost + 3000.0 {
                    self.book("road repairs", -cost);
                    self.civic.transit.road_quality = 1.0;
                    self.log("road_repaved", GOD_ID, self.civic.mayor, th, format!("Road crews repaved all {:.0} km of Eden's roads (${cost:.0}). The potholes are gone.", self.civic.transit.road_km), json!({"cost": cost}));
                } else if chance(0.02) {
                    self.log("potholes", GOD_ID, None, th, format!("Eden's roads are crumbling (condition {:.0}%) and Town Hall can't afford to fix them — cyclists curse the potholes.", q * 100.0), json!({"quality": q}));
                }
            }
        }
        // --- Buses ---
        if self.civic.transit.buses == 0 {
            if pop >= BUS_POP && self.civic.transit.roads_built && self.civic.treasury > BUS_COST * 3.0 + 3000.0 {
                self.ensure_named(DEPOT, PlaceKind::Office, "Eden Bus Depot opens by the main road, with a yard for the town's new buses.");
                let n = ((pop as f64) / 35.0).ceil().max(2.0) as u32;
                self.book("buses", -BUS_COST * n as f64);
                self.civic.transit.buses = n;
                self.civic.transit.bus_since = Some(self.year);
                self.hire_drivers();
                let names = self.civic.transit.drivers.iter().map(|d| self.name(*d)).collect::<Vec<_>>().join(", ");
                let depot = self.depot();
                let crew = if names.is_empty() { " Town Hall is still looking for drivers.".to_string() } else { format!(" Drivers: {names}.") };
                self.log("bus_launched", GOD_ID, self.civic.mayor, depot, format!("{by} launched the Eden Bus Service: {n} buses running from the depot to every street, 50¢ a ride.{crew}"), json!({"buses": n}));
            }
        } else {
            self.hire_drivers();
            // Driver wages.
            let pay: Vec<AgentId> = self.civic.transit.drivers.clone();
            for d in pay {
                self.book("bus drivers", -DRIVER_PAY);
                if let Some(a) = self.agents.get_mut(&d) {
                    a.money += DRIVER_PAY;
                }
            }
            if self.civic.transit.metro_open.is_some() {
                self.book("metro upkeep", -METRO_UPKEEP);
            }
            // Bus upkeep.
            self.book("bus upkeep", -1.5 * self.civic.transit.buses as f64);
            // The fleet follows demand: enough buses for weekday riders to sit.
            if weekday {
                let d = &mut self.civic.transit.bus_demand;
                *d = if *d <= 0.0 { bus as f64 } else { *d * 0.9 + bus as f64 * 0.1 };
            }
            let seats = self.civic.transit.buses as f64 * BUS_SEATS;
            let want = (self.civic.transit.bus_demand / (BUS_SEATS * 0.85)).ceil() as u32;
            if bus as f64 > seats && weekday {
                self.civic.transit.crowded_days += 1;
                if self.civic.transit.crowded_days % 20 == 1 {
                    let depot = self.depot();
                    self.log("bus_crowded", GOD_ID, None, depot, format!("Eden's buses are packed: {bus} riders squeezing into seats for {seats:.0}. Commuters are standing in the aisles."), json!({"riders": bus}));
                }
            }
            // Once a week Town Hall buys what's missing (up to 4 at a time).
            if (self.day_number() as u64) % 7 == 0 && want > self.civic.transit.buses {
                let add = (want - self.civic.transit.buses).min(4);
                let cost = BUS_COST * add as f64;
                if self.civic.treasury > cost + 20_000.0 {
                    self.book("buses", -cost);
                    self.civic.transit.buses += add;
                    self.civic.transit.crowded_days = 0;
                    let n = self.civic.transit.buses;
                    let depot = self.depot();
                    self.log("bus_added", GOD_ID, self.civic.mayor, depot, format!("{by} bought {add} more bus{} for ${cost:.0} — Eden now runs {n}, enough seats for {:.0} riders.", if add == 1 { "" } else { "es" }, n as f64 * BUS_SEATS), json!({"buses": n}));
                }
            }
        }
        self.lines_day();
        // --- Subway (M1) ---
        if self.civic.transit.metro_open.is_none() {
            match self.civic.transit.metro_started {
                None => {
                    let busy = self.civic.transit.congestion > 0.9 || self.civic.transit.crowded_days > 5;
                    if pop >= METRO_POP && busy && self.civic.treasury > METRO_COST * 0.5 + 10000.0 {
                        self.civic.transit.metro_started = Some(self.year);
                        self.log("metro_approved", GOD_ID, self.civic.mayor, th, format!("{by} broke ground on the Eden Metro: an underground line under Market Street, about a year of digging and ${METRO_COST:.0}."), json!({}));
                    }
                }
                Some(since) => {
                    let daily = METRO_COST / METRO_BUILD_DAYS;
                    if self.civic.treasury > daily + 2000.0 {
                        // Old Mill materials make each day's work cheaper.
                        self.book("metro construction", -daily * self.works_discount());
                        self.civic.transit.metro_spent += daily;
                    } else if chance(0.03) {
                        self.log("metro_stalled", GOD_ID, None, th, format!("Work on the Eden Metro stalled — Town Hall has run short of money ({:.0}% built).", 100.0 * self.civic.transit.metro_spent / METRO_COST), json!({}));
                    }
                    let pct = self.civic.transit.metro_spent / METRO_COST;
                    let half = (self.year - since) * 365.0;
                    if (half as u64) % 120 == 0 && half >= 1.0 && pct < 1.0 && chance(0.5) {
                        self.log("metro_progress", GOD_ID, None, th, format!("Eden Metro tunnelling is {:.0}% done.", pct * 100.0), json!({"pct": pct}));
                    }
                    if pct >= 1.0 {
                        self.ensure_named(METRO, PlaceKind::Office, "Eden Metro Central Station opens under Market Street.");
                        self.civic.transit.metro_open = Some(self.year);
                        if let Some(m1) = self.civic.transit.lines.first_mut() {
                            m1.stage = "open".into();
                            m1.opened = Some(self.year);
                            m1.spent = m1.cost;
                        }
                        let st = self.metro_station();
                        self.log("metro_opened", GOD_ID, self.civic.mayor, st, format!("The Eden Metro is open! Trains under Market Street every few minutes, ${METRO_FARE:.0} a ride — the fastest, safest way across town, serving most neighbourhoods."), json!({}));
                        if let Some(m) = self.civic.mayor {
                            self.feel(m, "proud");
                        }
                    }
                }
            }
        }
    }

    /// Once: set up the network plan, with the metro Eden already has as M1.
    fn network_migrate(&mut self) {
        if !self.civic.transit.lines.is_empty() {
            // Networks planned before the ferry existed get it added.
            if !self.civic.transit.lines.iter().any(|l| l.kind == "ferry") {
                if let Some(f) = network_plan().into_iter().find(|l| l.kind == "ferry") {
                    let at = self.civic.transit.lines.len().min(5);
                    self.civic.transit.lines.insert(at, f);
                }
            }
            return;
        }
        let t = &mut self.civic.transit;
        t.lines = network_plan();
        let m1 = &mut t.lines[0];
        if let Some(o) = t.metro_open {
            m1.stage = "open".into();
            m1.opened = Some(o);
            m1.spent = m1.cost;
            m1.started = t.metro_started;
        } else if t.metro_started.is_some() {
            m1.stage = "building".into();
            m1.started = t.metro_started;
            m1.spent = t.metro_spent;
        }
    }

    /// New lines: Town Hall builds the next one in the plan when the town is
    /// big enough and the trains (or buses) are full, one at a time.
    fn lines_day(&mut self) {
        let th = self.town_hall_place();
        let by = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        let pop = self.alive_count();
        self.ferry_day(&by, th, pop);
        // M1 is still built the old way (transit_day's subway section).
        let Some(i) = (1..self.civic.transit.lines.len()).find(|&i| self.civic.transit.lines[i].stage != "open" && self.civic.transit.lines[i].kind != "ferry") else { return };
        let l = self.civic.transit.lines[i].clone();
        let what = match l.kind.as_str() { "ferry" => "ferry line", "tram" => "tram line", "suburban" => "suburban railway", _ => "metro line" };
        if l.stage == "planned" {
            if self.civic.transit.metro_open.is_none() || pop < l.needs_pop {
                return;
            }
            let t = &self.civic.transit;
            let rail_full = t.lines.iter().filter(|x| x.stage == "open").any(|x| x.riders_today as f64 > x.capacity as f64 * 0.85);
            let busy = rail_full || t.crowded_days > 5 || t.congestion > 0.9 || pop >= l.needs_pop + 60;
            if busy && self.civic.treasury > l.cost * 0.5 + 20_000.0 {
                let lm = &mut self.civic.transit.lines[i];
                lm.stage = "building".into();
                lm.started = Some(self.year);
                self.log("line_approved", GOD_ID, self.civic.mayor, th, format!("{by} approved {} — the {} ({what}, {} stations: {}), about {:.0} days of work and ${:.0}.", l.id, l.name, l.stations.len(), l.stations.join(" – "), l.build_days, l.cost), json!({"line": l.id}));
            }
            return;
        }
        let daily = l.cost / l.build_days;
        if self.civic.treasury > daily + 5000.0 {
            self.book("transit construction", -daily * self.works_discount());
            self.civic.transit.lines[i].spent += daily;
        } else if chance(0.03) {
            self.log("line_stalled", GOD_ID, None, th, format!("Work on {} stalled — Town Hall is short of money ({:.0}% built).", l.id, 100.0 * l.spent / l.cost), json!({"line": l.id}));
        }
        let lm = &self.civic.transit.lines[i];
        let pct = lm.spent / lm.cost;
        let days = ((self.year - lm.started.unwrap_or(self.year)) * 365.0) as u64;
        if days > 0 && days % 90 == 0 && pct < 1.0 && chance(0.5) {
            self.log("line_progress", GOD_ID, None, th, format!("{} {} is {:.0}% built.", l.id, l.name, pct * 100.0), json!({"line": l.id, "pct": pct}));
        }
        if pct >= 1.0 {
            let lm = &mut self.civic.transit.lines[i];
            lm.stage = "open".into();
            lm.opened = Some(self.year);
            let st = self.metro_station();
            let fare = if l.kind == "tram" { BUS_FARE } else { METRO_FARE };
            self.log("line_opened", GOD_ID, self.civic.mayor, st, format!("{} {} is open! {} stations from {} to {}, ${fare:.2} a ride.", l.id, l.name, l.stations.len(), l.stations.first().cloned().unwrap_or_default(), l.stations.last().cloned().unwrap_or_default()), json!({"line": l.id}));
            if let Some(m) = self.civic.mayor {
                self.feel(m, "proud");
            }
        }
    }

    /// The Danube ferry: Town Hall buys boats and builds piers once the town
    /// reaches FERRY_POP, independent of the metro queue.
    fn ferry_day(&mut self, by: &str, th: Option<u32>, pop: usize) {
        let Some(i) = self.civic.transit.lines.iter().position(|l| l.kind == "ferry") else { return };
        let l = self.civic.transit.lines[i].clone();
        match l.stage.as_str() {
            "planned" => {
                if pop >= l.needs_pop && self.civic.treasury > l.cost * 0.5 + 5000.0 {
                    let lm = &mut self.civic.transit.lines[i];
                    lm.stage = "building".into();
                    lm.started = Some(self.year);
                    self.log("line_approved", GOD_ID, self.civic.mayor, th, format!("{by} approved {} — the {}: boats and {} piers along the Danube ({}), about {:.0} days of work and ${:.0}.", l.id, l.name, l.stations.len(), l.stations.join(" – "), l.build_days, l.cost), json!({"line": l.id}));
                }
            }
            "building" => {
                let daily = l.cost / l.build_days;
                if self.civic.treasury > daily + 2000.0 {
                    self.book("transit construction", -daily * self.works_discount());
                    self.civic.transit.lines[i].spent += daily;
                }
                if self.civic.transit.lines[i].spent >= l.cost {
                    let lm = &mut self.civic.transit.lines[i];
                    lm.stage = "open".into();
                    lm.opened = Some(self.year);
                    self.log("line_opened", GOD_ID, self.civic.mayor, th, format!("{} {} is running! Boats cross the Danube between {} piers, from {} to {}, ${BUS_FARE:.2} a ride.", l.id, l.name, l.stations.len(), l.stations.first().cloned().unwrap_or_default(), l.stations.last().cloned().unwrap_or_default()), json!({"line": l.id}));
                }
            }
            _ => {}
        }
    }

    fn depot(&self) -> Option<u32> {
        self.places.iter().find(|p| p.name == DEPOT).map(|p| p.id)
    }

    fn metro_station(&self) -> Option<u32> {
        self.places.iter().find(|p| p.name == METRO).map(|p| p.id)
    }

    fn town_hall_place(&self) -> Option<u32> {
        Some(self.town_hall())
    }

    /// One driver per bus, hired from residents in low-rank or no work.
    fn hire_drivers(&mut self) {
        self.civic.transit.drivers.retain(|d| self.agents.get(d).map(|a| a.alive()).unwrap_or(false));
        let Some(depot) = self.depot() else { return };
        while (self.civic.transit.drivers.len() as u32) < self.civic.transit.buses {
            // Jobless people first, then the lowest-ranked workers; steady ones preferred.
            let Some(d) = self
                .agents
                .values()
                .filter(|a| a.alive() && a.is_adult() && a.age_years < 60.0 && a.business.is_none() && a.job_rank <= 2 && !self.is_official(a.id) && !self.is_venture_owner(a.id) && !self.is_company_staff(a.id) && !self.in_jail(a.id) && !self.in_rehab(a.id) && !self.civic.politics.council.contains(&a.id) && !self.civic.students.contains_key(&a.id))
                .filter(|a| a.workplace.map(|w| !self.civic.owners.contains_key(&w)).unwrap_or(true))
                .max_by(|x, y| {
                    let k = |a: &Agent| (if a.workplace.is_none() { 2.0 } else { 0.0 }) - a.job_rank as f32 * 0.5 + a.traits.conscientiousness;
                    k(x).total_cmp(&k(y))
                })
                .map(|a| a.id)
            else {
                return;
            };
            self.civic.transit.drivers.push(d);
            if let Some(a) = self.agents.get_mut(&d) {
                a.workplace = Some(depot);
                a.job_rank = 1;
                a.remember("I got a job driving one of Eden's buses.");
            }
            if self.civic.transit.bus_since.map(|s| self.year - s > 0.01).unwrap_or(false) {
                let n = self.name(d);
                self.log("hired", d, None, Some(depot), format!("{n} was hired to drive an Eden bus."), json!({}));
            }
        }
        for d in self.civic.transit.drivers.clone() {
            if let Some(a) = self.agents.get_mut(&d) {
                a.workplace = Some(depot);
            }
        }
    }

    pub(super) fn transit_lines(&self, me: AgentId) -> String {
        if self.is_driver(me) {
            return "You drive one of Eden's buses.\n".into();
        }
        if self.mill_crew(me) {
            return "You work on the town crew at the Old Mill Workshop, repairing bikes and making materials for public works.\n".into();
        }
        match self.civic.transit.modes.get(&me) {
            Some(Commute::Bus) => "You take the bus to work ($1 a day).\n".into(),
            Some(Commute::Metro) => "You take the metro to work ($2 a day).\n".into(),
            Some(Commute::Tram) => "You take the Grand Ring tram to work ($1 a day).\n".into(),
            Some(Commute::Rail) => "You take the HÉV suburban train to work ($2 a day).\n".into(),
            Some(Commute::Ferry) => "You take the Danube ferry across the river to work ($1 a day), watching the bridges go by.\n".into(),
            Some(Commute::Walk) if self.civic.transit.road_quality < 0.4 && self.civic.transit.roads_built => "You walk to work on potholed roads.\n".into(),
            _ => String::new(),
        }
    }

    pub fn transit_json(&self) -> serde_json::Value {
        let t = &self.civic.transit;
        let mut counts: BTreeMap<&str, u32> = BTreeMap::new();
        for m in t.modes.values() {
            *counts.entry(m.label()).or_default() += 1;
        }
        let stage = if t.metro_open.is_some() {
            "open"
        } else if t.metro_started.is_some() {
            "under construction"
        } else {
            "not yet"
        };
        json!({
            "population": self.alive_count(),
            "roads": {"built": t.roads_built, "km": t.road_km, "condition": t.road_quality, "lanes": t.lanes, "congestion": t.congestion, "jam_days": t.jam_days, "built_at_population": ROAD_POP},
            "bus": {"running": t.buses > 0, "buses": t.buses, "since": t.bus_since, "drivers": t.drivers.iter().map(|d| self.name(*d)).collect::<Vec<_>>(), "riders_today": t.riders_today.0, "seats": t.buses as f64 * BUS_SEATS, "fare": BUS_FARE, "starts_at_population": BUS_POP},
            "metro": {"stage": stage, "started": t.metro_started, "built_pct": t.metro_spent / METRO_COST, "opened": t.metro_open, "riders_today": t.riders_today.1, "fare": METRO_FARE, "cost": METRO_COST, "starts_at_population": METRO_POP},
            "commutes": counts,
            "lines": t.lines.iter().map(|l| json!({"id": l.id, "name": l.name, "kind": l.kind, "color": l.color, "stage": l.stage, "stations": l.stations, "riders_today": l.riders_today, "capacity": l.capacity, "built_pct": (l.spent / l.cost).min(1.0), "opened": l.opened, "started": l.started, "cost": l.cost, "needs_population": l.needs_pop})).collect::<Vec<_>>(),
            "bus_target": (t.bus_demand / (BUS_SEATS * 0.85)).ceil(),
            "old_mill": self.mill_json(),
            "fares_last_30_days": self.books(30).0.iter().find(|x| x.0 == "transit fares").map(|x| x.1).unwrap_or(0.0),
        })
    }

    pub fn commute_json(&self, id: AgentId) -> serde_json::Value {
        json!(self.civic.transit.modes.get(&id).map(|m| m.label()))
    }
}
