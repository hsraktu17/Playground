//! Business growth. Product companies keep most of their profit instead of
//! paying it all out, review their books every month, and spend savings on
//! growing: hiring staff, bigger workshops (more contract output), marketing
//! (more shoppers pick their products) and, for the strongest, export deals
//! with towns beyond Eden. Prices move with demand. A company with almost no
//! sales for a year shuts down and its products go back on the shelf.

use super::*;
use serde_json::json;

/// Share of savings above the cash floor paid to owners each day.
pub const PAYOUT: f64 = 0.015;
/// Cash a company always keeps.
pub const FLOOR: f64 = 300.0;
/// Daily top-up a company pays each employee, on top of the town wage.
const STAFF_PAY: f64 = 15.0;
const MAX_STAFF: usize = 4;
const MAX_LEVEL: u8 = 5;
const MAX_EXPORT: u8 = 3;
const TOWNS: [&str; 3] = ["Riverton", "Ashford", "Millbrook"];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Growth {
    #[serde(default)]
    pub capacity: u8,
    #[serde(default)]
    pub brand: u8,
    #[serde(default)]
    pub export: u8,
    #[serde(default)]
    pub staff: Vec<AgentId>,
    #[serde(default)]
    pub last_review: f64,
    /// Units and revenue counters at the last review, per product.
    #[serde(default)]
    pub units_mark: BTreeMap<u64, u64>,
    #[serde(default)]
    pub last_month_units: BTreeMap<u64, u64>,
    #[serde(default)]
    pub revenue_mark: f64,
    /// Revenue per month, most recent last (up to 12).
    #[serde(default)]
    pub monthly: Vec<f64>,
    #[serde(default)]
    pub export_income: f64,
    #[serde(default)]
    pub invested: f64,
    /// Leases a second factory floor at the Old Mill.
    #[serde(default)]
    pub annex: bool,
    /// No hiring until this year (after layoffs; see layoffs.rs).
    #[serde(default)]
    pub freeze_until: f64,
}

impl World {
    fn biz_products(&self, bid: u64) -> Vec<u64> {
        self.products.values().filter(|p| p.business == Some(bid)).map(|p| p.id).collect()
    }

    fn biz_revenue(&self, bid: u64) -> f64 {
        self.products.values().filter(|p| p.business == Some(bid)).map(|p| p.revenue + p.contract_income).sum::<f64>() + self.civic.growth.get(&bid).map(|g| g.export_income).unwrap_or(0.0)
    }

    /// Extra pull on shoppers from a company's marketing.
    pub(super) fn brand_mult(&self, bid: u64) -> f64 {
        1.0 + 0.12 * self.civic.growth.get(&bid).map(|g| g.brand).unwrap_or(0) as f64
    }

    /// Extra contract output from a bigger workshop and more hands.
    pub(super) fn output_mult(&self, bid: u64) -> f64 {
        let g = self.civic.growth.get(&bid);
        (1.0 + 0.25 * g.map(|g| g.capacity).unwrap_or(0) as f64) * (1.0 + 0.2 * g.map(|g| g.staff.len()).unwrap_or(0) as f64)
    }


    /// A worker brought in from outside town for a company's Old Mill floor.
    fn hire_from_outside(&mut self, bid: u64) -> AgentId {
        let bname = self.businesses[&bid].name.clone();
        let req = SpawnRequest { age: Some(rf(22.0, 45.0) as f64), backstory: Some(format!("A skilled worker who moved to Eden for a job at {bname}.")), ..Default::default() };
        let id = self.spawn_unchecked(GOD_ID, req);
        let mill = self.old_mill();
        if let Some(a) = self.agents.get_mut(&id) {
            a.workplace = mill;
            a.job_rank = 1;
            a.money = 300.0;
            a.project = None;
            a.remember(format!("I moved to Eden to work for {bname} at the Old Mill."));
        }
        self.feel(id, "hopeful");
        id
    }

    /// On a company's staff — or a researcher signed up at the lab for
    /// their stint. Either way, other employers don't poach them.
    pub fn is_company_staff(&self, id: AgentId) -> bool {
        self.civic.growth.values().any(|g| g.staff.contains(&id)) || self.lab_bound(id)
    }

