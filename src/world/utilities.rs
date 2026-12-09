//! Public works. Town Hall runs departments that keep the town working, and
//! every one of them works the same way: a plant with a capacity, a demand
//! that grows with the town, staff, a condition that needs upkeep, a bill
//! everybody pays, and something that goes wrong when it falls short.
//!
//! The first department is electricity. Eden Power Station serves the whole
//! town; when demand beats what it can supply, quarters are cut off in turn,
//! and a worn-out grid throws faults of its own.

use super::*;
use serde_json::json;

pub const POWER_STATION: &str = "Eden Power Station";
pub const WATERWORKS: &str = "Eden Waterworks";
pub const SEWAGE_WORKS: &str = "Eden Sewage Works";
/// What a unit of water costs a customer (drains included), and what it costs to pump and to treat.
const WATER_RATE: f64 = 0.2;
const PUMPING: f64 = 0.04;
const TREATING: f64 = 0.03;
const WATER_BUILD: f64 = 14.0;
const SEWER_BUILD: f64 = 16.0;

/// What a unit of electricity costs a customer, and what it costs to make.
const RATE: f64 = 0.32;
const FUEL: f64 = 0.08;
/// Upkeep per unit of capacity per day at a full maintenance budget.
const UPKEEP: f64 = 0.02;
const ENGINEER_PAY: f64 = 6.0;
const CHIEF_PAY: f64 = 9.0;
const CREW: usize = 3;
/// What a new unit of capacity costs to build.
const BUILD: f64 = 22.0;
/// Which quarters are cut off first when there is not enough to go round:
/// the works, then homes, and the hospital's quarter and the square last.
pub(super) const SHED: [usize; 18] = [18, 7, 8, 15, 16, 17, 9, 13, 6, 4, 12, 10, 1, 3, 2, 11, 0, 5];

/// One department of public works.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Utility {
    #[serde(default)]
    pub founded: Option<f64>,
    /// Units a day the plant can supply when in perfect order.
    #[serde(default)]
    pub capacity: f64,
    /// 0 (falling apart) to 1 (as new).
    #[serde(default)]
    pub condition: f64,
    /// How much of the upkeep budget is being paid: 1 = all of it.
    #[serde(default)]
    pub maintenance: f64,
    #[serde(default)]
    pub staff: Vec<AgentId>,
    #[serde(default)]
    pub demand: f64,
    #[serde(default)]
    pub served: f64,
    /// Quarters cut off today.
    #[serde(default)]
    pub dark: Vec<usize>,
    /// Days on which somebody was cut off.
    #[serde(default)]
    pub outage_days: u32,
    /// Days running that demand has pressed on capacity.
    #[serde(default)]
    pub strained: u32,
    #[serde(default)]
    pub expansions: u32,
    #[serde(default)]
    pub last_warning: f64,
    /// (year, demand, capacity) for each of the last days.
    #[serde(default)]
    pub history: Vec<(f64, f64, f64)>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Utilities {
    #[serde(default)]
    pub power: Utility,
    /// The Water Board: the waterworks (this) and the sewage works (`sewer`), run by one crew.
    #[serde(default)]
    pub water: Utility,
    #[serde(default)]
    pub sewer: Sewer,
    #[serde(default)]
    pub waste: super::services::Waste,
    #[serde(default)]
    pub fire: super::services::Brigade,
    #[serde(default)]
    pub air: super::services::Air,
    #[serde(default)]
    pub ice: super::services::Ice,
}

/// The drains and the works they run to. What it cannot treat goes into the Danube.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Sewer {
    /// Units of waste water a day the works can treat.
    #[serde(default)]
    pub capacity: f64,
    #[serde(default)]
    pub load: f64,
    #[serde(default)]
    pub overflow: f64,
    /// How foul the river is, 0 (clean) to 1.
    #[serde(default)]
    pub pollution: f64,
    #[serde(default)]
    pub overflow_days: u32,
    /// Days running that the works has overflowed.
    #[serde(default)]
    pub strained: u32,
    #[serde(default)]
    pub expansions: u32,
    #[serde(default)]
    pub fouled: bool,
    #[serde(default)]
    pub last_warning: f64,
    /// (load, overflow) for each of the last 30 days: what the works has to be built for.
    #[serde(default)]
    pub recent: Vec<(f64, f64)>,
}

/// How much electricity a place of this kind draws a day, before the people in it.
fn base_load(role: &str) -> (f64, f64) {
    match role {
        "home" => (0.5, 1.0),
        "tech_works" | "tech_lab" | "lab" | "university" | "hospital" | "factory" => (8.0, 0.8),
        "airport" => (15.0, 0.5),
        "company" | "venture" | "mill" | "store" => (4.0, 0.6),
        "park" | "sports" | "cemetery" | "cruise" | "construction" | "estate" | "chapel" | "attraction" => (0.5, 0.0),
        "power" | "water" | "sewer" => (0.0, 0.0),
        _ => (3.0, 0.5),
    }
}

