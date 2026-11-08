//! Campaign finance: rich people and companies give money to the candidate
//! whose platform helps them, candidates spend that money to reach more
//! voters, and taking too much from one donor can turn into a scandal.
//! All rule-based, no AI calls.

use super::*;
use serde_json::{Value, json};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Gift {
    pub cand: AgentId,
    /// The person who gave (for a company, the founder who signed the cheque).
    pub donor: AgentId,
    #[serde(default)]
    pub biz: Option<u64>,
    pub amount: f64,
    pub year: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CampaignFinance {
    /// Gifts in the current campaign.
    #[serde(default)]
    pub gifts: Vec<Gift>,
    /// Money each candidate has spent this campaign.
    #[serde(default)]
    pub spent: BTreeMap<AgentId, f64>,
    /// Candidates hit by a "bought" scandal this campaign.
    #[serde(default)]
    pub scandal: std::collections::BTreeSet<AgentId>,
    /// Summary of the last finished campaign, for the Election screen.
    #[serde(default)]
    pub last: Vec<Value>,
}

/// Gifts at or above this get a line in the town log.
const LOG_GIFT: f64 = 250.0;

impl World {
    fn raised(&self, c: AgentId) -> f64 {
        self.civic.finance.gifts.iter().filter(|g| g.cand == c).map(|g| g.amount).sum()
    }

    fn war_chest(&self, c: AgentId) -> f64 {
        (self.raised(c) - self.civic.finance.spent.get(&c).copied().unwrap_or(0.0)).max(0.0)
    }

    /// Biggest single donor's total and their share of everything raised.
    fn top_donor(&self, c: AgentId) -> Option<(String, f64, f64)> {
        let mut by: BTreeMap<String, f64> = BTreeMap::new();
        for g in self.civic.finance.gifts.iter().filter(|g| g.cand == c) {
            *by.entry(self.donor_name(g)).or_default() += g.amount;
        }
        let total: f64 = by.values().sum();
        let (n, a) = by.into_iter().max_by(|x, y| x.1.total_cmp(&y.1))?;
        Some((n, a, a / total.max(1.0)))
    }

    fn donor_name(&self, g: &Gift) -> String {
        match g.biz.and_then(|b| self.businesses.get(&b)) {
            Some(b) => b.name.clone(),
            None => self.name(g.donor),
        }
    }

    /// How much a donor stands to gain from a platform (0..1).
    fn platform_interest(&self, donor: AgentId, owns_company: bool, policy: &str) -> f64 {
        let Some(a) = self.agents.get(&donor) else { return 0.0 };
        let t = &a.traits;
        let base = match policy {
            "business" => if owns_company { 1.0 } else { 0.3 + t.openness as f64 * 0.3 },
            "low_taxes" => 0.6 + if owns_company { 0.2 } else { 0.0 } + t.conscientiousness as f64 * 0.2,
            "science" => 0.2 + t.openness as f64 * 0.5 + if a.project.is_some() { 0.3 } else { 0.0 },
            "health" => t.agreeableness as f64 * 0.6,
            "festivals" => t.extraversion as f64 * 0.5,
            "parks" => (1.0 - t.neuroticism as f64) * 0.4,
            _ => 0.2,
        };
        base
    }

    /// Pick the candidate a donor would fund, if any is worth it.
    fn favourite(&self, donor: AgentId, owns_company: bool) -> Option<AgentId> {
        let dp = self.party_of(donor).map(String::from);
        self.civic
            .candidates
            .iter()
            .filter(|c| c.id != donor)
            .map(|c| {
                let aff = self.rels.get(&key(donor, c.id)).map(|r| r.affinity).unwrap_or(0.0) as f64;
                let party = if dp.is_some() && self.party_of(c.id).map(String::from) == dp { 0.5 } else { 0.0 };
                (c.id, self.platform_interest(donor, owns_company, &c.policy) + aff * 0.8 + party)
            })
            .filter(|x| x.1 > 0.6)
            .max_by(|x, y| x.1.total_cmp(&y.1))
            .map(|x| x.0)
    }

    fn record_gift(&mut self, g: Gift) {
        let th = self.town_hall();
        if g.amount >= LOG_GIFT {
            let dn = self.donor_name(&g);
            let cn = self.name(g.cand);
            let who = if g.biz.is_some() { "company" } else { "donor" };
            self.log("campaign_donation", g.donor, Some(g.cand), Some(th), format!("{dn} gave ${:.0} to {cn}'s campaign.", g.amount), json!({"amount": g.amount, "biz": g.biz, "kind": who}));
        }
        self.civic.finance.gifts.push(g);
    }

    /// Daily during campaign season: donations, paid campaigning, scandals.
    pub(super) fn campaign_finance_day(&mut self) {
        if self.civic.candidates.is_empty() || self.year >= self.civic.next_election {
            return;
        }
        let year = self.year;
        let cands: Vec<AgentId> = self.civic.candidates.iter().map(|c| c.id).collect();
        // Rich people give.
        let rich: Vec<(AgentId, f64, bool)> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && !cands.contains(&a.id) && a.jailed_until <= year)
            .map(|a| (a.id, a.money.max(0.0) + self.savings_of(a.id), a.business.is_some()))
            .filter(|x| x.1 > 4000.0)
            .collect();
        for (id, wealth, owner) in rich {
            if !chance(0.02 + (wealth / 200_000.0).min(0.08)) {
                continue;
            }
            let Some(c) = self.favourite(id, owner) else { continue };
            let amount = (wealth * rf(0.002, 0.012) as f64).clamp(50.0, 25_000.0).round();
            // Cash first, then savings.
            let Some(a) = self.agents.get_mut(&id) else { continue };
            let from_cash = amount.min(a.money.max(0.0));
            a.money -= from_cash;
            let rest = amount - from_cash;
            if rest > 0.0 {
                let d = self.bank.deposits.entry(id).or_default();
                let take = rest.min(*d);
                *d -= take;
                if take + from_cash < amount * 0.99 {
                    if let Some(a) = self.agents.get_mut(&id) {
                        a.money += from_cash;
                    }
                    *self.bank.deposits.entry(id).or_default() += take;
                    continue;
                }
            }
            self.record_gift(Gift { cand: c, donor: id, biz: None, amount, year });
        }
        // Companies give from their funds.
        let firms: Vec<(u64, AgentId, f64)> = self
            .businesses
            .values()
            .filter(|b| !b.closed && b.funds > 5000.0)
            .filter_map(|b| b.founders.first().map(|f| (b.id, *f, b.funds)))
            .collect();
        for (bid, boss, funds) in firms {
            if !chance(0.05) || cands.contains(&boss) {
                continue;
            }
            let Some(c) = self.favourite(boss, true) else { continue };
            let amount = (funds * rf(0.004, 0.02) as f64).clamp(200.0, 40_000.0).round();
            let Some(b) = self.businesses.get_mut(&bid) else { continue };
            b.funds -= amount;
            self.biz_book(bid, "political donation", -amount);
            self.record_gift(Gift { cand: c, donor: boss, biz: Some(bid), amount, year });
        }
        // Money becomes reach: candidates spend their war chests on events and ads.
        let park = self.place_of(PlaceKind::Park);
        for c in cands.clone() {
            let chest = self.war_chest(c);
            if chest < 200.0 || !chance(0.6) {
                continue;
            }
            let cost = chest.min(200.0 + chest * 0.15).round();
            *self.civic.finance.spent.entry(c).or_default() += cost;
            // The money goes to the printers, cooks and musicians of Eden.
            let helpers: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.is_adult() && a.id != c).map(|a| a.id).collect();
            if !helpers.is_empty() {
                for _ in 0..3 {
                    let h = helpers[rand::random_range(0..helpers.len())];
                    if let Some(a) = self.agents.get_mut(&h) {
                        a.earn("campaign work", cost / 3.0);
                    }
                }
            }
            let reach = 0.2 + 0.35 * (1.0 - (-cost / 3000.0).exp());
            let fans: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.id != c && chance(reach)).map(|a| a.id).collect();
            let n = fans.len();
            for f in fans {
                let r = self.rel(c, f);
                r.affinity = (r.affinity + 0.02).min(1.0);
            }
            let cn = self.name(c);
            let how = if cost >= 3000.0 {
                pick(&["held a big rally with free food in Central Park", "paid for posters on every street", "ran a town-wide advert campaign", "hired a band for a campaign concert"])
            } else {
                pick(&["printed a stack of leaflets", "bought coffee for everyone at the cafe", "put up posters around the market", "rented a stall at the market"])
            };
            self.log("campaign_ad", c, None, Some(park), format!("{cn} {how} (${cost:.0}), reaching {n} people."), json!({"cost": cost, "reach": n}));
        }
        // Scandal: one donor paying for most of a campaign looks like buying a mayor.
        for c in cands {
            if self.civic.finance.scandal.contains(&c) {
                continue;
            }
            let raised = self.raised(c);
            let Some((dn, amt, share)) = self.top_donor(c) else { continue };
            if raised < 3000.0 || share < 0.5 || amt < 2500.0 {
                continue;
            }
            if !chance(0.02 + (share - 0.5) * 0.12) {
                continue;
            }
            self.civic.finance.scandal.insert(c);
            let cn = self.name(c);
            let pct = share * 100.0;
            let angry: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.is_adult() && a.id != c && chance(0.45)).map(|a| a.id).collect();
            for v in angry {
                let r = self.rel(c, v);
                r.affinity = (r.affinity - 0.06).max(-1.0);
            }
            if let Some(a) = self.agents.get_mut(&c) {
                a.remember(format!("The town found out {dn} paid for most of my campaign. They say I've been bought."));
            }
            self.feel(c, "ashamed");
            self.log(
                "campaign_scandal",
                c,
                None,
                Some(self.town_hall()),
                format!("Scandal: has {cn} been bought? {dn} gave ${amt:.0} — {pct:.0}% of the whole campaign. Voters are angry."),
                json!({"donor": dn, "amount": amt, "share": share}),
            );
        }
    }

    /// Extra pull on voters from money spent, with diminishing returns,
    /// and the cost of a scandal.
    pub(super) fn money_edge(&self, c: AgentId) -> f64 {
        let spent = self.civic.finance.spent.get(&c).copied().unwrap_or(0.0);
        let edge = 0.25 * (1.0 - (-spent / 10_000.0).exp());
        let scandal = if self.civic.finance.scandal.contains(&c) { 0.35 } else { 0.0 };
        edge - scandal
    }

    /// Money side of each candidate, for the Election screen.
    pub(super) fn finance_json(&self, c: AgentId) -> Value {
        let mut by: BTreeMap<String, (f64, bool, AgentId)> = BTreeMap::new();
        for g in self.civic.finance.gifts.iter().filter(|g| g.cand == c) {
            let e = by.entry(self.donor_name(g)).or_insert((0.0, g.biz.is_some(), g.donor));
            e.0 += g.amount;
        }
        let raised: f64 = by.values().map(|x| x.0).sum();
        let mut donors: Vec<(String, (f64, bool, AgentId))> = by.into_iter().collect();
        donors.sort_by(|x, y| y.1.0.total_cmp(&x.1.0));
        let n = donors.len();
        let list: Vec<Value> = donors
            .into_iter()
            .take(6)
            .map(|(name, (amt, company, id))| json!({"name": name, "amount": amt, "company": company, "id": id, "share": amt / raised.max(1.0)}))
            .collect();
        json!({"raised": raised, "spent": self.civic.finance.spent.get(&c).copied().unwrap_or(0.0), "chest": self.war_chest(c),
               "donor_count": n, "donors": list, "scandal": self.civic.finance.scandal.contains(&c),
               "top_share": self.top_donor(c).map(|t| t.2).unwrap_or(0.0)})
    }

    /// After the vote: a "bought mayor" starts weaker, leftovers go to the town,
    /// and the books are kept for the Election screen.
    pub(super) fn close_campaign_finance(&mut self, cands: &[AgentId], winner: AgentId) {
        let mut last = Vec::new();
        let mut leftover = 0.0;
        for &c in cands {
            let mut j = self.finance_json(c);
            j["name"] = json!(self.name(c));
            j["won"] = json!(c == winner);
            leftover += self.war_chest(c);
            last.push(j);
        }
        if self.civic.finance.scandal.contains(&winner) {
            self.civic.approval = (self.civic.approval - 0.1).max(0.05);
            let wn = self.name(winner);
            let th = self.town_hall();
            self.log("bought_mayor", winner, None, Some(th), format!("Mayor {wn} won, but many call it a bought election. Trust in Town Hall starts low."), json!({}));
        }
        if leftover > 0.0 {
            self.book("leftover campaign funds", leftover);
        }
        self.civic.finance = CampaignFinance { last, ..Default::default() };
    }
}
