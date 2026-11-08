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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Commute {
    #[default]
    Walk,
    Bike,
    Bus,
    Metro,
}

impl Commute {
    fn label(&self) -> &'static str {
        match self {
            Commute::Walk => "walks",
            Commute::Bike => "cycles",
            Commute::Bus => "takes the bus",
            Commute::Metro => "takes the metro",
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
        // The metro line serves about 60% of homes.
        let near_station = (id.wrapping_mul(2654435761) >> 7) % 10 < 6;
        if t.metro_open.is_some() && near_station && a.money > 20.0 {
            return Commute::Metro;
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
        }
    }

    /// Accident risk on the town's streets, multiplied into the accident chance.
    pub(super) fn street_risk(&self, id: AgentId) -> f64 {
        let t = &self.civic.transit;
        let road = if t.roads_built { 0.8 + 0.6 * (1.0 - t.road_quality) } else { 1.0 };
        let traffic = 1.0 + 0.2 * (t.congestion - 0.8).max(0.0);
        match self.commute_of(id) {
            Commute::Metro => 0.7,
            Commute::Bus => 0.85 * road,
            _ => road * traffic,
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
        let (mut road_users, mut bus, mut metro) = (0u32, 0u32, 0u32);
        let mut fares = 0.0;
        for w in &workers {
            let m = self.choose_commute(*w);
            self.civic.transit.modes.insert(*w, m);
            match m {
                Commute::Bus => bus += 1,
                Commute::Metro => metro += 1,
                _ => road_users += 1,
            }
            if weekday {
                let fare = match m {
                    Commute::Bus => BUS_FARE * 2.0,
                    Commute::Metro => METRO_FARE * 2.0,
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
        if self.civic.transit.roads_built {
            // Buses take up road space too, but move far more people.
            let load = road_users as f64 + 0.15 * bus as f64;
            let cap = self.civic.transit.lanes as f64 * 20.0;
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
            let seats = self.civic.transit.buses as f64 * BUS_SEATS;
            if bus as f64 > seats * 0.9 && weekday {
                self.civic.transit.crowded_days += 1;
                if self.civic.transit.crowded_days == 10 {
                    let depot = self.depot();
                    self.log("bus_crowded", GOD_ID, None, depot, format!("Eden's buses are packed: {bus} riders squeezing into seats for {seats:.0}. Commuters are standing in the aisles."), json!({"riders": bus}));
                }
                if self.civic.transit.crowded_days >= 25 && self.civic.treasury > BUS_COST + 3000.0 {
                    self.book("buses", -BUS_COST);
                    self.civic.transit.buses += 1;
                    self.civic.transit.crowded_days = 0;
                    let n = self.civic.transit.buses;
                    let depot = self.depot();
                    self.log("bus_added", GOD_ID, self.civic.mayor, depot, format!("{by} bought another bus for ${BUS_COST:.0} — Eden now runs {n}."), json!({"buses": n}));
                }
            } else {
                self.civic.transit.crowded_days = self.civic.transit.crowded_days.saturating_sub(1);
            }
        }
        // --- Subway ---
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
            "old_mill": self.mill_json(),
            "fares_last_30_days": self.books(30).0.iter().find(|x| x.0 == "transit fares").map(|x| x.1).unwrap_or(0.0),
        })
    }

    pub fn commute_json(&self, id: AgentId) -> serde_json::Value {
        json!(self.civic.transit.modes.get(&id).map(|m| m.label()))
    }
}
