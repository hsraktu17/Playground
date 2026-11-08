//! Alimony after a divorce. Gender plays no part: Town Hall compares what each
//! former spouse can earn, and whoever earns more supports whoever earns less,
//! for a time that grows with the length of the marriage. Payments come out of
//! cash first, then savings. Missed payments pile up as arrears, cost karma and
//! breed a grudge. Support ends when the term is served, the receiver
//! remarries, or either of them dies.

use super::*;
use serde_json::json;

/// Share of the yearly earnings gap paid as support.
const SHARE: f64 = 0.2;
/// No order when the poorer spouse earns at least this share of the richer one's.
const FAIR_RATIO: f64 = 0.75;
/// Support lasts this many years per year married (with bounds below).
const TERM_PER_YEAR: f64 = 0.5;
const MIN_TERM: f64 = 60.0 / 365.0;
const MAX_TERM: f64 = 5.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alimony {
    pub payer: AgentId,
    pub payee: AgentId,
    pub daily: f64,
    pub from: f64,
    pub until: f64,
    #[serde(default)]
    pub paid: f64,
    #[serde(default)]
    pub arrears: f64,
    #[serde(default)]
    pub missed: u32,
}

impl World {
    /// Yearly income from owning things: each open company's product profit
    /// and contracts (split between its founders), inventor royalties, and an
    /// owned shop's cut, each averaged over the years it has been earning.
    pub fn business_income(&self, id: AgentId) -> f64 {
        let now = self.year;
        let per_year = |amount: f64, since: f64| amount / (now - since).max(0.25);
        let mut total = 0.0;
        for p in self.products.values() {
            let Some(since) = p.launched_year else { continue };
            if let Some(b) = p.business.and_then(|b| self.businesses.get(&b)).filter(|b| !b.closed && b.founders.contains(&id)) {
                let profit = p.revenue - p.unit_cost * p.units_sold as f64 + p.contract_income;
                total += per_year(profit.max(0.0), since) / b.founders.len().max(1) as f64;
            }
            if p.inventors.contains(&id) {
                total += per_year(p.royalties, since) / p.inventors.len().max(1) as f64;
            }
        }
        for (place, owner) in &self.civic.owners {
            match self.civic.leases.get(place) {
                // Rented out: the owner earns the rent.
                Some(l) if *owner == id => total += l.rent * 365.0,
                Some(_) => {}
                None if *owner == id => {
                    let since = self.civic.owned_since.get(place).copied().unwrap_or(now - 1.0);
                    total += per_year(self.civic.owner_income.get(place).copied().unwrap_or(0.0), since);
                }
                None => {}
            }
        }
        // Renting a shop: the till's cut, less the rent.
        for l in self.civic.leases.values().filter(|l| l.tenant == id) {
            total += per_year(l.takings, l.from) - l.rent * 365.0;
        }
        total
    }

    /// Yearly earning power: wage, plus what their companies, inventions and
    /// shops bring in, plus a small share of what they already hold.
    pub(super) fn earning_power(&self, id: AgentId) -> f64 {
        let Some(a) = self.agents.get(&id) else { return 0.0 };
        self.daily_wage(id) * 365.0 * 5.0 / 7.0 + self.business_income(id) + 0.05 * (a.money + self.savings_of(id)).max(0.0)
    }

    /// Called when a marriage ends in divorce.
    pub(super) fn settle_divorce(&mut self, a: AgentId, b: AgentId, married_since: f64) {
        let (ea, eb) = (self.earning_power(a), self.earning_power(b));
        let (payer, payee, hi, lo) = if ea >= eb { (a, b, ea, eb) } else { (b, a, eb, ea) };
        let (np, nr) = (self.name(payer), self.name(payee));
        let th = self.courthouse();
        let years = (self.year - married_since).max(0.0);
        if hi <= 0.0 || lo >= hi * FAIR_RATIO {
            self.log("alimony_none", payer, Some(payee), Some(th), format!("{np} and {nr} earn about the same, so {} ordered no alimony in their divorce.", self.court_voice()), json!({"earn": [ea, eb]}));
            return;
        }
        let daily = SHARE * (hi - lo) / 365.0;
        let term = (years * TERM_PER_YEAR).clamp(MIN_TERM, MAX_TERM);
        let until = self.year + term;
        self.civic.alimony.retain(|o| !(o.payer == payer && o.payee == payee));
        self.civic.alimony.push(Alimony { payer, payee, daily, from: self.year, until, paid: 0.0, arrears: 0.0, missed: 0 });
        let months = (term * 12.0).round();
        self.log(
            "alimony_ordered",
            payer,
            Some(payee),
            Some(th),
            format!("{} ordered {np} to pay {nr} ${daily:.0} a day in alimony for {months} months — {np} earns more.", self.court_voice()),
            json!({"daily": daily, "until": until, "earn": {"payer": hi, "payee": lo}, "married_years": years}),
        );
        if let Some(x) = self.agents.get_mut(&payer) {
            x.remember(format!("After the divorce I have to pay {nr} ${daily:.0} a day for {months} months."));
        }
        if let Some(x) = self.agents.get_mut(&payee) {
            x.remember(format!("{np} will pay me ${daily:.0} a day for {months} months after our divorce."));
        }
        self.persist_civic();
    }

