//! Eden Stock Exchange. Established companies list 1,000 shares: the founders
//! keep 60%, and 40% go on sale to the public, with the money going to the
//! company to fund its growth. Townspeople with spare money buy and sell by
//! temperament: careful value investors buy below fair value and take profits
//! above it, bold ones chase rising prices, nervous ones panic when prices
//! fall. Fair value comes from the company's earnings and savings; prices
//! drift toward it, pushed around by buying and selling, momentum and news.
//! Dividends are shared out by shareholding. A company that closes delists
//! and its shares become worthless.
//!
//! Big ventures (the hotel, the factories, the airport...) can list too, once
//! they've proved their earnings: 35% of a venture's shares go to the public,
//! the money goes to its owners, and 35% of its income is paid out to those
//! shareholders from then on.

use super::*;
use serde_json::json;

pub const EXCHANGE: &str = "Eden Stock Exchange";
pub const SHARES: u64 = 1000;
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
/// Savings and cash it takes before an open, calm mind plays the market daily.
const BOLD_WEALTH: f64 = 25_000.0;
/// Venture listings are keyed apart from businesses: this plus the venture's id.
pub const VENTURE_KEY: u64 = 1 << 40;
/// Ventures split into more, cheaper shares so ordinary people can afford them.
pub const VENTURE_SHARES: u64 = 10_000;
/// Share of a venture sold to the public (and of its income paid to them).
const VENTURE_FLOAT: f64 = 0.35;
/// A venture must be worth this much (four years' earnings) to list.
const VENTURE_LIST_WORTH: f64 = 300_000.0;
/// ...and have been open this long.
const VENTURE_LIST_AGE: f64 = 90.0 / 365.0;
/// What the town puts on a venture: years of its current earnings.
const VENTURE_YEARS: f64 = 4.0;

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
    /// Total shares (0 means the usual 1,000 of a business listing).
    #[serde(default)]
    pub shares: u64,
}

