//! The mountains west of Buda, hiking, and the tourist destinations a mayor
//! can dream up.
//!
//! * Hiking: five marked trails, from an easy loop through the beech woods
//!   to a long day over the Pilis crags. On weekends (and any day for those
//!   not at work) people head into the hills: alone, or with friends, which
//!   brings them closer. A hike lifts the mood and the body; harder trails
//!   need fitter legs. Rain keeps most at home and winter closes the high
//!   trails. Now and then someone turns an ankle or gets lost, and the
//!   mountain rescue carries them down; after a few rescues Town Hall builds
//!   a trail hut, which makes the hills safer.
//! * Tourist destinations: the mayor thinks about what would bring visitors
//!   to Eden: a cable car up Pilis, ski slopes, thermal baths, a Christmas
//!   market on the promenade, a museum on Castle Hill. A mayor who is open,
//!   outgoing or elected on festivals or business is keener, and more so
//!   when trains and planes bring travellers. The Council votes on it; if it
//!   passes Town Hall builds it from the treasury. Once open it draws
//!   visitors (by season, by reputation, more with a railway and an airport)
//!   who buy tickets and spend in town, hires staff, and residents enjoy it
//!   too.
//!
//! All rule-based.

use super::*;
use serde_json::json;

/// (name, difficulty 1–3, km, what you see).
pub const TRAILS: [(&str, u8, f64, &str); 5] = [
    ("Normafa Loop", 1, 4.0, "the beech woods and the old ski meadow"),
    ("János Hill Lookout", 2, 6.0, "the Elisabeth Lookout and the whole of Eden below"),
    ("Hármashatár Ridge", 2, 8.0, "hang-gliders riding the wind off the ridge"),
    ("Pilis Summit Trail", 3, 14.0, "the bare summit of Pilis and the plains beyond"),
    ("Dobogókő Crossing", 3, 18.0, "the Danube Bend from the high crags"),
];

pub const TRAIL_HUT: &str = "Normafa Trail Hut";
const HUT_COST: f64 = 6_000.0;