impl World {
    /// The quarter every place stands in (the same answer every map gets).
    pub fn quarter_map(&self) -> BTreeMap<u32, usize> {
        let live: Vec<&Place> = self.places.iter().filter(|p| !self.civic.ventures.merged_places.contains(&p.id)).collect();
        let sites: Vec<String> = live.iter().map(|p| self.site_json(p.id).and_then(|s| s["site_for"].as_str().map(String::from)).unwrap_or_default()).collect();
        let q = crate::quarters::assign(live.iter().zip(&sites).map(|(p, s)| (self.place_role(p.id), s.as_str(), p.name.as_str())));
        // A company stands where it bought its land.
        let land = &self.civic.land.sites;
        live.iter().map(|p| p.id).zip(q).map(|(id, q)| (id, land.get(&id).copied().unwrap_or(q))).collect()
    }

    pub fn power_station(&self) -> Option<u32> {
        self.places.iter().find(|p| p.name == POWER_STATION).map(|p| p.id)
    }

    /// Is this place without electricity today?
    pub fn blacked_out(&self, place: u32, quarters: &BTreeMap<u32, usize>) -> bool {
        let dark = &self.civic.utilities.power.dark;
        !dark.is_empty() && quarters.get(&place).map(|q| dark.contains(q)).unwrap_or(false)
    }

    /// What every place draws today, by place.
    fn power_loads(&self) -> BTreeMap<u32, f64> {
        let season = match self.season() {
            "winter" => 1.25,
            "summer" => 1.1,
            _ => 1.0,
        };
        let mut people: BTreeMap<u32, f64> = BTreeMap::new();
        for a in self.agents.values().filter(|a| a.alive()) {
            *people.entry(a.home).or_default() += 1.0;
            if let Some(w) = a.workplace.filter(|w| *w != a.home) {
                *people.entry(w).or_default() += 1.0;
            }
        }
        self.places
            .iter()
            .filter(|p| !self.civic.ventures.merged_places.contains(&p.id))
            .map(|p| {
                let (base, each) = base_load(self.place_role(p.id));
                (p.id, (base + each * people.get(&p.id).copied().unwrap_or(0.0)) * season)
            })
            .collect()
    }

    /// A department's crew are townspeople without other work (or, when nobody
    /// is free, engineers hired from outside, as the police were); the first is
    /// the chief. Like the police, the crew is the list: whatever else moved
    /// them, they are back at their works each morning.
    pub(super) fn crew_up(&mut self, crew: Vec<AgentId>, station: u32, works: &str, kind: &str) -> Vec<AgentId> {
        self.crew_of(crew, CREW, station, works, kind, "engineer")
    }

    /// The same, for a crew of any size and trade (`job` is what the rest are called).
    pub(super) fn crew_of(&mut self, mut crew: Vec<AgentId>, size: usize, station: u32, works: &str, kind: &str, job: &str) -> Vec<AgentId> {
        // Anyone who has since taken a job somewhere else has left the crew;
        // they aren't marched back here.
        crew.retain(|id| self.agents.get(id).map(|a| a.alive() && a.workplace.is_none_or(|w| w == station)).unwrap_or(false) && !self.in_jail(*id));
        for id in &crew {
            if let Some(a) = self.agents.get_mut(id) {
                a.workplace = Some(station);
            }
        }
        while crew.len() < size {
            let pick = self
                .agents
                .values()
                .filter(|a| a.status == Status::Alive && a.is_adult() && (21.0..62.0).contains(&a.age_years) && a.workplace.is_none() && a.business.is_none() && a.project.is_none())
                .filter(|a| !self.is_official(a.id) && !crew.contains(&a.id) && a.jailed_until <= self.year)
                .max_by(|a, b| a.traits.conscientiousness.total_cmp(&b.traits.conscientiousness))
                .map(|a| a.id);
            // The first of the crew runs the place, unless someone (another farm's crew, say) already works there.
            let chief = crew.is_empty() && !self.agents.values().any(|a| a.alive() && a.workplace == Some(station));
            let outsider = pick.is_none();
            // Only the essential services (power, water, waste, fire) bring in people from outside once the
            // town is full; a farm, a ski lift, a port or a railway waits for a resident to come free.
            let essential = !matches!(kind, "farm_hired" | "tourism_hired" | "rail_hired" | "port_hired");
            if outsider && !essential && self.alive_count() >= self.cfg.max_population {
                break;
            }
            let id = pick.unwrap_or_else(|| {
                let req = SpawnRequest { age: Some(rf(26.0, 48.0) as f64), backstory: Some(format!("A {job} who moved to Eden for a job at {works}.")), ..Default::default() };
                self.spawn_unchecked(GOD_ID, req)
            });
            if let Some(a) = self.agents.get_mut(&id) {
                if outsider {
                    a.traits.conscientiousness = a.traits.conscientiousness.max(0.7);
                    a.money = 400.0;
                    a.project = None;
                }
                a.workplace = Some(station);
                a.remember(if chief { format!("I am the chief at {works}. The town depends on it, and on me.") } else { format!("I work at {works} as a {job}.") });
            }
            let n = self.name(id);
            self.log(kind, id, self.civic.mayor, Some(station), format!("{n} {} {works} as {}.", if outsider { "came to town to join" } else { "joined" }, if chief { "its chief".to_string() } else { format!("a {job}") }), json!({"chief": chief, "outsider": outsider}));
            self.feel(id, "proud");
            crew.push(id);
        }
        crew
    }

