//! Takeovers in crowded markets. When more than a handful of product companies
//! make the same kind of thing (remedies, games, lamps…), the market is
//! saturated: once a month the most profitable company in it buys out its
//! weakest rival, if it can pay. The buyer pays a fair price plus a premium —
//! shareholders are bought out at that price, the rest goes to the founders —
//! takes over the rival's products and cash, and offers the founders a job on
//! its staff. All rule-based.
use super::*;
use serde_json::json;

/// More product companies than this in one market means it's saturated.
const SATURATED: usize = 4;
/// A rival must have been trading this long before it can be bought out.
const MIN_AGE: f64 = 1.0;
/// It must be well behind the leader: under this share of its yearly profit.
const WEAK: f64 = 0.35;
/// Paid over the rival's value to win the founders round.
const PREMIUM: f64 = 1.25;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Takeover {
    pub year: f64,
    pub market: String,
    pub buyer: String,
    pub target: String,
    pub price: f64,
    pub left: usize,
}

impl World {
    /// What kind of market a company is in, from its products.
    fn market_of(&self, bid: u64) -> Option<&'static str> {
        self.products.values().filter(|p| p.business == Some(bid)).map(|p| products::house_of(p.field)).next()
    }

    /// Money the lead founder can raise: the company's cash, their own cash and savings.
    fn takeover_funds(&self, bid: u64) -> f64 {
        let Some(b) = self.businesses.get(&bid) else { return 0.0 };
        let f = b.founders.first().copied();
        b.funds.max(0.0) + f.and_then(|f| self.agents.get(&f)).map(|a| a.money.max(0.0)).unwrap_or(0.0) + f.map(|f| self.savings_of(f)).unwrap_or(0.0)
    }

    pub(super) fn mergers_day(&mut self) {
        let day = (self.year * 365.0).floor() as i64;
        if day % 30 != 15 {
            return;
        }
        let mut markets: BTreeMap<&'static str, Vec<(u64, f64)>> = BTreeMap::new();
        // Companies Town Hall runs for children neither buy nor get sold.
        for b in self.businesses.values().filter(|b| !b.closed && !b.founders.is_empty() && !self.civic.business_heirs.contains_key(&b.id)) {
            if let Some(m) = self.market_of(b.id) {
                markets.entry(m).or_default().push((b.id, self.company_profit(b.id)));
            }
        }
        for (market, mut cos) in markets {
            if cos.len() <= SATURATED {
                continue;
            }
            cos.sort_by(|a, b| b.1.total_cmp(&a.1));
            let (buyer, top) = cos[0];
            // Fair competition: a company that already makes a big line can't
            // buy up its rivals.
            if self.line_size(buyer) >= products::BIG_LINE {
                let day = (self.year * 365.0).floor() as i64;
                if day % 180 == 15 {
                    let bn = self.businesses[&buyer].name.clone();
                    let lead = self.biz_lead(buyer).unwrap_or(GOD_ID);
                    self.log("takeover_blocked", lead, None, Some(self.businesses[&buyer].place), format!("Town Hall blocked {bn} from buying out its rivals: it already makes {} products, and Eden wants fair competition.", self.line_size(buyer)), json!({"business": buyer}));
                }
                continue;
            }
            let buyer_founders = self.businesses[&buyer].founders.clone();
            let now = self.year;
            let target = cos.iter().rev().find(|(id, p)| {
                let b = &self.businesses[id];
                *id != buyer && now - b.founded_year >= MIN_AGE && *p < WEAK * top && !b.founders.iter().any(|f| buyer_founders.contains(f))
            });
            let Some(&(target, _)) = target else { continue };
            let listed = self.civic.exchange.listings.get(&target).map(|l| l.price * stock::SHARES as f64).unwrap_or(0.0);
            let price = (self.company_value(target).max(listed) * PREMIUM).round();
            if self.takeover_funds(buyer) < price {
                continue;
            }
            self.acquire(buyer, target, price, market, cos.len() - 1);
        }
    }

    /// Town Hall, as trustee, sells a company it runs for children to the
    /// strongest rival in its market. Returns true if sold.
    pub(super) fn sell_trust_company(&mut self, target: u64) -> bool {
        let Some(market) = self.market_of(target) else { return false };
        let listed = self.civic.exchange.listings.get(&target).map(|l| l.price * stock::SHARES as f64).unwrap_or(0.0);
        let price = self.company_value(target).max(listed).max(1000.0).round();
        let rivals: Vec<u64> = self
            .businesses
            .values()
            .filter(|b| !b.closed && b.id != target && !b.founders.is_empty() && !self.civic.business_heirs.contains_key(&b.id))
            .filter(|b| b.founders.iter().any(|f| self.agents.get(f).map(|a| a.alive()).unwrap_or(false)))
            .filter(|b| self.market_of(b.id) == Some(market))
            .map(|b| b.id)
            .collect();
        let Some(buyer) = rivals.iter().copied().filter(|b| self.takeover_funds(*b) >= price).max_by(|a, b| self.company_profit(*a).total_cmp(&self.company_profit(*b))) else { return false };
        let left = rivals.len();
        self.acquire(buyer, target, price, market, left);
        true
    }

    fn acquire(&mut self, buyer: u64, target: u64, price: f64, market: &str, left: usize) {
        // The buyer pays: company cash first, then the lead founder's cash and savings.
        let lead = self.businesses[&buyer].founders[0];
        let mut owed = price;
        if let Some(b) = self.businesses.get_mut(&buyer) {
            let take = owed.min(b.funds.max(0.0));
            b.funds -= take;
            owed -= take;
        }
        if owed > 0.0 {
            if let Some(a) = self.agents.get_mut(&lead) {
                let take = owed.min(a.money.max(0.0));
                a.money -= take;
                owed -= take;
            }
        }
        if owed > 0.0 {
            owed -= self.take_savings(lead, owed);
        }
        let paid = price - owed;
        self.biz_book(buyer, "takeover", -paid);

        // Shareholders are bought out at the deal price; founders get the rest.
        let mut to_holders = 0.0;
        let mut paid_out = 0.0;
        if self.civic.exchange.listings.remove(&target).is_some() {
            let per = paid / stock::SHARES as f64;
            let holders: Vec<(AgentId, u64)> = self.civic.exchange.holdings.iter().filter_map(|(a, h)| h.get(&target).map(|n| (*a, *n))).collect();
            let founders = self.businesses[&target].founders.clone();
            for (a, n) in holders {
                let cash = per * n as f64;
                paid_out += cash;
                if !founders.contains(&a) {
                    to_holders += cash;
                }
                if let Some(x) = self.agents.get_mut(&a) {
                    x.earn("takeover payout", cash);
                }
                if let Some(h) = self.civic.exchange.holdings.get_mut(&a) {
                    h.remove(&target);
                }
                if let Some(c) = self.civic.exchange.cost.get_mut(&a) {
                    c.remove(&target);
                }
            }
        }
        let (bname, bplace) = { let b = &self.businesses[&buyer]; (b.name.clone(), b.place) };
        let t = self.businesses[&target].clone();
        let each = (paid - paid_out).max(0.0) / t.founders.len().max(1) as f64;
        // A company Town Hall ran for children: what founders would get goes to them.
        if t.founders.is_empty() {
            if let Some(hs) = self.civic.business_heirs.get(&target).cloned() {
                self.pay_heirs(&hs, (paid - paid_out).max(0.0), "takeover payout");
            }
        }

        // Products and cash move across.
        let mut moved = vec![];
        for p in self.products.values_mut().filter(|p| p.business == Some(target)) {
            p.business = Some(buyer);
            moved.push(p.name.clone());
        }
        if let Some(b) = self.businesses.get_mut(&buyer) {
            b.funds += t.funds.max(0.0);
        }

        // Founders sell up and join the buyer's staff.
        let year = self.year;
        for f in &t.founders {
            if let Some(a) = self.agents.get_mut(f) {
                a.earn("takeover payout", each);
                a.business = None;
                a.workplace = Some(bplace);
                a.job_rank = 1;
                a.last_business_closed = year;
                a.remember(format!("I sold {} to {bname} for ${each:.0} and joined their staff.", t.name));
            }
            self.civic.growth.entry(buyer).or_default().staff.push(*f);
            self.feel(*f, "relieved");
        }
        self.feel(lead, "proud");
        if let Some(b) = self.businesses.get_mut(&target) {
            b.closed = true;
            b.funds = 0.0;
        }
        self.civic.growth.remove(&target);
        self.civic.company_sales.remove(&target);
        let _ = self.db.send(DbMsg::Business(self.businesses[&target].clone()));
        let _ = self.db.send(DbMsg::Business(self.businesses[&buyer].clone()));

        let fnames: Vec<String> = t.founders.iter().map(|f| self.name(*f)).collect();
        let ln = self.name(lead);
        let holders = if to_holders > 0.0 { format!(" (${to_holders:.0} of it to outside shareholders)") } else { String::new() };
        let text = format!(
            "{ln}'s {bname} bought out its rival {} ({}'s) for ${paid:.0}{holders}: {} now carr{} the {bname} name, and {} joined its staff. Eden's {} market is down to {left} compan{}.",
            t.name,
            fnames.join(" & "),
            moved.join(", "),
            if moved.len() == 1 { "ies" } else { "y" },
            fnames.join(" & "),
            market.to_lowercase(),
            if left == 1 { "y".to_string() } else { "ies".to_string() },
        );
        self.log("takeover", lead, t.founders.first().copied(), Some(bplace), text, json!({"buyer": buyer, "target": target, "price": paid, "market": market}));
        self.civic.takeovers.push(Takeover { year, market: market.to_string(), buyer: bname, target: t.name.clone(), price: paid, left });
        if self.civic.takeovers.len() > 40 {
            self.civic.takeovers.remove(0);
        }
    }

    /// Each market: how many companies, the leader, and recent takeovers.
    pub fn markets_json(&self) -> serde_json::Value {
        let mut markets: BTreeMap<&'static str, Vec<(String, f64)>> = BTreeMap::new();
        // Companies Town Hall runs for children neither buy nor get sold.
        for b in self.businesses.values().filter(|b| !b.closed && !b.founders.is_empty() && !self.civic.business_heirs.contains_key(&b.id)) {
            if let Some(m) = self.market_of(b.id) {
                markets.entry(m).or_default().push((b.name.clone(), self.company_profit(b.id)));
            }
        }
        let list: Vec<serde_json::Value> = markets
            .into_iter()
            .map(|(m, mut v)| {
                v.sort_by(|a, b| b.1.total_cmp(&a.1));
                json!({"market": m, "companies": v.len(), "saturated": v.len() > SATURATED, "leader": v.first().map(|x| x.0.clone()), "leader_profit": v.first().map(|x| x.1), "weakest": v.last().map(|x| x.0.clone())})
            })
            .collect();
        json!({"markets": list, "saturated_above": SATURATED, "takeovers": self.civic.takeovers.iter().rev().take(15).collect::<Vec<_>>()})
    }
}
