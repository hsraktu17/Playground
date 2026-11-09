//! Company books. Every dollar a company earns or spends is booked on a line
//! (sales, wages, adverts…) by month, plus who it paid. This is what the
//! business screen shows as profit and loss — real numbers, not estimates.

use super::*;
use serde_json::{Value, json};

/// Lines that are trading income.
const INCOME: &[&str] = &["product sales", "contracts", "export orders", "trade", "town subsidy"];
/// Lines that are running costs.
const COSTS: &[&str] = &["staff wages", "owner pay", "manager pay", "advertising", "annex rent"];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Ledger {
    pub month: i64,
    pub cur: BTreeMap<String, f64>,
    /// Paid to each person this month (wages, owner pay, dividends).
    #[serde(default)]
    pub paid: BTreeMap<AgentId, f64>,
    /// Closed months, oldest first (up to 12).
    #[serde(default)]
    pub past: Vec<(i64, BTreeMap<String, f64>)>,
    #[serde(default)]
    pub paid_last: BTreeMap<AgentId, f64>,
}

fn sum(m: &BTreeMap<String, f64>, lines: &[&str]) -> f64 {
    m.iter().filter(|(k, _)| lines.contains(&k.as_str())).map(|(_, v)| v).sum()
}

impl World {
    fn ledger_mut(&mut self, bid: u64) -> &mut Ledger {
        let month = (self.year * 12.0).floor() as i64;
        let l = self.civic.ledgers.entry(bid).or_default();
        if l.month != month {
            if !l.cur.is_empty() || l.month != 0 {
                let cur = std::mem::take(&mut l.cur);
                l.past.push((l.month, cur));
                if l.past.len() > 12 {
                    l.past.remove(0);
                }
                l.paid_last = std::mem::take(&mut l.paid);
            }
            l.month = month;
        }
        l
    }

    /// The last finished month's operating profit: (month, profit).
    pub(super) fn biz_last_month(&self, bid: u64) -> Option<(i64, f64)> {
        let l = self.civic.ledgers.get(&bid)?;
        let month = (self.year * 12.0).floor() as i64;
        if l.month != month {
            // The current record is already a finished month.
            return Some((l.month, sum(&l.cur, INCOME) + sum(&l.cur, COSTS)));
        }
        l.past.last().map(|(m, x)| (*m, sum(x, INCOME) + sum(x, COSTS)))
    }

    /// What a company took in (sales, contracts, exports) last full month.
    pub(super) fn biz_last_month_income(&self, bid: u64) -> f64 {
        let Some(l) = self.civic.ledgers.get(&bid) else { return 0.0 };
        let month = (self.year * 12.0).floor() as i64;
        if l.month != month {
            return sum(&l.cur, INCOME);
        }
        l.past.last().map(|(_, x)| sum(x, INCOME)).unwrap_or(0.0)
    }

    /// Book money in (+) or out (-) of a company on a named line.
    pub(super) fn biz_book(&mut self, bid: u64, line: &str, amount: f64) {
        if amount == 0.0 || !amount.is_finite() {
            return;
        }
        *self.ledger_mut(bid).cur.entry(line.to_string()).or_default() += amount;
    }

    /// Record that a company paid someone (wages, owner pay, dividends).
    pub(super) fn biz_paid(&mut self, bid: u64, to: AgentId, amount: f64) {
        if amount > 0.0 {
            *self.ledger_mut(bid).paid.entry(to).or_default() += amount;
        }
    }

