//! Tech takeovers. Once a month the biggest tech company in Eden may buy out
//! a much smaller rival, if its owner can pay: a premium over the rival's
//! worth, with any public shareholders bought out at that price. The buyer
//! takes over the rival's products, its projects and its whole staff; the
//! rival's founder joins the buyer. Town Hall blocks a takeover that would
//! leave one company with most of Eden's tech business. All rule-based.

use super::ventures::{Stage, VentureKind};
use super::*;
use serde_json::json;

/// Paid over the rival's worth (four years' earnings).
const PREMIUM: f64 = 1.3;
/// The rival must be worth under this share of the buyer.
const SMALL: f64 = 0.45;
/// ...and have been open this long.
const MIN_AGE: f64 = 1.0;
/// Town Hall blocks it if the buyer would then earn more than this share of
/// all tech income in Eden...
const MAX_SHARE: f64 = 0.7;
/// ...or fewer than this many tech companies would be left.
const MIN_LEFT: usize = 2;
/// A month's chance the buyer goes ahead when a deal is possible.
const DEAL_CHANCE: f64 = 0.35;

impl World {
    fn tech_worth(&self, i: usize) -> f64 {
        let v = &self.civic.ventures.list[i];
        v.income_30.iter().sum::<f64>() * 365.0 / v.income_30.len().max(1) as f64 * 4.0
    }

