//! Employee share plans (ESOP) and share buybacks for ventures.
//!
//! ESOP: every privately-owned venture sets aside 15% of its shares for its
//! staff. After a year's service, an employee vests shares every month (more
//! the more senior they are, half as much again at tech companies). Vested
//! shares earn their part of the venture's income every day, are cashed out
//! in part once a year (the owner buys them back), and are bought back in
//! full when the employee leaves (or from their heirs when they die). In a
//! takeover they are paid out at the deal price.
//!
//! Buybacks: once a month, the owner of a listed venture whose shares trade
//! below fair value spends some of their wealth buying shares back from the
//! market and retiring them, so fewer shares are public and the rest earn
//! more. Unsold IPO shares nobody wanted after a year are withdrawn.
//! All rule-based.

use super::stock::{VENTURE_KEY, VENTURE_SHARES};
use super::ventures::{Stage, VentureKind};
use super::*;
use serde_json::{Value, json};

/// Shares (of 10,000) set aside for staff.
pub const ESOP_POOL: f64 = 1500.0;
/// Years of service before shares vest.
const CLIFF: f64 = 1.0;
/// Shares vested a year, by job rank.
const VEST: [f64; 5] = [12.0, 20.0, 35.0, 60.0, 100.0];
/// Tech companies give half as much again.
const TECH_BOOST: f64 = 1.5;
/// Share of their stake an employee cashes out each year (listed / private).
const CASHOUT_LISTED: f64 = 0.25;
const CASHOUT_PRIVATE: f64 = 0.10;
/// Buybacks: owner needs this much, spends up to this share of it a month.
const BUYBACK_MIN_WEALTH: f64 = 100_000.0;
const BUYBACK_SPEND: f64 = 0.05;
const BUYBACK_CAP: f64 = 40_000.0;
/// Premium paid to shareholders who sell back.
const BUYBACK_PREMIUM: f64 = 1.05;
/// Buybacks stop once only this share of a venture is public.
const MIN_FLOAT: f64 = 0.10;
/// Unsold IPO shares kept on offer when the rest are withdrawn.
const IPO_KEEP: u64 = 500;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EsopGrant {
    /// Vested shares (of the venture's 10,000).
    #[serde(default)]
    pub units: f64,
    /// When they first vested.
    #[serde(default)]
    pub since: f64,
    /// Profit share paid so far.
    #[serde(default)]
    pub earned: f64,
    /// Cashed out (shares bought back) so far.
    #[serde(default)]
    pub cashed: f64,
}

impl World {
    fn esop_eligible(v: &super::ventures::Venture) -> bool {
        v.stage == Stage::Open && v.merged_into.is_none() && v.town_share < 1.0 && v.owner != GOD_ID
    }

    pub(super) fn esop_units(v: &super::ventures::Venture) -> f64 {
        v.esop.values().map(|g| g.units).sum()
    }

    /// What one share of a venture is worth: the market price if listed,
    /// otherwise four years' earnings over 10,000 shares.
    pub(super) fn venture_share_value(&self, i: usize) -> f64 {
        let v = &self.civic.ventures.list[i];
        if let Some(l) = self.civic.exchange.listings.get(&(VENTURE_KEY + v.id)) {
            return l.price;
        }
        v.income_30.iter().sum::<f64>() * 365.0 / v.income_30.len().max(1) as f64 * 4.0 / VENTURE_SHARES as f64
    }

    /// The staff's part of today's owner income (called from pay_owner).
    /// Returns what was paid out.
    pub(super) fn esop_profit_share(&mut self, i: usize, amount: f64) -> f64 {
        if amount <= 0.0 || self.civic.ventures.list[i].esop.is_empty() {
            return 0.0;
        }
        let grants: Vec<(AgentId, f64)> = self.civic.ventures.list[i].esop.iter().map(|(a, g)| (*a, g.units)).collect();
        let mut given = 0.0;
        for (a, u) in grants {
            let part = amount * u / VENTURE_SHARES as f64;
            if let Some(x) = self.agents.get_mut(&a).filter(|x| x.alive()) {
                x.earn("ESOP", part);
                given += part;
                if let Some(g) = self.civic.ventures.list[i].esop.get_mut(&a) {
                    g.earned += part;
                }
            }
        }
        self.civic.ventures.list[i].esop_paid += given;
        given
    }

