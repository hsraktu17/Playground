//! Cars: Eden's car factories build cars on weekdays and sell them — to
//! residents who can afford one, to businesses that need a van, and out of
//! town to buyers who come through the airport. An engine workshop supplies
//! each car's engine. What a factory earns is what it sells; unsold cars sit
//! in its yard. All rule-based, no AI calls.

use super::ventures::{Stage, Venture};
use super::*;
use serde_json::json;

/// A car someone owns.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Car {
    pub model: String,
    pub maker: u64,
    pub price: f64,
    pub year: f64,
}

/// One factory's (or engine workshop's) running tally.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Maker {
    /// Finished cars waiting for buyers.
    pub stock: f64,
    pub built: u64,
    pub local: u64,
    pub fleet: u64,
    pub export: u64,
    pub revenue: f64,
    /// Sales not yet collected into the venture's takings.
    pub pending: f64,
    pub month_export: u64,
    pub month_export_rev: f64,
    pub engines: u64,
    #[serde(default)]
    pub yard_full: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Cars {
    pub owned: BTreeMap<AgentId, Car>,
    /// Business id -> when it last bought a van.
    pub fleets: BTreeMap<u64, f64>,
    /// Venture id -> its tally.
    pub makers: BTreeMap<u64, Maker>,
    /// Recent sales: (year, buyer, model, price).
    pub sales: Vec<(f64, String, String, f64)>,
}

/// Models by price: (suffix, price, who it's for).
const MODELS: &[(&str, f64)] = &[("Sprite", 9_000.0), ("Tourer", 14_000.0), ("Grand", 24_000.0)];
const VAN: (&str, f64) = ("Hauler", 18_000.0);
const EXPORT_PRICE: f64 = 12_000.0;
/// What the engine workshop charges per engine.
const ENGINE_PRICE: f64 = 2_500.0;
/// Most finished cars a yard holds.
const YARD: f64 = 40.0;
/// A car lasts this long before its owner thinks of replacing it.
const CAR_LIFE: f64 = 10.0;
/// Fuel and repairs, per day.
const RUNNING: f64 = 4.0;

/// Whether a venture's description is about cars ("car", "cars", "car's"),
/// not carpets, carts or care homes.
pub(super) fn about_cars(what: &str) -> bool {
    what.split(|ch: char| !ch.is_alphanumeric()).any(|w| matches!(w, "car" | "cars" | "automobile" | "automobiles" | "motorcar"))
}

/// A factory that builds cars (industry).
pub fn is_car_maker(v: &Venture) -> bool {
    v.stage == Stage::Open && v.custom.as_ref().map(|c| c.category == "industry" && about_cars(&c.what)).unwrap_or(false)
}

/// A showroom or dealership: sells the factories' cars for a commission.
pub fn is_car_dealer(v: &Venture) -> bool {
    v.stage == Stage::Open && v.custom.as_ref().map(|c| c.category != "industry" && about_cars(&c.what)).unwrap_or(false)
}

/// A dealer's cut of each car it sells.
const COMMISSION: f64 = 0.12;

pub fn is_engine_maker(v: &Venture) -> bool {
    v.stage == Stage::Open && v.custom.as_ref().map(|c| c.what.contains("engine")).unwrap_or(false)
}

impl World {
    fn brand(&self, i: usize) -> String {
        let v = &self.civic.ventures.list[i];
        self.name(v.owner).split(' ').nth(1).unwrap_or("Eden").to_string()
    }

    /// Takes a factory's (or engine workshop's) sales since yesterday.
    pub(super) fn collect_car_sales(&mut self, vid: u64) -> f64 {
        self.civic.cars.makers.get_mut(&vid).map(|m| std::mem::take(&mut m.pending)).unwrap_or(0.0)
    }