/// What a mayor can make of Eden: (key, name, cost, build days, ticket, pitch).
pub const DESTINATIONS: [(&str, &str, f64, f64, f64, &str); 5] = [
    ("cablecar", "Pilis Cable Car", 110_000.0, 200.0, 6.0, "a cable car from the edge of Buda to the summit of Pilis, with a lookout café at the top"),
    ("baths", "Széchenyi Thermal Baths", 140_000.0, 260.0, 5.0, "thermal baths fed by the hot springs under City Park: steaming outdoor pools, open all winter"),
    ("ski", "Normafa Ski Slopes", 80_000.0, 150.0, 7.0, "ski runs and a lift on the snowy slopes above Normafa"),
    ("market", "Danube Promenade Market", 35_000.0, 90.0, 0.0, "a riverside promenade with stalls all year and a Christmas market every December"),
    ("museum", "Castle Hill Museum", 60_000.0, 160.0, 4.0, "a museum of Eden's story on Castle Hill, and a heritage trail through the old streets"),
];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Destination {
    pub key: String,
    pub name: String,
    /// "building", "open" or "rejected".
    pub stage: String,
    pub proposed: f64,
    #[serde(default)]
    pub by: Option<AgentId>,
    pub cost: f64,
    #[serde(default)]
    pub spent: f64,
    pub build_days: f64,
    #[serde(default)]
    pub opened: Option<f64>,
    #[serde(default)]
    pub votes: (u32, u32),
    #[serde(default)]
    pub staff: Vec<AgentId>,
    #[serde(default)]
    pub visitors_today: u32,
    #[serde(default)]
    pub locals_today: u32,
    #[serde(default)]
    pub visitors_total: u64,
    #[serde(default)]
    pub income_total: f64,
    /// 0..1: how well known it is.
    #[serde(default)]
    pub reputation: f64,
    #[serde(default)]
    pub best_day: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Mountains {
    /// Who is out on each trail today.
    #[serde(default)]
    pub hikers_today: BTreeMap<String, u32>,
    #[serde(default)]
    pub hikes_total: u64,
    #[serde(default)]
    pub injuries: u32,
    #[serde(default)]
    pub rescues: u32,
    #[serde(default)]
    pub hut_open: Option<f64>,
    #[serde(default)]
    pub last_summary: f64,
    #[serde(default)]
    pub destinations: Vec<Destination>,
    /// When the mayor last weighed up a new destination.
    #[serde(default)]
    pub last_idea: f64,
    #[serde(default)]
    pub tourists_today: u32,
}

impl World {
    /// Daily.
    pub(super) fn mountains_day(&mut self) {
        self.hiking_day();
        self.tourism_idea_day();
        self.destinations_day();
    }

    // ---------- hiking ----------

    fn hiking_day(&mut self) {
        let weekend = self.is_weekend();
        let rain = self.is_rainy();
        let season = self.season();
        let winter = season == "winter";
        let year = self.year;
        let hut = self.civic.mountains.hut_open.is_some();
        let mut today: BTreeMap<String, u32> = BTreeMap::new();
        let mut out: Vec<AgentId> = Vec::new();
        let ids: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.age_years >= 10.0 && a.age_years < 78.0 && a.health > 0.45 && a.jailed_until <= year).map(|a| a.id).collect();
        let mut mishaps: Vec<(AgentId, String, bool)> = Vec::new();
        for id in ids {
            if out.contains(&id) {
                continue;
            }
            let a = &self.agents[&id];
            let free = weekend || a.workplace.is_none() || a.age_years >= 65.0;
            if !free {
                continue;
            }
            let t = &a.traits;
            let keen = 0.5 + 0.6 * t.openness as f64 + 0.3 * t.conscientiousness as f64 - 0.3 * t.neuroticism as f64;
            let base = if weekend { 0.022 } else { 0.006 } * keen * if rain { 0.25 } else { 1.0 } * if winter { 0.45 } else if season == "autumn" { 1.25 } else { 1.0 };
            if !chance(base) {
                continue;
            }
            // Fitter legs take on harder trails; winter shuts the high ones.
            let fit = 0.6 * a.health as f64 + 0.2 * t.conscientiousness as f64 + if a.age_years < 50.0 { 0.2 } else { 0.0 };
            let max = if winter { 1 } else { (1.0 + fit * 2.4).floor().clamp(1.0, 3.0) as u8 };
            let options: Vec<&(&str, u8, f64, &str)> = TRAILS.iter().filter(|x| x.1 <= max).collect();
            let trail = options[rand::random_range(0..options.len())];
            // Friends along for the day.
            let mut group = vec![id];
            if chance(0.55) {
                for f in self.pals(id, 0.3, 3) {
                    if !out.contains(&f) && self.agents.get(&f).is_some_and(|x| x.alive() && x.health > 0.45 && x.age_years >= 10.0) && chance(0.6) {
                        group.push(f);
                    }
                }
            }
            for &g in &group {
                out.push(g);
                if let Some(x) = self.agents.get_mut(&g) {
                    x.mood = lift(x.mood, 0.05 + 0.03 * trail.1 as f32);
                    x.health = (x.health + 0.004 * trail.1 as f32).min(1.0);
                    if chance(0.15) {
                        let what = match season {
                            "autumn" => " — the woods were gold and red",
                            "spring" => " — wildflowers all along the path",
                            "winter" => " — snowshoes, and our breath in clouds",
                            _ => "",
                        };
                        x.remember(format!("I hiked the {} and saw {}{what}.", trail.0, trail.3));
                    }
                }
            }
            for i in 0..group.len() {
                for j in i + 1..group.len() {
                    let r = self.rel(group[i], group[j]);
                    r.affinity = (r.affinity + 0.03).min(1.0);
                }
            }
            *today.entry(trail.0.to_string()).or_default() += group.len() as u32;
            // Mishaps: harder trails, wet rock and ice raise the odds; the hut lowers them.
            let risk = 0.0025 * (trail.1 as f64).powi(2) * if rain { 1.6 } else { 1.0 } * if winter { 1.8 } else { 1.0 } * if hut { 0.5 } else { 1.0 };
            if chance(risk * group.len() as f64) {
                let who = group[rand::random_range(0..group.len())];
                mishaps.push((who, trail.0.to_string(), trail.1 == 3 && chance(0.4)));
            }
        }
        let total: u32 = today.values().sum();
        // ---- Mishaps and the mountain rescue. ----
        for (who, trail, lost) in mishaps {
            let n = self.name(who);
            let hurt = if lost { rf(0.02, 0.1) } else { rf(0.08, 0.25) };
            if let Some(a) = self.agents.get_mut(&who) {
                a.health = (a.health - hurt).max(0.05);
                a.remember(if lost { format!("I got lost on the {trail} and the mountain rescue found me after dark.") } else { format!("I hurt myself on the {trail}.") });
            }
            self.feel(who, if lost { "anxious" } else { "frustrated" });
            if lost {
                self.civic.mountains.rescues += 1;
                self.log("mountain_rescue", who, None, None, format!("{n} got lost on the {trail} as the light went — the mountain rescue found them by torchlight and walked them down, cold but safe."), json!({"trail": trail}));
            } else {
                self.civic.mountains.injuries += 1;
                let how = pick(&["turned an ankle", "slipped on wet rock", "took a tumble on the scree", "twisted a knee on the descent"]);
                self.log("hiking_injury", who, None, None, format!("{n} {how} on the {trail} and limped home with help."), json!({"trail": trail}));
            }
        }
        // ---- A trail hut, once the hills have shown they need one. ----
        let m = &self.civic.mountains;
        if m.hut_open.is_none() && m.rescues + m.injuries >= 3 && !self.austerity() && self.civic.treasury > HUT_COST + 15_000.0 {
            self.book("trails", -HUT_COST);
            self.ensure_named(TRAIL_HUT, PlaceKind::Park, "A timber trail hut opens at the Normafa trailhead: maps, a first-aid post, hot tea, and a phone line to the mountain rescue.");
            self.civic.mountains.hut_open = Some(year);
            let by = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
            let hut = self.works(TRAIL_HUT);
            self.log("trail_hut", self.civic.mayor.unwrap_or(GOD_ID), None, hut, format!("{by} opened the {TRAIL_HUT} after one too many rescues in the hills: marked trails, maps, first aid and a warden on weekends (${HUT_COST:.0})."), json!({}));
        }
        // ---- A word on the weekend in the hills. ----
        if weekend && total >= 12 && year - self.civic.mountains.last_summary > 13.0 / 365.0 {
            self.civic.mountains.last_summary = year;
            let (top, n) = today.iter().max_by_key(|x| *x.1).map(|(k, v)| (k.clone(), *v)).unwrap_or_default();
            let mood = match season {
                "autumn" => "under the autumn colours",
                "spring" => "among the first wildflowers",
                "winter" => "on snowshoes through the white woods",
                _ => "in the summer sun",
            };
            self.log("hiking_day", GOD_ID, None, self.works(TRAIL_HUT), format!("{total} people went hiking in the hills {mood}; the {top} was busiest ({n})."), json!({"hikers": total, "trails": today}));
        }
        let mm = &mut self.civic.mountains;
        mm.hikes_total += total as u64;
        mm.hikers_today = today;
    }

    // ---------- tourist destinations ----------

    /// Monthly, a mayor may think up a destination and put it to the Council.
    fn tourism_idea_day(&mut self) {
        let Some(mayor) = self.civic.mayor.filter(|_| !self.civic.politics.acting_mayor) else { return };
        let year = self.year;
        if year - self.civic.mountains.last_idea < 1.0 / 12.0 {
            return;
        }
        self.civic.mountains.last_idea = year;
        let pop = self.alive_count();
        // One big project at a time, and a year to see how the last one does.
        if pop < 120 || self.austerity() || self.civic.mountains.destinations.iter().any(|d| d.stage == "building" || (d.stage != "rejected" && year - d.proposed < 1.0)) {
            return;
        }
        // What isn't built yet (and wasn't turned down in the last two years).
        let open: Vec<&(&str, &str, f64, f64, f64, &str)> = DESTINATIONS
            .iter()
            .filter(|d| !self.civic.mountains.destinations.iter().any(|x| x.key == d.0 && (x.stage != "rejected" || year - x.proposed < 2.0)))
            .filter(|d| self.civic.treasury > d.2 * 0.6 + 40_000.0)
            .collect();
        if open.is_empty() {
            return;
        }
        let a = &self.agents[&mayor];
        let t = &a.traits;
        let policy = self.civic.policy.as_deref().unwrap_or("");
        let travellers = if self.rail_open() { 0.15 } else { 0.0 } + if self.any_airport() { 0.15 } else { 0.0 };
        let keen = 0.3 * t.openness as f64 + 0.3 * t.extraversion as f64 + match policy { "festivals" => 0.3, "business" => 0.2, "low_taxes" => -0.2, _ => 0.0 } + travellers + (self.civic.treasury / 1_000_000.0).min(0.2);
        if keen + rf(0.0, 0.3) as f64 <= 0.75 || !chance(0.35) {
            return;
        }
        // The one that suits this mayor and this town best.
        let hikes = self.civic.mountains.hikes_total as f64;
        let pick = open
            .iter()
            .max_by(|x, y| {
                let s = |d: &&(&str, &str, f64, f64, f64, &str)| -> f64 {
                    rf(0.0, 0.4) as f64
                        + match d.0 {
                            "cablecar" | "ski" => 0.2 * t.openness as f64 + (hikes / 5000.0).min(0.3),
                            "baths" => 0.3 * (1.0 - t.neuroticism as f64) + 0.1,
                            "market" => 0.3 * t.extraversion as f64 + if policy == "festivals" { 0.3 } else { 0.0 },
                            "museum" => 0.3 * t.conscientiousness as f64,
                            _ => 0.0,
                        }
                };
                s(x).total_cmp(&s(y))
            })
            .copied()
            .copied()
            .unwrap();
        let (key, name, cost, days, _, pitch) = pick;
        let mn = a.name.clone();
        let th = self.town_hall();
        self.log("tourism_idea", mayor, None, Some(th), format!("Mayor {mn} has a dream for Eden: {pitch} — the {name}, for about ${cost:.0}. \"People will come from all over to see it.\" It goes to the Council."), json!({"destination": key, "cost": cost}));
        // The Council votes.
        let council: Vec<AgentId> = self.civic.politics.council.iter().copied().filter(|c| self.agents.get(c).is_some_and(|x| x.alive())).collect();
        let strain = cost / self.civic.treasury.max(1.0);
        let (mut yes, mut no) = (0u32, 0u32);
        for c in &council {
            let focus = self.party_of(*c).and_then(|p| self.party(p)).map(|p| p.focus.clone()).unwrap_or_default();
            let lean = match (focus.as_str(), key) {
                ("festivals", _) => 0.35,
                ("business", _) => 0.25,
                ("science", "museum") => 0.3,
                ("health", "baths") => 0.35,
                ("parks", "cablecar" | "ski") => -0.35,
                ("parks", _) => 0.05,
                ("low_taxes", _) => -0.35,
                _ => 0.0,
            };
            let regard = self.rels.get(&key_of(*c, mayor)).map(|r| r.affinity as f64).unwrap_or(0.0);
            let s = lean + 0.25 * regard + 0.15 - 0.6 * strain - 0.3 * self.fiscal_stress() + rf(-0.25, 0.25) as f64 + if *c == mayor { 1.0 } else { 0.0 };
            if s > 0.0 { yes += 1 } else { no += 1 }
        }
        let passed = council.is_empty() || yes > no;
        let year = self.year;
        let mut d = Destination { key: key.into(), name: name.into(), stage: if passed { "building".into() } else { "rejected".into() }, proposed: year, by: Some(mayor), cost, build_days: days, votes: (yes, no), ..Default::default() };
        if passed {
            let site = match key {
                "cablecar" => "Surveyors climb Pilis to stake out the cable car's pylons.",
                "ski" => "Workers clear the first ski runs above Normafa.",
                "baths" => "Drillers find the hot springs under City Park.",
                "market" => "Pavers start on the riverside promenade.",
                _ => "Builders put up scaffolding on Castle Hill.",
            };
            self.ensure_named(name, if key == "baths" { PlaceKind::Sports } else { PlaceKind::Park }, site);
            self.log("tourism_approved", mayor, None, self.works(name), format!("The Council backed Mayor {mn}'s {name}, {yes} to {no}. Work starts now: about {days:.0} days."), json!({"destination": key, "yes": yes, "no": no}));
            self.feel(mayor, "excited");
        } else {
            self.log("tourism_rejected", mayor, None, Some(th), format!("The Council turned down Mayor {mn}'s {name}, {no} to {yes}: too dear, or not what Eden needs."), json!({"destination": key, "yes": yes, "no": no}));
            self.feel(mayor, "frustrated");
            d.spent = 0.0;
        }
        self.civic.mountains.destinations.push(d);
    }

    fn destinations_day(&mut self) {
        let season = self.season();
        let month = ((self.year.fract() * 12.0) as u32) % 12;
        let weekend = self.is_weekend();
        let travellers = 1.0 + if self.rail_open() { 0.4 } else { 0.0 } + if self.any_airport() { 0.4 } else { 0.0 };
        let air_bad = self.civic.utilities.air.aqi > 150.0;
        let pop = self.alive_count() as f64;
        let mut tourists = 0u32;
        for i in 0..self.civic.mountains.destinations.len() {
            let d = self.civic.mountains.destinations[i].clone();
            match d.stage.as_str() {
                "building" => {
                    let daily = d.cost / d.build_days;
                    let st = self.works(&d.name);
                    if self.civic.treasury > daily + 5000.0 {
                        self.book("tourism construction", -daily * self.works_discount());
                        self.civic.mountains.destinations[i].spent += daily;
                    }
                    let pct = self.civic.mountains.destinations[i].spent / d.cost;
                    if (d.spent / d.cost * 2.0).floor() < (pct * 2.0).floor() && pct < 1.0 {
                        self.log("tourism_progress", GOD_ID, None, st, format!("The {} is half built.", d.name), json!({"destination": d.key}));
                    }
                    if pct >= 1.0 {
                        let year = self.year;
                        let dm = &mut self.civic.mountains.destinations[i];
                        dm.stage = "open".into();
                        dm.opened = Some(year);
                        dm.reputation = 0.25;
                        if let Some(s) = st {
                            let crew = self.crew_of(vec![], 3, s, &d.name, "tourism_hired", "attendant");
                            self.civic.mountains.destinations[i].staff = crew;
                        }
                        let who = d.by.map(|m| format!(" — Mayor {}'s idea —", self.name(m))).unwrap_or_default();
                        let what = match d.key.as_str() {
                            "cablecar" => "The first cabins swung up the mountain to cheers, and the lookout café served its first coffee above the clouds.",
                            "baths" => "Steam rose off the outdoor pools as the first bathers stepped into the hot water.",
                            "ski" => "The lift creaked into life and the first skiers carved down above Normafa.",
                            "market" => "Stalls lined the river and a brass band played on the promenade.",
                            _ => "The doors opened on Eden's story, from its founders to today.",
                        };
                        self.log("tourism_opened", d.by.unwrap_or(GOD_ID), None, st, format!("The {}{who} is open! {what}", d.name), json!({"destination": d.key}));
                    }
                }
                "open" => {
                    // Seasons: what people come for, and when.
                    let season_pull = match (d.key.as_str(), season) {
                        ("ski", "winter") => 1.6,
                        ("ski", _) => 0.0,
                        ("cablecar", "summer" | "autumn") => 1.3,
                        ("cablecar", "winter") => 0.5,
                        ("baths", "winter") => 1.4,
                        ("market", _) if month == 11 => 2.5,
                        ("market", "summer") => 1.2,
                        _ => 1.0,
                    };
                    let base = match d.key.as_str() {
                        "baths" => 40.0,
                        "cablecar" => 35.0,
                        "ski" => 45.0,
                        "market" => 30.0,
                        _ => 20.0,
                    };
                    let rep = d.reputation;
                    let visitors = (base * season_pull * (0.4 + rep) * travellers * if weekend { 1.6 } else { 1.0 } * rf(0.7, 1.3) as f64).round() as u32;
                    // Locals go too, mostly at weekends.
                    let locals = if season_pull > 0.0 { (pop * if weekend { 0.03 } else { 0.008 } * season_pull * rf(0.6, 1.4) as f64).round() as u32 } else { 0 };
                    if locals > 0 {
                        let who: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.money > 30.0).map(|a| a.id).collect();
                        for _ in 0..locals.min(who.len() as u32) {
                            let id = who[rand::random_range(0..who.len())];
                            if let Some(a) = self.agents.get_mut(&id) {
                                a.mood = lift(a.mood, 0.04);
                                let tk = DESTINATIONS.iter().find(|x| x.0 == d.key).map(|x| x.4).unwrap_or(0.0) * 0.5;
                                a.money -= tk;
                                *a.spending.entry("leisure".into()).or_default() += tk;
                                if chance(0.05) {
                                    a.remember(format!("A day at the {} — worth every cent.", d.name));
                                }
                            }
                        }
                    }
                    let ticket = DESTINATIONS.iter().find(|x| x.0 == d.key).map(|x| x.4).unwrap_or(0.0);
                    let income = visitors as f64 * ticket + locals as f64 * ticket * 0.5;
                    if income > 0.0 {
                        self.book("tourism tickets", income);
                    }
                    self.book("tourism upkeep", -(d.cost / 4000.0));
                    // Staff.
                    let st = self.works(&d.name);
                    if let Some(s) = st {
                        let crew = self.crew_of(d.staff.clone(), 3, s, &d.name, "tourism_hired", "attendant");
                        for (k, p) in crew.iter().enumerate() {
                            let pay = if k == 0 { 8.0 } else { 5.0 };
                            self.book("tourism wages", -pay);
                            if let Some(a) = self.agents.get_mut(p) {
                                a.earn("wages", pay);
                            }
                        }
                        self.civic.mountains.destinations[i].staff = crew;
                    }
                    // Word of mouth: grows while it's busy and the air is clean.
                    let drift = if air_bad { -0.002 } else { 0.0015 * (visitors as f64 / 40.0).min(1.5) };
                    let total = d.visitors_total + visitors as u64;
                    self.civic.ventures.visitors_today += visitors as f64;
                    tourists += visitors;
                    // Milestones and record days.
                    let step = 10_000u64;
                    if total / step > d.visitors_total / step {
                        self.log("tourism_milestone", GOD_ID, None, st, format!("The {} welcomed its {}th visitor.", d.name, (total / step) * step), json!({"destination": d.key, "visitors": total}));
                    }
                    if visitors as f64 > (d.best_day.max(80) as f64) * 1.15 {
                        self.log("tourism_record", GOD_ID, None, st, format!("A record day at the {}: {visitors} visitors{}.", d.name, if d.key == "market" && month == 11 { " under the Christmas lights" } else { "" }), json!({"destination": d.key, "visitors": visitors}));
                    }
                    let dm = &mut self.civic.mountains.destinations[i];
                    dm.reputation = (dm.reputation + drift).clamp(0.05, 1.0);
                    dm.visitors_today = visitors;
                    dm.locals_today = locals;
                    dm.visitors_total = total;
                    dm.income_total += income;
                    dm.best_day = dm.best_day.max(visitors);
                }
                _ => {}
            }
        }
        self.civic.mountains.tourists_today = tourists;
    }

    pub fn is_tourism_staff(&self, id: AgentId) -> bool {
        self.civic.mountains.destinations.iter().any(|d| d.staff.contains(&id))
    }

    pub fn mountains_json(&self) -> serde_json::Value {
        let m = &self.civic.mountains;
        json!({
            "trails": TRAILS.iter().map(|t| json!({"name": t.0, "difficulty": t.1, "km": t.2, "sight": t.3, "hikers_today": m.hikers_today.get(t.0).copied().unwrap_or(0)})).collect::<Vec<_>>(),
            "hikers_today": m.hikers_today.values().sum::<u32>(), "hikes_total": m.hikes_total, "injuries": m.injuries, "rescues": m.rescues, "hut_open": m.hut_open,
            "tourists_today": m.tourists_today,
            "destinations": m.destinations.iter().map(|d| json!({
                "key": d.key, "name": d.name, "stage": d.stage, "proposed": d.proposed, "by": d.by.map(|x| self.name(x)), "cost": d.cost, "built_pct": (d.spent / d.cost).min(1.0),
                "opened": d.opened, "votes": [d.votes.0, d.votes.1], "visitors_today": d.visitors_today, "locals_today": d.locals_today, "visitors_total": d.visitors_total,
                "income_total": d.income_total, "reputation": d.reputation, "best_day": d.best_day, "staff": d.staff.iter().map(|x| self.name(*x)).collect::<Vec<_>>(),
            })).collect::<Vec<_>>(),
            "ideas_left": DESTINATIONS.iter().filter(|d| !m.destinations.iter().any(|x| x.key == d.0 && x.stage != "rejected")).map(|d| json!({"name": d.1, "cost": d.2, "pitch": d.5})).collect::<Vec<_>>(),
        })
    }
}

fn key_of(a: AgentId, b: AgentId) -> (AgentId, AgentId) {
    key(a, b)
}
