//! Buying, selling and renting what people own.
//!
//! Companies: a founder who wants out can sell their company, or just their
//! stake in it, to anyone who wants it and can pay (cash, or a bank loan).
//! Shops and restaurants: an owner can sell, or rent the place to a tenant who
//! runs it and keeps the till's cut, paying the owner a daily rent.
//!
//! Every decision is the person's own: the seller from their age, mood,
//! money and appetite for business; each would-be buyer or tenant from their
//! own ambition, talent and means. A deal happens only when both sides want
//! it. Each asset rests a while after changing hands, so things don't churn.

use super::*;
use serde_json::json;

/// An asset can change hands again only after this long.
const COOLDOWN: f64 = 1.0;
/// Listings with no taker are withdrawn after this long.
const LISTING_LIFE: f64 = 120.0 / 365.0;
/// Days of missed rent before eviction.
const EVICT_AFTER: u32 = 30;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lease {
    pub tenant: AgentId,
    pub rent: f64,
    pub from: f64,
    pub until: f64,
    #[serde(default)]
    pub paid: f64,
    #[serde(default)]
    pub takings: f64,
    #[serde(default)]
    pub missed: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompanyListing {
    pub seller: AgentId,
    pub price: f64,
    pub since: f64,
    pub why: String,
}

impl World {
    // ---------- who runs what ----------

    /// Who runs the shop day to day: the tenant if it's rented, else the owner.
    pub fn operator_of(&self, place: u32) -> Option<AgentId> {
        self.civic.leases.get(&place).map(|l| l.tenant).or_else(|| self.owner_of(place))
    }

    pub fn tenancy_of(&self, id: AgentId) -> Option<u32> {
        self.civic.leases.iter().find(|(_, l)| l.tenant == id).map(|(p, _)| *p)
    }

    /// A job at a town workplace (never someone else's company premises).
    pub(super) fn town_job(&self, a: &Agent) -> u32 {
        let lab = self.place_of(PlaceKind::ResearchLab);
        let smart = a.tier.smarts() + a.capability.bonus();
        if !self.lab_full() && chance((smart as f64 - 0.3) * 1.2) {
            return lab;
        }
        let company_sites: Vec<u32> = self.businesses.values().map(|b| b.place).collect();
        let town: Vec<u32> = self
            .places
            .iter()
            .filter(|p| matches!(p.kind, PlaceKind::Office | PlaceKind::Workshop | PlaceKind::Supermarket | PlaceKind::Cafe | PlaceKind::Hospital))
            .filter(|p| !company_sites.contains(&p.id) && !p.name.contains("School") && !self.is_venture_place(p.id))
            .map(|p| p.id)
            .collect();
        if town.is_empty() { lab } else { pick(&town) }
    }

    fn can_pay(&mut self, id: AgentId, amount: f64) -> bool {
        let cash = self.agents.get(&id).map(|a| a.money).unwrap_or(0.0);
        if cash >= amount + 10.0 {
            self.agents.get_mut(&id).unwrap().money -= amount;
            true
        } else if self.savings_of(id) >= amount {
            *self.bank.deposits.get_mut(&id).unwrap() -= amount;
            true
        } else {
            false
        }
    }

    /// Why this person might want out of what they own, if anything.
    fn wants_out(&self, id: AgentId) -> Option<&'static str> {
        let a = self.agents.get(&id)?;
        if !a.alive() {
            return None;
        }
        let r = rand::random::<f64>();
        if a.age_years >= 60.0 && r < 0.012 {
            Some("wants to slow down at their age")
        } else if self.in_crisis(id) && r < 0.01 {
            Some("is having a mid-life crisis and wants a fresh start")
        } else if a.money < 50.0 && self.debt_of(id) > 0.0 && r < 0.02 {
            Some("needs the money")
        } else if a.mood < 0.3 && r < 0.008 {
            Some("is unhappy and wants out")
        } else if self.entrepreneur_score(a) < 0.35 && r < 0.003 {
            Some("never really enjoyed running a business")
        } else {
            None
        }
    }

    pub(super) fn pick_weighted_pub(cands: &[(AgentId, f64)]) -> Option<AgentId> {
        Self::pick_weighted(cands)
    }

    /// Picks one of the willing, with the keenest more likely (not just the richest).
    fn pick_weighted(cands: &[(AgentId, f64)]) -> Option<AgentId> {
        let total: f64 = cands.iter().map(|c| c.1.max(0.01)).sum();
        if cands.is_empty() {
            return None;
        }
        let mut r = rand::random::<f64>() * total;
        for (id, w) in cands {
            r -= w.max(0.01);
            if r <= 0.0 {
                return Some(*id);
            }
        }
        cands.last().map(|c| c.0)
    }

    // ---------- companies ----------

    /// What a company earns a year (product profit and contracts; for the others, recent funds).
    pub fn company_profit(&self, bid: u64) -> f64 {
        let now = self.year;
        let mut total = 0.0;
        let mut any = false;
        for p in self.products.values().filter(|p| p.business == Some(bid)) {
            let Some(since) = p.launched_year else { continue };
            any = true;
            let profit = p.revenue - p.unit_cost * p.units_sold as f64 + p.contract_income;
            total += profit.max(0.0) / (now - since).max(0.25);
        }
        if !any {
            if let Some(b) = self.businesses.get(&bid) {
                total = b.funds.max(0.0) / (now - b.founded_year).max(0.5);
            }
        }
        total
    }

    pub fn company_value(&self, bid: u64) -> f64 {
        let Some(b) = self.businesses.get(&bid) else { return 0.0 };
        (500.0 + b.funds.max(0.0) + 2.0 * self.company_profit(bid)).round()
    }

    fn list_company(&mut self, bid: u64, seller: AgentId, why: &str) {
        let Some(b) = self.businesses.get(&bid) else { return };
        let n = b.founders.len().max(1) as f64;
        // A listed company's seller hands over their shares too, so the
        // price is at least what those shares fetch on the exchange.
        let shares = self.civic.exchange.listings.get(&bid).map(|l| self.held(seller, bid) as f64 * l.price).unwrap_or(0.0);
        let price = (self.company_value(bid) / n).max(shares).round();
        let (name, place) = (b.name.clone(), b.place);
        let what = if n > 1.0 { format!("their share of {name}") } else { name.clone() };
        let sn = self.name(seller);
        self.civic.company_sales.insert(bid, CompanyListing { seller, price, since: self.year, why: why.into() });
        self.log("business_for_sale", seller, None, Some(place), format!("{sn} {why}, so they put {what} up for sale at ${price:.0}."), json!({"business_id": bid, "price": price}));
    }

    /// God (or the server) puts a company up for sale on its founder's behalf.
    pub fn list_company_for_sale(&mut self, bid: u64) -> Result<String, String> {
        let b = self.businesses.get(&bid).filter(|b| !b.closed).ok_or("no such open company")?;
        let seller = *b.founders.first().ok_or("it has no owner")?;
        self.list_company(bid, seller, "was nudged by God to sell");
        self.company_buyer_search(bid);
        Ok(if self.civic.company_sales.contains_key(&bid) { "listed; waiting for a buyer".into() } else { "sold".into() })
    }

    fn company_buyer_search(&mut self, bid: u64) {
        let Some(l) = self.civic.company_sales.get(&bid).cloned() else { return };
        let Some(b) = self.businesses.get(&bid).cloned() else { return };
        let cands: Vec<(AgentId, f64, bool)> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.business.is_none() && a.project.is_none() && a.id != l.seller && !b.founders.contains(&a.id) && !self.is_teacher(a.id))
            .filter(|a| !self.is_official(a.id) && self.tenancy_of(a.id).is_none() && self.owned_by(a.id).is_empty())
            .filter_map(|a| {
                let keen = self.entrepreneur_score(a) + 0.1 * a.karma as f64;
                let cash = a.money + self.savings_of(a.id);
                if cash >= l.price * 1.05 && keen > 0.4 {
                    Some((a.id, keen, false))
                } else if cash >= l.price * 0.4 && keen > 0.55 && self.debt_of(a.id) == 0.0 {
                    Some((a.id, keen * 0.5, true))
                } else {
                    None
                }
            })
            // Each decides for themselves today.
            .filter(|(_, keen, _)| chance(0.03 * keen))
            .collect();
        let Some(buyer) = Self::pick_weighted(&cands.iter().map(|c| (c.0, c.1)).collect::<Vec<_>>()) else { return };
        let borrow = cands.iter().find(|c| c.0 == buyer).map(|c| c.2).unwrap_or(false);
        if borrow {
            let need = (l.price * 1.05 - self.agents[&buyer].money).ceil().max(0.0);
            if !self.apply_for_loan(buyer, need, &format!("buying into {}", b.name)) {
                return;
            }
        }
        if !self.can_pay(buyer, l.price) {
            return;
        }
        self.transfer_company(bid, l.seller, buyer, l.price);
    }

    fn transfer_company(&mut self, bid: u64, seller: AgentId, buyer: AgentId, price: f64) {
        self.civic.company_sales.remove(&bid);
        let Some(b) = self.businesses.get_mut(&bid) else { return };
        for f in b.founders.iter_mut() {
            if *f == seller {
                *f = buyer;
            }
        }
        let (name, place, whole) = (b.name.clone(), b.place, b.founders.len() == 1);
        let b = b.clone();
        let _ = self.db.send(DbMsg::Business(b));
        let (sn, bn) = (self.name(seller), self.name(buyer));
        // The seller's shares in the company go with it: owning a listed
        // company means owning its shares, not just running it.
        let shares = self.held(seller, bid);
        if shares > 0 {
            self.change_holding(seller, bid, -(shares as i64), 0.0);
            self.change_holding(buyer, bid, shares as i64, price);
        }
        let job = self.agents.get(&seller).map(|a| self.town_job(a));
        if let Some(a) = self.agents.get_mut(&seller) {
            a.earn("sold a business", price);
            a.business = None;
            if let Some(j) = job {
                a.workplace = Some(j);
            }
            a.job_rank = 1;
            a.remember(format!("I sold {} to {bn} for ${price:.0}.", if whole { name.clone() } else { format!("my share of {name}") }));
        }
        if let Some(a) = self.agents.get_mut(&buyer) {
            a.business = Some(bid);
            a.workplace = Some(place);
            a.remember(format!("I bought {} from {sn} for ${price:.0}.", if whole { name.clone() } else { format!("{sn}'s share of {name}") }));
        }
        self.civic.biz_traded.insert(bid, self.year);
        self.feel(buyer, "proud");
        self.feel(seller, if self.agents.get(&seller).map(|a| a.age_years >= 60.0).unwrap_or(false) { "nostalgic" } else { "hopeful" });
        let what = if whole { name } else { format!("{sn}'s share of {name}") };
        let with = if shares > 0 { format!(", with {sn}'s {shares} shares in it") } else { String::new() };
        self.log("business_sold", buyer, Some(seller), Some(place), format!("{bn} bought {what} from {sn} for ${price:.0}{with}."), json!({"business_id": bid, "price": price, "shares": shares}));
    }

    // ---------- shops ----------

    /// Asking price: half the town's list price, half what it really earns.
    pub fn shop_price(&self, place: u32) -> Option<f64> {
        let kind = self.places.get(place as usize)?.kind;
        let base = civic::sale_price(kind)?;
        let earned = self.shop_owner_yearly(place);
        Some((0.5 * base + 0.5 * (2.0 * earned).max(base * 0.5)).round())
    }

    /// What running this shop brings in a year (from the till).
    fn shop_owner_yearly(&self, place: u32) -> f64 {
        if let Some(l) = self.civic.leases.get(&place) {
            return l.takings / (self.year - l.from).max(0.1);
        }
        let since = self.civic.owned_since.get(&place).copied().unwrap_or(self.year - 1.0);
        self.civic.owner_income.get(&place).copied().unwrap_or(0.0) / (self.year - since).max(0.25)
    }

    /// Hands a shop to its buyer: money, papers, job.
    pub(super) fn transfer_shop(&mut self, place: u32, buyer: AgentId, price: f64) {
        let Some(p) = self.places.get(place as usize).cloned() else { return };
        let current = self.owner_of(place);
        match current {
            Some(o) => {
                if let Some(a) = self.agents.get_mut(&o) {
                    a.earn("sold a shop", price);
                }
            }
            None => self.book("sale of town shops", price),
        }
        // A tenant who buys the place they rent ends their own lease.
        if self.civic.leases.get(&place).map(|l| l.tenant == buyer).unwrap_or(false) {
            self.civic.leases.remove(&place);
        }
        if let Some(o) = current {
            let job = self.agents.get(&o).filter(|a| a.alive() && a.workplace == Some(place)).map(|a| self.town_job(a));
            if let (Some(j), Some(a)) = (job, self.agents.get_mut(&o)) {
                a.workplace = Some(j);
                a.job_rank = a.job_rank.min(2);
            }
        }
        self.civic.owners.insert(place, buyer);
        self.civic.for_sale.remove(&place);
        self.civic.owned_since.insert(place, self.year);
        self.civic.owner_income.insert(place, 0.0);
        let bn = self.name(buyer);
        let from = current.map(|o| format!("from {}", self.name(o))).unwrap_or_else(|| "from the town".into());
        let is_mayor = self.civic.mayor == Some(buyer);
        let leased = self.civic.leases.contains_key(&place);
        // A teacher can own a shop as an investment but keeps teaching.
        let teacher = self.is_teacher(buyer);
        if let Some(a) = self.agents.get_mut(&buyer) {
            a.remember(format!("I bought {} {from} for ${price:.0}.", p.name));
            if a.business.is_none() && a.project.is_none() && !is_mayor && !leased && !teacher {
                a.workplace = Some(place);
                a.job_rank = career::TOP_RANK;
            }
        }
        self.feel(buyer, "proud");
        self.log("acquisition", buyer, current, Some(place), format!("{bn} bought {} {from} for ${price:.0}.", p.name), json!({"price": price, "tenant_stays": leased}));
        if !leased {
            self.hire_for(place, buyer);
        }
    }

    /// The owner rents the shop out to someone who wants to run it.
    fn try_lease(&mut self, place: u32, owner: AgentId, why: &str) -> bool {
        let Some(p) = self.places.get(place as usize).cloned() else { return false };
        // Rent leaves the tenant a fair share of the till; a place that earns
        // too little to split is sold instead.
        let daily_earn = self.shop_owner_yearly(place) / 365.0;
        if daily_earn < 8.0 {
            return false;
        }
        let rent = (self.rent_share() * daily_earn).round().max(3.0);
        let talent = match p.kind {
            PlaceKind::Pub => "music",
            PlaceKind::Cafe | PlaceKind::Restaurant => "cooking",
            _ => "selling",
        };
        let cands: Vec<(AgentId, f64)> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.id != owner && a.business.is_none() && a.project.is_none() && a.age_years < 62.0 && !self.is_teacher(a.id))
            .filter(|a| !self.is_official(a.id) && self.tenancy_of(a.id).is_none() && self.owned_by(a.id).is_empty())
            .filter(|a| a.money + self.savings_of(a.id) >= rent * 20.0)
            .map(|a| (a.id, 0.5 * self.entrepreneur_score(a) + 0.5 * a.talents.get(talent).copied().unwrap_or(0.1) as f64))
            .filter(|(_, keen)| *keen > 0.35 && chance(*keen))
            .collect();
        let Some(t) = Self::pick_weighted(&cands) else { return false };
        let days = rand::random_range(120..=365) as f64;
        let until = self.year + days / 365.0;
        self.civic.leases.insert(place, Lease { tenant: t, rent, from: self.year, until, paid: 0.0, takings: 0.0, missed: 0 });
        let (on, tn) = (self.name(owner), self.name(t));
        let job = self.agents.get(&owner).filter(|a| a.workplace == Some(place)).map(|a| self.town_job(a));
        if let (Some(j), Some(a)) = (job, self.agents.get_mut(&owner)) {
            a.workplace = Some(j);
            a.job_rank = a.job_rank.min(2);
        }
        if let Some(a) = self.agents.get_mut(&owner) {
            a.remember(format!("I rented {} to {tn} for ${rent:.0} a day.", p.name));
        }
        if let Some(a) = self.agents.get_mut(&t) {
            a.workplace = Some(place);
            a.job_rank = career::TOP_RANK;
            a.remember(format!("I'm renting {} from {on} for ${rent:.0} a day and running it myself.", p.name));
        }
        self.feel(t, "excited");
        self.log("lease_signed", owner, Some(t), Some(place), format!("{on} {why}, so they rented {} to {tn} for ${rent:.0} a day for {} months.", p.name, (days / 30.0).round()), json!({"rent": rent, "until": until}));
        self.hire_for(place, t);
        true
    }

    fn end_lease(&mut self, place: u32, kind: &str, text: String) {
        let Some(l) = self.civic.leases.remove(&place) else { return };
        let job = self.agents.get(&l.tenant).filter(|a| a.alive() && a.workplace == Some(place)).map(|a| self.town_job(a));
        if let (Some(j), Some(a)) = (job, self.agents.get_mut(&l.tenant)) {
            a.workplace = Some(j);
            a.job_rank = a.job_rank.min(2);
        }
        let owner = self.owner_of(place);
        // The owner takes the shop back and works it again if they're free.
        if let Some(o) = owner {
            let free = self.agents.get(&o).map(|a| a.alive() && a.business.is_none() && a.project.is_none() && a.age_years < 66.0).unwrap_or(false) && self.civic.mayor != Some(o) && !self.is_teacher(o);
            if free {
                if let Some(a) = self.agents.get_mut(&o) {
                    a.workplace = Some(place);
                    a.job_rank = career::TOP_RANK;
                }
            }
            self.civic.owned_since.insert(place, self.year);
            self.civic.owner_income.insert(place, 0.0);
        }
        self.log(kind, l.tenant, owner, Some(place), text, json!({"paid": l.paid, "takings": l.takings, "rent": l.rent}));
    }

    /// Once a day: rent, renewals, evictions; owners and founders deciding to sell or rent.
    pub(super) fn deals_day(&mut self) {
        // Rent.
        let leases: Vec<(u32, Lease)> = self.civic.leases.iter().map(|(p, l)| (*p, l.clone())).collect();
        for (place, l) in leases {
            let pn = self.place_name(place);
            let tn = self.name(l.tenant);
            let owner = self.owner_of(place);
            let on = owner.map(|o| self.name(o)).unwrap_or_else(|| "the town".into());
            if !self.agents.get(&l.tenant).map(|a| a.alive()).unwrap_or(false) {
                self.end_lease(place, "lease_ended", format!("{tn}'s lease on {pn} ended with their passing."));
                continue;
            }
            if self.year >= l.until {
                let profitable = l.takings / (self.year - l.from).max(0.1) > l.rent * 365.0;
                if l.missed == 0 && profitable && chance(0.6) {
                    let days = rand::random_range(120..=365) as f64;
                    if let Some(x) = self.civic.leases.get_mut(&place) {
                        x.until = self.year + days / 365.0;
                    }
                    self.log("lease_renewed", l.tenant, owner, Some(place), format!("{tn} renewed the lease on {pn} with {on} for another {} months.", (days / 30.0).round()), json!({"rent": l.rent}));
                } else {
                    let why = if profitable { "decided not to renew" } else { "found the rent wasn't worth it" };
                    self.end_lease(place, "lease_ended", format!("{tn}'s lease on {pn} is up — they {why}, and {on} has it back."));
                }
                continue;
            }
            let paid = self.can_pay(l.tenant, l.rent);
            if paid {
                match owner.and_then(|o| self.agents.get_mut(&o)) {
                    Some(a) => a.earn("rent", l.rent),
                    None => self.book("rent from town shops", l.rent),
                }
            }
            let Some(x) = self.civic.leases.get_mut(&place) else { continue };
            if paid {
                x.paid += l.rent;
                x.missed = 0;
            } else {
                x.missed += 1;
                let missed = x.missed;
                if missed == 7 {
                    self.log("rent_missed", l.tenant, owner, Some(place), format!("{tn} is a week behind on rent for {pn}."), json!({}));
                    self.feel(l.tenant, "anxious");
                }
                if missed >= EVICT_AFTER {
                    self.karma(l.tenant, -0.05);
                    if let Some(o) = owner {
                        self.grudge(o, l.tenant, 0.15, "unpaid rent");
                    }
                    self.end_lease(place, "evicted", format!("{on} evicted {tn} from {pn} after a month of unpaid rent."));
                    self.feel(l.tenant, "ashamed");
                }
            }
        }
        // Company listings look for buyers; stale ones are withdrawn.
        let listed: Vec<(u64, CompanyListing)> = self.civic.company_sales.iter().map(|(b, l)| (*b, l.clone())).collect();
        for (bid, l) in listed {
            let gone = !self.businesses.get(&bid).map(|b| !b.closed && b.founders.contains(&l.seller)).unwrap_or(false);
            if gone {
                self.civic.company_sales.remove(&bid);
            } else if self.year - l.since > LISTING_LIFE {
                self.civic.company_sales.remove(&bid);
                self.civic.biz_traded.insert(bid, self.year - COOLDOWN * 0.5);
                let (sn, name, place) = (self.name(l.seller), self.businesses[&bid].name.clone(), self.businesses[&bid].place);
                self.log("business_unsold", l.seller, None, Some(place), format!("Nobody bought {name}, so {sn} is keeping it for now."), json!({"business_id": bid}));
            } else {
                self.company_buyer_search(bid);
            }
        }
        // Founders deciding to sell.
        let stakes: Vec<(u64, AgentId)> = self
            .businesses
            .values()
            .filter(|b| !b.closed && !self.civic.company_sales.contains_key(&b.id))
            .filter(|b| self.civic.biz_traded.get(&b.id).map(|t| self.year - t >= COOLDOWN).unwrap_or(true) && self.year - b.founded_year >= 0.5)
            .flat_map(|b| b.founders.iter().map(move |f| (b.id, *f)))
            .collect();
        for (bid, f) in stakes {
            let restless = || {
                let a = self.agents.get(&f)?;
                let age = self.year - self.businesses.get(&bid)?.founded_year;
                (a.alive() && a.traits.openness > 0.6 && age > 2.0 && chance(0.0015)).then_some("wants to try something new")
            };
            if let Some(why) = self.wants_out(f).or_else(restless) {
                self.list_company(bid, f, why);
            }
        }
        // Shop owners deciding to sell or rent.
        let owned: Vec<(u32, AgentId)> = self.civic.owners.iter().map(|(p, o)| (*p, *o)).collect();
        for (place, o) in owned {
            if self.civic.for_sale.contains(&place) || self.civic.leases.contains_key(&place) {
                continue;
            }
            if self.civic.owned_since.get(&place).map(|t| self.year - t < COOLDOWN).unwrap_or(false) {
                continue;
            }
            let busy_elsewhere = self.agents.get(&o).map(|a| a.business.is_some() || a.workplace != Some(place)).unwrap_or(false) || self.civic.mayor == Some(o);
            let why = self.wants_out(o).or_else(|| (busy_elsewhere && chance(0.002)).then_some("is too busy to run it"));
            let Some(why) = why else { continue };
            let a = &self.agents[&o];
            // Keep it and let it earn (rent), or let it go (sell)?
            let p_rent = if why == "needs the money" {
                0.1
            } else if a.age_years >= 60.0 || busy_elsewhere {
                0.65
            } else {
                0.25 + 0.3 * a.traits.conscientiousness as f64
            };
            if chance(p_rent) && self.try_lease(place, o, why) {
                continue;
            }
            let on = self.name(o);
            let pn = self.place_name(place);
            let price = self.shop_price(place).unwrap_or(0.0);
            self.civic.for_sale.insert(place);
            self.log("for_sale", o, None, Some(place), format!("{on} {why}, so they put {pn} up for sale at ${price:.0}."), json!({"price": price}));
        }
    }

    // ---------- what people know ----------

    pub(super) fn market_lines(&self, me: AgentId) -> String {
        let mut s = String::new();
        for (p, l) in &self.civic.leases {
            let pn = self.place_name(*p);
            if l.tenant == me {
                let on = self.owner_of(*p).map(|o| self.name(o)).unwrap_or_else(|| "the town".into());
                s += &format!("You rent {pn} from {on} for ${:.0} a day and run it yourself{}.\n", l.rent, if l.missed > 0 { format!(" (you're {} days behind on rent)", l.missed) } else { String::new() });
            } else if self.owner_of(*p) == Some(me) {
                s += &format!("You own {pn} and rent it to {} for ${:.0} a day.\n", self.name(l.tenant), l.rent);
            }
        }
        for (b, l) in &self.civic.company_sales {
            if l.seller == me {
                s += &format!("You're trying to sell your stake in {} for ${:.0}.\n", self.businesses.get(b).map(|x| x.name.as_str()).unwrap_or("your company"), l.price);
            }
        }
        for p in self.owned_by(me) {
            if self.civic.for_sale.contains(&p) {
                s += &format!("You've put {} up for sale.\n", self.place_name(p));
            }
        }
        s
    }

    pub fn deals_of(&self, id: AgentId) -> serde_json::Value {
        json!({
            "rents": self.civic.leases.iter().filter(|(_, l)| l.tenant == id).map(|(p, l)| json!({"place": self.place_name(*p), "from": self.owner_of(*p).map(|o| self.name(o)), "rent": l.rent, "until": l.until, "missed": l.missed})).collect::<Vec<_>>(),
            "rents_out": self.civic.leases.iter().filter(|(p, _)| self.owner_of(**p) == Some(id)).map(|(p, l)| json!({"place": self.place_name(*p), "to": self.name(l.tenant), "rent": l.rent, "until": l.until})).collect::<Vec<_>>(),
            "selling": self.civic.company_sales.iter().filter(|(_, l)| l.seller == id).map(|(b, l)| json!({"company": self.businesses.get(b).map(|x| x.name.clone()), "price": l.price})).collect::<Vec<_>>(),
        })
    }
}