    fn staff_power(&mut self, station: u32) {
        let crew = std::mem::take(&mut self.civic.utilities.power.staff);
        self.civic.utilities.power.staff = self.crew_up(crew, station, POWER_STATION, "power_hired");
    }

    /// Essential works. Even while it is cutting costs, Town Hall pays to enlarge a plant that can't keep up,
    /// as long as it has the cash and the bill won't push it back into borrowing.
    pub(super) fn can_fund_essential(&self, cost: f64) -> bool {
        let t = self.civic.treasury;
        t > cost * 1.5 && (!self.austerity() || t - cost > super::bank::TOWN_BORROW_BELOW)
    }

    /// Share of the upkeep Town Hall pays: it skimps only when cash is really short (upkeep is cheap, and a
    /// neglected plant puts out less every day).
    pub(super) fn upkeep_share(&self) -> f64 {
        if self.austerity() && self.civic.treasury < super::bank::TOWN_BORROW_BELOW { 0.4 } else { 1.0 }
    }

    pub(super) fn utilities_day(&mut self) {
        self.power_day();
        self.water_day();
        self.clear_vacant_premises();
        self.land_market_day();
        self.waste_day();
        self.fire_day();
        self.air_day();
        self.ice_day();
    }

    fn power_day(&mut self) {
        let by = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        let loads = self.power_loads();
        let demand: f64 = loads.values().sum();

        // Town Hall founds the department: a station sized for the town as it is, with a little to spare.
        if self.civic.utilities.power.founded.is_none() {
            self.ensure_named(POWER_STATION, PlaceKind::Office, "Eden Power Station is built out by the canal: a boiler house, two chimneys and wires to every quarter of town.");
            let cap = (demand * 1.3 / 10.0).ceil() * 10.0;
            let cost = cap * BUILD * 0.25;
            self.book("power station", -cost);
            let u = &mut self.civic.utilities.power;
            *u = Utility { founded: Some(self.year), capacity: cap, condition: 0.92, maintenance: 1.0, ..Default::default() };
            let station = self.power_station().unwrap_or(0);
            self.log("power_founded", GOD_ID, self.civic.mayor, Some(station), format!("{by} founds the Eden Electricity Department: a power station that can supply {cap:.0} units a day (the town uses {demand:.0}), paid for by a bill of ${RATE:.2} a unit."), json!({"capacity": cap, "demand": demand, "cost": cost}));
        }
        let Some(station) = self.power_station() else { return };
        self.staff_power(station);
        let crew = self.civic.utilities.power.staff.len();

        // Upkeep: paid in full unless the town is short of money, and it shows in the grid's condition.
        let (cap, mut cond) = (self.civic.utilities.power.capacity, self.civic.utilities.power.condition);
        let upkeep_share = self.upkeep_share();
        let hands = crew as f64 / CREW as f64;
        cond += 0.0007 * upkeep_share * (0.4 + 0.6 * hands) - 0.0007;
        self.book("power station upkeep", -cap * UPKEEP * upkeep_share);

        // What the station can really put out today.
        let supply = cap * (0.55 + 0.45 * cond.clamp(0.0, 1.0));
        let quarters = self.quarter_map();
        let mut by_quarter: BTreeMap<usize, f64> = BTreeMap::new();
        for (p, l) in &loads {
            *by_quarter.entry(quarters.get(p).copied().unwrap_or(7)).or_default() += l;
        }
        let mut dark: Vec<usize> = vec![];
        let mut why = "";
        let mut need = demand;
        for q in SHED {
            if need <= supply {
                break;
            }
            if let Some(l) = by_quarter.get(&q).filter(|l| **l > 0.0) {
                dark.push(q);
                need -= l;
                why = "short";
            }
        }
        // A worn grid fails on its own, and storms bring lines down.
        let fault = 0.008 + (1.0 - cond).powi(2) * 0.2;
        if dark.is_empty() && chance(fault * if self.is_rainy() { 2.5 } else { 1.0 }) {
            let live: Vec<usize> = by_quarter.iter().filter(|(_, l)| **l > 0.0).map(|(q, _)| *q).collect();
            if !live.is_empty() {
                dark.push(live[rand::random_range(0..live.len())]);
                why = if self.is_rainy() { "storm" } else { "fault" };
                cond -= 0.02;
            }
        }
        cond = cond.clamp(0.05, 1.0);
        let served: f64 = loads.iter().filter(|(p, _)| !dark.contains(&quarters.get(*p).copied().unwrap_or(7))).map(|(_, l)| *l).sum();

        // Bills: everybody with power pays for what they used. Households share theirs.
        let mut bills = 0.0;
        let mut homes: BTreeMap<u32, Vec<AgentId>> = BTreeMap::new();
        for a in self.agents.values().filter(|a| a.status != Status::Dead && a.is_adult()) {
            homes.entry(a.home).or_default().push(a.id);
        }
        let biz: BTreeMap<u32, u64> = self.businesses.values().filter(|b| !b.closed).map(|b| (b.place, b.id)).collect();
        for (p, l) in &loads {
            if dark.contains(&quarters.get(p).copied().unwrap_or(7)) {
                continue;
            }
            let due = l * RATE;
            if let Some(b) = biz.get(p).and_then(|id| self.businesses.get_mut(id)) {
                b.funds -= due;
                bills += due;
            } else if let Some(payers) = homes.get(p).filter(|_| self.place_role(*p) == "home") {
                let each = due / payers.len() as f64;
                for id in payers {
                    if let Some(a) = self.agents.get_mut(id) {
                        let paid = each.min(a.money.max(0.0));
                        a.money -= paid;
                        bills += paid;
                    }
                }
            }
            // Town buildings are on the town's own account.
        }
        self.book("electricity bills", bills);
        self.book("power station fuel", -served * FUEL);
        let pay: Vec<(AgentId, f64)> = self.civic.utilities.power.staff.iter().enumerate().map(|(i, p)| (*p, if i == 0 { CHIEF_PAY } else { ENGINEER_PAY })).collect();
        for (p, amt) in pay {
            self.book("power station wages", -amt);
            if let Some(a) = self.agents.get_mut(&p) {
                a.earn("wages", amt);
            }
        }

        // A day in the dark: cold suppers, spoiled stock, short tempers.
        let was_dark = !self.civic.utilities.power.dark.is_empty();
        if !dark.is_empty() {
            let names: Vec<&str> = dark.iter().map(|q| crate::quarters::NAMES[*q]).collect();
            let mut hit = 0;
            let ids: Vec<AgentId> = self.agents.values().filter(|a| a.status == Status::Alive && quarters.get(&a.home).map(|q| dark.contains(q)).unwrap_or(false)).map(|a| a.id).collect();
            for id in ids {
                if let Some(a) = self.agents.get_mut(&id) {
                    a.mood = lift(a.mood, -0.07);
                    hit += 1;
                }
                if chance(0.3) {
                    self.feel(id, "frustrated");
                }
            }
            let mut lost = 0.0;
            for b in self.businesses.values_mut().filter(|b| !b.closed && quarters.get(&b.place).map(|q| dark.contains(q)).unwrap_or(false)) {
                let l = (b.funds.max(0.0) * 0.004).clamp(2.0, 40.0);
                b.funds -= l;
                lost += l;
            }
            let reason = match why {
                "short" => format!("the station cannot keep up: the town wants {demand:.0} units and it can supply {supply:.0}"),
                "storm" => "the storm brought a line down".to_string(),
                _ => "a transformer failed on the worn-out grid".to_string(),
            };
            if dark != self.civic.utilities.power.dark {
            self.log("blackout", GOD_ID, None, Some(station), format!("Blackout in {}: {reason}. {}", names.join(", "), if hit == 0 && lost < 1.0 { "Nobody lives there, but the lamps are out.".to_string() } else { format!("{hit} people sat in the dark and businesses lost ${lost:.0}.") }), json!({"quarters": dark, "why": why, "people": hit, "lost": lost}));
            }
            self.civic.utilities.power.outage_days += 1;
        } else if was_dark {
            self.log("power_restored", GOD_ID, None, Some(station), "The lights are back on all over Eden.".into(), json!({}));
        }

        // The town outgrows its station: after a month of strain Town Hall builds more, if it can pay.
        let strained = if demand > supply * 0.9 { self.civic.utilities.power.strained + 1 } else { 0 };
        let mut u = std::mem::take(&mut self.civic.utilities.power);
        u.strained = strained;
        u.condition = cond;
        u.maintenance = upkeep_share;
        u.demand = demand;
        u.served = served;
        u.dark = dark;
        u.history.push((self.year, demand, supply));
        if u.history.len() > 180 {
            u.history.remove(0);
        }
        if u.strained >= 30 {
            let add = (u.capacity * 0.4 / 10.0).ceil() * 10.0;
            let cost = add * BUILD;
            if self.can_fund_essential(cost) {
                u.capacity += add;
                u.condition = (u.condition + 0.15).min(1.0);
                u.strained = 0;
                u.expansions += 1;
                let cap = u.capacity;
                self.civic.utilities.power = u;
                self.book("power station", -cost);
                self.log("power_expanded", GOD_ID, self.civic.mayor, Some(station), format!("{by} added a new turbine hall to Eden Power Station for ${cost:.0}: it can now supply {cap:.0} units a day."), json!({"added": add, "cost": cost, "capacity": cap}));
                return;
            } else if self.year - u.last_warning > 30.0 / 365.0 {
                u.last_warning = self.year;
                self.civic.utilities.power = u;
                self.log("power_short", GOD_ID, self.civic.mayor, Some(station), format!("Eden Power Station is running flat out and Town Hall cannot afford the ${cost:.0} to enlarge it. Expect blackouts."), json!({"cost": cost}));
                return;
            }
        }
        self.civic.utilities.power = u;
    }