    fn recruit_for(&self, place: u32, own: &[AgentId]) -> Option<AgentId> {
        let mut taken: Vec<AgentId> = self.civic.growth.values().flat_map(|g| g.staff.clone()).collect();
        taken.extend_from_slice(own);
        self.agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.age_years < 65.0 && a.business.is_none() && a.project.is_none() && !taken.contains(&a.id) && a.workplace != Some(place))
            .filter(|a| !self.is_official(a.id) && !self.is_venture_owner(a.id) && !self.in_jail(a.id) && !self.in_rehab(a.id) && !self.lab_bound(a.id) && a.job_rank <= 2)
            .filter(|a| a.workplace.map(|w| self.operator_of(w).is_none()).unwrap_or(true))
            .map(|a| (a.id, if a.workplace.is_none() { 1.0 } else { 0.0 } + a.traits.conscientiousness as f64 + rf(0.0, 0.5) as f64))
            .max_by(|x, y| x.1.total_cmp(&y.1))
            .map(|x| x.0)
    }

    pub(super) fn growth_day(&mut self) {
        let open: Vec<u64> = self.businesses.values().filter(|b| !b.closed && self.products.values().any(|p| p.business == Some(b.id))).map(|b| b.id).collect();
        // Staff of closed companies go back to the job market.
        let closed: Vec<u64> = self.civic.growth.keys().copied().filter(|b| self.businesses.get(b).map(|x| x.closed).unwrap_or(true)).collect();
        for b in closed {
            if let Some(g) = self.civic.growth.remove(&b) {
                for s in g.staff {
                    if let Some(a) = self.agents.get_mut(&s) {
                        a.workplace = None;
                    }
                }
            }
        }
        for bid in open {
            let place = self.businesses[&bid].place;
            let bname = self.businesses[&bid].name.clone();
            let owner = self.biz_lead(bid).unwrap_or(GOD_ID);
            let on = self.name(owner);
            let mut g = self.civic.growth.remove(&bid).unwrap_or_default();
            if g.last_review == 0.0 {
                g.last_review = self.year;
                g.revenue_mark = self.biz_revenue(bid);
                for pid in self.biz_products(bid) {
                    g.units_mark.insert(pid, self.products[&pid].units_sold);
                }
            }
            // Staff who left or died.
            let mill = self.old_mill();
            g.staff.retain(|s| self.agents.get(s).map(|a| a.alive() && (a.workplace == Some(place) || (g.annex && a.workplace == mill))).unwrap_or(false));
            // Pay staff.
            let wages = STAFF_PAY * g.staff.len() as f64;
            if let Some(b) = self.businesses.get_mut(&bid) {
                b.funds -= wages;
            }
            for s in &g.staff {
                if let Some(a) = self.agents.get_mut(s) {
                    a.earn("wages", STAFF_PAY);
                }
            }
            self.biz_book(bid, "staff wages", -wages);
            for s in g.staff.clone() {
                self.biz_paid(bid, s, STAFF_PAY);
            }
            // Export orders from other towns.
            if g.export > 0 {
                let mut best: Vec<(u64, u64)> = g.last_month_units.iter().map(|(k, v)| (*k, *v)).collect();
                best.sort_by(|a, b| b.1.cmp(&a.1));
                for (pid, _) in best.into_iter().take(2) {
                    let Some(p) = self.products.get(&pid).cloned() else { continue };
                    let units = (g.export as f64 * rf(0.5, 1.5) as f64 * self.port_export_boost()).round();
                    let mut income = units * (p.price * 0.7 - p.unit_cost);
                    let firm = self.businesses.get(&bid).map(|b| b.name.clone()).unwrap_or_default();
                    let cut = self.port_export(&p.name, &firm, units as u32, "units", units * p.price * 0.7);
                    if cut > 0.0 {
                        self.biz_book(bid, "export customs", -cut);
                        income -= cut;
                    }
                    if let Some(b) = self.businesses.get_mut(&bid) {
                        b.funds += income;
                    }
                    self.biz_book(bid, "export orders", income);
                    g.export_income += income;
                    if let Some(pm) = self.products.get_mut(&pid) {
                        pm.units_sold += units as u64;
                    }
                }
            }
            // Monthly review.
            if self.year - g.last_review >= 30.0 / 365.0 {
                g.last_review = self.year;
                let rev = self.biz_revenue(bid);
                let month = (rev - g.revenue_mark).max(0.0);
                g.revenue_mark = rev;
                g.monthly.push(month);
                if g.monthly.len() > 12 {
                    g.monthly.remove(0);
                }
                // Prices follow demand.
                let mut raised = Vec::new();
                let mut cut = Vec::new();
                for pid in self.biz_products(bid) {
                    let now = self.products[&pid].units_sold;
                    let sold = now.saturating_sub(*g.units_mark.get(&pid).unwrap_or(&now));
                    g.units_mark.insert(pid, now);
                    let before = g.last_month_units.insert(pid, sold).unwrap_or(sold);
                    let p = self.products.get_mut(&pid).unwrap();
                    let base = p.unit_cost * 1.4;
                    if sold >= 10 && sold as f64 > before as f64 * 1.15 {
                        p.price = (p.price * 1.05 * 100.0).round() / 100.0;
                        raised.push(p.name.clone());
                    } else if (sold as f64) < before as f64 * 0.8 && p.price * 0.95 > base {
                        p.price = (p.price * 0.95 * 100.0).round() / 100.0;
                        cut.push(p.name.clone());
                    }
                }
                if !raised.is_empty() && chance(0.3) {
                    self.log("price_change", owner, None, Some(place), format!("{bname} raised prices 5% on {} — demand is up.", raised.join(", ")), json!({"business_id": bid, "up": raised}));
                }
                if !cut.is_empty() && chance(0.3) {
                    self.log("price_change", owner, None, Some(place), format!("{bname} cut prices 5% on {} to win back buyers.", cut.join(", ")), json!({"business_id": bid, "down": cut}));
                }
                self.company_layoff_review(bid, &mut g, STAFF_PAY);
                // A year with almost no business: close.
                if g.monthly.len() >= 12 && g.monthly.iter().sum::<f64>() < 150.0 && self.year - self.businesses[&bid].founded_year > 1.0 {
                    self.civic.growth.insert(bid, g);
                    self.close_business_pub(bid, "almost no sales for a year");
                    continue;
                }
                // Invest savings.
                let funds = self.businesses[&bid].funds;
                let has_contract = self.products.values().any(|p| p.business == Some(bid) && p.contract.is_some());
                let spare = funds - FLOOR - 150.0;
                // With an Old Mill annex: more room, more staff, and workers from
                // outside town when nobody local is free.
                let (max_staff, max_cap) = if g.annex { (MAX_STAFF + 4, MAX_LEVEL + 3) } else { (MAX_STAFF, MAX_LEVEL) };
                let wants_staff = month > 600.0 * (g.staff.len() + 1) as f64 && g.staff.len() < max_staff && spare > 500.0 && self.year >= g.freeze_until;
                let recruit = if wants_staff { self.recruit_for(place, &g.staff) } else { None };
                let maxed = g.brand >= MAX_LEVEL && g.capacity >= MAX_LEVEL && g.export >= MAX_EXPORT;
                let pick: Option<(&str, f64)> = if recruit.is_some() {
                    Some(("hire", 0.0))
                } else if wants_staff && g.annex {
                    Some(("hire_outside", 0.0))
                } else if maxed && !g.annex && self.civic.mill.tenant.is_none() && self.old_mill().is_some() && spare > super::mill::ANNEX_SETUP + 2000.0 {
                    Some(("annex", super::mill::ANNEX_SETUP))
                } else if g.export < MAX_EXPORT && g.brand >= 2 && month > 1500.0 && spare > 4000.0 * (g.export + 1) as f64 {
                    Some(("export", 4000.0 * (g.export + 1) as f64))
                } else if has_contract && g.capacity < max_cap && spare > 1000.0 * (g.capacity + 1) as f64 && (g.capacity <= g.brand || g.annex) {
                    Some(("capacity", 1000.0 * (g.capacity + 1) as f64))
                } else if g.brand < MAX_LEVEL && spare > 600.0 * (g.brand + 1) as f64 {
                    Some(("brand", 600.0 * (g.brand + 1) as f64))
                } else {
                    None
                };
                match pick {
                    Some(("hire_outside", _)) => {
                        let r = self.hire_from_outside(bid);
                        let rn = self.name(r);
                        g.staff.push(r);
                        self.log("biz_hired", owner, Some(r), mill, format!("{bname} couldn't find anyone free in Eden, so {on} hired {rn} from outside town to work at its Old Mill floor. Staff: {}.", g.staff.len() + 1), json!({"business_id": bid, "staff": g.staff.len() + 1, "outside": true}));
                    }
                    Some(("annex", cost)) => {
                        if let Some(b) = self.businesses.get_mut(&bid) {
                            b.funds -= cost;
                        }
                        g.invested += cost;
                        self.biz_book(bid, "investment", -cost);
                        g.annex = true;
                        self.civic.mill.tenant = Some((bid, self.year));
                        self.log("annex_leased", owner, None, mill, format!("{bname} has outgrown its workshop: {on} leased a factory floor at the Old Mill for ${:.0} a day (${cost:.0} to fit it out). Room for more machines and up to {} staff.", super::mill::ANNEX_RENT, MAX_STAFF + 4), json!({"business_id": bid}));
                        self.feel(owner, "proud");
                    }
                    Some(("hire", _)) => {
                        if let Some(r) = recruit {
                            let rn = self.name(r);
                            let from = self.agents[&r].workplace.map(|w| self.place_name(w));
                            if let Some(a) = self.agents.get_mut(&r) {
                                a.workplace = Some(place);
                                a.job_rank = 0;
                                a.remember(format!("I got a job at {bname}."));
                            }
                            g.staff.push(r);
                            self.feel(r, "hopeful");
                            let left = from.map(|f| format!(", leaving {f}")).unwrap_or_default();
                            self.log("biz_hired", owner, Some(r), Some(place), format!("{bname} is growing: {on} hired {rn}{left}. Staff: {}.", g.staff.len() + 1), json!({"business_id": bid, "staff": g.staff.len() + 1}));
                        }
                    }
                    Some((kind, cost)) => {
                        if let Some(b) = self.businesses.get_mut(&bid) {
                            b.funds -= cost;
                        }
                        g.invested += cost;
                        self.biz_book(bid, "investment", -cost);
                        let text = match kind {
                            "export" => {
                                g.export += 1;
                                let town = TOWNS[(g.export as usize - 1) % TOWNS.len()];
                                format!("{bname} signed an export deal: its best sellers now ship to {town} (${cost:.0} invested).")
                            }
                            "capacity" => {
                                g.capacity += 1;
                                format!("{bname} expanded its workshop to level {} — more output for its contracts (${cost:.0}).", g.capacity)
                            }
                            _ => {
                                g.brand += 1;
                                format!("{bname} spent ${cost:.0} on marketing — posters, samples and a stall at the market (brand level {}).", g.brand)
                            }
                        };
                        self.log("biz_invest", owner, None, Some(place), text, json!({"business_id": bid, "kind": kind, "cost": cost}));
                        self.feel(owner, "proud");
                    }
                    None => {}
                }
            }
            self.civic.growth.insert(bid, g);
        }
    }

    pub fn growth_json(&self) -> serde_json::Value {
        let rows: Vec<serde_json::Value> = self
            .businesses
            .values()
            .filter(|b| !b.closed)
            .filter_map(|b| {
                let g = self.civic.growth.get(&b.id)?;
                Some(json!({
                    "name": b.name, "owner": b.founders.first().map(|f| self.name(*f)), "funds": b.funds,
                    "staff": g.staff.iter().map(|s| self.name(*s)).collect::<Vec<_>>(),
                    "capacity": g.capacity, "brand": g.brand, "export": g.export,
                    "last_month": g.monthly.last(), "last_12_months": g.monthly.iter().sum::<f64>(), "invested": g.invested, "export_income": g.export_income,
                }))
            })
            .collect();
        json!({"businesses": rows, "payout_rate": PAYOUT})
    }
}