    /// Sells one car from the factory with the most in its yard.
    fn sell_car(&mut self, makers: &[usize]) -> Option<usize> {
        let best = makers.iter().copied().filter(|i| self.civic.cars.makers.get(&self.civic.ventures.list[*i].id).map(|m| m.stock >= 1.0).unwrap_or(false)).max_by(|a, b| {
            let s = |i: &usize| self.civic.cars.makers[&self.civic.ventures.list[*i].id].stock;
            s(a).total_cmp(&s(b))
        })?;
        let vid = self.civic.ventures.list[best].id;
        self.civic.cars.makers.get_mut(&vid).unwrap().stock -= 1.0;
        Some(best)
    }

    fn note_sale(&mut self, i: usize, price: f64, buyer: String, model: String) {
        let vid = self.civic.ventures.list[i].id;
        let m = self.civic.cars.makers.entry(vid).or_default();
        m.pending += price;
        m.revenue += price;
        let y = self.year;
        self.civic.cars.sales.push((y, buyer, model, price));
        if self.civic.cars.sales.len() > 40 {
            self.civic.cars.sales.remove(0);
        }
    }

    pub(super) fn cars_day(&mut self) {
        let makers: Vec<usize> = (0..self.civic.ventures.list.len()).filter(|i| is_car_maker(&self.civic.ventures.list[*i])).collect();
        let engines: Vec<usize> = (0..self.civic.ventures.list.len()).filter(|i| is_engine_maker(&self.civic.ventures.list[*i])).collect();
        let dealers: Vec<usize> = (0..self.civic.ventures.list.len()).filter(|i| is_car_dealer(&self.civic.ventures.list[*i])).collect();
        self.car_running_costs();
        if makers.is_empty() {
            return;
        }
        // A showroom never builds cars: any it has (from before it was
        // recognised as one) go back to the factory's yard.
        for &d in &dealers {
            let did = self.civic.ventures.list[d].id;
            let left = self.civic.cars.makers.get_mut(&did).map(|m| std::mem::take(&mut m.stock)).unwrap_or(0.0);
            if left >= 1.0 {
                let fid = self.civic.ventures.list[makers[0]].id;
                self.civic.cars.makers.entry(fid).or_default().stock += left.floor();
            }
        }
        // A showroom in town brings more residents in to buy.
        let pull = 1.0 + 0.3 * dealers.len().min(2) as f64;
        let weekday = !self.is_weekend();
        let year = self.year;
        let month = (year * 12.0).floor();
        let new_month = ((year - 1.0 / 365.0) * 12.0).floor() < month;

        // Build: weekdays, by the staff's skill. Each car needs an engine.
        if weekday {
            for &i in &makers {
                let v = self.civic.ventures.list[i].clone();
                let skill: f64 = v.staff.iter().filter_map(|s| self.agents.get(s)).map(|a| 0.5 + a.talents.get("carpentry").copied().unwrap_or(0.0) as f64).sum();
                let m = self.civic.cars.makers.entry(v.id).or_default();
                if m.stock >= YARD {
                    if !m.yard_full {
                        m.yard_full = true;
                        let on = self.name(v.owner);
                        self.log("car_yard_full", v.owner, None, v.place, format!("{}'s yard is full: {YARD:.0} unsold cars. {on} has slowed the line until buyers catch up.", v.name), json!({"venture": v.id}));
                    }
                    continue;
                }
                if m.stock < YARD * 0.75 {
                    m.yard_full = false;
                }
                let before = m.stock.floor();
                m.stock = (m.stock + skill * 0.08).min(YARD);
                let made = (m.stock.floor() - before).max(0.0) as u64;
                m.built += made;
                // Engines from Eden's engine workshop, if there is one.
                if made > 0 {
                    if let Some(&e) = engines.first() {
                        let cost = made as f64 * ENGINE_PRICE;
                        self.civic.cars.makers.get_mut(&v.id).unwrap().pending -= cost;
                        let eid = self.civic.ventures.list[e].id;
                        let em = self.civic.cars.makers.entry(eid).or_default();
                        em.pending += cost;
                        em.revenue += cost;
                        em.engines += made;
                    }
                }
            }
        }

        // Residents: adults with the means and no car (or an old one).
        let buyers: Vec<AgentId> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.age_years < 80.0 && !self.in_jail(a.id))
            .filter(|a| self.civic.cars.owned.get(&a.id).map(|c| year - c.year > CAR_LIFE).unwrap_or(true))
            .map(|a| a.id)
            .collect();
        for b in buyers {
            let a = &self.agents[&b];
            let wealth = a.money.max(0.0) + self.savings_of(b);
            if wealth < MODELS[0].1 * 1.5 {
                continue;
            }
            let p = 0.0015 * pull * (1.0 + if a.workplace.is_some() { 0.5 } else { 0.0 }) * (1.0 + 0.3 * a.traits.openness as f64);
            if !chance(p) {
                continue;
            }
            // The best model they can comfortably afford.
            let Some(&(suffix, price)) = MODELS.iter().rev().find(|m| m.1 * 1.5 <= wealth && m.1 <= (wealth * 0.3).max(MODELS[0].1)) else { continue };
            let Some(i) = self.sell_car(&makers) else { continue };
            let paid = self.pay_from(b, price);
            let model = format!("{} {suffix}", self.brand(i));
            let (mut vn, vid, mut place) = (self.civic.ventures.list[i].name.clone(), self.civic.ventures.list[i].id, self.civic.ventures.list[i].place);
            let n = self.name(b);
            // Most buyers go through a showroom if there is one; it keeps a cut.
            let dealer = if dealers.is_empty() || chance(0.2) { None } else { Some(dealers[rand::random_range(0..dealers.len())]) };
            let cut = if dealer.is_some() { (paid * COMMISSION).round() } else { 0.0 };
            if let Some(d) = dealer {
                let dv = &self.civic.ventures.list[d];
                vn = format!("{} (made by {vn})", dv.name);
                place = dv.place;
                let did = dv.id;
                let dm = self.civic.cars.makers.entry(did).or_default();
                dm.pending += cut;
                dm.revenue += cut;
                dm.local += 1;
            }
            let replacing = self.civic.cars.owned.get(&b).map(|c| c.model.clone());
            self.civic.cars.owned.insert(b, Car { model: model.clone(), maker: vid, price: paid, year });
            self.civic.cars.makers.entry(vid).or_default().local += 1;
            self.note_sale(i, paid - cut, n.clone(), model.clone());
            if let Some(a) = self.agents.get_mut(&b) {
                a.mood = lift(a.mood, 0.2);
                a.remember(format!("I bought a new {model} from {vn} for ${paid:.0}."));
            }
            self.feel(b, "proud");
            let why = replacing.map(|o| format!(", replacing their old {o}")).unwrap_or_default();
            self.log("car_bought", b, None, place, format!("{n} bought a new {model} from {vn} for ${paid:.0}{why}."), json!({"venture": vid, "price": paid, "model": model}));
        }