    /// Buys back `units` of someone's ESOP shares at `price` each, paid by
    /// the owner. Pays heirs if the holder died. Returns what was paid.
    fn esop_buy_back(&mut self, i: usize, who: AgentId, units: f64, price: f64) -> f64 {
        let v = self.civic.ventures.list[i].clone();
        let value = (units * price).max(0.0);
        let mut paid = self.pay_from(v.owner, value * (1.0 - if v.partner.is_some() { v.partner_share } else { 0.0 }));
        if let Some(p) = v.partner {
            paid += self.pay_from(p, value - paid);
        }
        if paid < value {
            paid += self.pay_from(v.owner, value - paid);
        }
        let units = if value > 0.0 { units * paid / value } else { units };
        let alive = self.agents.get(&who).map(|a| a.alive()).unwrap_or(false);
        if alive {
            if let Some(a) = self.agents.get_mut(&who) {
                a.earn("ESOP buyback", paid);
            }
        } else {
            let hs = self.heirs_of(who);
            if !self.pay_heirs(&hs, paid, "ESOP buyback") {
                // Nobody to inherit: the money stays with the owner.
                if let Some(a) = self.agents.get_mut(&v.owner) {
                    a.money += paid;
                }
            }
        }
        let vm = &mut self.civic.ventures.list[i];
        vm.esop_bought += paid;
        if let Some(g) = vm.esop.get_mut(&who) {
            g.units -= units;
            g.cashed += paid;
            if g.units < 0.01 {
                vm.esop.remove(&who);
            }
        }
        paid
    }

    /// Pays out every ESOP holder at `per_share` (a takeover). Returns the total.
    pub(super) fn esop_payout_all(&mut self, i: usize, per_share: f64, why: &str) -> f64 {
        let grants: Vec<(AgentId, f64)> = self.civic.ventures.list[i].esop.iter().map(|(a, g)| (*a, g.units)).collect();
        let mut total = 0.0;
        for (a, u) in grants {
            let pay = u * per_share;
            total += pay;
            if self.agents.get(&a).map(|x| x.alive()).unwrap_or(false) {
                if let Some(x) = self.agents.get_mut(&a) {
                    x.earn("ESOP buyback", pay);
                    x.remember(format!("My {u:.0} employee shares were paid out at ${per_share:.2} each (${pay:.0}) — {why}."));
                }
            } else {
                let hs = self.heirs_of(a);
                self.pay_heirs(&hs, pay, "ESOP buyback");
            }
        }
        let vm = &mut self.civic.ventures.list[i];
        vm.esop_bought += total;
        vm.esop.clear();
        total
    }