    /// How the Danube runs below the town: (how polluted, 0..1; in a word). None until there are drains to foul it.
    pub fn river_state(&self) -> Option<(f64, &'static str)> {
        self.civic.utilities.water.founded?;
        let p = self.civic.utilities.sewer.pollution;
        Some((p, if p > 0.35 { "foul" } else if p > 0.12 { "murky" } else { "clear" }))
    }

    pub fn works(&self, name: &str) -> Option<u32> {
        self.places.iter().find(|p| p.name == name).map(|p| p.id)
    }

    /// Is this place without running water today?
    pub fn dried_up(&self, place: u32, quarters: &BTreeMap<u32, usize>) -> bool {
        let dry = &self.civic.utilities.water.dark;
        !dry.is_empty() && quarters.get(&place).map(|q| dry.contains(q)).unwrap_or(false)
    }

    /// What every place draws from the mains today.
    fn water_loads(&self) -> BTreeMap<u32, f64> {
        let season = if self.season() == "summer" { 1.2 } else { 1.0 };
        let mut people: BTreeMap<u32, f64> = BTreeMap::new();
        for a in self.agents.values().filter(|a| a.alive()) {
            *people.entry(a.home).or_default() += 1.0;
            if let Some(w) = a.workplace.filter(|w| *w != a.home) {
                *people.entry(w).or_default() += 0.4;
            }
        }
        self.places
            .iter()
            .filter(|p| !self.civic.ventures.merged_places.contains(&p.id))
            .map(|p| {
                let base = match self.place_role(p.id) {
                    "home" => 0.5,
                    "cafe" | "pub" | "restaurant" | "hotel" | "hospital" => 5.0,
                    "factory" | "mill" | "company" => 3.0,
                    "park" | "sports" => 2.0, // the grass is watered
                    "power" => 6.0,           // the boilers
                    "water" | "sewer" | "cemetery" | "construction" | "cruise" => 0.0,
                    _ => 1.5,
                };
                (p.id, (base + people.get(&p.id).copied().unwrap_or(0.0)) * season)
            })
            .collect()
    }

