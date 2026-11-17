//! Land prices and where companies set up. Every quarter has a price per
//! plot, set by how central and lively it is, how crowded it already is, how
//! big the town has grown, and what spoils it (the highway's fumes, rubbish
//! in the street). A new company buys a plot where its trade does best for the
//! money: shops and pantries pay for footfall on the square and in the
//! tenements, workshops go where land is cheap. A crowded quarter grows dear
//! fast and fills up, so the town spreads out evenly instead of piling into
//! one district.

use super::*;
use serde_json::json;

const Q: usize = crate::quarters::NAMES.len();

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LandMarket {
    /// Price of a plot in each quarter today.
    #[serde(default)]
    pub prices: Vec<f64>,
    /// Which quarter each company's plot is in (place -> quarter), chosen when it bought the land.
    #[serde(default)]
    pub sites: BTreeMap<u32, usize>,
    /// Today's companies were given plots across town once, when the market opened.
    #[serde(default)]
    pub opened: bool,
    #[serde(default)]
    pub sales: f64,
    #[serde(default)]
    pub plots_sold: u32,
    /// The town-wide property cycle: above 0 a boom, below a slump.
    #[serde(default)]
    pub cycle: f64,
    /// Each quarter's own swing on top of the cycle.
    #[serde(default)]
    pub drift: Vec<f64>,
    /// "boom", "slump" or "steady", as last announced.
    #[serde(default)]
    pub phase: String,
    /// (year, price in each quarter), monthly.
    #[serde(default)]
    pub history: Vec<(f64, Vec<f64>)>,
}

/// What a plot is worth in a small town, by quarter, before anything else.
fn base_price(q: usize) -> f64 {
    match q {
        0 => 900.0,  // the square
        11 => 800.0, // castle hill
        5 => 700.0,  // civic quarter
        3 => 650.0,  // buda villas
        2 => 600.0,  // university quarter
        4 => 600.0,  // city park
        10 => 500.0, // buda hills
        13 => 450.0, // tech park
        1 => 400.0,  // tenements
        17 => 320.0, // printers' row
        15 => 300.0, // market halls
        7 => 250.0,
        8 => 250.0,
        16 => 220.0,
        9 => 200.0, // canal yards
        18 => 160.0, // the business park out by the highway
        6 => 150.0, // airport fields
        _ => 0.0,   // the island and the public works are not for sale
    }
}

/// How well a trade (its works quarter) does in a quarter: 1 = made for it, 0 = never.
fn fit(trade: usize, q: usize) -> f64 {
    if q == trade {
        return 1.0;
    }
    match (trade, q) {
        // up on the hills: cafés and wine bars with a view, a sanatorium, quiet studios
        (15, 10) => 0.55,
        (15, 11) => 0.5,
        (8, 10) => 0.45,
        (17, 10) => 0.35,
        (17, 11) => 0.3,
        // food: the square, the tenements, near the university and the villas
        (15, 0) => 0.95,
        (15, 1) => 0.8,
        (15, 2) => 0.5,
        (15, 3) => 0.45,
        (15, 5) => 0.4,
        // medicine: the square, the civic quarter by the hospital, the tenements
        (8, 0) => 0.8,
        (8, 5) => 0.85,
        (8, 1) => 0.6,
        (8, 2) => 0.55,
        (8, 3) => 0.4,
        // print and games: by the university, on the square, in the tech park
        (17, 2) => 0.9,
        (17, 0) => 0.7,
        (17, 13) => 0.55,
        (17, 1) => 0.45,
        (17, 5) => 0.4,
        // light and power: the canal yards, the tech park, the other works
        (16, 9) => 0.85,
        (16, 13) => 0.6,
        (16, 7) => 0.55,
        (16, 6) => 0.4,
        // wheels and metal: the canal yards, the airport fields, Csepel
        (7, 9) => 0.9,
        (7, 6) => 0.6,
        (7, 16) => 0.55,
        (7, 1) => 0.3,
        _ => 0.0,
    }
}

/// Does this company sell mostly to other businesses and institutions (so it can sit out of town by the highway)?
fn b2b(w: &World, business: u64, trade: usize) -> bool {
    matches!(trade, 7 | 16) || w.products.values().any(|p| p.business == Some(business) && p.contract.is_some())
}