        // Businesses: a delivery van every few years when they can afford it.
        let firms: Vec<u64> = self.businesses.values().filter(|b| !b.closed && b.funds > 40_000.0).map(|b| b.id).filter(|id| self.civic.cars.fleets.get(id).map(|t| year - t > 3.0).unwrap_or(true)).collect();
        for f in firms {
            if !chance(0.003) {
                continue;
            }
            let Some(i) = self.sell_car(&makers) else { break };
            let price = VAN.1;
            if let Some(b) = self.businesses.get_mut(&f) {
                b.funds -= price;
            }
            self.biz_book(f, "vehicles", -price);
            self.civic.cars.fleets.insert(f, year);
            let model = format!("{} {}", self.brand(i), VAN.0);
            let (vn, vid, place) = (self.civic.ventures.list[i].name.clone(), self.civic.ventures.list[i].id, self.civic.ventures.list[i].place);
            let bn = self.businesses[&f].name.clone();
            let owner = self.businesses[&f].founders.first().copied().unwrap_or(GOD_ID);
            self.civic.cars.makers.entry(vid).or_default().fleet += 1;
            self.note_sale(i, price, bn.clone(), model.clone());
            self.log("fleet_bought", owner, None, place, format!("{bn} bought a {model} delivery van from {vn} for ${price:.0}."), json!({"venture": vid, "business": f, "price": price}));
        }