    /// The Water Board's day: pump clean water to every quarter, carry the waste away and treat it.
    fn water_day(&mut self) {
        let by = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        let loads = self.water_loads();
        let demand: f64 = loads.values().sum();
        if self.civic.utilities.water.founded.is_none() {
            // One new department at a time: the Water Board follows the electricity works by a week.
            if self.civic.utilities.power.founded.map(|f| self.year - f < 7.0 / 365.0).unwrap_or(true) {
                return;
            }
            self.ensure_named(WATERWORKS, PlaceKind::Office, "Eden Waterworks is built upstream on the Danube: a pump house, filter beds and a water tower, with mains laid to every quarter.");
            self.ensure_named(SEWAGE_WORKS, PlaceKind::Office, "Eden Sewage Works is built downstream of the town: settling tanks that clean the town's waste water before it goes back to the river.");
            let cap = (demand * 1.3 / 10.0).ceil() * 10.0;
            let scap = (demand * 1.15 / 10.0).ceil() * 10.0;
            let cost = (cap * WATER_BUILD + scap * SEWER_BUILD) * 0.25;
            self.book("water board works", -cost);
            self.civic.utilities.water = Utility { founded: Some(self.year), capacity: cap, condition: 0.92, maintenance: 1.0, ..Default::default() };
            self.civic.utilities.sewer = Sewer { capacity: scap, ..Default::default() };
            let w = self.works(WATERWORKS).unwrap_or(0);
            self.log("water_founded", GOD_ID, self.civic.mayor, Some(w), format!("{by} founds the Eden Water Board: a waterworks that can pump {cap:.0} units a day (the town uses {demand:.0}) and a sewage works that can treat {scap:.0}, paid for by a bill of ${WATER_RATE:.2} a unit."), json!({"capacity": cap, "sewer_capacity": scap, "demand": demand, "cost": cost}));
        }
        let (Some(works), Some(sewage)) = (self.works(WATERWORKS), self.works(SEWAGE_WORKS)) else { return };
        let crew = std::mem::take(&mut self.civic.utilities.water.staff);
        self.civic.utilities.water.staff = self.crew_up(crew, works, WATERWORKS, "water_hired");
        let hands = self.civic.utilities.water.staff.len() as f64 / CREW as f64;

        let upkeep_share = self.upkeep_share();
        let (cap, mut cond) = (self.civic.utilities.water.capacity, self.civic.utilities.water.condition);
        let scap = self.civic.utilities.sewer.capacity;
        cond += 0.0007 * upkeep_share * (0.4 + 0.6 * hands) - 0.0007;
        self.book("water board upkeep", -(cap + scap) * UPKEEP * 0.6 * upkeep_share);

        // A dry summer lowers the river; a worn works pumps less.
        let drought = self.season() == "summer" && !self.is_rainy();
        let supply = cap * (0.55 + 0.45 * cond.clamp(0.0, 1.0)) * if drought { 0.85 } else { 1.0 };
        let quarters = self.quarter_map();
        let mut by_quarter: BTreeMap<usize, f64> = BTreeMap::new();
        for (p, l) in &loads {
            *by_quarter.entry(quarters.get(p).copied().unwrap_or(7)).or_default() += l;
        }
        let mut dry: Vec<usize> = vec![];
        let mut why = "";
        let mut need = demand;
        for q in SHED {
            if need <= supply {
                break;
            }
            if let Some(l) = by_quarter.get(&q).filter(|l| **l > 0.0) {
                dry.push(q);
                need -= l;
                why = if drought { "drought" } else { "short" };
            }
        }
        // Old mains burst.
        if dry.is_empty() && chance(0.006 + (1.0 - cond).powi(2) * 0.2) {
            let live: Vec<usize> = by_quarter.iter().filter(|(_, l)| **l > 0.0).map(|(q, _)| *q).collect();
            if !live.is_empty() {
                dry.push(live[rand::random_range(0..live.len())]);
                why = "burst";
                cond -= 0.02;
            }
        }
        cond = cond.clamp(0.05, 1.0);
        let wet = |p: &u32| !dry.contains(&quarters.get(p).copied().unwrap_or(7));
        let served: f64 = loads.iter().filter(|(p, _)| wet(p)).map(|(_, l)| *l).sum();

        // Bills, as for electricity: businesses from their funds, households between the adults.
        let mut bills = 0.0;
        let mut homes: BTreeMap<u32, Vec<AgentId>> = BTreeMap::new();
        for a in self.agents.values().filter(|a| a.status != Status::Dead && a.is_adult()) {
            homes.entry(a.home).or_default().push(a.id);
        }
        let biz: BTreeMap<u32, u64> = self.businesses.values().filter(|b| !b.closed).map(|b| (b.place, b.id)).collect();
        for (p, l) in loads.iter().filter(|(p, _)| wet(p)) {
            let due = l * WATER_RATE;
            if let Some(b) = biz.get(p).and_then(|id| self.businesses.get_mut(id)) {
                b.funds -= due;
                bills += due;
            } else if let Some(payers) = homes.get(p).filter(|_| self.place_role(*p) == "home") {
                let each = due / payers.len() as f64;
                for id in payers {
                    if let Some(a) = self.agents.get_mut(id) {
                        let paid = each.min(a.money.max(0.0));
                        a.money -= paid;
                        bills += paid;
                    }
                }
            }
        }
        self.book("water bills", bills);
        self.book("water board pumping", -served * PUMPING);
        let pay: Vec<(AgentId, f64)> = self.civic.utilities.water.staff.iter().enumerate().map(|(i, p)| (*p, if i == 0 { CHIEF_PAY } else { ENGINEER_PAY })).collect();
        for (p, amt) in pay {
            self.book("water board wages", -amt);
            if let Some(a) = self.agents.get_mut(&p) {
                a.earn("wages", amt);
            }
        }

        // A day with dry taps: buckets from the river, and kitchens that cannot open.
        let was_dry = !self.civic.utilities.water.dark.is_empty();
        if !dry.is_empty() {
            let names: Vec<&str> = dry.iter().map(|q| crate::quarters::NAMES[*q]).collect();
            let ids: Vec<AgentId> = self.agents.values().filter(|a| a.status == Status::Alive && quarters.get(&a.home).map(|q| dry.contains(q)).unwrap_or(false)).map(|a| a.id).collect();
            let hit = ids.len();
            for id in ids {
                if let Some(a) = self.agents.get_mut(&id) {
                    a.mood = lift(a.mood, -0.06);
                }
                if chance(0.25) {
                    self.feel(id, "frustrated");
                }
            }
            let mut lost = 0.0;
            for b in self.businesses.values_mut().filter(|b| !b.closed && quarters.get(&b.place).map(|q| dry.contains(q)).unwrap_or(false)) {
                let l = (b.funds.max(0.0) * 0.003).clamp(1.0, 30.0);
                b.funds -= l;
                lost += l;
            }
            let reason = match why {
                "drought" => format!("the Danube is low in the dry summer and the works can pump only {supply:.0} of the {demand:.0} units the town wants"),
                "short" => format!("the works cannot keep up: the town wants {demand:.0} units and it can pump {supply:.0}"),
                _ => "an old main burst".to_string(),
            };
            // Said once when it starts and again only if it spreads or moves; the days still count.
            if dry != self.civic.utilities.water.dark {
            self.log("water_cut", GOD_ID, None, Some(works), format!("No water in {}: {reason}. {}", names.join(", "), if hit == 0 && lost < 1.0 { "Nobody lives there, but the taps are dry.".to_string() } else { format!("{hit} people carried buckets and businesses lost ${lost:.0}.") }), json!({"quarters": dry, "why": why, "people": hit, "lost": lost}));
            }
            self.civic.utilities.water.outage_days += 1;
        } else if was_dry {
            self.log("water_restored", GOD_ID, None, Some(works), "The taps are running again all over Eden.".into(), json!({}));
        }

        // The drains: what the town used comes back as waste, with the rain on top when it pours.
        let mut s = std::mem::take(&mut self.civic.utilities.sewer);
        let load = served * 0.9 * if self.is_rainy() { 1.4 } else { 1.0 };
        let can = scap * (0.55 + 0.45 * cond);
        let overflow = (load - can).max(0.0);
        self.book("water board treatment", -(load - overflow) * TREATING);
        s.load = load;
        s.overflow = overflow;
        s.pollution = (s.pollution * 0.93 + if load > 0.0 { overflow / load * 0.45 } else { 0.0 }).clamp(0.0, 1.0);
        s.recent.push((load, overflow));
        if s.recent.len() > 30 {
            s.recent.remove(0);
        }
        // The bad days in the last month: rain comes and goes, but a works that spills on wet days is too small.
        s.strained = s.recent.iter().filter(|(_, o)| *o > 0.0).count() as u32;
        if overflow > 0.0 {
            s.overflow_days += 1;
        }
        if s.pollution > 0.35 && !s.fouled {
            s.fouled = true;
            self.log("river_fouled", GOD_ID, None, Some(sewage), format!("The Danube runs brown below the town: Eden Sewage Works is taking {load:.0} units a day and can treat only {can:.0}. The rest goes straight into the river."), json!({"pollution": s.pollution, "load": load, "can": can}));
        } else if s.pollution < 0.12 && s.fouled {
            s.fouled = false;
            self.log("river_clean", GOD_ID, None, Some(sewage), "The Danube runs clear again below the town.".into(), json!({}));
        }
        // A foul river makes people ill and sours everyone's mood.
        if s.pollution > 0.35 {
            let ids: Vec<AgentId> = self.agents.values().filter(|a| a.status == Status::Alive).map(|a| a.id).collect();
            for id in ids {
                if chance(0.006 * s.pollution) {
                    let (name, home) = (self.name(id), self.agents[&id].home);
                    if let Some(a) = self.agents.get_mut(&id) {
                        a.health = (a.health - 0.2).max(0.05);
                        a.energy = (a.energy - 0.3).max(0.0);
                        a.remember("I was sick from the bad water.");
                    }
                    self.log("illness", id, None, Some(home), format!("{name} was sick from the bad water."), json!({"severity": 0.2, "cause": "river"}));
                } else if let Some(a) = self.agents.get_mut(&id) {
                    a.mood = lift(a.mood, -0.01);
                }
            }
        }

        // Growing: a month of strain at the waterworks, or three weeks of overflowing drains, and Town Hall builds.
        let mut u = std::mem::take(&mut self.civic.utilities.water);
        u.strained = if demand > supply * 0.9 { u.strained + 1 } else { 0 };
        u.condition = cond;
        u.maintenance = upkeep_share;
        u.demand = demand;
        u.served = served;
        u.dark = dry;
        u.history.push((self.year, demand, supply));
        if u.history.len() > 180 {
            u.history.remove(0);
        }
        let rich = |w: &World, cost: f64| w.can_fund_essential(cost);
        if u.strained >= 30 {
            let add = (u.capacity * 0.4 / 10.0).ceil() * 10.0;
            let cost = add * WATER_BUILD;
            if rich(self, cost) {
                u.capacity += add;
                u.condition = (u.condition + 0.15).min(1.0);
                u.strained = 0;
                u.expansions += 1;
                self.book("water board works", -cost);
                self.log("water_expanded", GOD_ID, self.civic.mayor, Some(works), format!("{by} added new pumps and filter beds to Eden Waterworks for ${cost:.0}: it can now pump {:.0} units a day.", u.capacity), json!({"added": add, "cost": cost}));
            } else if self.year - u.last_warning > 30.0 / 365.0 {
                u.last_warning = self.year;
                self.log("water_short", GOD_ID, self.civic.mayor, Some(works), format!("Eden Waterworks is pumping flat out and Town Hall cannot afford the ${cost:.0} to enlarge it. Expect dry taps."), json!({"cost": cost}));
            }
        }
        if s.strained >= 6 {
            // Build for the wettest day of the month, with a margin, not just a little more.
            let peak = s.recent.iter().map(|(l, _)| *l).fold(0.0, f64::max);
            let need = peak * 1.1 / (0.55 + 0.45 * cond) - s.capacity;
            let add = (need.max(s.capacity * 0.2) / 10.0).ceil() * 10.0;
            let cost = add * SEWER_BUILD;
            if rich(self, cost) {
                s.capacity += add;
                s.strained = 0;
                s.recent.clear();
                s.expansions += 1;
                self.book("water board works", -cost);
                self.log("sewer_expanded", GOD_ID, self.civic.mayor, Some(sewage), format!("{by} added new settling tanks to Eden Sewage Works for ${cost:.0}: it can now treat {:.0} units a day.", s.capacity), json!({"added": add, "cost": cost}));
            } else if self.year - s.last_warning > 30.0 / 365.0 {
                s.last_warning = self.year;
                self.log("sewer_short", GOD_ID, self.civic.mayor, Some(sewage), format!("Eden Sewage Works spills into the river whenever it rains and Town Hall cannot afford the ${cost:.0} to enlarge it. The river pays for it."), json!({"cost": cost}));
            }
        }
        self.civic.utilities.water = u;
        self.civic.utilities.sewer = s;
    }