impl Listing {
    pub fn count(&self) -> u64 {
        if self.shares == 0 { SHARES } else { self.shares }
    }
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
    /// Every share sale, most recent last (up to 120).
    #[serde(default)]
    pub sales: Vec<Sale>,
    /// Today's selling, and the last 30 days of it.
    #[serde(default)]
    pub today: SalesDay,
    #[serde(default)]
    pub sales_days: Vec<SalesDay>,
    /// Standing sell orders from holders the exchange couldn't pay: other
    /// traders buy from these directly, at the going price.
    #[serde(default)]
    pub asks: Vec<Ask>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Ask {
    pub seller: AgentId,
    pub bid: u64,
    pub qty: u64,
    pub why: String,
    pub since: f64,
}

/// How long a sell order waits for a buyer before the holder gives up.
const ASK_DAYS: f64 = 10.0 / 365.0;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Sale {
    pub year: f64,
    pub seller: String,
    pub company: String,
    pub qty: u64,
    pub price: f64,
    pub value: f64,
    pub gain: f64,
    /// "bills", "profit" or "panic".
    pub why: String,
    /// Who bought: the exchange, or the owner buying back.
    pub buyer: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SalesDay {
    pub sellers: u32,
    pub shares: u64,
    pub value: f64,
    pub gain: f64,
    pub bills: u32,
    pub profit: u32,
    pub panic: u32,
    /// Holders who wanted to sell but found no buyer at the price.
    pub stuck: u32,
    pub stuck_value: f64,
}

impl World {
    fn exchange_place(&self) -> Option<u32> {
        self.places.iter().find(|p| p.name == EXCHANGE).map(|p| p.id)
    }

    pub(super) fn held(&self, id: AgentId, bid: u64) -> u64 {
        self.civic.exchange.holdings.get(&id).and_then(|h| h.get(&bid)).copied().unwrap_or(0)
    }

    pub(super) fn change_holding(&mut self, id: AgentId, bid: u64, delta: i64, paid: f64) {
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

    /// The venture behind a listing key, if it is a venture listing.
    pub(super) fn venture_index(&self, key: u64) -> Option<usize> {
        if key < VENTURE_KEY {
            return None;
        }
        self.civic.ventures.list.iter().position(|v| v.id == key - VENTURE_KEY)
    }

    /// The name of a listed company or venture.
    pub(super) fn listing_name(&self, key: u64) -> String {
        match self.venture_index(key) {
            Some(i) => self.civic.ventures.list[i].name.clone(),
            None => self.businesses.get(&key).map(|b| b.name.clone()).unwrap_or_default(),
        }
    }

    /// A venture's yearly earnings at its last 30 days' rate.
    /// A venture's worth for listing (four years' earnings) and how close it is to an IPO.
    pub fn venture_ipo_json(&self, v: &super::ventures::Venture) -> serde_json::Value {
        let yearly = v.income_30.iter().sum::<f64>() * 365.0 / v.income_30.len().max(1) as f64;
        let worth = yearly * VENTURE_YEARS;
        let listed = self.civic.exchange.listings.contains_key(&(VENTURE_KEY + v.id));
        let open_ok = v.opened.map(|o| self.year - o >= VENTURE_LIST_AGE).unwrap_or(false);
        let days_ok = v.income_30.len() >= 30;
        let worth_ok = worth >= VENTURE_LIST_WORTH;
        let eligible = !listed && v.stage == super::ventures::Stage::Open && open_ok && days_ok && worth_ok;
        let next = v.last_listing_thought.map(|t| t + 1.0).filter(|t| *t > self.year);
        json!({"worth": worth, "needed": VENTURE_LIST_WORTH, "listed": listed, "eligible": eligible, "open_long_enough": open_ok, "days_of_income": v.income_30.len(), "last_thought": v.last_listing_thought, "can_reconsider_at": next})
    }

    fn venture_yearly(&self, i: usize) -> f64 {
        let v = &self.civic.ventures.list[i];
        v.income_30.iter().sum::<f64>() * 365.0 / v.income_30.len().max(1) as f64
    }

    /// Fair value per share: profits times a multiple, plus cash in the company.
    fn fair_value(&self, bid: u64) -> f64 {
        if let Some(i) = self.venture_index(bid) {
            // Ventures: four years of earnings, nudged by whether they're growing.
            let inc = &self.civic.ventures.list[i].income_30;
            let n = inc.len();
            let growth = if n >= 20 {
                let recent: f64 = inc[n - 10..].iter().sum();
                let before: f64 = inc[..10].iter().sum();
                if before > 0.0 { (recent / before).clamp(0.8, 1.3) } else { 1.0 }
            } else {
                1.0
            };
            return (self.venture_yearly(i) * VENTURE_YEARS * growth / VENTURE_SHARES as f64).max(0.5);
        }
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
                    x.earn("dividends", part);
                    given += part;
                    self.biz_paid(bid, a, part);
                }
            }
            // Unsold shares' part stays in the company.
            if let Some(b) = self.businesses.get_mut(&bid) {
                b.funds += pay - given;
            }
            self.biz_book(bid, "dividends", pay - given);
            return;
        }
        if let Some(hs) = self.civic.business_heirs.get(&bid).cloned() {
            if self.pay_heirs(&hs, pay, "dividends") {
                return;
            }
        }
        let fs = self.businesses.get(&bid).map(|b| b.founders.clone()).unwrap_or_default();
        for f in &fs {
            if let Some(a) = self.agents.get_mut(f) {
                a.earn("dividends", pay / fs.len() as f64);
            }
            self.biz_paid(bid, *f, pay / fs.len() as f64);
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
        self.civic.exchange.listings.insert(bid, Listing { price, fair, ipo_price: price, ipo_year: self.year, ipo_left: ipo, pool: 0, history: vec![price], raised: 0.0, volume_today: 0, shares: SHARES });
        let place = self.exchange_place();
        let on = b.founders.iter().map(|f| self.name(*f)).collect::<Vec<_>>().join(" and ");
        self.log("ipo", b.founders.first().copied().unwrap_or(GOD_ID), None, place, format!("{} listed on the {EXCHANGE} at ${price:.2} a share (valuing it at ${:.0}). {on} keep{} 60%; {ipo} shares go on sale to the public.", b.name, price * SHARES as f64, if b.founders.len() == 1 { "s" } else { "" }), json!({"business_id": bid, "price": price}));
        for f in &b.founders {
            self.feel(*f, "proud");
        }
    }

    /// A venture goes public: 35% of its shares are offered on the exchange.
    fn ipo_venture(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let key = VENTURE_KEY + v.id;
        let fair = self.fair_value(key);
        let price = (fair * 0.9 * 100.0).round() / 100.0;
        let float = (VENTURE_SHARES as f64 * VENTURE_FLOAT) as u64;
        self.civic.exchange.listings.insert(key, Listing { price, fair, ipo_price: price, ipo_year: self.year, ipo_left: float, pool: 0, history: vec![price], raised: 0.0, volume_today: 0, shares: VENTURE_SHARES });
        self.civic.ventures.list[i].float = VENTURE_FLOAT;
        let on = self.name(v.owner);
        let mut keep = vec![on.clone()];
        if let Some(p) = v.partner {
            keep.push(self.name(p));
        }
        if v.town_share > 0.0 {
            keep.push("Town Hall".into());
        }
        let place = self.exchange_place();
        self.log(
            "ipo",
            v.owner,
            v.partner,
            place,
            format!("{} went public on the {EXCHANGE} at ${price:.2} a share (valuing it at ${:.0}). {float} shares — 35% — go on sale to anyone in Eden, and they'll get 35% of its income; {} keep{} the rest.", v.name, price * VENTURE_SHARES as f64, keep.join(" and "), if keep.len() == 1 { "s" } else { "" }),
            json!({"venture": v.id, "price": price}),
        );
        if let Some(a) = self.agents.get_mut(&v.owner) {
            a.remember(format!("I listed {} on the stock exchange: 35% of it now belongs to whoever buys the shares.", v.name));
        }
        self.feel(v.owner, "proud");
    }

    /// Money from a venture's share sale goes to its owners, by their share.
    fn venture_share_sale(&mut self, i: usize, raised: f64) {
        let v = &self.civic.ventures.list[i];
        let (o, p, s, t) = (v.owner, v.partner, v.partner_share, v.town_share.clamp(0.0, 1.0));
        self.civic.ventures.list[i].share_sales += raised;
        let to_town = raised * t;
        if to_town > 0.0 {
            self.book("venture share sales", to_town);
        }
        let rest = raised - to_town;
        let backers = self.civic.ventures.list[i].backers.clone();
        let b: f64 = backers.values().sum();
        for (id, share) in backers {
            *self.bank.deposits.entry(id).or_default() += rest * share;
        }
        *self.bank.deposits.entry(o).or_default() += rest * (1.0 - s - b).max(0.0);
        if let Some(p) = p {
            *self.bank.deposits.entry(p).or_default() += rest * s;
        }
    }

    /// Pays a listed venture's public shareholders their part of today's
    /// income. Returns what was paid out; the unsold shares' part stays with
    /// the owners.
    pub(super) fn venture_dividend(&mut self, i: usize, pay: f64) -> f64 {
        let key = VENTURE_KEY + self.civic.ventures.list[i].id;
        if pay <= 0.0 || !self.civic.exchange.listings.contains_key(&key) {
            return 0.0;
        }
        let float = VENTURE_SHARES as f64 * self.civic.ventures.list[i].float;
        let holders: Vec<(AgentId, u64)> = self.civic.exchange.holdings.iter().filter_map(|(a, h)| h.get(&key).map(|n| (*a, *n))).collect();
        let mut given = 0.0;
        for (a, n) in holders {
            let part = pay * n as f64 / float.max(1.0);
            if let Some(x) = self.agents.get_mut(&a).filter(|x| x.alive()) {
                x.earn("dividends", part);
                given += part;
            }
        }
        self.civic.ventures.list[i].dividends += given;
        given
    }

    fn delist(&mut self, bid: u64, why: &str) {
        let name = self.listing_name(bid);
        let Some(l) = self.civic.exchange.listings.remove(&bid) else { return };
        if let Some(i) = self.venture_index(bid) {
            self.civic.ventures.list[i].float = 0.0;
        }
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
        let gone: Vec<u64> = self
            .civic
            .exchange
            .listings
            .keys()
            .copied()
            .filter(|b| if *b >= VENTURE_KEY { self.venture_index(*b).map(|i| self.civic.ventures.list[i].stage != super::ventures::Stage::Open).unwrap_or(true) } else { self.businesses.get(b).map(|x| x.closed).unwrap_or(true) })
            .collect();
        for b in gone {
            self.delist(b, "the company closed");
        }
        // Ventures that have proved their earnings can go public.
        let now = self.year;
        let vcands: Vec<usize> = (0..self.civic.ventures.list.len())
            .filter(|&i| {
                let v = &self.civic.ventures.list[i];
                v.stage == super::ventures::Stage::Open
                    && v.opened.map(|o| now - o >= VENTURE_LIST_AGE).unwrap_or(false)
                    && v.income_30.len() >= 30
                    && !self.civic.exchange.listings.contains_key(&(VENTURE_KEY + v.id))
                    && self.agents.get(&v.owner).map(|a| a.alive()).unwrap_or(false)
                    && self.venture_yearly(i) * VENTURE_YEARS >= VENTURE_LIST_WORTH
            })
            .collect();
        for i in vcands {
            if !chance(0.01) {
                continue;
            }
            // The owner weighs it: cash now and less risk, against giving away
            // a third of the income. Open, bold owners and those still owed
            // their build cost go for it; the rest keep it private for now.
            let v = &self.civic.ventures.list[i];
            let (owner, last) = (v.owner, v.last_listing_thought);
            if last.map(|t| now - t < 1.0).unwrap_or(false) {
                continue;
            }
            let a = &self.agents[&owner];
            let unpaid = ((v.cost - v.income) / v.cost).clamp(0.0, 1.0);
            let score = 0.5 * a.traits.openness as f64 + 0.3 * unpaid - 0.2 * a.traits.conscientiousness as f64 + rf(-0.2, 0.2) as f64;
            self.civic.ventures.list[i].last_listing_thought = Some(now);
            if score > 0.25 {
                self.ipo_venture(i);
            } else {
                let vn = self.civic.ventures.list[i].name.clone();
                if let Some(a) = self.agents.get_mut(&owner) {
                    a.remember(format!("I thought about listing {vn} on the stock exchange, but I'd rather keep all of it for now."));
                }
            }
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
        self.civic.exchange.today = SalesDay::default();
        // Old sell orders lapse; the rest shrink to what the seller still holds.
        let mut asks = std::mem::take(&mut self.civic.exchange.asks);
        asks.retain_mut(|a| {
            a.qty = a.qty.min(self.held(a.seller, a.bid));
            a.qty > 0 && now - a.since < ASK_DAYS && self.civic.exchange.listings.contains_key(&a.bid) && self.agents.get(&a.seller).map(|x| x.alive()).unwrap_or(false)
        });
        self.civic.exchange.asks = asks;
        // How the whole market did over the past week.
        let ih = &self.civic.exchange.index_history;
        let market_week = ih.get(ih.len().saturating_sub(7)).zip(ih.last()).map(|(a, b)| b / a - 1.0).unwrap_or(0.0);
        // Traders.
        let traders: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.is_adult() && !self.in_jail(a.id) && !self.in_rehab(a.id)).map(|a| a.id).collect();
        for t in traders {
            let bold = self.is_bold_trader(t);
            // Bold traders watch the market every day; everyone else now and then.
            if !chance(if bold { 1.0 } else { 0.08 }) {
                continue;
            }
            let a = &self.agents[&t];
            let (open, consc, neuro) = (a.traits.openness as f64, a.traits.conscientiousness as f64, a.traits.neuroticism as f64);
            let purse = a.money;
            // What they're willing to put in: cash on hand plus a slice of their
            // savings — bigger for open, calm minds, and much bigger for bold traders.
            let saved = self.savings_of(t);
            let invest = purse.max(0.0) + saved * if bold { 0.5 } else { (0.05 + 0.25 * open) * (1.0 - 0.6 * neuro) };
            let mine: Vec<(u64, u64)> = self.civic.exchange.holdings.get(&t).map(|h| h.iter().map(|(k, v)| (*k, *v)).collect()).unwrap_or_default();
            let founder_of = |w: &World, b: u64| w.businesses.get(&b).map(|x| x.founders.contains(&t)).unwrap_or(false);
            // Sell: need cash, take profits, or panic.
            let mut sold = false;
            let mut stuck: Option<(u64, f64)> = None;
            for (b, n) in &mine {
                if founder_of(self, *b) {
                    continue;
                }
                let l = &self.civic.exchange.listings[b];
                let week = l.history.len().saturating_sub(7);
                let drop = l.history.get(week).map(|p| l.price / p - 1.0).unwrap_or(0.0);
                let need = purse < 100.0;
                // Bold traders take profits quickly; others wait for a clear overshoot.
                let rich = if bold { l.price > l.fair * 1.08 && chance(0.5) } else { l.price > l.fair * (1.15 + 0.3 * open) && chance(0.4 + 0.4 * consc) };
                // Bold traders hold their nerve through a fall; that's when they buy.
                let panic = !bold && drop < -0.12 && chance(neuro);
                if !(need || rich || panic) {
                    continue;
                }
                let qty = if need { (*n).min(((150.0 / l.price).ceil() as u64).max(1)) } else { ((*n as f64) * if panic { 0.6 } else { 0.4 }).ceil() as u64 };
                let price = l.price;
                let value = qty as f64 * price;
                let why = if panic { "panic" } else if need { "bills" } else { "profit" };
                // A venture's owner buys back its shares cheaply when nobody else will.
                let buyback = if self.civic.exchange.cash < value && price < l.fair {
                    self.venture_index(*b).map(|i| self.civic.ventures.list[i].owner).filter(|o| *o != t && self.wealth_of(*o) >= value * 3.0)
                } else {
                    None
                };
                if let Some(o) = buyback {
                    self.pay_from(o, value);
                    let paid = self.civic.exchange.cost.get(&t).and_then(|c| c.get(b)).copied().unwrap_or(0.0);
                    let avg = paid / *n as f64;
                    self.change_holding(t, *b, -(qty as i64), -avg * qty as f64);
                    self.change_holding(o, *b, qty as i64, value);
                    self.agents.get_mut(&t).unwrap().earn("sold shares", value);
                    let on = self.name(o);
                    self.note_share_sale(t, *b, qty, price, value - avg * qty as f64, why, &on);
                    if value >= 500.0 {
                        let (tn, bn) = (self.name(t), self.listing_name(*b));
                        self.log("stock_trade", o, Some(t), place, format!("{on} bought back {qty} shares of {bn} from {tn} at ${price:.2} (${value:.0}) — cheap for what it earns."), json!({"business_id": b, "qty": qty, "price": price, "buyback": true}));
                    }
                    sold = true;
                    break;
                }
                if self.civic.exchange.cash < value {
                    // No buyer at this price: the price slips — a lot while
                    // it's dear, only a little once it's already cheap for
                    // what the company earns (holders would rather wait).
                    let l = self.civic.exchange.listings.get_mut(b).unwrap();
                    l.price *= if l.price > l.fair * 0.9 { 0.98 } else { 0.997 };
                    // ...and the holder leaves a standing order for other traders.
                    let ex = &mut self.civic.exchange;
                    match ex.asks.iter_mut().find(|a| a.seller == t && a.bid == *b) {
                        Some(a) => a.qty = a.qty.max(qty),
                        None => ex.asks.push(Ask { seller: t, bid: *b, qty, why: why.to_string(), since: now }),
                    }
                    if stuck.is_none() {
                        stuck = Some((*b, value));
                    }
                    continue;
                }
                self.civic.exchange.cash -= value;
                let paid = self.civic.exchange.cost.get(&t).and_then(|c| c.get(b)).copied().unwrap_or(0.0);
                let avg = paid / *n as f64;
                self.change_holding(t, *b, -(qty as i64), -avg * qty as f64);
                self.agents.get_mut(&t).unwrap().earn("sold shares", value);
                let l = self.civic.exchange.listings.get_mut(b).unwrap();
                l.pool += qty;
                l.volume_today -= qty as i64;
                let gain = value - avg * qty as f64;
                self.note_share_sale(t, *b, qty, price, gain, why, "the exchange");
                if value >= 200.0 {
                    let (tn, bn) = (self.name(t), self.listing_name(*b));
                    let why = match why { "panic" => "in a panic", "bills" => "to pay the bills", _ => "to lock in profits" };
                    self.log("stock_trade", t, None, place, format!("{tn} sold {qty} shares of {bn} at ${price:.2} {why} — {} ${:.0}.", if gain >= 0.0 { "a gain of" } else { "a loss of" }, gain.abs()), json!({"business_id": b, "qty": -(qty as i64), "price": price, "gain": gain, "why": why}));
                }
                self.feel(t, if gain >= 0.0 { "pleased" } else { "anxious" });
                sold = true;
                break;
            }
            if let (false, Some((b, value))) = (sold, stuck) {
                let d = &mut self.civic.exchange.today;
                d.stuck += 1;
                d.stuck_value += value;
                if chance(0.15) {
                    let bn = self.listing_name(b);
                    if let Some(a) = self.agents.get_mut(&t) {
                        a.remember(format!("I tried to sell my {bn} shares, but the exchange had no money to buy them. I've left them up for sale in case another investor wants them."));
                    }
                    self.feel(t, "frustrated");
                }
            }
            if sold || invest < MIN_PURSE {
                continue;
            }
            // Buy: cheap against fair value (careful investors) or rising fast (bold ones).
            let budget = invest * if bold { 0.25 + 0.15 * open } else { (0.05 + 0.15 * open) * (1.0 - 0.5 * neuro) };
            let (keen, cap) = if bold { (0.04, 800) } else { (0.1, 150) };
            // When the whole market has slid, bold traders go shopping with more.
            let budget = if bold && market_week < -0.04 { budget * 1.5 } else { budget };
            let mut best: Option<(u64, f64, bool)> = None;
            for b in &ids {
                let l = &self.civic.exchange.listings[b];
                if l.price > budget {
                    continue;
                }
                let value = (l.fair / l.price - 1.0) * (0.5 + consc);
                let month = l.history.len().saturating_sub(30);
                let trend = l.history.get(month).map(|p| l.price / p - 1.0).unwrap_or(0.0) * (0.3 + open);
                // Bold traders buy the dip: a sharp fall in a sound company (not
                // far above what it earns) is a bargain, not a warning.
                let week = l.history.len().saturating_sub(7);
                let fall = -l.history.get(week).map(|p| l.price / p - 1.0).unwrap_or(0.0);
                let dip = bold && fall > 0.06 && l.price < l.fair * 0.95 && l.price >= 10.0;
                let s = if dip { value + fall * 3.0 + trend.max(0.0) } else { value + trend } + rf(-0.1, 0.1) as f64;
                if s > keen && best.map(|x| s > x.1).unwrap_or(true) {
                    best = Some((*b, s, dip));
                }
            }
            let Some((b, _, dip)) = best else { continue };
            let l = self.civic.exchange.listings[&b].clone();
            let wanted = ((budget / l.price).floor() as u64).min(cap);
            let offered: u64 = self.civic.exchange.asks.iter().filter(|a| a.bid == b && a.seller != t).map(|a| a.qty).sum();
            // Holders waiting to sell come first: they've been in line longest.
            if offered > 0 && wanted > 0 {
                self.buy_from_holders(t, b, wanted, l.price, place, dip);
                continue;
            }
            if l.ipo_left + l.pool == 0 {
                // Nothing for sale: the buyer bids the price up instead.
                if wanted > 0 && l.price < l.fair * 1.2 {
                    let lm = self.civic.exchange.listings.get_mut(&b).unwrap();
                    lm.volume_today += wanted.min(20) as i64;
                }
                continue;
            }
            let qty = wanted.min(l.ipo_left + l.pool);
            if qty == 0 {
                continue;
            }
            let value = qty as f64 * l.price;
            self.pay_from(t, value);
            self.change_holding(t, b, qty as i64, value);
            let from_ipo = qty.min(l.ipo_left);
            let lm = self.civic.exchange.listings.get_mut(&b).unwrap();
            lm.ipo_left -= from_ipo;
            lm.pool -= qty - from_ipo;
            lm.volume_today += qty as i64;
            let raised = from_ipo as f64 * l.price;
            lm.raised += raised;
            self.civic.exchange.cash += (qty - from_ipo) as f64 * l.price;
            if let Some(i) = self.venture_index(b) {
                self.venture_share_sale(i, raised);
            } else {
                if let Some(bz) = self.businesses.get_mut(&b) {
                    bz.funds += raised;
                }
                self.biz_book(b, "share sale", raised);
            }
            if value >= 500.0 {
                let (tn, bn) = (self.name(t), self.listing_name(b));
                let text = if dip {
                    format!("{tn}, one of Eden's bold traders, bought the dip: {qty} shares of {bn} at ${:.2} (${value:.0}) while others were selling.", l.price)
                } else if bold {
                    format!("{tn}, one of Eden's bold traders, bought {qty} shares of {bn} at ${:.2} (${value:.0}).", l.price)
                } else {
                    format!("{tn} bought {qty} shares of {bn} at ${:.2} (${value:.0}).", l.price)
                };
                self.log("stock_trade", t, None, place, text, json!({"business_id": b, "qty": qty, "price": l.price, "bold": bold, "dip": dip}));
            }
            self.feel(t, "hopeful");
        }
        // Close of trading: prices drift toward fair value, pushed by demand and noise.
        let mut moves: Vec<(String, f64)> = Vec::new();
        for b in &ids {
            let bn = self.listing_name(*b);
            let l = self.civic.exchange.listings.get_mut(b).unwrap();
            let open = *l.history.last().unwrap_or(&l.price);
            let pull = 0.03 * (l.fair / l.price).ln();
            let flow = (0.0015 * l.volume_today as f64).clamp(-0.05, 0.05);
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
        // The day's selling, in one line.
        let d = std::mem::take(&mut self.civic.exchange.today);
        if d.sellers > 0 || d.stuck >= 2 {
            let mut why = Vec::new();
            for (n, w) in [(d.bills, "to pay bills"), (d.profit, "taking profits"), (d.panic, "in a panic")] {
                if n > 0 {
                    why.push(format!("{n} {w}"));
                }
            }
            let mut text = if d.sellers > 0 {
                format!("Selling on the exchange today: {} {} sold {} shares for ${:.0} ({}), {} ${:.0} in all.", d.sellers, if d.sellers == 1 { "holder" } else { "holders" }, d.shares, d.value, why.join(", "), if d.gain >= 0.0 { "gaining" } else { "losing" }, d.gain.abs())
            } else {
                "Nobody managed to sell shares on the exchange today.".to_string()
            };
            if d.stuck > 0 {
                text.push_str(&format!(" {} more couldn't sell to the exchange (${:.0} worth) and left their shares up for other investors; {} sell orders are waiting.", d.stuck, d.stuck_value, self.civic.exchange.asks.len()));
            }
            self.log("stock_sales", GOD_ID, None, place, text, json!({"sellers": d.sellers, "shares": d.shares, "value": d.value, "gain": d.gain, "stuck": d.stuck}));
        }
        let days = &mut self.civic.exchange.sales_days;
        days.push(d);
        if days.len() > 30 {
            days.remove(0);
        }
    }

    /// Eden's bold traders: open, calm, well-off adults who play the market daily.
    pub(super) fn is_bold_trader(&self, id: AgentId) -> bool {
        let Some(a) = self.agents.get(&id) else { return false };
        a.traits.openness > 0.65 && a.traits.neuroticism < 0.45 && a.age_years < 75.0 && self.wealth_of(id) >= BOLD_WEALTH
    }

    /// A trader buys up to `wanted` shares straight from holders with standing
    /// sell orders, oldest first, at today's price.
    fn buy_from_holders(&mut self, buyer: AgentId, b: u64, wanted: u64, price: f64, place: Option<u32>, dip: bool) {
        let cname = self.listing_name(b);
        let mut left = wanted;
        let mut bought = 0u64;
        let mut sellers: Vec<String> = Vec::new();
        let mut i = 0;
        while left > 0 && i < self.civic.exchange.asks.len() {
            let a = self.civic.exchange.asks[i].clone();
            if a.bid != b || a.seller == buyer {
                i += 1;
                continue;
            }
            let q = a.qty.min(left).min(self.held(a.seller, b));
            if q == 0 {
                self.civic.exchange.asks.remove(i);
                continue;
            }
            let value = q as f64 * price;
            if self.wealth_of(buyer) < value {
                break;
            }
            let held = self.held(a.seller, b);
            let paid = self.civic.exchange.cost.get(&a.seller).and_then(|c| c.get(&b)).copied().unwrap_or(0.0);
            let avg = paid / held.max(1) as f64;
            self.pay_from(buyer, value);
            self.change_holding(buyer, b, q as i64, value);
            self.change_holding(a.seller, b, -(q as i64), -avg * q as f64);
            self.agents.get_mut(&a.seller).unwrap().earn("sold shares", value);
            let bn = self.name(buyer);
            let gain = value - avg * q as f64;
            self.note_share_sale(a.seller, b, q, price, gain, &a.why, &bn);
            self.feel(a.seller, if gain >= 0.0 { "pleased" } else { "anxious" });
            let sn = self.name(a.seller);
            if let Some(s) = self.agents.get_mut(&a.seller) {
                s.remember(format!("{bn} bought {q} of my {cname} shares at ${price:.2} — I finally got my money out."));
            }
            sellers.push(sn);
            bought += q;
            left -= q;
            if q == a.qty {
                self.civic.exchange.asks.remove(i);
            } else {
                self.civic.exchange.asks[i].qty -= q;
                i += 1;
            }
        }
        if bought == 0 {
            return;
        }
        self.feel(buyer, "hopeful");
        let value = bought as f64 * price;
        if value >= 200.0 {
            let (bn, cn) = (self.name(buyer), cname);
            sellers.dedup();
            let from = if sellers.len() == 1 { sellers[0].clone() } else { format!("{} and {} other{}", sellers[0], sellers.len() - 1, if sellers.len() == 2 { "" } else { "s" }) };
            let text = if dip {
                format!("{bn}, one of Eden's bold traders, bought the dip: {bought} shares of {cn} at ${price:.2} (${value:.0}) straight from {from}, who wanted out.")
            } else {
                format!("{bn} bought {bought} shares of {cn} at ${price:.2} (${value:.0}) straight from {from}, who had been waiting for a buyer.")
            };
            self.log("stock_trade", buyer, None, place, text, json!({"business_id": b, "qty": bought, "price": price, "from_holders": true, "dip": dip}));
        }
    }

    fn note_share_sale(&mut self, t: AgentId, b: u64, qty: u64, price: f64, gain: f64, why: &str, buyer: &str) {
        let (seller, company) = (self.name(t), self.listing_name(b));
        let year = self.year;
        let ex = &mut self.civic.exchange;
        let value = qty as f64 * price;
        let d = &mut ex.today;
        d.sellers += 1;
        d.shares += qty;
        d.value += value;
        d.gain += gain;
        match why {
            "panic" => d.panic += 1,
            "bills" => d.bills += 1,
            _ => d.profit += 1,
        }
        ex.sales.push(Sale { year, seller, company, qty, price, value, gain, why: why.to_string(), buyer: buyer.to_string() });
        if ex.sales.len() > 120 {
            ex.sales.remove(0);
        }
    }

    /// Value of someone's shares at today's prices.
    pub fn portfolio_value(&self, id: AgentId) -> f64 {
        self.civic.exchange.holdings.get(&id).map(|h| h.iter().map(|(b, n)| self.civic.exchange.listings.get(b).map(|l| l.price * *n as f64).unwrap_or(0.0)).sum()).unwrap_or(0.0)
    }

    pub(super) fn stock_lines(&self, me: AgentId) -> String {
        let Some(h) = self.civic.exchange.holdings.get(&me).filter(|h| !h.is_empty()) else { return String::new() };
        let parts: Vec<String> = h.iter().filter_map(|(b, n)| Some(format!("{n} shares of {} (${:.2} each)", self.listing_name(*b), self.civic.exchange.listings.get(b)?.price))).collect();
        format!("You own {} — worth ${:.0} today.\n", parts.join(", "), self.portfolio_value(me))
    }

    pub fn stocks_of(&self, id: AgentId) -> serde_json::Value {
        let h = self.civic.exchange.holdings.get(&id).cloned().unwrap_or_default();
        json!(h.iter().filter_map(|(b, n)| {
            let l = self.civic.exchange.listings.get(b)?;
            let paid = self.civic.exchange.cost.get(&id).and_then(|c| c.get(b)).copied().unwrap_or(0.0);
            Some(json!({"company": self.listing_name(*b), "venture": *b >= VENTURE_KEY, "shares": n, "price": l.price, "value": l.price * *n as f64, "paid": paid}))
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
               "stock_market_cap": self.civic.exchange.listings.values().map(|l| l.price * l.count() as f64).sum::<f64>()})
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
                    "company": self.listing_name(*b), "venture": *b >= VENTURE_KEY, "shares": l.count(), "price": l.price, "fair_value": l.fair, "ipo_price": l.ipo_price, "listed": l.ipo_year,
                    "market_cap": l.price * l.count() as f64, "change_1d": ch(1), "change_30d": ch(30), "raised_for_company": l.raised,
                    "unsold_ipo_shares": l.ipo_left, "history": l.history.iter().rev().take(30).rev().collect::<Vec<_>>(), "exchange_pool": l.pool, "top_holders": top.into_iter().take(5).collect::<Vec<_>>(),
                })
            })
            .collect();
        let mut investors: Vec<(String, f64)> = ex.holdings.keys().map(|a| (self.name(*a), self.portfolio_value(*a))).filter(|x| x.1 > 0.0).collect();
        investors.sort_by(|x, y| y.1.total_cmp(&x.1));
        let sd = &ex.sales_days;
        let sum = |f: fn(&SalesDay) -> f64| sd.iter().map(f).sum::<f64>();
        let sales_30d = json!({
            "days": sd.len(), "sellers": sum(|d| d.sellers as f64), "shares": sum(|d| d.shares as f64), "value": sum(|d| d.value), "gain": sum(|d| d.gain),
            "bills": sum(|d| d.bills as f64), "profit": sum(|d| d.profit as f64), "panic": sum(|d| d.panic as f64), "stuck": sum(|d| d.stuck as f64), "stuck_value": sum(|d| d.stuck_value),
            "daily_value": sd.iter().map(|d| d.value).collect::<Vec<_>>(),
        });
        json!({
            "sales_30d": sales_30d, "recent_sales": ex.sales.iter().rev().take(25).collect::<Vec<_>>(),
            "waiting_sales": ex.asks.iter().map(|a| json!({"seller": self.name(a.seller), "company": self.listing_name(a.bid), "qty": a.qty, "why": a.why, "since": a.since, "value": a.qty as f64 * ex.listings.get(&a.bid).map(|l| l.price).unwrap_or(0.0)})).collect::<Vec<_>>(),
            "index": ex.index_history.last(), "index_history": ex.index_history.iter().rev().take(60).rev().collect::<Vec<_>>(), "open": self.exchange_place().is_some(), "index_30d_ago": ex.index_history.len().checked_sub(31).map(|i| ex.index_history[i]),
            "listings": listings, "top_investors": investors.into_iter().take(10).collect::<Vec<_>>(), "exchange_cash": ex.cash, "economy": self.gdp_json(), "competition": self.markets_json(),
        })
    }
}
