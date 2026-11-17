//! The railway, and the signals on Eden's streets.
//!
//! * Railway (from 130 people, when Town Hall can fund it): eight months of
//!   track-laying out past the M0, then Eden Keleti Railway Station. Mainline
//!   trains run to the capital every day: visitors arrive (and spend in the
//!   town's cafés, shops and hotels), residents take weekend day trips, and
//!   firms in the works quarters save money sending goods by rail freight.
//!   Snow on the points or a signal fault delays trains. The station road
//!   crosses the tracks at a level crossing; after a near miss Town Hall
//!   puts up barriers.
//! * Traffic lights and zebra crossings (from 50 people, once roads exist):
//!   Town Hall signals the busiest junctions a few at a time, faster after
//!   crashes. Lights make junctions safer and keep traffic moving; crossings
//!   protect people on foot. Lamps fail now and then and are mended, and in
//!   a blackout the lights go dark and the junctions get dangerous.
//!
//! All rule-based.

use super::*;
use serde_json::json;

pub const RAIL_STATION: &str = "Eden Keleti Railway Station";
const RAIL_POP: usize = 130;
const RAIL_COST: f64 = 90_000.0;
const RAIL_DAYS: f64 = 240.0;
const RAIL_CREW: usize = 4;
/// What each visitor's ticket leaves with the town (station fee).
const STATION_FEE: f64 = 1.0;
/// A return day trip to the capital.
const DAY_TRIP: f64 = 12.0;
const RAIL_UPKEEP: f64 = 25.0;
const BARRIER_COST: f64 = 4_000.0;