    pub fn utilities_json(&self) -> serde_json::Value {
        let u = &self.civic.utilities.power;
        let supply = u.capacity * (0.55 + 0.45 * u.condition.clamp(0.0, 1.0));
        let (income, costs, _, _) = self.books(30);
        let line = |v: &[(String, f64)], k: &str| v.iter().filter(|(n, _)| n.contains(k)).map(|(_, a)| a.abs()).sum::<f64>();
        let quarters = self.quarter_map();
        let loads = self.power_loads();
        let mut by_quarter: BTreeMap<usize, f64> = BTreeMap::new();
        for (p, l) in &loads {
            *by_quarter.entry(quarters.get(p).copied().unwrap_or(7)).or_default() += l;
        }
        let wu = &self.civic.utilities.water;
        let sw = &self.civic.utilities.sewer;
        let drought = self.season() == "summer" && !self.is_rainy();
        let wsupply = wu.capacity * (0.55 + 0.45 * wu.condition.clamp(0.0, 1.0)) * if drought { 0.85 } else { 1.0 };
        let wloads = self.water_loads();
        let mut wq: BTreeMap<usize, f64> = BTreeMap::new();
        for (p, l) in &wloads {
            *wq.entry(quarters.get(p).copied().unwrap_or(7)).or_default() += l;
        }
        json!({
            "water": {
                "founded": wu.founded, "station": self.works(WATERWORKS), "capacity": wu.capacity, "supply": wsupply, "demand": wu.demand, "served": wu.served, "drought": drought,
                "load": if wsupply > 0.0 { wu.demand / wsupply } else { 0.0 }, "condition": wu.condition, "austerity": self.austerity(), "rate": WATER_RATE,
                "outage_days": wu.outage_days, "strained_days": wu.strained, "expansions": wu.expansions, "next_expansion_cost": (wu.capacity * 0.4 / 10.0).ceil() * 10.0 * WATER_BUILD,
                "staff": wu.staff.iter().enumerate().map(|(i, p)| json!({"name": self.name(*p), "role": if i == 0 { "chief engineer" } else { "engineer" }, "pay": if i == 0 { CHIEF_PAY } else { ENGINEER_PAY }})).collect::<Vec<_>>(),
                "crew_wanted": CREW,
                "dark": wu.dark.iter().map(|q| crate::quarters::NAMES[*q]).collect::<Vec<_>>(),
                "quarters": wq.iter().map(|(q, l)| json!({"name": crate::quarters::NAMES[*q], "load": l, "dark": wu.dark.contains(q)})).collect::<Vec<_>>(),
                "history": wu.history.iter().map(|(y, d, s)| json!({"year": y, "demand": d, "supply": s})).collect::<Vec<_>>(),
                "money_30d": {"bills": line(&income, "water bills"), "pumping": line(&costs, "water board pumping"), "treatment": line(&costs, "water board treatment"), "wages": line(&costs, "water board wages"), "upkeep": line(&costs, "water board upkeep"), "building": line(&costs, "water board works")},
            },
            "sewer": {
                "station": self.works(SEWAGE_WORKS), "capacity": sw.capacity, "can_treat": sw.capacity * (0.55 + 0.45 * wu.condition.clamp(0.0, 1.0)), "load": sw.load, "overflow": sw.overflow, "pollution": sw.pollution,
                "fouled": sw.fouled, "overflow_days": sw.overflow_days, "strained_days": sw.strained, "expansions": sw.expansions, "next_expansion_cost": (sw.capacity * 0.2 / 10.0).ceil() * 10.0 * SEWER_BUILD, "spill_days_30": sw.strained, "wet_peak_30": sw.recent.iter().map(|(l, _)| *l).fold(0.0, f64::max),
            },
            "power": {
                "founded": u.founded, "station": self.power_station(), "capacity": u.capacity, "supply": supply, "demand": u.demand, "served": u.served,
                "load": if supply > 0.0 { u.demand / supply } else { 0.0 }, "condition": u.condition, "maintenance": u.maintenance, "austerity": self.austerity(),
                "rate": RATE, "outage_days": u.outage_days, "strained_days": u.strained, "expansions": u.expansions, "next_expansion_cost": (u.capacity * 0.4 / 10.0).ceil() * 10.0 * BUILD,
                "staff": u.staff.iter().enumerate().map(|(i, p)| json!({"name": self.name(*p), "role": if i == 0 { "chief engineer" } else { "engineer" }, "pay": if i == 0 { CHIEF_PAY } else { ENGINEER_PAY }})).collect::<Vec<_>>(),
                "crew_wanted": CREW,
                "dark": u.dark.iter().map(|q| crate::quarters::NAMES[*q]).collect::<Vec<_>>(),
                "quarters": by_quarter.iter().map(|(q, l)| json!({"name": crate::quarters::NAMES[*q], "load": l, "dark": u.dark.contains(q)})).collect::<Vec<_>>(),
                "history": u.history.iter().map(|(y, d, s)| json!({"year": y, "demand": d, "supply": s})).collect::<Vec<_>>(),
                "money_30d": {"bills": line(&income, "electricity"), "fuel": line(&costs, "power station fuel"), "wages": line(&costs, "power station wages"), "upkeep": line(&costs, "power station upkeep"), "building": (line(&costs, "power station") - line(&costs, "power station wages") - line(&costs, "power station upkeep") - line(&costs, "power station fuel")).max(0.0)},
            }
        })
    }
}