    /// Once a month: vest shares, buy back leavers', yearly cash-outs and
    /// market buybacks.
    pub(super) fn esop_day(&mut self) {
        let month = (self.year * 12.0).floor() as i64;
        if self.civic.ventures.last_esop_month == month {
            return;
        }
        self.civic.ventures.last_esop_month = month;
        let now = self.year;
        for i in 0..self.civic.ventures.list.len() {
            let v = self.civic.ventures.list[i].clone();
            if !Self::esop_eligible(&v) {
                // Shares in a venture that closed are worth nothing.
                if v.stage != Stage::Open && !v.esop.is_empty() && v.merged_into.is_none() {
                    self.civic.ventures.list[i].esop.clear();
                }
                continue;
            }
            let price = self.venture_share_value(i);
            let listed = self.civic.exchange.listings.contains_key(&(VENTURE_KEY + v.id));
            // ---- Leavers (and the dead) are bought out. ----
            let leavers: Vec<(AgentId, f64)> = v.esop.iter().filter(|(a, _)| !v.staff.contains(a) || !self.agents.get(a).map(|x| x.alive()).unwrap_or(false)).map(|(a, g)| (*a, g.units)).collect();
            for (a, u) in leavers {
                let paid = self.esop_buy_back(i, a, u, price);
                let dead = !self.agents.get(&a).map(|x| x.alive()).unwrap_or(false);
                let an = self.name(a);
                let on = self.name(v.owner);
                let text = if dead {
                    format!("{on} bought back the late {an}'s {u:.0} employee shares in {} for ${paid:.0}, paid to the family.", v.name)
                } else {
                    format!("{an} left {} and {on} bought back their {u:.0} employee shares for ${paid:.0}.", v.name)
                };
                self.log("esop_buyback", v.owner, Some(a), v.place, text, json!({"venture": v.id, "units": u, "paid": paid}));
            }
            // ---- Vesting. ----
            let used = Self::esop_units(&self.civic.ventures.list[i]);
            let mut room = (ESOP_POOL - used).max(0.0);
            let boost = if v.kind == VentureKind::Tech { TECH_BOOST } else { 1.0 };
            for s in &v.staff {
                if room <= 0.0 {
                    break;
                }
                if *s == v.owner || Some(*s) == v.partner {
                    continue;
                }
                let Some(h) = v.hired.get(s).copied() else { continue };
                if now - h < CLIFF {
                    continue;
                }
                let rank = self.agents.get(s).map(|a| a.job_rank.min(4) as usize).unwrap_or(0);
                let add = (VEST[rank] * boost / 12.0).min(room);
                room -= add;
                let first = !self.civic.ventures.list[i].esop.contains_key(s);
                let g = self.civic.ventures.list[i].esop.entry(*s).or_insert_with(|| EsopGrant { since: now, ..Default::default() });
                g.units += add;
                if first {
                    let sn = self.name(*s);
                    if let Some(a) = self.agents.get_mut(s) {
                        a.remember(format!("After a year at {} I've started earning employee shares — a piece of the company and its profits.", v.name));
                    }
                    self.log("esop_grant", v.owner, Some(*s), v.place, format!("{sn} has worked at {} a year and joined its employee share plan: they now own part of it and share its profits.", v.name), json!({"venture": v.id}));
                    self.feel(*s, "proud");
                }
            }
            // ---- Yearly cash-out, on each holder's anniversary. ----
            let rate = if listed { CASHOUT_LISTED } else { CASHOUT_PRIVATE };
            let due: Vec<(AgentId, f64)> = self.civic.ventures.list[i]
                .esop
                .iter()
                .filter(|(_, g)| now - g.since >= 1.0 && ((g.since * 12.0).floor() as i64).rem_euclid(12) == month.rem_euclid(12))
                .map(|(a, g)| (*a, g.units * rate))
                .collect();
            for (a, u) in due {
                if self.wealth_of(v.owner) < u * price * 3.0 {
                    continue;
                }
                let paid = self.esop_buy_back(i, a, u, price);
                if paid >= 1000.0 {
                    let an = self.name(a);
                    if let Some(x) = self.agents.get_mut(&a) {
                        x.remember(format!("I cashed in {u:.0} of my {} shares for ${paid:.0}.", v.name));
                    }
                    self.log("esop_cashout", a, Some(v.owner), v.place, format!("{an} cashed in {u:.0} employee shares of {} for ${paid:.0} (${price:.2} a share).", v.name), json!({"venture": v.id, "units": u, "paid": paid}));
                    self.feel(a, "excited");
                }
            }
            if listed {
                self.venture_buyback(i);
            }
        }
    }