    /// Once a day: move the money, chase arrears, end finished orders.
    pub(super) fn alimony_day(&mut self) {
        if self.civic.alimony.is_empty() {
            return;
        }
        let th = self.courthouse();
        let orders = self.civic.alimony.clone();
        let mut keep = Vec::new();
        for mut o in orders {
            let (np, nr) = (self.name(o.payer), self.name(o.payee));
            let alive = |w: &World, id| w.agents.get(&id).map(|a: &Agent| a.status == Status::Alive).unwrap_or(false);
            let why_end = if !alive(self, o.payer) {
                Some(format!("{np} has died, so their alimony to {nr} ends."))
            } else if !alive(self, o.payee) {
                Some(format!("{nr} has died, so {np}'s alimony ends."))
            } else if self.agents[&o.payee].spouse.is_some() {
                Some(format!("{nr} has remarried, so {np} no longer pays alimony."))
            } else if self.year >= o.until {
                Some(format!("{np} made the last alimony payment to {nr} (${:.0} in all).", o.paid))
            } else {
                None
            };
            if let Some(text) = why_end {
                self.log("alimony_ended", o.payer, Some(o.payee), Some(th), text, json!({"paid": o.paid, "arrears": o.arrears}));
                continue;
            }
            let due = o.daily + o.arrears.min(o.daily * 2.0);
            let cash = self.agents[&o.payer].money;
            let saved = self.savings_of(o.payer);
            let paid = if cash >= due + 10.0 {
                self.agents.get_mut(&o.payer).unwrap().money -= due;
                due
            } else if saved >= due {
                *self.bank.deposits.get_mut(&o.payer).unwrap() -= due;
                due
            } else {
                let part = (cash - 10.0).max(0.0);
                self.agents.get_mut(&o.payer).unwrap().money -= part;
                part
            };
            if let Some(r) = self.agents.get_mut(&o.payee) {
                r.earn("alimony", paid);
            }
            o.paid += paid;
            o.arrears = (o.arrears + o.daily - paid).max(0.0);
            if paid + 1e-6 < o.daily {
                o.missed += 1;
                if o.missed % 30 == 0 {
                    self.log("alimony_missed", o.payer, Some(o.payee), Some(th), format!("{np} is behind on alimony to {nr} — ${:.0} owed.", o.arrears), json!({"arrears": o.arrears}));
                    self.karma(o.payer, -0.03);
                    self.grudge(o.payee, o.payer, 0.15, "unpaid alimony");
                    self.feel(o.payee, "angry");
                    self.feel(o.payer, "anxious");
                }
            } else if o.arrears <= 0.0 {
                o.missed = 0;
            }
            keep.push(o);
        }
        self.civic.alimony = keep;
    }

    pub(super) fn alimony_lines(&self, me: AgentId) -> String {
        let mut s = String::new();
        for o in &self.civic.alimony {
            if o.payer == me {
                s += &format!("You pay {} ${:.0} a day in alimony{}.\n", self.name(o.payee), o.daily, if o.arrears > 0.0 { format!(" and are ${:.0} behind", o.arrears) } else { String::new() });
            } else if o.payee == me {
                s += &format!("{} pays you ${:.0} a day in alimony.\n", self.name(o.payer), o.daily);
            }
        }
        s
    }

    pub fn alimony_of(&self, id: AgentId) -> Vec<serde_json::Value> {
        self.civic
            .alimony
            .iter()
            .filter(|o| o.payer == id || o.payee == id)
            .map(|o| {
                json!({"role": if o.payer == id { "pays" } else { "receives" }, "with": self.name(if o.payer == id { o.payee } else { o.payer }),
                       "daily": o.daily, "until": o.until, "paid": o.paid, "arrears": o.arrears})
            })
            .collect()
    }
}