/// Shops live off passers-by; workshops hardly care.
fn retail(trade: usize) -> bool {
    matches!(trade, 15 | 8 | 17)
}

impl World {
    /// Everything standing in each quarter, and the people who live or work there.
    fn quarter_counts(&self, quarters: &BTreeMap<u32, usize>) -> (Vec<f64>, Vec<f64>) {
        let mut built = vec![0.0; Q];
        for q in quarters.values() {
            if *q < Q {
                built[*q] += 1.0;
            }
        }
        let mut people = vec![0.0; Q];
        for a in self.agents.values().filter(|a| a.alive()) {
            for p in [Some(a.home), a.workplace].into_iter().flatten() {
                if let Some(q) = quarters.get(&p).filter(|q| **q < Q) {
                    people[*q] += 1.0;
                }
            }
        }
        (built, people)
    }

    /// What a plot should cost in each quarter today.
    fn fair_prices(&self, quarters: &BTreeMap<u32, usize>) -> Vec<f64> {
        let (built, people) = self.quarter_counts(quarters);
        let alive = self.agents.values().filter(|a| a.alive()).count() as f64;
        let growth = (alive / 100.0).sqrt().clamp(0.7, 4.0);
        let avg = built.iter().zip(0..).filter(|(_, q)| base_price(*q) > 0.0).map(|(b, _)| *b).sum::<f64>() / (0..Q).filter(|q| base_price(*q) > 0.0).count().max(1) as f64;
        let metro = self.civic.transit.metro_open.is_some();
        let w = &self.civic.utilities.waste;
        (0..Q)
            .map(|q| {
                let base = base_price(q);
                if base == 0.0 {
                    return 0.0;
                }
                // Crowding: every building past the town's average makes the next plot dearer, fast.
                let crowd = 1.0 + 0.04 * built[q] + 0.12 * (built[q] - avg).max(0.0);
                let lively = 1.0 + (people[q] / 40.0).min(1.0) * 0.3;
                let mut x = base * growth * crowd * lively;
                if metro && matches!(q, 0 | 1 | 5) {
                    x *= 1.15;
                }
                if super::services::ROADSIDE.contains(&q) {
                    x *= 0.85;
                }
                let days = match (w.piles.get(q), w.daily.get(q)) {
                    (Some(p), Some(d)) if *d > 0.0 => p / d,
                    _ => 0.0,
                };
                if days > 3.0 {
                    x *= 0.85;
                }
                x
            })
            .collect()
    }

    /// Where a company of this trade buys land: the best fit for the money, never a quarter already
    /// far fuller than the rest. Returns (quarter, price).
    fn choose_site(&self, business: u64, name: &str, funds: f64, quarters: &BTreeMap<u32, usize>, prices: &[f64]) -> (usize, f64) {
        let trade = crate::quarters::trade_of(name);
        let trader = b2b(self, business, trade);
        let (built, people) = self.quarter_counts(quarters);
        let open: Vec<usize> = (0..Q).filter(|q| base_price(*q) > 0.0).collect();
        let avg = open.iter().map(|q| built[*q]).sum::<f64>() / open.len().max(1) as f64;
        let cap = (avg * 1.8).max(10.0);
        let mut best = (trade, prices.get(trade).copied().unwrap_or(0.0), f64::MIN);
        for q in open {
            let f = if q == crate::quarters::BUSINESS_PARK { if trader { 0.95 } else { 0.0 } } else { fit(trade, q) };
            let price = prices[q];
            if f <= 0.0 || built[q] >= cap || price > funds.max(0.0) * 0.6 {
                continue;
            }
            let foot = (1.0 + people[q] / 30.0).min(3.0);
            let score = f * foot.powf(if retail(trade) { 1.0 } else { 0.3 }) / (price / 250.0).max(0.2).powf(0.9) * rf(0.8, 1.2) as f64;
            if score > best.2 {
                best = (q, price, score);
            }
        }
        (best.0, best.1)
    }

