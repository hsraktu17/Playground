//! Eden Stock Exchange. Established companies list 1,000 shares: the founders
//! keep 60%, and 40% go on sale to the public, with the money going to the
//! company to fund its growth. Townspeople with spare money buy and sell by
//! temperament: careful value investors buy below fair value and take profits
//! above it, bold ones chase rising prices, nervous ones panic when prices
//! fall. Fair value comes from the company's earnings and savings; prices
//! drift toward it, pushed around by buying and selling, momentum and news.
//! Dividends are shared out by shareholding. A company that closes delists
//! and its shares become worthless.

use super::*;
use serde_json::json;

pub const EXCHANGE: &str = "Eden Stock Exchange";
const SHARES: u64 = 1000;
const FOUNDER_SHARE: f64 = 0.6;
/// Listing needs this much yearly revenue and this long in business.
const LIST_REVENUE: f64 = 15000.0;
const LIST_AGE: f64 = 1.0;
/// Price-to-earnings multiple the town puts on profits.
const PE: f64 = 9.0;
/// Rough share of revenue that is profit.
const MARGIN: f64 = 0.35;
/// What a trader needs in hand before investing.
const MIN_PURSE: f64 = 800.0;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Listing {
    pub price: f64,
    pub fair: f64,
    pub ipo_price: f64,
    pub ipo_year: f64,
    /// Shares from the listing still unsold (sales fund the company).
    pub ipo_left: u64,
    /// Shares held by the exchange after investors sold them back.
    pub pool: u64,
    /// Closing prices, most recent last (up to 90 days).
    pub history: Vec<f64>,
    #[serde(default)]
    pub raised: f64,
    #[serde(default)]
    pub volume_today: i64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Exchange {
    pub listings: BTreeMap<u64, Listing>,
    /// Who holds how many shares of which company.
    pub holdings: BTreeMap<AgentId, BTreeMap<u64, u64>>,
    /// What each holder paid in all, per company (for gains and losses).
    #[serde(default)]
    pub cost: BTreeMap<AgentId, BTreeMap<u64, f64>>,
    /// The exchange's own cash, for buying back shares people sell.
    pub cash: f64,
    #[serde(default)]
    pub index_history: Vec<f64>,
}

impl World {
    fn exchange_place(&self) -> Option<u32> {
        self.places.iter().find(|p| p.name == EXCHANGE).map(|p| p.id)
    }

    fn held(&self, id: AgentId, bid: u64) -> u64 {
        self.civic.exchange.holdings.get(&id).and_then(|h| h.get(&bid)).copied().unwrap_or(0)
    }

    fn change_holding(&mut self, id: AgentId, bid: u64, delta: i64, paid: f64) {
        let h = self.civic.exchange.holdings.entry(id).or_default();
        let n = h.entry(bid).or_default();
        *n = (*n as i64 + delta).max(0) as u64;
        let left = *n;
        if left == 0 {
            h.remove(&bid);
        }
        let c = self.civic.exchange.cost.entry(id).or_default();
        if left == 0 {
            c.remove(&bid);
        } else {
            *c.entry(bid).or_default() += paid;
        }
    }

    /// Fair value per share: profits times a multiple, plus cash in the company.
    fn fair_value(&self, bid: u64) -> f64 {
        let g = self.civic.growth.get(&bid);
        let months = g.map(|g| g.monthly.len()).unwrap_or(0).max(1) as f64;
        let yearly = g.map(|g| g.monthly.iter().sum::<f64>()).unwrap_or(0.0) * 12.0 / months;
        let growth = g
            .map(|g| {
                let n = g.monthly.len();
                if n >= 6 {
                    let recent: f64 = g.monthly[n - 3..].iter().sum();
                    let before: f64 = g.monthly[n - 6..n - 3].iter().sum();
                    if before > 0.0 { (recent / before).clamp(0.7, 1.5) } else { 1.0 }
                } else {
                    1.0
                }
            })
            .unwrap_or(1.0);
        let funds = self.businesses.get(&bid).map(|b| b.funds.max(0.0)).unwrap_or(0.0);
        ((yearly * MARGIN * PE * growth + funds) / SHARES as f64).max(0.5)
    }

    /// Pay a company's dividend: by shareholding if listed, else to the founders.
    pub(super) fn pay_dividend(&mut self, bid: u64, pay: f64) {
        if pay <= 0.0 {
            return;
        }
        if self.civic.exchange.listings.contains_key(&bid) {
            let holders: Vec<(AgentId, u64)> = self.civic.exchange.holdings.iter().filter_map(|(a, h)| h.get(&bid).map(|n| (*a, *n))).collect();
            let mut given = 0.0;
            for (a, n) in holders {
                let part = pay * n as f64 / SHARES as f64;
                if let Some(x) = self.agents.get_mut(&a).filter(|x| x.alive()) {
                    x.money += part;
                    given += part;
                }
            }
            // Unsold shares' part stays in the company.
            if let Some(b) = self.businesses.get_mut(&bid) {
                b.funds += pay - given;
            }
            return;
        }
        let fs = self.businesses.get(&bid).map(|b| b.founders.clone()).unwrap_or_default();
        for f in &fs {
            if let Some(a) = self.agents.get_mut(f) {
                a.money += pay / fs.len() as f64;
            }
        }
    }

    fn ipo_company(&mut self, bid: u64) {
        let Some(b) = self.businesses.get(&bid).cloned() else { return };
        let fair = self.fair_value(bid);
        let price = (fair * 0.9 * 100.0).round() / 100.0;
        let founder_total = (SHARES as f64 * FOUNDER_SHARE) as u64;
        let each = founder_total / b.founders.len().max(1) as u64;
        for f in &b.founders {
            self.change_holding(*f, bid, each as i64, 0.0);
        }
        let ipo = SHARES - each * b.founders.len().max(1) as u64;
        self.civic.exchange.listings.insert(bid, Listing { price, fair, ipo_price: price, ipo_year: self.year, ipo_left: ipo, pool: 0, history: vec![price], raised: 0.0, volume_today: 0 });
        let place = self.exchange_place();
        let on = b.founders.iter().map(|f| self.name(*f)).collect::<Vec<_>>().join(" and ");
        self.log("ipo", b.founders.first().copied().unwrap_or(GOD_ID), None, place, format!("{} listed on the {EXCHANGE} at ${price:.2} a share (valuing it at ${:.0}). {on} keep{} 60%; {ipo} shares go on sale to the public.", b.name, price * SHARES as f64, if b.founders.len() == 1 { "s" } else { "" }), json!({"business_id": bid, "price": price}));
        for f in &b.founders {
            self.feel(*f, "proud");
        }
    }

    fn delist(&mut self, bid: u64, why: &str) {
        let Some(l) = self.civic.exchange.listings.remove(&bid) else { return };
        let name = self.businesses.get(&bid).map(|b| b.name.clone()).unwrap_or_default();
        let mut lost = 0.0;
        let holders: Vec<AgentId> = self.civic.exchange.holdings.iter().filter(|(_, h)| h.contains_key(&bid)).map(|(a, _)| *a).collect();
        for a in &holders {
            let n = self.held(*a, bid);
            lost += n as f64 * l.price;
            if let Some(h) = self.civic.exchange.holdings.get_mut(a) {
                h.remove(&bid);
            }
            if let Some(c) = self.civic.exchange.cost.get_mut(a) {
                c.remove(&bid);
            }
            self.feel(*a, "anxious");
        }
        let place = self.exchange_place();
        self.log("delisted", GOD_ID, None, place, format!("{name} was struck off the {EXCHANGE} ({why}); {} shareholders lost about ${lost:.0}.", holders.len()), json!({"business_id": bid, "lost": lost}));
    }

    pub(super) fn stock_day(&mut self) {
        if self.ensure_named(EXCHANGE, PlaceKind::Office, "The Eden Stock Exchange opens in the old bank hall: established companies can sell shares to the public to raise money, and anyone with savings can invest.") {
            self.civic.exchange.cash = 5000.0;
            return;
        }
        let place = self.exchange_place();
        // Closed companies leave the exchange.
        let gone: Vec<u64> = self.civic.exchange.listings.keys().copied().filter(|b| self.businesses.get(b).map(|x| x.closed).unwrap_or(true)).collect();
        for b in gone {
            self.delist(b, "the company closed");
        }
        // New listings: established, growing product companies.
        let cands: Vec<u64> = self
            .businesses
            .values()
            .filter(|b| !b.closed && !self.civic.exchange.listings.contains_key(&b.id) && self.year - b.founded_year >= LIST_AGE)
            .filter(|b| self.civic.growth.get(&b.id).map(|g| g.monthly.len() >= 6 && g.monthly.iter().sum::<f64>() * 12.0 / g.monthly.len() as f64 >= LIST_REVENUE).unwrap_or(false))
            .map(|b| b.id)
            .collect();
        for b in cands {
            if chance(0.03) {
                self.ipo_company(b);
            }
        }
        if self.civic.exchange.listings.is_empty() {
            return;
        }
        // Fair values move with the books.
        let ids: Vec<u64> = self.civic.exchange.listings.keys().copied().collect();
        for b in &ids {
            let f = self.fair_value(*b);
            let l = self.civic.exchange.listings.get_mut(b).unwrap();
            l.fair = f;
            l.volume_today = 0;
        }
        // Traders.
        let traders: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.is_adult() && !self.in_jail(a.id) && !self.in_rehab(a.id)).map(|a| a.id).collect();
        for t in traders {
            if !chance(0.08) {
                continue;
            }
            let a = &self.agents[&t];
            let (open, consc, neuro) = (a.traits.openness as f64, a.traits.conscientiousness as f64, a.traits.neuroticism as f64);
            let purse = a.money;
            let mine: Vec<(u64, u64)> = self.civic.exchange.holdings.get(&t).map(|h| h.iter().map(|(k, v)| (*k, *v)).collect()).unwrap_or_default();
            let founder_of = |w: &World, b: u64| w.businesses.get(&b).map(|x| x.founders.contains(&t)).unwrap_or(false);
            // Sell: need cash, take profits, or panic.
            let mut sold = false;
            for (b, n) in &mine {
                if founder_of(self, *b) {
                    continue;
                }
                let l = &self.civic.exchange.listings[b];
                let week = l.history.len().saturating_sub(7);
                let drop = l.history.get(week).map(|p| l.price / p - 1.0).unwrap_or(0.0);
                let need = purse < 100.0;
                let rich = l.price > l.fair * (1.15 + 0.3 * open) && chance(0.4 + 0.4 * consc);
                let panic = drop < -0.12 && chance(neuro);
                if !(need || rich || panic) {
                    continue;
                }
                let qty = if need { (*n).min(((150.0 / l.price).ceil() as u64).max(1)) } else { ((*n as f64) * if panic { 0.6 } else { 0.4 }).ceil() as u64 };
                let price = l.price;
                let value = qty as f64 * price;
                if self.civic.exchange.cash < value {
                    // No buyer at this price: the price slips.
                    let l = self.civic.exchange.listings.get_mut(b).unwrap();
                    l.price *= 0.98;
                    continue;
                }
                self.civic.exchange.cash -= value;
                let paid = self.civic.exchange.cost.get(&t).and_then(|c| c.get(b)).copied().unwrap_or(0.0);
                let avg = paid / *n as f64;
                self.change_holding(t, *b, -(qty as i64), -avg * qty as f64);
                self.agents.get_mut(&t).unwrap().money += value;
                let l = self.civic.exchange.listings.get_mut(b).unwrap();
                l.pool += qty;
                l.volume_today -= qty as i64;
                let gain = value - avg * qty as f64;
                if value >= 500.0 || (panic && value >= 200.0) {
                    let (tn, bn) = (self.name(t), self.businesses[b].name.clone());
                    let why = if panic { "in a panic" } else if need { "to pay the bills" } else { "to lock in profits" };
                    self.log("stock_trade", t, None, place, format!("{tn} sold {qty} shares of {bn} at ${price:.2} {why} — {} ${:.0}.", if gain >= 0.0 { "a gain of" } else { "a loss of" }, gain.abs()), json!({"business_id": b, "qty": -(qty as i64), "price": price, "gain": gain}));
                }
                self.feel(t, if gain >= 0.0 { "pleased" } else { "anxious" });
                sold = true;
                break;
            }
            if sold || purse < MIN_PURSE {
                continue;
            }
            // Buy: cheap against fair value (careful investors) or rising fast (bold ones).
            let budget = purse * (0.05 + 0.15 * open) * (1.0 - 0.5 * neuro);
            let mut best: Option<(u64, f64)> = None;
            for b in &ids {
                let l = &self.civic.exchange.listings[b];
                if l.ipo_left + l.pool == 0 || l.price > budget {
                    continue;
                }
                let value = (l.fair / l.price - 1.0) * (0.5 + consc);
                let month = l.history.len().saturating_sub(30);
                let trend = l.history.get(month).map(|p| l.price / p - 1.0).unwrap_or(0.0) * (0.3 + open);
                let s = value + trend + rf(-0.1, 0.1) as f64;
                if s > 0.1 && best.map(|x| s > x.1).unwrap_or(true) {
                    best = Some((*b, s));
                }
            }
            let Some((b, _)) = best else { continue };
            let l = self.civic.exchange.listings[&b].clone();
            let qty = ((budget / l.price).floor() as u64).min(l.ipo_left + l.pool).min(60);
            if qty == 0 {
                continue;
            }
            let value = qty as f64 * l.price;
            self.agents.get_mut(&t).unwrap().money -= value;
            self.change_holding(t, b, qty as i64, value);
            let from_ipo = qty.min(l.ipo_left);
            let lm = self.civic.exchange.listings.get_mut(&b).unwrap();
            lm.ipo_left -= from_ipo;
            lm.pool -= qty - from_ipo;
            lm.volume_today += qty as i64;
            let raised = from_ipo as f64 * l.price;
            lm.raised += raised;
            self.civic.exchange.cash += (qty - from_ipo) as f64 * l.price;
            if let Some(bz) = self.businesses.get_mut(&b) {
                bz.funds += raised;
            }
            if value >= 500.0 {
                let (tn, bn) = (self.name(t), self.businesses[&b].name.clone());
                self.log("stock_trade", t, None, place, format!("{tn} bought {qty} shares of {bn} at ${:.2} (${value:.0}).", l.price), json!({"business_id": b, "qty": qty, "price": l.price}));
            }
            self.feel(t, "hopeful");
        }
        // Close of trading: prices drift toward fair value, pushed by demand and noise.
        let mut moves: Vec<(String, f64)> = Vec::new();
        for b in &ids {
            let bn = self.businesses[b].name.clone();
            let l = self.civic.exchange.listings.get_mut(b).unwrap();
            let open = *l.history.last().unwrap_or(&l.price);
            let pull = 0.03 * (l.fair / l.price).ln();
            let flow = 0.0015 * l.volume_today as f64;
            let n = l.history.len();
            let momentum = if n >= 6 { 0.15 * (l.history[n - 1] / l.history[n - 6]).ln() / 5.0 } else { 0.0 };
            let shock = rf(-0.02, 0.02) as f64;
            l.price = (l.price * (pull + flow + momentum + shock).exp()).max(0.25);
            l.price = (l.price * 100.0).round() / 100.0;
            l.history.push(l.price);
            if l.history.len() > 90 {
                l.history.remove(0);
            }
            moves.push((bn, l.price / open - 1.0));
        }
        // Index: average change since listing, scaled to 100.
        let idx = {
            let ls: Vec<&Listing> = self.civic.exchange.listings.values().collect();
            100.0 * ls.iter().map(|l| l.price / l.ipo_price).sum::<f64>() / ls.len().max(1) as f64
        };
        let ih = &mut self.civic.exchange.index_history;
        ih.push(idx);
        if ih.len() > 90 {
            ih.remove(0);
        }
        for (bn, ch) in moves {
            if ch.abs() >= 0.08 {
                let (k, w) = if ch > 0.0 { ("stock_surge", "jumped") } else { ("stock_crash", "fell") };
                self.log(k, GOD_ID, None, place, format!("{bn} shares {w} {:.0}% today.", ch.abs() * 100.0), json!({"change": ch}));
            }
        }
    }

    /// Value of someone's shares at today's prices.
    pub fn portfolio_value(&self, id: AgentId) -> f64 {
        self.civic.exchange.holdings.get(&id).map(|h| h.iter().map(|(b, n)| self.civic.exchange.listings.get(b).map(|l| l.price * *n as f64).unwrap_or(0.0)).sum()).unwrap_or(0.0)
    }

    pub(super) fn stock_lines(&self, me: AgentId) -> String {
        let Some(h) = self.civic.exchange.holdings.get(&me).filter(|h| !h.is_empty()) else { return String::new() };
        let parts: Vec<String> = h.iter().filter_map(|(b, n)| Some(format!("{n} shares of {} (${:.2} each)", self.businesses.get(b)?.name, self.civic.exchange.listings.get(b)?.price))).collect();
        format!("You own {} — worth ${:.0} today.\n", parts.join(", "), self.portfolio_value(me))
    }

    pub fn stocks_of(&self, id: AgentId) -> serde_json::Value {
        let h = self.civic.exchange.holdings.get(&id).cloned().unwrap_or_default();
        json!(h.iter().filter_map(|(b, n)| {
            let l = self.civic.exchange.listings.get(b)?;
            let paid = self.civic.exchange.cost.get(&id).and_then(|c| c.get(b)).copied().unwrap_or(0.0);
            Some(json!({"company": self.businesses.get(b)?.name, "shares": n, "price": l.price, "value": l.price * *n as f64, "paid": paid}))
        }).collect::<Vec<_>>())
    }

    /// Eden's yearly GDP, income approach: wages + owners' profits, royalties and
    /// rents + what Town Hall spends on services (excluding its own wage bill,
    /// which is already in wages, and loan repayments).
    pub fn gdp_json(&self) -> serde_json::Value {
        let people: Vec<&Agent> = self.agents.values().filter(|a| a.alive()).collect();
        let wages: f64 = people.iter().map(|a| self.daily_wage(a.id)).sum::<f64>() * 365.0 * 5.0 / 7.0;
        let profits: f64 = people.iter().map(|a| self.business_income(a.id).max(0.0)).sum();
        let days = self.civic.politics.ledger.len().min(30).max(1) as f64;
        let (_, spend, _, _) = self.books(30);
        let public: f64 = spend.iter().filter(|(k, _)| !k.contains("wage") && !k.contains("stipend") && !k.contains("loan")).map(|x| x.1).sum::<f64>() * 365.0 / days;
        let gdp = wages + profits + public;
        let n = people.len().max(1) as f64;
        json!({"gdp": gdp, "per_person": gdp / n, "wages": wages, "profits_rents_royalties": profits, "public_services": public, "population": people.len(),
               "stock_market_cap": self.civic.exchange.listings.values().map(|l| l.price * SHARES as f64).sum::<f64>()})
    }

    pub fn market_json(&self) -> serde_json::Value {
        let ex = &self.civic.exchange;
        let listings: Vec<serde_json::Value> = ex
            .listings
            .iter()
            .map(|(b, l)| {
                let n = l.history.len();
                let ch = |d: usize| if n > d { Some(l.price / l.history[n - 1 - d] - 1.0) } else { None };
                let mut top: Vec<(String, u64)> = ex.holdings.iter().filter_map(|(a, h)| h.get(b).map(|s| (self.name(*a), *s))).collect();
                top.sort_by(|x, y| y.1.cmp(&x.1));
                json!({
                    "company": self.businesses.get(b).map(|x| x.name.clone()), "price": l.price, "fair_value": l.fair, "ipo_price": l.ipo_price, "listed": l.ipo_year,
                    "market_cap": l.price * SHARES as f64, "change_1d": ch(1), "change_30d": ch(30), "raised_for_company": l.raised,
                    "unsold_ipo_shares": l.ipo_left, "history": l.history.iter().rev().take(30).rev().collect::<Vec<_>>(), "exchange_pool": l.pool, "top_holders": top.into_iter().take(5).collect::<Vec<_>>(),
                })
            })
            .collect();
        let mut investors: Vec<(String, f64)> = ex.holdings.keys().map(|a| (self.name(*a), self.portfolio_value(*a))).filter(|x| x.1 > 0.0).collect();
        investors.sort_by(|x, y| y.1.total_cmp(&x.1));
        json!({
            "index": ex.index_history.last(), "index_history": ex.index_history.iter().rev().take(60).rev().collect::<Vec<_>>(), "open": self.exchange_place().is_some(), "index_30d_ago": ex.index_history.len().checked_sub(31).map(|i| ex.index_history[i]),
            "listings": listings, "top_investors": investors.into_iter().take(10).collect::<Vec<_>>(), "exchange_cash": ex.cash, "economy": self.gdp_json(),
        })
    }
}