    /// The owner of a listed venture buys back cheap shares and retires them.
    fn venture_buyback(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let key = VENTURE_KEY + v.id;
        let Some(l) = self.civic.exchange.listings.get(&key).cloned() else { return };
        let now = self.year;
        let place = self.places.iter().find(|p| p.name == super::stock::EXCHANGE).map(|p| p.id);
        // Unsold IPO shares nobody wanted for a year are withdrawn.
        // (Some stay on offer so people can still buy in.)
        if l.ipo_left > IPO_KEEP && now - l.ipo_year >= 1.0 {
            let n = l.ipo_left - IPO_KEEP;
            let lm = self.civic.exchange.listings.get_mut(&key).unwrap();
            lm.ipo_left = IPO_KEEP;
            let vm = &mut self.civic.ventures.list[i];
            vm.float = (vm.float - n as f64 / VENTURE_SHARES as f64).max(0.0);
            vm.buyback_shares += n;
            self.log("share_buyback", v.owner, None, place, format!("{} withdrew {n} shares nobody bought at its listing; {:.0}% of it is now public.", v.name, self.civic.ventures.list[i].float * 100.0), json!({"venture": v.id, "withdrawn": n}));
        }
        let l = self.civic.exchange.listings[&key].clone();
        if l.price >= l.fair * 0.95 || now - v.last_buyback < 0.25 || self.civic.ventures.list[i].float <= MIN_FLOAT {
            return;
        }
        let wealth = self.wealth_of(v.owner);
        if wealth < BUYBACK_MIN_WEALTH || !chance(0.5) {
            return;
        }
        let budget = (wealth * BUYBACK_SPEND).min(BUYBACK_CAP);
        let bid = l.price * BUYBACK_PREMIUM;
        let room = ((self.civic.ventures.list[i].float - MIN_FLOAT) * VENTURE_SHARES as f64).floor().max(0.0) as u64;
        let mut want = ((budget / bid).floor() as u64).min(room);
        if want == 0 {
            return;
        }
        let (mut bought, mut spent, mut sellers) = (0u64, 0.0, 0usize);
        // First from the exchange's own pool.
        let from_pool = want.min(l.pool);
        if from_pool > 0 {
            let value = from_pool as f64 * l.price;
            spent += self.pay_from(v.owner, value);
            self.civic.exchange.cash += value;
            self.civic.exchange.listings.get_mut(&key).unwrap().pool -= from_pool;
            bought += from_pool;
            want -= from_pool;
        }
        // Then from shareholders, biggest first, at a small premium.
        let mut holders: Vec<(AgentId, u64)> = self.civic.exchange.holdings.iter().filter(|(a, _)| **a != v.owner && Some(**a) != v.partner).filter_map(|(a, h)| h.get(&key).map(|n| (*a, *n))).collect();
        holders.sort_by_key(|h| std::cmp::Reverse(h.1));
        for (a, n) in holders {
            if want == 0 {
                break;
            }
            let q = want.min((n as f64 * 0.5).ceil() as u64).max(1).min(n);
            let value = q as f64 * bid;
            let paid = self.pay_from(v.owner, value);
            if paid < value * 0.99 {
                if let Some(o) = self.agents.get_mut(&v.owner) {
                    o.money += paid;
                }
                break;
            }
            let cost = self.civic.exchange.cost.get(&a).and_then(|c| c.get(&key)).copied().unwrap_or(0.0);
            self.change_holding(a, key, -(q as i64), -cost / n as f64 * q as f64);
            if let Some(x) = self.agents.get_mut(&a) {
                x.earn("sold shares", value);
            }
            spent += value;
            bought += q;
            want -= q;
            sellers += 1;
        }
        if bought == 0 {
            return;
        }
        let lm = self.civic.exchange.listings.get_mut(&key).unwrap();
        lm.volume_today += (bought as i64).min(40);
        let vm = &mut self.civic.ventures.list[i];
        vm.float = (vm.float - bought as f64 / VENTURE_SHARES as f64).max(0.0);
        vm.buyback_shares += bought;
        vm.buyback_spent += spent;
        vm.last_buyback = now;
        let on = self.name(v.owner);
        self.log(
            "share_buyback",
            v.owner,
            None,
            place,
            format!("{on} bought back {bought} shares of {} for ${spent:.0} ({sellers} sellers, ${bid:.2} a share) — cheap for what it earns. {:.1}% of it is public now.", v.name, self.civic.ventures.list[i].float * 100.0),
            json!({"venture": v.id, "shares": bought, "spent": spent}),
        );
    }

    pub(super) fn esop_json(&self, i: usize) -> Value {
        let v = &self.civic.ventures.list[i];
        let price = self.venture_share_value(i);
        let mut gs: Vec<(&AgentId, &EsopGrant)> = v.esop.iter().collect();
        gs.sort_by(|a, b| b.1.units.total_cmp(&a.1.units));
        let staff_waiting = v.staff.iter().filter(|s| !v.esop.contains_key(s) && **s != v.owner).filter_map(|s| v.hired.get(s).map(|h| (CLIFF - (self.year - h)).max(0.0))).filter(|d| *d > 0.0).count();
        json!({
            "eligible": Self::esop_eligible(v),
            "pool": ESOP_POOL, "used": Self::esop_units(v), "share_price": price,
            "value": Self::esop_units(v) * price, "profit_share_paid": v.esop_paid, "bought_back": v.esop_bought,
            "members": gs.iter().map(|(a, g)| json!({"name": self.name(**a), "units": g.units, "value": g.units * price, "earned": g.earned, "cashed": g.cashed, "since": g.since})).collect::<Vec<_>>(),
            "waiting": staff_waiting,
            "buyback": {"shares": v.buyback_shares, "spent": v.buyback_spent, "last": v.last_buyback},
        })
    }
}
