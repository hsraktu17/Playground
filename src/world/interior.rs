//! What it looks like inside a building: who is there and what they are
//! doing, who works there and what they earn, plus whatever that kind of
//! place keeps (a company's books, the school's classes, the jail's cells…).

use super::*;
use serde_json::{Value, json};

impl World {
    /// A finer label than PlaceKind (all civic buildings are "office").
    pub fn place_role(&self, id: u32) -> &'static str {
        let Some(p) = self.places.get(id as usize) else { return "unknown" };
        let n = p.name.as_str();
        if self.businesses.values().any(|b| b.place == id) {
            return "company";
        }
        if let Some(r) = self.venture_role(id) {
            return r;
        }
        if n == "Danube River Cruise" {
            return "cruise";
        }
        if n == "Royal Palace" {
            return "palace";
        }
        if n == super::utilities::POWER_STATION {
            return "power";
        }
        if n == super::utilities::WATERWORKS {
            return "water";
        }
        if n == super::utilities::SEWAGE_WORKS {
            return "sewer";
        }
        if n == super::services::WASTE_DEPOT {
            return "waste";
        }
        if n == super::services::FIRE_STATION {
            return "fire";
        }
        if n == super::railway::RAIL_STATION {
            return "railway";
        }
        if n == super::seaport::PORT_NAME {
            return "port";
        }
        if n == super::mountains::TRAIL_HUT {
            return "hut";
        }
        if let Some(d) = super::mountains::DESTINATIONS.iter().find(|d| d.1 == n) {
            return d.0;
        }
        match p.kind {
            PlaceKind::Home => "home",
            PlaceKind::Supermarket => "shop",
            PlaceKind::Cafe => "cafe",
            PlaceKind::Pub => "pub",
            PlaceKind::Restaurant => "restaurant",
            PlaceKind::Park => "park",
            PlaceKind::Sports => "sports",
            PlaceKind::Hospital => "hospital",
            PlaceKind::Chapel => "chapel",
            PlaceKind::Cemetery => "cemetery",
            PlaceKind::ResearchLab => "lab",
            PlaceKind::Bank => "bank",
            _ if n.contains("Tech Lab") => "tech_lab",
            _ if n.contains("School") => "school",
            _ if n.contains("University") => "university",
            _ if n.contains("Town Hall") => "town_hall",
            _ if n.contains("Courthouse") => "court",
            _ if n.contains("Police") => "police",
            _ if n.contains("Jail") => "jail",
            _ if n.contains("Recovery") => "rehab",
            _ if n.contains("Exchange") => "exchange",
            _ if n.contains("Metro") => "metro",
            _ if n.contains("Airport") || n.contains("Airfield") => "airport",
            _ if n.contains("Tech Works") => "tech_works",
            _ if n.contains("Depot") => "depot",
            _ if n.contains("Old Mill") => "mill",
            PlaceKind::Workshop => "workshop",
            _ => "office",
        }
    }

    fn doing_text(&self, a: &Agent) -> String {
        if a.status == Status::Asleep {
            return "asleep".into();
        }
        if a.busy {
            return "deep in conversation".into();
        }
        let s = match a.activity {
            Activity::Working => match self.job_title(a.id) {
                Some(t) => format!("working ({t})"),
                None => "working".into(),
            },
            Activity::Eating => "eating".into(),
            Activity::Shopping => "shopping".into(),
            Activity::Socializing => "chatting with friends".into(),
            Activity::Studying => "in class".into(),
            Activity::Playing => "playing".into(),
            Activity::Resting => "resting".into(),
            Activity::Strolling => "out for a walk".into(),
            Activity::Sleeping => "sleeping".into(),
            Activity::Recovering => "recovering".into(),
            Activity::Researching => "at the lab bench".into(),
            #[allow(unreachable_patterns)]
            _ => format!("{:?}", a.activity).to_lowercase(),
        };
        s
    }

    /// A few words for the building's sign on the map, plus a trend (-1/0/1)
    /// and a money figure for the map's money overlay.
    pub fn place_badge(&self, id: u32) -> (String, i8, Option<f64>) {
        let short = |n: f64| if n.abs() >= 1000.0 { format!("${:.1}k", n / 1000.0) } else { format!("${n:.0}") };
        let first = |a: AgentId| self.name(a).split(' ').next().unwrap_or("").to_string();
        match self.place_role(id) {
            "company" => {
                let Some(b) = self.businesses.values().find(|b| b.place == id) else { return (String::new(), 0, None) };
                let m = self.civic.growth.get(&b.id).map(|g| g.monthly.clone()).unwrap_or_default();
                let (last, prev) = (m.last().copied(), m.len().checked_sub(2).map(|i| m[i]));
                let trend = match (last, prev) {
                    (Some(l), Some(p)) if l > p * 1.05 => 1,
                    (Some(l), Some(p)) if l < p * 0.95 => -1,
                    _ => 0,
                };
                let listed = if self.civic.exchange.listings.contains_key(&b.id) { " 📈" } else { "" };
                (match last { Some(l) => format!("{}/mo{listed}", short(l)), None => format!("bank {}{listed}", short(b.funds)) }, trend, Some(b.funds))
            }
            "school" => {
                let avgs: Vec<f32> = self.civic.school.cards.keys().filter_map(|p| self.pupil_average(*p)).collect();
                let g = if avgs.is_empty() { "—".to_string() } else { super::school::letter(avgs.iter().sum::<f32>() / avgs.len() as f32).to_string() };
                (format!("{} teachers · avg {g}", self.teachers().len()), 0, None)
            }
            "university" => (format!("{} students", self.civic.students.len()), 0, None),
            "jail" => (format!("{} inmates", self.agents.values().filter(|a| a.alive() && a.jailed_until > self.year).count()), 0, None),
            "hospital" => (format!("{} unwell", self.agents.values().filter(|a| a.alive() && a.health < 0.45).count()), 0, None),
            "town_hall" => (self.civic.mayor.map(|m| format!("Mayor {}", first(m))).unwrap_or("no mayor".into()), 0, Some(self.civic.treasury)),
            "court" => (format!("{} cases waiting", self.court_json()["pending"].as_array().map(|a| a.len()).unwrap_or(0)), 0, None),
            "police" => (format!("{} officers", self.civic.police.len()), 0, None),
            "bank" => (format!("{} saved", short(self.bank.deposits.values().sum::<f64>())), 0, Some(self.bank.deposits.values().sum::<f64>())),
            "exchange" => (format!("{} listed", self.civic.exchange.listings.len()), 0, None),
            "depot" => (format!("{} buses", self.civic.transit.buses), 0, None),
            "water" => {
                let u = &self.civic.utilities.water;
                (if u.dark.is_empty() { format!("pumping {:.0}", u.served) } else { "dry taps".to_string() }, 0, None)
            }
            "sewer" => {
                let s = &self.civic.utilities.sewer;
                (if s.overflow > 0.0 { "overflowing".to_string() } else { format!("treating {:.0}", s.load) }, 0, None)
            }
            "waste" => {
                let w = &self.civic.utilities.waste;
                (if w.board.dark.is_empty() { format!("collecting {:.0} · tip {:.0}% full", w.board.served, w.landfill * 100.0) } else { "missing rounds".to_string() }, 0, None)
            }
            "fire" => {
                let f = &self.civic.utilities.fire;
                (format!("{} fires · {} saved", f.fires, f.saved), 0, None)
            }
            "power" => {
                let u = &self.civic.utilities.power;
                let supply = u.capacity * (0.55 + 0.45 * u.condition.clamp(0.0, 1.0));
                (if u.dark.is_empty() { format!("load {:.0}%", if supply > 0.0 { 100.0 * u.demand / supply } else { 0.0 }) } else { "blackout".to_string() }, 0, None)
            }
            "metro" => (format!("{} riders today", self.civic.transit.riders_today.1), 0, None),
            "hut" => {
                let m = &self.civic.mountains;
                (format!("{} hiking today", m.hikers_today.values().sum::<u32>()), 0, None)
            }
            "cablecar" | "baths" | "ski" | "market" | "museum" => {
                let d = self.civic.mountains.destinations.iter().find(|d| d.name == self.places[id as usize].name);
                (d.map(|d| if d.stage == "open" { format!("{} visitors · {} locals", d.visitors_today, d.locals_today) } else { format!("{:.0}% built", 100.0 * (d.spent / d.cost).min(1.0)) }).unwrap_or_default(), 0, None)
            }
            "railway" => {
                let r = &self.civic.transit.rail;
                (if r.stage == "open" { format!("{} trains · {} visitors{}", r.trains_today, r.visitors_today, if r.delayed_today > 0 { format!(" · {} late", r.delayed_today) } else { String::new() }) } else { format!("{:.0}% built", 100.0 * (r.spent / 90_000.0).min(1.0)) }, 0, None)
            }
            "airport" => (self.civic.ventures.list.iter().find(|v| v.place == Some(id)).map(|v| if v.passengers > 0 || v.visitors == 0 { format!("{} passengers", v.passengers) } else { format!("{} travellers", v.visitors) }).unwrap_or_default(), 0, None),
            "construction" => (self.site_json(id).map(|s| format!("{:.0}% · {} builders", s["built_pct"].as_f64().unwrap_or(0.0) * 100.0, s["builders"].as_array().map(|b| b.len()).unwrap_or(0))).unwrap_or_default(), 0, None),
            "hotel" | "attraction" | "factory" | "store" | "transit" | "venture" => (format!("{} visitors", self.civic.ventures.list.iter().find(|v| v.place == Some(id)).map(|v| v.visitors).unwrap_or(0)), 0, None),
            "tech_works" => (format!("staff of {}", self.civic.ventures.list.iter().find(|v| v.place == Some(id)).map(|v| v.staff.len()).unwrap_or(0)), 0, None),
            "mill" => (format!("crew of {}", self.civic.mill.crew.len()), 0, None),
            "shop" | "cafe" | "pub" | "restaurant" => {
                let who = self.operator_of(id).map(|o| format!("run by {}", first(o))).unwrap_or("town-run".into());
                (who, 0, None)
            }
            _ => (String::new(), 0, None),
        }
    }

    pub fn place_interior_json(&self, id: u32) -> Value {
        let Some(p) = self.places.get(id as usize) else { return Value::Null };
        let role = self.place_role(id);
        let here: Vec<Value> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.location == id)
            .map(|a| {
                json!({"id": a.id, "name": a.name, "gender": a.gender, "age": a.age_years, "tier": a.tier, "status": a.status, "activity": a.activity,
                       "emotion": a.emotion, "mood": a.mood, "busy": a.busy, "doing": self.doing_text(a), "title": self.job_title(a.id),
                       "works_here": a.workplace == Some(id)})
            })
            .collect();
        let mut here = here;
        here.sort_by_key(|h| h["id"].as_u64().unwrap_or(0));
        let staff: Vec<Value> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.workplace == Some(id))
            .map(|a| json!({"id": a.id, "name": a.name, "title": self.job_title(a.id), "pay": self.daily_wage(a.id), "rank": a.job_rank, "mood": a.mood, "here": a.location == id}))
            .collect();
        let mut extra = json!({});
        match role {
            "company" => {
                if let Some(b) = self.businesses.values().find(|b| b.place == id) {
                    extra = json!({"business": self.business_json(b.id)});
                }
            }
            "home" => {
                let res: Vec<Value> = self
                    .agents
                    .values()
                    .filter(|a| a.alive() && a.home == id)
                    .map(|a| json!({"id": a.id, "name": a.name, "age": a.age_years, "title": self.job_title(a.id), "home_now": a.location == id,
                                    "partner": a.spouse.or(a.partner).map(|s| self.name(s))}))
                    .collect();
                extra = json!({"residents": res});
            }
            "school" => extra = json!({"school": self.school_json()}),
            "university" => extra = json!({"university": self.education_json()}),
            "town_hall" => extra = json!({"election": self.election_json(), "politics": self.politics_json()}),
            "court" => extra = json!({"court": self.court_json()}),
            "police" => extra = json!({"police": self.police_json()}),
            "jail" => {
                let inmates: Vec<Value> = self
                    .agents
                    .values()
                    .filter(|a| a.alive() && a.jailed_until > self.year)
                    .map(|a| json!({"id": a.id, "name": a.name, "days_left": (a.jailed_until - self.year) * 365.0, "age": a.age_years}))
                    .collect();
                extra = json!({"inmates": inmates});
            }
            "rehab" => extra = json!({"rehab": self.rehab_json()}),
            "exchange" => extra = json!({"market": self.market_json()}),
            "depot" | "metro" => extra = json!({"transit": self.transit_json()}),
            "construction" => extra = json!({"site": self.site_json(id)}),
            "airport" | "tech_works" | "hotel" | "attraction" | "factory" | "store" | "transit" | "venture" => extra = json!({"venture": self.ventures_json()["ventures"].as_array().and_then(|v| v.iter().find(|x| x["place"] == json!(id)).cloned())}),
            "mill" => extra = json!({"mill": self.mill_json()}),
            "tech_lab" => extra = json!({"tech": self.tech_lab_json()}),
            "hospital" => {
                let pats: Vec<Value> = self
                    .agents
                    .values()
                    .filter(|a| a.alive() && (a.health < 0.45 || (a.location == id && a.workplace != Some(id))))
                    .map(|a| json!({"id": a.id, "name": a.name, "age": a.age_years, "health": a.health, "here": a.location == id}))
                    .collect();
                extra = json!({"patients": pats});
            }
            "cemetery" => {
                let mut graves: Vec<Value> = self
                    .agents
                    .values()
                    .filter(|a| a.status == Status::Dead)
                    .map(|a| json!({"id": a.id, "name": a.name, "age": a.age_years, "cause": a.cause_of_death}))
                    .collect();
                graves.reverse();
                extra = json!({"graves": graves});
            }
            "shop" | "cafe" | "pub" | "restaurant" => {
                let owner = self.owner_of(id).map(|o| self.name(o));
                extra = json!({"owner": owner, "price": super::civic::sale_price(p.kind)});
            }
            _ => {}
        }
        json!({"id": id, "name": p.name, "kind": p.kind, "role": role, "here": here, "staff": staff, "extra": extra, "year": self.year,
               "hour": (self.year * 365.0 * 24.0) % 24.0})
    }
}