    /// A new company buys its plot (called once its workshop exists).
    pub(super) fn site_business(&mut self, place: u32, business: u64) {
        let quarters = self.quarter_map();
        let prices = if self.civic.land.prices.len() == Q { self.civic.land.prices.clone() } else { self.fair_prices(&quarters) };
        let Some(b) = self.businesses.get(&business) else { return };
        let (name, funds) = (b.name.clone(), b.funds);
        let (q, price) = self.choose_site(business, &name, funds, &quarters, &prices);
        if let Some(b) = self.businesses.get_mut(&business) {
            b.funds -= price;
        }
        self.book("land sales", price);
        let m = &mut self.civic.land;
        m.sites.insert(place, q);
        m.sales += price;
        m.plots_sold += 1;
        let qn = crate::quarters::NAMES[q];
        self.log("land_bought", GOD_ID, None, Some(place), format!("{name} bought a plot in {} for ${price:.0}.", title(qn)), json!({"quarter": q, "price": price}));
    }

    /// The land market's day: prices drift toward what each quarter is worth; once, when it opens,
    /// the companies already trading are given plots across town.
    pub(super) fn land_market_day(&mut self) {
        let quarters = self.quarter_map();
        let mut fair = self.fair_prices(&quarters);
        // The market moves: a slow town-wide cycle of booms and slumps, each quarter's own swings,
        // and a fire in a quarter knocks its prices for a while.
        let gauss = || (0..4).map(|_| rf(-1.0, 1.0) as f64).sum::<f64>() / 2.0;
        let shock: Vec<f64> = {
            let mut s = vec![0.0; Q];
            for f in self.civic.utilities.fire.log.iter().filter(|f| self.year - f.started < 20.0 / 365.0) {
                if let Some(q) = quarters.get(&f.place).filter(|q| **q < Q) {
                    s[*q] -= if f.contained { 0.01 } else { 0.05 };
                }
            }
            s
        };
        let m = &mut self.civic.land;
        m.cycle = (m.cycle * 0.985 + gauss() * 0.018).clamp(-0.35, 0.35);
        m.drift.resize(Q, 0.0);
        for (d, s) in m.drift.iter_mut().zip(&shock) {
            *d = (*d * 0.97 + gauss() * 0.01 + s * 0.2).clamp(-0.25, 0.25);
        }
        for (q, f) in fair.iter_mut().enumerate() {
            *f *= (1.0 + m.cycle) * (1.0 + m.drift[q]);
        }
        let phase = if m.cycle > 0.12 { "boom" } else if m.cycle < -0.12 { "slump" } else { "steady" };
        let turned = phase != m.phase && !m.phase.is_empty();
        let was = std::mem::replace(&mut m.phase, phase.to_string());
        let cycle = m.cycle;
        if m.prices.len() != Q {
            m.prices = fair.clone();
        } else {
            for (p, f) in m.prices.iter_mut().zip(&fair) {
                *p = *p * 0.9 + f * 0.1;
            }
        }
        if m.history.last().map(|(y, _)| self.year - y >= 30.0 / 365.0).unwrap_or(true) {
            let row = (self.year, m.prices.clone());
            m.history.push(row);
            if m.history.len() > 48 {
                m.history.remove(0);
            }
        }
        if turned {
            let text = match (phase, was.as_str()) {
                ("boom", _) => "Property is booming in Eden: plots are changing hands above asking and prices are climbing every week.".to_string(),
                ("slump", _) => "Eden's property market has slumped: buyers have gone quiet and land prices are falling.".to_string(),
                (_, "boom") => "The property boom is cooling off: land prices have stopped climbing.".to_string(),
                _ => "Land prices have steadied after the slump.".to_string(),
            };
            self.log(if phase == "steady" { "property_steady" } else { "property_cycle" }, GOD_ID, None, None, text, json!({"phase": phase, "cycle": cycle}));
        }
        if self.civic.land.opened {
            self.b2b_moves();
        }
        if !self.civic.land.opened {
            self.civic.land.opened = true;
            let mut ids: Vec<(u64, u32)> = self.businesses.values().filter(|b| !b.closed && self.places.get(b.place as usize).map(|p| p.kind == PlaceKind::Workshop).unwrap_or(false)).map(|b| (b.id, b.place)).collect();
            ids.sort();
            let mut moved = 0;
            for (id, place) in ids {
                let quarters = self.quarter_map();
                let prices = self.fair_prices(&quarters);
                let b = &self.businesses[&id];
                // Already trading: they pick by fit and footfall, as if land had always been priced (no charge).
                let (q, _) = self.choose_site(id, &b.name.clone(), f64::MAX, &quarters, &prices);
                if quarters.get(&place) != Some(&q) {
                    moved += 1;
                }
                self.civic.land.sites.insert(place, q);
            }
            self.civic.land.prices = self.fair_prices(&self.quarter_map());
            self.log("land_market", GOD_ID, self.civic.mayor, None, format!("Eden opens a land market: every quarter now has its own price per plot. {moved} companies have taken shopfronts and yards across town, closer to their customers, instead of all crowding into the works."), json!({"moved": moved}));
        }
    }