        // Exports: buyers from outside, more as the airport gets busier.
        let visitors = self.civic.ventures.visitors_today;
        let mut want = 0.05 + visitors / 250.0 + self.port_car_boost();
        while want > 0.0 {
            if !chance(want.min(1.0)) {
                break;
            }
            want -= 1.0;
            let Some(i) = self.sell_car(&makers) else { break };
            let vid = self.civic.ventures.list[i].id;
            let m = self.civic.cars.makers.entry(vid).or_default();
            m.export += 1;
            m.month_export += 1;
            m.month_export_rev += EXPORT_PRICE;
            let model = format!("{} Tourer", self.brand(i));
            self.note_sale(i, EXPORT_PRICE, "a buyer from outside Eden".into(), model.clone());
            let maker = self.civic.ventures.list[i].name.clone();
            let cut = self.port_export(&model, &maker, 1, "cars", EXPORT_PRICE);
            if cut > 0.0 {
                if let Some(m) = self.civic.cars.makers.get_mut(&vid) {
                    m.pending -= cut;
                }
            }
        }

        // Monthly: the export tally.
        if new_month {
            for &i in &makers {
                let v = self.civic.ventures.list[i].clone();
                let Some(m) = self.civic.cars.makers.get_mut(&v.id) else { continue };
                let (n, r, stock) = (m.month_export, m.month_export_rev, m.stock.floor());
                m.month_export = 0;
                m.month_export_rev = 0.0;
                if n > 0 {
                    self.log("car_exports", v.owner, None, v.place, format!("{} shipped {n} car{} out of Eden last month (${r:.0}). {stock:.0} in the yard.", v.name, if n == 1 { "" } else { "s" }), json!({"venture": v.id, "cars": n, "revenue": r}));
                }
            }
        }
    }

    /// Owning a car: easier commutes, but fuel and repairs cost money.
    fn car_running_costs(&mut self) {
        let weekday = !self.is_weekend();
        let owners: Vec<AgentId> = self.civic.cars.owned.keys().copied().collect();
        let mut duty = 0.0;
        for o in owners {
            let Some(a) = self.agents.get_mut(&o) else { continue };
            if !a.alive() {
                self.civic.cars.owned.remove(&o);
                continue;
            }
            let cost = RUNNING.min(a.money.max(0.0));
            a.money -= cost;
            duty += cost * 0.1;
            if weekday && a.workplace.is_some() {
                a.energy = (a.energy + 0.01).min(1.0);
            }
        }
        if duty > 0.0 {
            self.book("fuel duty", duty);
        }
    }

    pub(super) fn car_lines(&self, id: AgentId) -> String {
        self.civic.cars.owned.get(&id).map(|c| format!("You drive a {} (bought for ${:.0}).\n", c.model, c.price)).unwrap_or_default()
    }

    pub fn cars_json(&self) -> serde_json::Value {
        let c = &self.civic.cars;
        let y = self.year;
        let makers: Vec<serde_json::Value> = c
            .makers
            .iter()
            .filter_map(|(vid, m)| {
                let v = self.civic.ventures.list.iter().find(|v| v.id == *vid)?;
                Some(json!({"venture": v.name, "kind": if is_engine_maker(v) { "engines" } else if is_car_dealer(v) { "showroom" } else { "cars" }, "in_yard": m.stock.floor(), "built": m.built, "sold_local": m.local, "sold_fleet": m.fleet, "sold_export": m.export, "engines": m.engines, "revenue": m.revenue}))
            })
            .collect();
        let mut models: BTreeMap<String, usize> = BTreeMap::new();
        for car in c.owned.values() {
            *models.entry(car.model.clone()).or_default() += 1;
        }
        json!({
            "cars_owned": c.owned.len(),
            "models": models,
            "vans": c.fleets.len(),
            "makers": makers,
            "sold_30d": c.sales.iter().filter(|s| y - s.0 < 30.0 / 365.0).count(),
            "recent_sales": c.sales.iter().rev().take(12).map(|s| json!({"year": s.0, "buyer": s.1, "model": s.2, "price": s.3})).collect::<Vec<_>>(),
        })
    }
}
