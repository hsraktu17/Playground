//! Everyone's money at a glance: what they're worth, where it comes from
//! and where it goes — lifetime and over the last 30 days. Read-only, no AI.

use super::ventures::Stage;
use super::*;
use serde_json::json;

/// One day's picture: per person, lifetime income and spending by source,
/// and net worth.
#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub year: f64,
    pub people: BTreeMap<AgentId, (BTreeMap<String, f64>, BTreeMap<String, f64>, f64)>,
}

impl World {
    /// What someone owns, split up: (cash, savings, debt, shares, businesses, ventures).
    fn worth_parts(&self, id: AgentId) -> (f64, f64, f64, f64, f64, f64) {
        let Some(a) = self.agents.get(&id) else { return Default::default() };
        let shares = self.portfolio_value(id);
        let biz: f64 = self
            .businesses
            .values()
            .filter(|b| !b.closed && b.founders.contains(&id))
            .map(|b| self.company_value(b.id) / b.founders.len().max(1) as f64)
            .sum();
        let ven: f64 = self
            .civic
            .ventures
            .list
            .iter()
            .filter(|v| v.stage != Stage::Abandoned)
            .map(|v| {
                let mut s = 0.0;
                if v.owner == id {
                    s += 1.0 - v.partner_share - v.town_share - v.backers.values().sum::<f64>();
                }
                s += v.backers.get(&id).copied().unwrap_or(0.0);
                if v.partner == Some(id) {
                    s += v.partner_share;
                }
                // A listed venture is worth what the market says, and the
                // public owns its float; otherwise it's valued at build cost.
                match self.civic.exchange.listings.get(&(super::stock::VENTURE_KEY + v.id)) {
                    Some(l) => l.price * l.shares as f64 * s * (1.0 - v.float),
                    None => v.cost * s,
                }
            })
            .sum();
        (a.money, self.savings_of(id), self.debt_of(id), shares, biz, ven)
    }

    fn net_worth(&self, id: AgentId) -> f64 {
        let (c, s, d, sh, b, v) = self.worth_parts(id);
        c + s - d + sh + b + v
    }

    /// Daily: remember today's picture, keeping the last 31 days.
    pub(super) fn wealth_snapshot(&mut self) {
        let people = self.agents.values().filter(|a| a.alive()).map(|a| (a.id, (a.income.clone(), a.spending.clone(), self.net_worth(a.id)))).collect();
        self.wealth_days.push_back(Snapshot { year: self.year, people });
        while self.wealth_days.len() > 31 {
            self.wealth_days.pop_front();
        }
    }

    /// Everyone, richest first, with where their money comes from and goes.
    pub fn wealth_json(&self) -> serde_json::Value {
        let old = self.wealth_days.front();
        let span_days = old.map(|o| ((self.year - o.year) * 365.0).round()).unwrap_or(0.0);
        let diff = |now: &BTreeMap<String, f64>, then: Option<&BTreeMap<String, f64>>| -> BTreeMap<String, f64> {
            now.iter().map(|(k, v)| (k.clone(), v - then.and_then(|t| t.get(k)).copied().unwrap_or(0.0))).filter(|(_, v)| *v > 0.5).collect()
        };
        let mut people: Vec<serde_json::Value> = self
            .agents
            .values()
            .filter(|a| a.alive())
            .map(|a| {
                let (cash, savings, debt, shares, biz, ven) = self.worth_parts(a.id);
                let worth = cash + savings - debt + shares + biz + ven;
                let then = old.and_then(|o| o.people.get(&a.id));
                let inc = diff(&a.income, then.map(|t| &t.0));
                let spend = diff(&a.spending, then.map(|t| &t.1));
                let job = a.workplace.map(|w| self.place_name(w)).unwrap_or_default();
                json!({
                    "id": a.id, "name": a.name, "age": a.age_years, "job": job,
                    "worth": worth, "cash": cash, "savings": savings, "debt": debt, "shares": shares, "businesses": biz, "ventures": ven,
                    "worth_then": then.map(|t| t.2),
                    "income_30": inc, "spending_30": spend,
                    "income_life": a.income, "spending_life": a.spending,
                })
            })
            .collect();
        people.sort_by(|x, y| y["worth"].as_f64().unwrap_or(0.0).total_cmp(&x["worth"].as_f64().unwrap_or(0.0)));
        json!({"ok": true, "year": self.year, "span_days": span_days, "people": people})
    }
}