const SIGNAL_POP: usize = 50;
const LIGHT_COST: f64 = 1_200.0;
const CROSSING_COST: f64 = 300.0;
/// Upkeep per set of lights a day.
const LIGHT_UPKEEP: f64 = 0.4;
const LAMP_FIX: f64 = 80.0;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Railway {
    /// "" (not yet), "building" or "open".
    #[serde(default)]
    pub stage: String,
    #[serde(default)]
    pub started: Option<f64>,
    #[serde(default)]
    pub opened: Option<f64>,
    #[serde(default)]
    pub spent: f64,
    #[serde(default)]
    pub staff: Vec<AgentId>,
    #[serde(default)]
    pub trains_today: u32,
    #[serde(default)]
    pub delayed_today: u32,
    #[serde(default)]
    pub delay_reason: String,
    #[serde(default)]
    pub visitors_today: u32,
    #[serde(default)]
    pub trippers_today: u32,
    #[serde(default)]
    pub passengers_total: u64,
    #[serde(default)]
    pub freight_today: f64,
    #[serde(default)]
    pub freight_total: f64,
    #[serde(default)]
    pub fares_total: f64,
    /// Barriers at the level crossing on the station road.
    #[serde(default)]
    pub barriers: bool,
    #[serde(default)]
    pub near_misses: u32,
    #[serde(default)]
    pub last_delay_log: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Signals {
    /// Junctions on Eden's roads.
    #[serde(default)]
    pub junctions: u32,
    /// Junctions with traffic lights, and how many sets are broken.
    #[serde(default)]
    pub lights: u32,
    #[serde(default)]
    pub faulty: u32,
    /// Zebra crossings.
    #[serde(default)]
    pub crossings: u32,
    /// The lights are out today (a blackout).
    #[serde(default)]
    pub dark_today: bool,
    #[serde(default)]
    pub crashes: u32,
    #[serde(default)]
    pub crashes_30: Vec<f64>,
    #[serde(default)]
    pub first_lights: Option<f64>,
    #[serde(default)]
    pub last_install: f64,
    #[serde(default)]
    pub last_dark_log: f64,
}

impl World {
    /// Share of junctions whose lights are working today.
    fn light_cover(&self) -> f64 {
        let s = &self.civic.transit.signals;
        if s.junctions == 0 || s.dark_today {
            return 0.0;
        }
        (s.lights.saturating_sub(s.faulty)) as f64 / s.junctions as f64
    }

    fn crossing_cover(&self) -> f64 {
        let s = &self.civic.transit.signals;
        if s.junctions == 0 {
            return 0.0;
        }
        (s.crossings as f64 / s.junctions as f64).min(1.0)
    }

    /// Street-accident multiplier from lights and crossings (and dark lights in a blackout).
    pub(super) fn signal_risk(&self, on_foot: bool) -> f64 {
        let s = &self.civic.transit.signals;
        let dark = if s.dark_today && s.lights > 0 { 1.25 } else { 1.0 };
        let cross = if on_foot { 0.25 * self.crossing_cover() } else { 0.0 };
        dark * (1.0 - 0.3 * self.light_cover() - cross)
    }

    /// How much more traffic the roads carry with junctions under signals.
    pub(super) fn signal_flow(&self) -> f64 {
        1.0 + 0.15 * self.light_cover()
    }

    pub(super) fn rail_open(&self) -> bool {
        self.civic.transit.rail.stage == "open"
    }

    /// Daily, from transit_day.
    pub(super) fn railway_and_signals_day(&mut self, road_users: u32) {
        self.signals_day(road_users);
        self.railway_day();
    }

    // ---------- signals ----------

    fn signals_day(&mut self, road_users: u32) {
        let pop = self.alive_count();
        if !self.civic.transit.roads_built || pop < SIGNAL_POP {
            return;
        }
        let th = self.town_hall();
        let by = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        let year = self.year;
        let junctions = (self.civic.transit.road_km / 1.5).round().max(4.0) as u32;
        let dark = !self.civic.utilities.power.dark.is_empty();
        let congestion = self.civic.transit.congestion;
        {
            let s = &mut self.civic.transit.signals;
            s.junctions = junctions;
            s.dark_today = dark;
            s.crashes_30.retain(|y| year - y < 30.0 / 365.0);
        }
        let s = self.civic.transit.signals.clone();
        // ---- Installing: the busiest junctions first, a few at a time. ----
        let recent = s.crashes_30.len() as f64;
        let want_lights = ((junctions as f64) * (0.25 + 0.5 * congestion.min(1.2) + 0.05 * recent).min(0.9)).round() as u32;
        let want_cross = junctions;
        let gap = if recent >= 2.0 { 7.0 } else { 30.0 } / 365.0;
        if year - s.last_install >= gap && !self.austerity() && (s.lights < want_lights || s.crossings < want_cross) {
            let lights = (want_lights.saturating_sub(s.lights)).min(3);
            let cross = (want_cross.saturating_sub(s.crossings)).min(4);
            let cost = (lights as f64 * LIGHT_COST + cross as f64 * CROSSING_COST) * self.works_discount();
            if cost > 0.0 && self.civic.treasury > cost + 15_000.0 {
                self.book("traffic signals", -cost);
                let sm = &mut self.civic.transit.signals;
                sm.lights += lights;
                sm.crossings += cross;
                sm.last_install = year;
                let first = sm.first_lights.is_none() && lights > 0;
                if first {
                    sm.first_lights = Some(year);
                }
                let (nl, nc) = (sm.lights, sm.crossings);
                if first {
                    self.log("traffic_lights", GOD_ID, self.civic.mayor, Some(th), format!("{by} put up Eden's first traffic lights — {lights} sets on the busiest junctions — and painted {cross} zebra crossings, for ${cost:.0}. Red means stop, Eden."), json!({"lights": nl, "crossings": nc}));
                } else if lights > 0 {
                    let why = if recent >= 2.0 { format!("after {recent:.0} crashes this month") } else { "as traffic grows".into() };
                    self.log("traffic_lights", GOD_ID, self.civic.mayor, Some(th), format!("{by} signalled {lights} more junctions {why}: {nl} of Eden's {junctions} junctions now have lights, and {nc} have zebra crossings."), json!({"lights": nl, "crossings": nc}));
                }
            }
        }
        // ---- Upkeep, failures and repairs. ----
        let s = self.civic.transit.signals.clone();
        if s.lights > 0 {
            self.book("traffic signals", -(s.lights as f64) * LIGHT_UPKEEP);
            let working = s.lights - s.faulty;
            let fails = (0..working).filter(|_| chance(0.0015)).count() as u32;
            if fails > 0 {
                self.civic.transit.signals.faulty += fails;
                if chance(0.4) {
                    self.log("signal_fault", GOD_ID, None, Some(th), format!("A set of traffic lights got stuck on red — drivers edged through one at a time until the electricians came."), json!({"faulty": s.faulty + fails}));
                }
            }
            if s.faulty > 0 && chance(0.35) && self.civic.treasury > LAMP_FIX {
                self.book("traffic signals", -LAMP_FIX);
                self.civic.transit.signals.faulty -= 1;
            }
            if dark && year - s.last_dark_log > 20.0 / 365.0 {
                self.civic.transit.signals.last_dark_log = year;
                self.log("signals_dark", GOD_ID, None, Some(th), "The blackout took the traffic lights with it — every junction became a free-for-all and police waved cars through by hand.".into(), json!({}));
            }
        }
        // ---- Crashes at junctions. ----
        let cover = self.light_cover();
        let p = (0.004 * road_users as f64 / 20.0) * (0.5 + congestion) * (1.0 - 0.65 * cover) * if dark && s.lights > 0 { 2.0 } else { 1.0 };
        if chance(p.min(0.2)) {
            let road: Vec<AgentId> = self.civic.transit.modes.iter().filter(|(_, m)| matches!(m, super::transit::Commute::Walk | super::transit::Commute::Bike | super::transit::Commute::Bus)).map(|(id, _)| *id).collect();
            if road.is_empty() {
                return;
            }
            let who = road[rand::random_range(0..road.len())];
            let hurt = rf(0.05, 0.3);
            if let Some(a) = self.agents.get_mut(&who) {
                a.health = (a.health - hurt).max(0.05);
                a.mood = (a.mood - 0.1).max(0.0);
                a.remember("I was hurt in a crash at a junction.");
            }
            let n = self.name(who);
            let place = if cover < 0.1 { "an unsignalled junction" } else if dark { "a junction with its lights out" } else { "a busy junction" };
            let how = if hurt > 0.2 { "badly hurt" } else { "shaken and bruised" };
            self.log("junction_crash", who, None, Some(th), format!("{n} was {how} in a crash at {place}."), json!({"hurt": hurt, "lights": cover}));
            let sm = &mut self.civic.transit.signals;
            sm.crashes += 1;
            sm.crashes_30.push(year);
        }
    }

    // ---------- the railway ----------

    fn railway_day(&mut self) {
        let pop = self.alive_count();
        let th = self.town_hall();
        let by = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        let year = self.year;
        let r = self.civic.transit.rail.clone();
        match r.stage.as_str() {
            "" => {
                if pop >= RAIL_POP && !self.austerity() && self.civic.treasury > RAIL_COST * 0.4 + 30_000.0 {
                    self.ensure_named(RAIL_STATION, PlaceKind::Office, "Surveyors stake out a railway line past the M0 and a station yard on the eastern edge of town.");
                    let rm = &mut self.civic.transit.rail;
                    rm.stage = "building".into();
                    rm.started = Some(year);
                    let st = self.works(RAIL_STATION);
                    self.log("railway_approved", GOD_ID, self.civic.mayor, st.or(Some(th)), format!("{by} approved Eden's railway: a mainline from the capital out past the M0 to a new station, Eden Keleti — about {RAIL_DAYS:.0} days of work and ${RAIL_COST:.0}."), json!({"cost": RAIL_COST}));
                }
            }
            "building" => {
                let daily = RAIL_COST / RAIL_DAYS;
                let st = self.works(RAIL_STATION);
                if self.civic.treasury > daily + 5000.0 {
                    self.book("railway construction", -daily * self.works_discount());
                    self.civic.transit.rail.spent += daily;
                } else if chance(0.03) {
                    self.log("railway_stalled", GOD_ID, None, st, format!("Track-laying stopped — Town Hall is short of money ({:.0}% built).", 100.0 * r.spent / RAIL_COST), json!({}));
                }
                let pct = self.civic.transit.rail.spent / RAIL_COST;
                let before = r.spent / RAIL_COST;
                if (before * 4.0).floor() < (pct * 4.0).floor() && pct < 1.0 {
                    let what = ["the embankment is up", "the rails are down past the M0", "the station roof is on"][((pct * 4.0).floor() as usize).clamp(1, 3) - 1];
                    self.log("railway_progress", GOD_ID, None, st, format!("The railway is {:.0}% built — {what}.", pct * 100.0), json!({"pct": pct}));
                }
                if pct >= 1.0 {
                    let rm = &mut self.civic.transit.rail;
                    rm.stage = "open".into();
                    rm.opened = Some(year);
                    if let Some(st) = st {
                        let crew = self.crew_of(vec![], RAIL_CREW, st, RAIL_STATION, "rail_hired", "railway worker");
                        self.civic.transit.rail.staff = crew;
                    }
                    self.log("railway_opened", GOD_ID, self.civic.mayor, st, format!("The first train from the capital steamed into Eden Keleti Railway Station to a brass band and a crowd on the platform. Trains run every day now: visitors in, day trips out, and freight for the works."), json!({}));
                    if let Some(m) = self.civic.mayor {
                        self.feel(m, "proud");
                    }
                }
            }
            _ => self.trains_day(),
        }
    }

    fn trains_day(&mut self) {
        let pop = self.alive_count();
        let year = self.year;
        let st = self.works(RAIL_STATION);
        let weekend = self.is_weekend();
        // Keep the station staffed.
        if let Some(s) = st {
            let crew = self.civic.transit.rail.staff.clone();
            let crew = self.crew_of(crew, RAIL_CREW, s, RAIL_STATION, "rail_hired", "railway worker");
            self.civic.transit.rail.staff = crew;
        }
        let trains = (4 + pop as u32 / 30).min(24) + if weekend { 2 } else { 0 };
        // ---- Delays. ----
        let frozen = self.civic.utilities.ice.frozen;
        let (delayed, why) = if self.season() == "winter" && chance(if frozen { 0.25 } else { 0.1 }) {
            (rand::random_range(1..=trains.div_ceil(2)), "snow and ice on the points")
        } else if self.is_rainy() && chance(0.06) {
            (rand::random_range(1..=3).min(trains), "a signal fault in the rain")
        } else if chance(0.01) {
            (1, "a cow on the line")
        } else {
            (0, "")
        };
        if delayed > 0 && year - self.civic.transit.rail.last_delay_log > 21.0 / 365.0 {
            self.civic.transit.rail.last_delay_log = year;
            self.log("train_delayed", GOD_ID, None, st, format!("{delayed} of today's {trains} trains ran late at Eden Keleti — {why}."), json!({"delayed": delayed}));
        }
        let on_time = 1.0 - 0.5 * delayed as f64 / trains as f64;
        // ---- Visitors off the trains. ----
        let visitors = (trains as f64 * rf(1.5, 4.5) as f64 * (1.0 + pop as f64 / 400.0) * on_time * if weekend { 1.5 } else { 1.0 }).round();
        self.civic.ventures.visitors_today += visitors;
        // ---- Day trips to the capital at weekends. ----
        let mut trippers = 0u32;
        if weekend {
            let who: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.is_adult() && a.money > DAY_TRIP * 10.0 && !self.in_jail(a.id)).map(|a| a.id).collect();
            for id in who {
                if !chance(0.012) {
                    continue;
                }
                if let Some(a) = self.agents.get_mut(&id) {
                    a.money -= DAY_TRIP;
                    *a.spending.entry("transport".into()).or_default() += DAY_TRIP;
                    a.mood = lift(a.mood, 0.08);
                    if chance(0.3) {
                        a.remember(pick(&["I took the train to the capital for the day.", "A day in the capital — museums, a big market, and the train home at dusk.", "I watched the fields go by on the train to the capital."]));
                    }
                }
                trippers += 1;
            }
            if trippers >= 5 && chance(0.25) {
                self.log("day_trip", GOD_ID, None, st, format!("{trippers} people from Eden took the train to the capital for the day."), json!({"trippers": trippers}));
            }
        }
        // ---- Freight: firms in the works ship by rail and save on haulage. ----
        let quarters = self.quarter_map();
        let works: Vec<u64> = self.businesses.values().filter(|b| !b.closed && quarters.get(&b.place).is_some_and(|q| matches!(q, 7 | 8 | 9 | 15 | 16 | 17 | 18))).map(|b| b.id).collect();
        let mut freight = 0.0;
        for b in works {
            let save = 1.2 * on_time;
            if let Some(bz) = self.businesses.get_mut(&b) {
                bz.funds += save;
            }
            self.biz_book(b, "rail freight savings", save);
            freight += save;
        }
        // ---- The town's books. ----
        let fees = visitors * STATION_FEE + trippers as f64 * 2.0;
        self.book("railway fares", fees);
        self.book("railway upkeep", -RAIL_UPKEEP);
        let staff = self.civic.transit.rail.staff.clone();
        for (i, p) in staff.iter().enumerate() {
            let pay = if i == 0 { 9.0 } else { 6.0 };
            self.book("railway wages", -pay);
            if let Some(a) = self.agents.get_mut(p) {
                a.earn("wages", pay);
            }
        }
        // ---- The level crossing on the station road. ----
        if !self.civic.transit.rail.barriers && chance(0.004) {
            let road: Vec<AgentId> = self.civic.transit.modes.iter().filter(|(_, m)| matches!(m, super::transit::Commute::Walk | super::transit::Commute::Bike)).map(|(id, _)| *id).collect();
            if !road.is_empty() {
                let who = road[rand::random_range(0..road.len())];
                let n = self.name(who);
                self.feel(who, "anxious");
                if let Some(a) = self.agents.get_mut(&who) {
                    a.remember("A train nearly hit me at the level crossing.");
                }
                self.civic.transit.rail.near_misses += 1;
                self.log("level_crossing", who, None, st, format!("{n} had a near miss at the level crossing on the station road — the train's horn was the only warning."), json!({}));
                if self.civic.treasury > BARRIER_COST + 10_000.0 {
                    self.book("railway construction", -BARRIER_COST);
                    self.civic.transit.rail.barriers = true;
                    self.log("level_crossing", GOD_ID, self.civic.mayor, st, format!("Town Hall put up barriers, bells and flashing lights at the level crossing (${BARRIER_COST:.0})."), json!({}));
                }
            }
        }
        let rm = &mut self.civic.transit.rail;
        rm.trains_today = trains;
        rm.delayed_today = delayed;
        rm.delay_reason = why.into();
        rm.visitors_today = visitors as u32;
        rm.trippers_today = trippers;
        rm.passengers_total += visitors as u64 + trippers as u64 * 2;
        rm.freight_today = freight;
        rm.freight_total += freight;
        rm.fares_total += fees;
    }

    pub fn is_rail_staff(&self, id: AgentId) -> bool {
        self.civic.transit.rail.staff.contains(&id)
    }

    pub fn rail_json(&self) -> serde_json::Value {
        let r = &self.civic.transit.rail;
        let s = &self.civic.transit.signals;
        json!({
            "rail": {"stage": if r.stage.is_empty() { "not yet" } else { r.stage.as_str() }, "built_pct": (r.spent / RAIL_COST).min(1.0), "started": r.started, "opened": r.opened, "cost": RAIL_COST, "starts_at_population": RAIL_POP,
                "trains_today": r.trains_today, "delayed_today": r.delayed_today, "delay_reason": r.delay_reason, "visitors_today": r.visitors_today, "trippers_today": r.trippers_today,
                "passengers_total": r.passengers_total, "freight_today": r.freight_today, "freight_total": r.freight_total, "fares_total": r.fares_total, "barriers": r.barriers, "near_misses": r.near_misses,
                "staff": r.staff.iter().map(|x| self.name(*x)).collect::<Vec<_>>(), "station": RAIL_STATION},
            "signals": {"junctions": s.junctions, "lights": s.lights, "faulty": s.faulty, "crossings": s.crossings, "dark": s.dark_today, "crashes": s.crashes, "crashes_30d": s.crashes_30.len(), "first_lights": s.first_lights, "cover": self.light_cover()},
        })
    }
}