    /// Full picture of a company for its building screen.
    pub fn business_json(&self, bid: u64) -> Value {
        let Some(b) = self.businesses.get(&bid) else { return Value::Null };
        let g = self.civic.growth.get(&bid);
        let l = self.civic.ledgers.get(&bid).cloned().unwrap_or_default();
        let last = l.past.last().map(|x| x.1.clone()).unwrap_or_default();
        let mut year: BTreeMap<String, f64> = BTreeMap::new();
        for (_, m) in l.past.iter() {
            for (k, v) in m {
                *year.entry(k.clone()).or_default() += v;
            }
        }
        let op = |m: &BTreeMap<String, f64>| sum(m, INCOME) + sum(m, COSTS);
        let months: Vec<Value> = l.past.iter().map(|(_, m)| json!({"income": sum(m, INCOME), "costs": -sum(m, COSTS), "profit": op(m)})).collect();
        let place = b.place;
        let mill = self.old_mill();
        let staff_ids: Vec<AgentId> = g.map(|g| g.staff.clone()).unwrap_or_default();
        let person = |id: &AgentId, role: &str| {
            let a = self.agents.get(id);
            json!({"id": id, "name": self.name(*id), "role": role, "title": self.job_title(*id),
                   "at_annex": a.map(|a| a.workplace == mill && mill != Some(place)).unwrap_or(false),
                   "this_month": l.paid.get(id).copied().unwrap_or(0.0), "last_month": l.paid_last.get(id).copied().unwrap_or(0.0),
                   "mood": a.map(|a| a.mood), "alive": a.map(|a| a.alive()).unwrap_or(false)})
        };
        let mut people: Vec<Value> = b.founders.iter().map(|f| person(f, "owner")).collect();
        people.extend(staff_ids.iter().map(|s| person(s, "staff")));
        // Anyone else paid (shareholders getting dividends).
        let mut others: Vec<(AgentId, f64)> = l.paid_last.iter().chain(l.paid.iter()).filter(|(k, _)| !b.founders.contains(k) && !staff_ids.contains(k)).map(|(k, v)| (*k, *v)).collect();
        others.sort_by(|x, y| y.1.total_cmp(&x.1));
        others.dedup_by_key(|x| x.0);
        let products: Vec<Value> = self
            .products
            .values()
            .filter(|p| p.business == Some(bid))
            .map(|p| json!({"name": p.name, "price": p.price, "unit_cost": p.unit_cost, "units_sold": p.units_sold, "revenue": p.revenue, "contract": p.contract, "contract_income": p.contract_income}))
            .collect();
        let listing = self.civic.exchange.listings.get(&bid).map(|ls| {
            let mut holders: Vec<(AgentId, u64)> = self.civic.exchange.holdings.iter().filter_map(|(a, h)| h.get(&bid).map(|n| (*a, *n))).filter(|x| x.1 > 0).collect();
            holders.sort_by(|x, y| y.1.cmp(&x.1));
            json!({"price": ls.price, "fair": ls.fair, "ipo_price": ls.ipo_price, "ipo_year": ls.ipo_year, "change": ls.price / ls.ipo_price.max(0.01) - 1.0,
                   "market_cap": ls.price * super::stock::SHARES as f64, "unsold": ls.ipo_left, "raised": ls.raised, "history": ls.history,
                   "holders_count": holders.len(),
                   "holders": holders.iter().take(12).map(|(a, n)| json!({"name": self.name(*a), "shares": n, "pct": *n as f64 / super::stock::SHARES as f64 * 100.0, "founder": b.founders.contains(a)})).collect::<Vec<_>>()})
        });
        // What's wrong, in plain words.
        let mut problems: Vec<String> = Vec::new();
        let monthly = g.map(|g| g.monthly.clone()).unwrap_or_default();
        if b.closed {
            problems.push("Closed for good.".into());
        }
        if let Some(g) = g {
            let (max_staff, max_cap) = if g.annex { (8, 8) } else { (4, 5) };
            if g.brand >= 5 && g.capacity as usize >= max_cap && g.staff.is_empty() {
                problems.push("Every upgrade is maxed but nobody works here — the owner does it all.".into());
            } else if g.staff.is_empty() && g.capacity >= 3 {
                problems.push("Big workshop, no staff: machines stand idle.".into());
            }
            if g.staff.len() >= max_staff && g.capacity as usize >= max_cap && !g.annex {
                problems.push("Out of room: full staff and capacity — needs the Old Mill annex to grow.".into());
            }
        }
        if monthly.len() >= 4 {
            let n = monthly.len();
            let prev = (monthly[n - 2] + monthly[n - 3] + monthly[n - 4]) / 3.0;
            let now = monthly[n - 1];
            if prev > 0.0 && now < prev * 0.8 {
                problems.push(format!("Sales fell {:.0}% against the 3 months before.", (1.0 - now / prev) * 100.0));
            } else if prev > 0.0 && (now / prev - 1.0).abs() < 0.03 && monthly[n - 2] > 0.0 && (monthly[n - 2] / monthly[n - 3].max(1.0) - 1.0).abs() < 0.03 {
                problems.push("Sales have been flat for months: no new customers or products.".into());
            }
        }
        if !last.is_empty() && op(&last) < 0.0 {
            problems.push(format!("Lost ${:.0} last month: costs are higher than sales.", -op(&last)));
        }
        if b.funds < 500.0 && !b.closed {
            problems.push(format!("Only ${:.0} in the bank — one bad month from closing.", b.funds));
        }
        if self.is_product_business(bid) && products.is_empty() {
            problems.push("No product to sell.".into());
        }
        if self.civic.mill.tenant.map(|t| t.0) == Some(bid) && self.civic.mill.rent_missed > 0 {
            problems.push(format!("Behind on Old Mill rent ({} days).", self.civic.mill.rent_missed));
        }
        if let Some(ls) = self.civic.exchange.listings.get(&bid) {
            if ls.price < ls.ipo_price * 0.7 {
                problems.push(format!("Shares are down {:.0}% since the IPO.", (1.0 - ls.price / ls.ipo_price) * 100.0));
            }
        }
        if b.founders.iter().all(|f| self.agents.get(f).map(|a| a.mood < 0.35).unwrap_or(true)) && !b.closed {
            problems.push("The owners are miserable.".into());
        }
        json!({
            "id": b.id, "name": b.name, "pitch": b.pitch, "place": place, "founded": b.founded_year, "closed": b.closed, "funds": b.funds,
            "upgrades": g.map(|g| json!({"capacity": g.capacity, "brand": g.brand, "export": g.export, "annex": g.annex, "invested": g.invested})),
            "monthly_revenue": monthly,
            "this_month": l.cur, "last_month": last, "last_12": year,
            "profit_last_month": op(&last), "profit_this_month": op(&l.cur), "profit_12": op(&year),
            "income_12": sum(&year, INCOME), "costs_12": -sum(&year, COSTS),
            "dividends_12": -year.get("dividends").copied().unwrap_or(0.0), "invested_12": -year.get("investment").copied().unwrap_or(0.0),
            "months": months,
            "people": people,
            "shareholders_paid": others.iter().take(8).map(|(a, v)| json!({"name": self.name(*a), "amount": v})).collect::<Vec<_>>(),
            "products": products,
            "listing": listing,
            "problems": problems,
        })
    }
}