    /// Now and then a company that sells to other businesses sells its plot in town and moves out to
    /// the business park, banking the difference.
    pub(super) fn b2b_moves(&mut self) {
        let park = crate::quarters::BUSINESS_PARK;
        let quarters = self.quarter_map();
        let (built, _) = self.quarter_counts(&quarters);
        let open: Vec<usize> = (0..Q).filter(|q| base_price(*q) > 0.0).collect();
        let cap = (open.iter().map(|q| built[*q]).sum::<f64>() / open.len().max(1) as f64 * 1.8).max(10.0);
        if built[park] >= cap {
            return;
        }
        let cands: Vec<(u64, u32, String)> = self.businesses.values().filter(|b| !b.closed && quarters.get(&b.place).is_some_and(|q| *q != park)).map(|b| (b.id, b.place, b.name.clone())).collect();
        for (id, place, name) in cands {
            let here = quarters[&place];
            let trade = crate::quarters::trade_of(&name);
            let gain = self.land_price_at(here) - self.land_price_at(park);
            if !b2b(self, id, trade) || gain < 150.0 || !chance(0.004) {
                continue;
            }
            if let Some(b) = self.businesses.get_mut(&id) {
                b.funds += gain;
            }
            self.civic.land.sites.insert(place, park);
            self.log("moved_out", GOD_ID, None, Some(place), format!("{name} sold its plot in {} and moved out to the Business Park by {}: its customers are other firms, and the land is ${gain:.0} cheaper.", title(crate::quarters::NAMES[here]), super::services::HIGHWAY), json!({"from": here, "gain": gain}));
            return; // one a day at most
        }
    }

    pub fn land_prices_json(&self) -> serde_json::Value {
        let m = &self.civic.land;
        let quarters = self.quarter_map();
        let (built, people) = self.quarter_counts(&quarters);
        let month_ago = m.history.iter().rev().find(|(y, _)| self.year - y >= 28.0 / 365.0).or(m.history.first()).map(|(_, p)| p.clone()).unwrap_or_default();
        json!({
            "quarters": (0..Q).filter(|q| base_price(*q) > 0.0).map(|q| {
                let now = m.prices.get(q).copied().unwrap_or(0.0);
                let then = month_ago.get(q).copied().unwrap_or(now);
                json!({"quarter": q, "name": crate::quarters::NAMES[q], "price": now, "change_30d": if then > 0.0 { now / then - 1.0 } else { 0.0 }, "buildings": built[q], "people": people[q]})
            }).collect::<Vec<_>>(),
            "phase": if m.phase.is_empty() { "steady" } else { m.phase.as_str() }, "cycle": m.cycle,
            "sales": m.sales, "plots_sold": m.plots_sold,
            "history": m.history.iter().map(|(y, p)| json!({"year": y, "prices": p})).collect::<Vec<_>>(),
        })
    }

    pub fn land_price_at(&self, quarter: usize) -> f64 {
        self.civic.land.prices.get(quarter).copied().unwrap_or(0.0)
    }
}

fn title(s: &str) -> String {
    s.to_lowercase().split(' ').map(|w| {
        let mut c = w.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    }).collect::<Vec<_>>().join(" ")
}