    /// Once a month: the biggest tech company may buy a small rival.
    pub(super) fn tech_takeovers_day(&mut self) {
        let month = (self.year * 12.0).floor() as i64;
        if self.civic.ventures.last_takeover_month == month {
            return;
        }
        self.civic.ventures.last_takeover_month = month;
        let now = self.year;
        let techs: Vec<usize> = (0..self.civic.ventures.list.len())
            .filter(|&i| {
                let v = &self.civic.ventures.list[i];
                v.kind == VentureKind::Tech && v.stage == Stage::Open && v.merged_into.is_none() && v.town_share < 1.0
            })
            .collect();
        if techs.len() < 2 {
            return;
        }
        let Some(&buyer) = techs.iter().max_by(|a, b| self.tech_worth(**a).total_cmp(&self.tech_worth(**b))) else { return };
        let bw = self.tech_worth(buyer);
        // The smallest rival that's old enough, well behind, and whose owner is alive.
        let target = techs
            .iter()
            .copied()
            .filter(|&i| i != buyer)
            .filter(|&i| {
                let v = &self.civic.ventures.list[i];
                v.opened.map(|o| now - o >= MIN_AGE).unwrap_or(false) && self.tech_worth(i) < bw * SMALL && v.income_30.len() >= 30
            })
            .min_by(|a, b| self.tech_worth(*a).total_cmp(&self.tech_worth(*b)));
        let Some(target) = target else { return };
        if !chance(DEAL_CHANCE) {
            return;
        }
        let (bv, tv) = (self.civic.ventures.list[buyer].clone(), self.civic.ventures.list[target].clone());
        let place = bv.place;
        // Town Hall: fair competition.
        let income = |i: usize| self.civic.ventures.list[i].income_30.iter().sum::<f64>();
        let all: f64 = techs.iter().map(|i| income(*i)).sum();
        let share = (income(buyer) + income(target)) / all.max(1.0);
        if share > MAX_SHARE || techs.len() - 1 < MIN_LEFT {
            let why = if share > MAX_SHARE { format!("{} would earn {:.0}% of all the tech money in Eden", bv.name, share * 100.0) } else { "Eden would be left with too few tech companies".into() };
            self.log("tech_takeover_blocked", self.civic.mayor.unwrap_or(GOD_ID), Some(bv.owner), place, format!("Town Hall blocked {} from buying {}: {why}, and Eden wants fair competition.", bv.name, tv.name), json!({"buyer": bv.id, "target": tv.id}));
            return;
        }
        // The price, and can the buyer's owner (and partner) pay it?
        let price = (self.tech_worth(target).max(tv.cost) * PREMIUM).round();
        let can = self.wealth_of(bv.owner) + bv.partner.map(|p| self.wealth_of(p)).unwrap_or(0.0);
        if can < price * 1.1 {
            return;
        }
        let mut paid = self.pay_from(bv.owner, price * (1.0 - bv.partner_share));
        if let Some(p) = bv.partner {
            paid += self.pay_from(p, price - paid);
        }
        if paid < price {
            paid += self.pay_from(bv.owner, price - paid);
        }
        if paid < price * 0.99 {
            // Couldn't raise it after all: give the money back.
            if let Some(a) = self.agents.get_mut(&bv.owner) {
                a.money += paid;
            }
            return;
        }
        // Public shareholders are bought out at the deal price per share.
        let key = super::stock::VENTURE_KEY + tv.id;
        let per_share = price / super::stock::VENTURE_SHARES as f64;
        let mut to_holders = 0.0;
        if self.civic.exchange.listings.contains_key(&key) {
            let holders: Vec<(AgentId, u64)> = self.civic.exchange.holdings.iter().filter_map(|(a, h)| h.get(&key).map(|n| (*a, *n))).collect();
            for (a, n) in holders {
                let pay = n as f64 * per_share;
                to_holders += pay;
                if let Some(h) = self.civic.exchange.holdings.get_mut(&a) {
                    h.remove(&key);
                }
                if let Some(c) = self.civic.exchange.cost.get_mut(&a) {
                    c.remove(&key);
                }
                if self.agents.get(&a).map(|x| x.alive()).unwrap_or(false) {
                    if let Some(x) = self.agents.get_mut(&a) {
                        x.earn("sold shares", pay);
                        x.remember(format!("{} bought {} — my shares were paid out at ${per_share:.2} each (${pay:.0}).", bv.name, tv.name));
                    }
                }
            }
            self.civic.exchange.listings.remove(&key);
        }
        // Staff with employee shares are paid out at the deal price too.
        let to_staff = self.esop_payout_all(target, per_share, &format!("{} bought {}", bv.name, tv.name));
        let rest = price - to_holders - to_staff;
        let to_partner = tv.partner.map(|_| rest * tv.partner_share).unwrap_or(0.0);
        if let Some(a) = self.agents.get_mut(&tv.owner) {
            a.earn("venture sale", rest - to_partner);
            a.remember(format!("I sold {} to {} for ${price:.0}. I work there now.", tv.name, bv.name));
        }
        if let Some(p) = tv.partner {
            if let Some(a) = self.agents.get_mut(&p) {
                a.earn("venture sale", to_partner);
            }
        }
        // ---- Products, projects and know-how move over. ----
        if let Some(tl) = self.civic.tech.remove(&tv.id) {
            let offset = 100_000 * (tv.id as u32 + 1);
            let bl = self.civic.tech.entry(bv.id).or_default();
            let mut moved = vec![];
            for mut p in tl.products {
                p.id += offset;
                moved.push(p.model.clone());
                bl.products.push(p);
            }
            for mut r in tl.reqs.into_iter().filter(|r| r.stage != "done") {
                r.product += offset;
                r.id = bl.next_id;
                bl.next_id += 1;
                bl.reqs.push(r);
            }
            for (k, v) in tl.owners {
                *bl.owners.entry(k).or_default() += v;
            }
            bl.insight += tl.insight;
            bl.reputation = bl.reputation.max(tl.reputation * 0.9);
            let _ = moved;
        }
        // ---- Staff (and the founder) join the buyer. ----
        let mut staff = tv.staff.clone();
        if !staff.contains(&tv.owner) && self.agents.get(&tv.owner).map(|a| a.alive() && a.business.is_none()).unwrap_or(false) {
            staff.push(tv.owner);
        }
        let year = self.year;
        for s in &staff {
            if let Some(a) = self.agents.get_mut(s) {
                a.workplace = bv.place;
                if *s != tv.owner {
                    a.remember(format!("{} bought {} — I work for {} now.", bv.name, tv.name, bv.name));
                }
            }
            let bm = &mut self.civic.ventures.list[buyer];
            if !bm.staff.contains(s) {
                bm.staff.push(*s);
                bm.hired.insert(*s, year);
            }
        }
        // The rival's building becomes part of the buyer's campus (off the map).
        let tm = &mut self.civic.ventures.list[target];
        tm.staff.clear();
        tm.stage = Stage::Abandoned;
        tm.merged_into = Some(bv.id);
        tm.town_paid = price;
        tm.float = 0.0;
        if let Some(p) = tm.place.take() {
            self.civic.ventures.merged_places.push(p);
            for a in self.agents.values_mut() {
                if a.location == p {
                    a.location = bv.place.unwrap_or(p);
                }
                if a.workplace == Some(p) {
                    a.workplace = bv.place;
                }
            }
        }
        let bo = self.name(bv.owner);
        let to = self.name(tv.owner);
        let mut notes = vec![];
        if to_holders > 0.0 {
            notes.push(format!("${to_holders:.0} to shareholders"));
        }
        if to_staff > 0.0 {
            notes.push(format!("${to_staff:.0} to staff for their employee shares"));
        }
        let holders_note = if notes.is_empty() { String::new() } else { format!(" ({}, at ${per_share:.2} a share)", notes.join(" and ")) };
        let text = format!(
            "{bo}'s {} bought out its rival {} from {to} for ${price:.0}{holders_note}. Its products, projects and {} staff move over, and {to} joins {} too. Eden now has {} tech companies.",
            bv.name,
            tv.name,
            tv.staff.len(),
            bv.name,
            techs.len() - 1
        );
        self.log("tech_takeover", bv.owner, Some(tv.owner), place, text, json!({"buyer": bv.id, "target": tv.id, "price": price, "to_holders": to_holders, "to_staff": to_staff}));
        self.feel(bv.owner, "proud");
        self.feel(tv.owner, "excited");
    }
}
