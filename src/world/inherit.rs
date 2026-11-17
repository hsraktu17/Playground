//! Inheritance: when someone dies, what they owned passes to their family —
//! their spouse or partner first, then their children, then their parents,
//! then their brothers and sisters. Someone with no family leaves it to the
//! town. Large estates pay a little inheritance tax. All rule-based.

use super::*;
use serde_json::json;

/// Estates above this pay inheritance tax on the rest.
const TAX_FREE: f64 = 20_000.0;
const TAX_RATE: f64 = 0.05;
/// A boyfriend or girlfriend who isn't the heir gets this small part of the
/// money, as a keepsake; the family gets the rest.
const PARTNER_SHARE: f64 = 0.05;
/// A Town Hall manager's daily base pay, from the company's funds…
const MANAGER_PAY: f64 = 20.0;
/// The most of its monthly income a child-owned company spends on its manager.
const MANAGER_SHARE_OF_INCOME: f64 = 0.2;
/// Don't sell a child-owned company if a supply deal it could win is re-tendered within this long (years).
const RETENDER_WAIT: f64 = 0.5;
/// …plus this share of the profit the company pays out.
const MANAGER_CUT: f64 = 0.10;
/// Starting money Town Hall lends a company it runs for children.
const TRUST_LOAN: f64 = 5000.0;
/// Months in a row of losses before Town Hall sells the company.
const LOSING_MONTHS: u32 = 6;

impl World {
    /// Who inherits from someone, in order of who comes first: their
    /// husband or wife, then their children (oldest first), then their
    /// parents, then their brothers and sisters. A boyfriend or girlfriend
    /// inherits only when there is no family at all.
    pub(super) fn heirs_of(&self, id: AgentId) -> Vec<AgentId> {
        let Some(a) = self.agents.get(&id) else { return vec![] };
        let alive = |x: &AgentId| self.agents.get(x).map(|p| p.alive()).unwrap_or(false);
        if let Some(s) = a.spouse.filter(alive) {
            return vec![s];
        }
        let mut kids: Vec<AgentId> = a.children.iter().copied().filter(alive).collect();
        if !kids.is_empty() {
            kids.sort_by(|x, y| self.agents[y].age_years.total_cmp(&self.agents[x].age_years));
            return kids;
        }
        let parents: Vec<AgentId> = a.parents.iter().copied().filter(alive).collect();
        if !parents.is_empty() {
            return parents;
        }
        let mut sibs: Vec<AgentId> = a.parents.iter().filter_map(|p| self.agents.get(p)).flat_map(|p| p.children.iter().copied()).filter(|c| *c != id).filter(alive).collect();
        sibs.sort();
        sibs.dedup();
        if !sibs.is_empty() {
            return sibs;
        }
        a.partner.filter(alive).into_iter().collect()
    }

    /// Pay a share of income to several heirs equally. A child's part is
    /// kept for them until they turn 18. Returns false if none are alive.
    pub(super) fn pay_heirs(&mut self, heirs: &[AgentId], amount: f64, why: &str) -> bool {
        let living: Vec<AgentId> = heirs.iter().copied().filter(|h| self.agents.get(h).map(|a| a.alive()).unwrap_or(false)).collect();
        if living.is_empty() {
            return false;
        }
        let each = amount / living.len() as f64;
        for h in living {
            if self.agents[&h].is_adult() {
                if let Some(a) = self.agents.get_mut(&h) {
                    a.earn(why, each);
                }
            } else {
                *self.civic.child_trust.entry(h).or_default() += each;
            }
        }
        true
    }

    /// Who makes a company's decisions: its first living founder, or the
    /// manager Town Hall appointed while its owners are children.
    pub(super) fn biz_lead(&self, bid: u64) -> Option<AgentId> {
        let b = self.businesses.get(&bid)?;
        let alive = |x: &AgentId| self.agents.get(x).map(|a| a.alive()).unwrap_or(false);
        b.founders.iter().copied().find(alive).or_else(|| self.civic.business_managers.get(&bid).copied().filter(alive))
    }

    /// From a company's payout: first its Town Hall loan is repaid (up to
    /// half), then its manager takes a tenth. Returns what was taken.
    pub(super) fn trust_company_share(&mut self, bid: u64, pay: f64) -> f64 {
        let mut taken = 0.0;
        // Once an heir runs it, what's left of the loan comes out of half of
        // each dividend.
        if let Some(owed) = self.civic.trust_loans.get_mut(&bid) {
            let r = owed.min(pay * 0.5).max(0.0);
            *owed -= r;
            taken += r;
            if r > 0.0 {
                self.book("loans repaid by children's companies", r);
            }
        }
        if let Some(m) = self.civic.business_managers.get(&bid).copied() {
            let cut = (pay - taken).max(0.0) * MANAGER_CUT;
            if let Some(a) = self.agents.get_mut(&m) {
                a.earn("managing", cut);
            }
            taken += cut;
        }
        taken
    }

    /// A supply deal for something this company makes that comes up for
    /// re-tender soon: (institution, discovery, years until then).
    fn retender_soon(&self, bid: u64) -> Option<(String, String, f64)> {
        let mine: Vec<String> = self.products.values().filter(|p| p.business == Some(bid)).map(|p| p.discovery.to_lowercase()).collect();
        self.products
            .values()
            .filter(|q| q.contract.is_some() && mine.contains(&q.discovery.to_lowercase()))
            .filter_map(|q| {
                let since = q.contract_since.or(q.launched_year)?;
                let wait = super::products::CONTRACT_YEARS - (self.year - since);
                (wait > 0.0 && wait <= RETENDER_WAIT).then(|| (q.contract.clone().unwrap(), q.discovery.clone(), wait))
            })
            .min_by(|a, b| a.2.total_cmp(&b.2))
    }

    fn manager_score(a: &Agent) -> f64 {
        1.5 * a.talents.get("selling").copied().unwrap_or(0.0) as f64 + 0.6 * a.traits.extraversion as f64 + 0.4 * a.traits.conscientiousness as f64
    }

    /// Town Hall picks a manager for a company it runs for children: someone
    /// good at selling and with people, who doesn't run a business already.
    fn appoint_manager(&mut self, bid: u64) {
        let taken: Vec<AgentId> = self.civic.business_managers.values().copied().collect();
        let heirs = self.civic.business_heirs.get(&bid).cloned().unwrap_or_default();
        let best = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.age_years < 65.0 && a.business.is_none() && !taken.contains(&a.id) && !heirs.contains(&a.id) )
            .filter(|a| !self.in_jail(a.id) && !self.is_official(a.id) && !self.is_venture_owner(a.id) && !self.is_researcher(a.id))
            .filter(|a| !self.is_teacher(a.id) && !self.civic.police.contains(&a.id))
            .map(|a| (a.id, Self::manager_score(a)))
            .max_by(|x, y| x.1.total_cmp(&y.1));
        let Some((m, _)) = best else { return };
        self.civic.business_managers.insert(bid, m);
        let (bn, place) = (self.businesses[&bid].name.clone(), self.businesses[&bid].place);
        let n = self.name(m);
        let kids: Vec<String> = heirs.iter().map(|h| self.name(*h)).collect();
        if let Some(a) = self.agents.get_mut(&m) {
            a.remember(format!("Town Hall asked me to manage {bn} for {}, for ${MANAGER_PAY:.0} a day plus a tenth of the profits.", kids.join(", ")));
            a.mood = lift(a.mood, 0.1);
        }
        self.log("manager_appointed", m, None, Some(place), format!("Town Hall appointed {n} to manage {bn} for its young owners ({}), at ${MANAGER_PAY:.0} a day plus a tenth of the profits. The rest stays theirs.", kids.join(", ")), json!({"business": bid}));
        self.feel(m, "proud");
    }

    /// Money a child has locked in the bank until they turn 18.
    pub fn child_trust_of(&self, id: AgentId) -> f64 {
        self.civic.child_trust.get(&id).copied().unwrap_or(0.0)
    }

    /// Children's locked savings, for the bank page.
    pub fn child_trust_json(&self) -> serde_json::Value {
        let mut v: Vec<(String, f64, f64)> = self.civic.child_trust.iter().map(|(k, m)| (self.name(*k), *m, self.agents.get(k).map(|a| a.age_years).unwrap_or(0.0))).collect();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        json!(v.iter().map(|(n, m, age)| json!({"name": n, "balance": m, "age": age, "unlocks_in_years": (18.0 - age).max(0.0)})).collect::<Vec<_>>())
    }

    /// Daily: children's trust money is released at 18 (and any big sums
    /// that reach a child with a trust, like dividends, are added to it);
    /// a business run by Town Hall for child heirs passes to the oldest when
    /// they come of age.
    fn trusts_day(&mut self) {
        let kids: Vec<AgentId> = self.civic.child_trust.keys().copied().collect();
        for k in kids {
            let Some(a) = self.agents.get(&k) else { continue };
            if !a.alive() {
                // A child who died: their trust passes on with the rest of their estate.
                let m = self.civic.child_trust.remove(&k).unwrap_or(0.0);
                if let Some(a) = self.agents.get_mut(&k) {
                    a.money += m;
                }
                continue;
            }
            // Locked savings earn the bank's savings rate.
            if let Some(m) = self.civic.child_trust.get_mut(&k) {
                *m += *m * super::bank::SAVINGS_RATE / 365.0;
            }
            let Some(a) = self.agents.get(&k) else { continue };
            if a.is_adult() {
                let m = self.civic.child_trust.remove(&k).unwrap_or(0.0);
                *self.bank.deposits.entry(k).or_default() += m;
                let n = self.name(k);
                if let Some(a) = self.agents.get_mut(&k) {
                    a.remember(format!("I turned 18 and got the ${m:.0} my family left me."));
                    a.mood = lift(a.mood, 0.1);
                }
                if m >= 100.0 {
                    self.log("inheritance", k, None, None, format!("{n} turned 18 and can now use the ${m:.0} kept for them since their parent died."), json!({"trust_released": m}));
                }
            } else if a.money > 100.0 {
                let extra = a.money - 100.0;
                self.agents.get_mut(&k).unwrap().money -= extra;
                *self.civic.child_trust.entry(k).or_default() += extra;
            }
        }
        // Ventures and shops: drop heirs who died, and put a grown-up heir in charge.
        let vs: Vec<(u64, Vec<AgentId>)> = self.civic.venture_heirs.iter().map(|(k, v)| (*k, v.clone())).collect();
        for (vid, hs) in vs {
            let living: Vec<AgentId> = hs.into_iter().filter(|h| self.agents.get(h).map(|a| a.alive()).unwrap_or(false)).collect();
            let Some(i) = self.civic.ventures.list.iter().position(|v| v.id == vid) else {
                self.civic.venture_heirs.remove(&vid);
                continue;
            };
            if living.is_empty() {
                self.civic.venture_heirs.remove(&vid);
                let v = &mut self.civic.ventures.list[i];
                if self.agents.get(&v.owner).map(|a| !a.alive()).unwrap_or(true) {
                    v.town_share = 1.0;
                }
                continue;
            }
            self.civic.venture_heirs.insert(vid, living.clone());
            let owner = self.civic.ventures.list[i].owner;
            let owner_dead = self.agents.get(&owner).map(|a| !a.alive()).unwrap_or(true);
            if owner_dead {
                if let Some(h) = living.iter().copied().find(|h| self.agents[h].is_adult()) {
                    self.civic.ventures.list[i].owner = h;
                    let vn = self.civic.ventures.list[i].name.clone();
                    let n = self.name(h);
                    let others = living.len() - 1;
                    if let Some(a) = self.agents.get_mut(&h) {
                        a.remember(format!("I came of age and now run {vn}, which our family owns together."));
                    }
                    let also = if others > 0 { format!(" Its profits are still shared equally with {others} brother{}/sister{}.", if others == 1 { "" } else { "s" }, if others == 1 { "" } else { "s" }) } else { String::new() };
                    self.log("inheritance", h, None, None, format!("{n} came of age and now runs {vn}, which Town Hall looked after for the family.{also}"), json!({"venture": vid, "trust": true}));
                }
            }
        }
        let bs: Vec<(u64, Vec<AgentId>)> = self.civic.business_heirs.iter().map(|(k, v)| (*k, v.clone())).collect();
        for (bid, hs) in bs {
            let living: Vec<AgentId> = hs.into_iter().filter(|h| self.agents.get(h).map(|a| a.alive()).unwrap_or(false)).collect();
            let open = self.businesses.get(&bid).map(|b| !b.closed).unwrap_or(false);
            if living.is_empty() || !open {
                self.civic.business_heirs.remove(&bid);
                self.civic.business_managers.remove(&bid);
                continue;
            }
            self.civic.business_heirs.insert(bid, living.clone());
            let has_founder = self.businesses[&bid].founders.iter().any(|f| self.agents.get(f).map(|a| a.alive()).unwrap_or(false));
            if has_founder {
                // An owner runs it now: the manager steps down.
                if let Some(m) = self.civic.business_managers.remove(&bid) {
                    let (mn, bn) = (self.name(m), self.businesses[&bid].name.clone());
                    if let Some(a) = self.agents.get_mut(&m) {
                        a.remember(format!("I handed {bn} back to its owners."));
                    }
                    self.log("manager_stepped_down", m, None, Some(self.businesses[&bid].place), format!("{mn} stepped down as manager of {bn}: its owner runs it now."), json!({"business": bid}));
                }
            } else {
                // Town Hall's manager runs it, paid from the company.
                let mut ok = self.civic.business_managers.get(&bid).map(|m| self.agents.get(m).map(|a| a.alive() && !self.in_jail(*m) && a.business.is_none()).unwrap_or(false)).unwrap_or(false);
                // Every season Town Hall checks it has the best manager it can get.
                if ok && self.day_number() % 90 == 0 {
                    let cur = self.civic.business_managers[&bid];
                    let mine = self.agents.get(&cur).map(Self::manager_score).unwrap_or(0.0);
                    let taken: Vec<AgentId> = self.civic.business_managers.values().copied().collect();
                    let best = self.agents.values().filter(|a| a.alive() && a.is_adult() && a.age_years < 65.0 && a.business.is_none() && !taken.contains(&a.id) && !living.contains(&a.id))
                        .filter(|a| !self.in_jail(a.id) && !self.is_official(a.id) && !self.is_venture_owner(a.id) && !self.is_researcher(a.id) && !self.is_teacher(a.id) && !self.civic.police.contains(&a.id))
                        .map(Self::manager_score).fold(0.0_f64, f64::max);
                    if best > mine * 1.25 {
                        let (cn, bn) = (self.name(cur), self.businesses[&bid].name.clone());
                        if let Some(a) = self.agents.get_mut(&cur) {
                            a.remember(format!("Town Hall replaced me as manager of {bn} with someone stronger."));
                        }
                        self.log("manager_stepped_down", cur, None, Some(self.businesses[&bid].place), format!("Town Hall replaced {cn} as manager of {bn} with a stronger seller."), json!({"business": bid}));
                        ok = false;
                    }
                }
                if !ok {
                    self.civic.business_managers.remove(&bid);
                    self.appoint_manager(bid);
                }
                // Starting money, once, so the manager can advertise and invest.
                if self.civic.business_managers.contains_key(&bid) && !self.civic.trust_loans.contains_key(&bid) && self.businesses[&bid].funds < 1000.0 {
                    self.civic.trust_loans.insert(bid, TRUST_LOAN);
                    self.businesses.get_mut(&bid).unwrap().funds += TRUST_LOAN;
                    self.book("loans to children's companies", -TRUST_LOAN);
                    self.biz_book(bid, "town loan", TRUST_LOAN);
                    let (bn, place) = (self.businesses[&bid].name.clone(), self.businesses[&bid].place);
                    self.log("trust_loan", GOD_ID, None, Some(place), format!("Town Hall lent {bn} ${TRUST_LOAN:.0} to advertise and grow, to be repaid from its profits before any dividends."), json!({"business": bid, "amount": TRUST_LOAN}));
                }
                // Six losing months in a row: sell it while it's worth something.
                let soon = self.retender_soon(bid);
                if let Some((month, profit)) = self.biz_last_month(bid) {
                    let e = self.civic.trust_losing.entry(bid).or_insert((month, 0));
                    if e.0 != month {
                        e.0 = month;
                        e.1 = if profit < 0.0 { e.1 + 1 } else { 0 };
                    }
                    if e.1 >= LOSING_MONTHS {
                        if let Some((inst, disc, wait)) = soon {
                            // Hold off: it gets one more shot at the deal first.
                            e.1 = LOSING_MONTHS - 1;
                            let bn = self.businesses[&bid].name.clone();
                            let months = (wait * 12.0).ceil().max(1.0);
                            self.log("trust_sale_paused", GOD_ID, None, None, format!("{bn} lost money {LOSING_MONTHS} months running, but Town Hall is holding off selling it: {inst} re-tenders its {disc} deal in about {months:.0} month(s), and {bn} will bid."), json!({"business": bid}));
                            continue;
                        }
                        let bn = self.businesses[&bid].name.clone();
                        let kids: Vec<String> = living.iter().map(|h| self.name(*h)).collect();
                        if self.sell_trust_company(bid) {
                            let owed = self.civic.trust_loans.remove(&bid).unwrap_or(0.0);
                            self.civic.trust_losing.remove(&bid);
                            if let Some(m) = self.civic.business_managers.remove(&bid) {
                                if let Some(a) = self.agents.get_mut(&m) {
                                    a.remember(format!("Town Hall sold {bn}; my time as its manager is over."));
                                }
                            }
                            let note = if owed >= 1.0 { format!(" Town Hall wrote off the ${owed:.0} it was still owed.") } else { String::new() };
                            self.log("trust_sale", GOD_ID, None, None, format!("{bn} lost money {LOSING_MONTHS} months in a row, so Town Hall sold it to protect its young owners ({}): the sale money went into their locked accounts.{note}", kids.join(", ")), json!({"business": bid}));
                            continue;
                        } else {
                            // No buyer yet: try again next month.
                            if let Some(e) = self.civic.trust_losing.get_mut(&bid) {
                                e.1 = LOSING_MONTHS - 1;
                            }
                        }
                    }
                }
                if let Some(m) = self.civic.business_managers.get(&bid).copied() {
                    // The company pays its manager no more than a fifth of what
                    // it took in last month; Town Hall covers the rest.
                    let afford = (self.biz_last_month_income(bid) * MANAGER_SHARE_OF_INCOME / 30.0).min(MANAGER_PAY);
                    let from_funds = self.businesses[&bid].funds.clamp(0.0, afford);
                    self.businesses.get_mut(&bid).unwrap().funds -= from_funds;
                    if from_funds > 0.0 {
                        self.biz_book(bid, "manager pay", -from_funds);
                    }
                    if MANAGER_PAY - from_funds > 0.0 {
                        self.book("managers for children's companies", -(MANAGER_PAY - from_funds));
                    }
                    if let Some(a) = self.agents.get_mut(&m) {
                        a.earn("managing", MANAGER_PAY);
                    }
                }
            }
            if !has_founder {
                if let Some(h) = living.iter().copied().find(|h| self.agents[h].is_adult() && self.agents[h].business.is_none()) {
                    let (bn, place) = { let b = self.businesses.get_mut(&bid).unwrap(); b.founders.retain(|f| *f != h); b.founders.push(h); (b.name.clone(), b.place) };
                    if let Some(a) = self.agents.get_mut(&h) {
                        a.business = Some(bid);
                        a.workplace = Some(place);
                        a.remember(format!("I came of age and now run {bn}, our family's company."));
                    }
                    let n = self.name(h);
                    self.log("inheritance", h, None, Some(place), format!("{n} came of age and now runs {bn}, which Town Hall ran for the family. Its profits are still shared equally between the children."), json!({"business": bid, "trust": true}));
                }
            }
        }
        let ss: Vec<(u32, Vec<AgentId>)> = self.civic.shop_heirs.iter().map(|(k, v)| (*k, v.clone())).collect();
        for (pid, hs) in ss {
            let living: Vec<AgentId> = hs.into_iter().filter(|h| self.agents.get(h).map(|a| a.alive()).unwrap_or(false)).collect();
            if living.is_empty() {
                self.civic.shop_heirs.remove(&pid);
                continue;
            }
            self.civic.shop_heirs.insert(pid, living.clone());
            if !self.civic.owners.contains_key(&pid) {
                if let Some(h) = living.iter().copied().find(|h| self.agents[h].is_adult()) {
                    self.civic.owners.insert(pid, h);
                    let (n, pn) = (self.name(h), self.place_name(pid));
                    self.log("inheritance", h, None, Some(pid), format!("{n} came of age and now runs {pn}, which the family owns together."), json!({"place": pid, "trust": true}));
                }
            }
        }
    }

    /// Daily: anyone dead who still holds something (including the dead
    /// from before inheritance existed, and money that reached them after
    /// they died) has it passed on.
    pub(super) fn estates_day(&mut self) {
        self.trusts_day();
        self.end_dead_romances();
        let dead: Vec<AgentId> = self.agents.values().filter(|a| !a.alive() && a.status == Status::Dead).map(|a| a.id).collect();
        for id in dead {
            let holds = self.agents[&id].money > 1.0
                || self.savings_of(id) > 1.0
                || self.civic.exchange.holdings.get(&id).map(|h| !h.is_empty()).unwrap_or(false)
                || self.civic.ventures.list.iter().any(|v| (v.owner == id && v.town_share < 1.0 && !self.civic.venture_heirs.contains_key(&v.id)) || v.partner == Some(id))
                || self.civic.owners.values().any(|o| *o == id);
            if holds {
                self.settle_estate(id);
            }
        }
    }

    /// Pass on everything someone left.
    pub(super) fn settle_estate(&mut self, id: AgentId) {
        let heirs = self.heirs_of(id);
        let name = self.name(id);
        // Money: cash and every bank account.
        let cash = self.agents.get(&id).map(|a| a.money.max(0.0)).unwrap_or(0.0);
        if let Some(a) = self.agents.get_mut(&id) {
            if a.money > 0.0 {
                a.money = 0.0;
            }
        }
        let mut saved = self.bank.deposits.remove(&id).unwrap_or(0.0).max(0.0);
        for b in self.civic.pbanks.values_mut().filter(|b| b.failed.is_none()) {
            saved += b.accounts.remove(&id).unwrap_or(0.0).max(0.0);
        }
        let money = cash + saved;
        let tax = (money - TAX_FREE).max(0.0) * TAX_RATE;
        let mut parts: Vec<String> = Vec::new();
        let mut lover_note = String::new();
        if heirs.is_empty() {
            if money > 0.0 {
                self.book("unclaimed estates", money);
            }
            // Shares go back on the market; ventures pass to the town.
            let held = self.civic.exchange.holdings.remove(&id).unwrap_or_default();
            self.civic.exchange.cost.remove(&id);
            for (bid, n) in held {
                if let Some(l) = self.civic.exchange.listings.get_mut(&bid) {
                    l.ipo_left += n;
                }
            }
            for v in self.civic.ventures.list.iter_mut() {
                if v.owner == id && v.town_share < 1.0 {
                    v.town_share = 1.0;
                    parts.push(v.name.clone());
                } else if v.partner == Some(id) {
                    v.partner = None;
                    v.partner_share = 0.0;
                }
            }
            let shops: Vec<u32> = self.civic.owners.iter().filter(|(_, o)| **o == id).map(|(p, _)| *p).collect();
            for p in shops {
                self.civic.owners.remove(&p);
            }
        } else {
            if tax > 0.0 {
                self.book("inheritance tax", tax);
            }
            // A boyfriend or girlfriend gets a small keepsake; the family the rest.
            let lover = self.agents.get(&id).and_then(|a| a.partner.filter(|p| Some(*p) != a.spouse)).filter(|p| !heirs.contains(p) && self.agents.get(p).map(|x| x.alive()).unwrap_or(false));
            let mut net = money - tax;
            if let Some(l) = lover {
                let gift = net * PARTNER_SHARE;
                if gift >= 1.0 {
                    net -= gift;
                    *self.bank.deposits.entry(l).or_default() += gift;
                    let (ln, dn) = (self.name(l), name.clone());
                    if let Some(a) = self.agents.get_mut(&l) {
                        a.note_income("inheritance", gift);
                        a.remember(format!("{dn} left me ${gift:.0} to remember them by."));
                    }
                    lover_note = format!(" {ln}, who they were seeing, was left ${gift:.0} to remember them by.");
                }
            }
            let each = net / heirs.len() as f64;
            for h in &heirs {
                if self.agents.get(h).map(|a| a.is_adult()).unwrap_or(true) {
                    *self.bank.deposits.entry(*h).or_default() += each;
                } else {
                    *self.civic.child_trust.entry(*h).or_default() += each;
                }
                if let Some(a) = self.agents.get_mut(h) {
                    a.note_income("inheritance", each);
                }
            }
            if money >= 1.0 {
                let minors = heirs.iter().any(|h| self.agents.get(h).map(|a| !a.is_adult()).unwrap_or(false));
                parts.insert(0, format!("${:.0}{}", net, if minors { " (the children's part is kept for them until they turn 18)" } else { "" }));
            }
        }
        // Everything else goes whole to the oldest grown-up heir (shares are
        // split). If every heir is a child, the town holds it in trust.
        let first = heirs.iter().copied().find(|h| self.agents.get(h).map(|a| a.is_adult()).unwrap_or(false));
        let ward = if first.is_none() { heirs.first().copied() } else { None };
        // Shares.
        if !heirs.is_empty() {
            let held = self.civic.exchange.holdings.remove(&id).unwrap_or_default();
            let cost = self.civic.exchange.cost.remove(&id).unwrap_or_default();
            let mut n_shares = 0;
            for (bid, n) in held {
                let k = heirs.len() as u64;
                let paid = cost.get(&bid).copied().unwrap_or(0.0);
                for (j, h) in heirs.iter().enumerate() {
                    let part = n / k + if (j as u64) < n % k { 1 } else { 0 };
                    if part > 0 {
                        self.change_holding(*h, bid, part as i64, paid * part as f64 / n.max(1) as f64);
                    }
                }
                n_shares += n;
            }
            if n_shares > 0 {
                parts.push(format!("{n_shares} share{}", if n_shares == 1 { "" } else { "s" }));
            }
        }
        // A company they founded: the heirs share its profits equally.
        if heirs.len() > 1 || ward.is_some() {
            if let Some(b) = self.agents.get(&id).and_then(|a| a.business) {
                if self.businesses.get(&b).map(|bz| !bz.closed && bz.founders.contains(&id)).unwrap_or(false) {
                    self.civic.business_heirs.insert(b, heirs.clone());
                    if ward.is_some() {
                        let bn = self.businesses[&b].name.clone();
                        parts.push(format!("{bn} (run by Town Hall until the oldest turns 18, its profits shared equally)"));
                    }
                }
            }
        }
        // Several heirs own the business together and share its profits
        // equally; Town Hall runs it while they're all children.
        if heirs.len() > 1 || ward.is_some() {
            let manager = first.unwrap_or(id);
            let mut held = Vec::new();
            for v in self.civic.ventures.list.iter_mut() {
                if v.owner == id && v.town_share < 1.0 && !self.civic.venture_heirs.contains_key(&v.id) {
                    v.owner = manager;
                    if v.partner.map(|p| heirs.contains(&p)).unwrap_or(false) {
                        v.partner = None;
                        v.partner_share = 0.0;
                    }
                    self.civic.venture_heirs.insert(v.id, heirs.clone());
                    held.push(v.name.clone());
                } else if v.partner == Some(id) && first.is_none() {
                    v.partner = None;
                    v.partner_share = 0.0;
                }
            }
            let shops: Vec<u32> = self.civic.owners.iter().filter(|(_, o)| **o == id).map(|(p, _)| *p).collect();
            for p in shops {
                match first {
                    Some(h) => {
                        self.civic.owners.insert(p, h);
                    }
                    None => {
                        self.civic.owners.remove(&p);
                    }
                }
                self.civic.shop_heirs.insert(p, heirs.clone());
                held.push(self.place_name(p));
            }
            if !held.is_empty() {
                let who = match first {
                    Some(h) => format!("run by {}", self.name(h)),
                    None => "run by Town Hall until the oldest turns 18".to_string(),
                };
                let split = match heirs.len() { 1 => String::new(), 2 => ", owned equally by both".to_string(), n => format!(", owned equally by all {n}") };
                parts.push(format!("{} ({who}{split})", held.join(", ")));
            }
        }
        if let Some(h) = first {
            // Ventures they owned or had a stake in.
            let mut vnames = Vec::new();
            for v in self.civic.ventures.list.iter_mut() {
                if v.owner == id {
                    v.owner = h;
                    if v.partner == Some(h) {
                        v.partner = None;
                        v.partner_share = 0.0;
                    }
                    vnames.push(v.name.clone());
                } else if v.partner == Some(id) {
                    if v.owner == h {
                        v.partner = None;
                        v.partner_share = 0.0;
                    } else {
                        v.partner = Some(h);
                    }
                    vnames.push(format!("a stake in {}", v.name));
                }
            }
            parts.extend(vnames);
            // Shops and places they owned.
            let shops: Vec<u32> = self.civic.owners.iter().filter(|(_, o)| **o == id).map(|(p, _)| *p).collect();
            for p in shops {
                self.civic.owners.insert(p, h);
                if let Some(pl) = self.places.iter().find(|x| x.id == p) {
                    parts.push(pl.name.clone());
                }
            }
            // Their business: the oldest grown-up heir joins its founders
            // (children who inherit too share its profits, see below).
            if let Some(b) = self.agents.get(&id).and_then(|a| a.business) {
                if let Some(bz) = self.businesses.get_mut(&b) {
                    if !bz.closed && bz.founders.contains(&id) && !bz.founders.contains(&h) {
                        bz.founders.push(h);
                        parts.push(bz.name.clone());
                        if let Some(a) = self.agents.get_mut(&h) {
                            if a.business.is_none() {
                                a.business = Some(b);
                            }
                        }
                    }
                }
            }
            // Their car, if the heir has none.
            if !self.civic.cars.owned.contains_key(&h) {
                if let Some(c) = self.civic.cars.owned.remove(&id) {
                    self.civic.cars.owned.insert(h, c);
                    parts.push("their car".into());
                }
            }
        }
        // Tell the family, and the town.
        // Small sums that reach the dead later pass on quietly.
        if heirs.is_empty() {
            if money >= 1000.0 || !parts.is_empty() {
                let th = self.town_hall();
                let also = if parts.is_empty() { String::new() } else { format!(", and Town Hall now runs {}", parts.join(", ")) };
                self.log("estate_unclaimed", id, None, Some(th), format!("{name} left no family: their ${money:.0} went to Town Hall{also}."), json!({"amount": money}));
            }
            return;
        }
        if money < 1000.0 && parts.len() <= 1 {
            return;
        }
        let names: Vec<String> = heirs.iter().map(|h| self.name(*h)).collect();
        let what = parts.join(", ");
        for h in &heirs {
            if let Some(a) = self.agents.get_mut(h) {
                a.remember(format!("I inherited from {name}: {what}."));
            }
        }
        let taxed = if tax >= 1.0 { format!(" (the town took ${tax:.0} in inheritance tax)") } else { String::new() };
        let split = if heirs.len() > 1 { " between them" } else { "" };
        self.log("inheritance", heirs[0], Some(id), None, format!("{} inherited from {name}{split}: {what}{taxed}.{lover_note}", names.join(" and "), ), json!({"from": id, "heirs": heirs, "money": money - tax, "tax": tax}));
    }

    /// A romance ends when one of the pair dies: the bond becomes a fond
    /// memory, so nobody celebrates anniversaries with the dead.
    pub(super) fn end_dead_romances(&mut self) {
        let dead = |w: &World, x: AgentId| w.agents.get(&x).map(|a| !a.alive()).unwrap_or(true);
        let ks: Vec<(AgentId, AgentId)> = self.rels.iter().filter(|(_, r)| matches!(r.bond, Bond::Dating | Bond::Engaged | Bond::Married) && (dead(self, r.a) || dead(self, r.b))).map(|(k, _)| *k).collect();
        for k in ks {
            if let Some(r) = self.rels.get_mut(&k) {
                r.bond = Bond::Friend;
            }
            self.dirty_rels.insert(k);
            for (x, y) in [(k.0, k.1), (k.1, k.0)] {
                if let Some(a) = self.agents.get_mut(&x) {
                    if a.alive() {
                        if a.partner == Some(y) {
                            a.partner = None;
                        }
                        if a.spouse == Some(y) {
                            a.spouse = None;
                        }
                    }
                }
            }
        }
    }

    /// Correct an estate settled under the old rules, where a boyfriend or
    /// girlfriend got everything ahead of the children. They keep a small
    /// keepsake; the rest goes to the children, kept for them until 18, and
    /// Town Hall runs the company while they're young.
    pub fn redo_estate(&mut self, dead: AgentId, from: AgentId, money: f64, shares: &BTreeMap<u64, u64>, business: Option<u64>) -> Result<String, String> {
        if self.agents.get(&dead).map(|a| a.alive()).unwrap_or(true) {
            return Err("that person isn't dead".into());
        }
        let kids: Vec<AgentId> = self.heirs_of(dead).into_iter().filter(|h| *h != from).collect();
        if kids.is_empty() {
            return Err("no other heirs to give it to".into());
        }
        let (dn, fname) = (self.name(dead), self.name(from));
        // Money: they keep the keepsake; the rest is taken back.
        let keep = money * PARTNER_SHARE;
        let want = (money - keep).max(0.0);
        let cash = self.agents.get(&from).map(|a| a.money.max(0.0)).unwrap_or(0.0);
        let from_cash = cash.min(want);
        if let Some(a) = self.agents.get_mut(&from) {
            a.money -= from_cash;
        }
        let from_bank = self.take_savings(from, want - from_cash);
        let back = from_cash + from_bank;
        let each = back / kids.len() as f64;
        for k in &kids {
            if self.agents.get(k).map(|a| a.is_adult()).unwrap_or(true) {
                *self.bank.deposits.entry(*k).or_default() += each;
            } else {
                *self.civic.child_trust.entry(*k).or_default() += each;
            }
        }
        // Shares go to the children, split equally.
        let mut moved = 0u64;
        for (bid, n) in shares {
            let have = self.civic.exchange.holdings.get(&from).and_then(|h| h.get(bid)).copied().unwrap_or(0);
            let n = (*n).min(have);
            if n == 0 {
                continue;
            }
            self.change_holding(from, *bid, -(n as i64), 0.0);
            let k = kids.len() as u64;
            for (j, h) in kids.iter().enumerate() {
                let part = n / k + if (j as u64) < n % k { 1 } else { 0 };
                if part > 0 {
                    self.change_holding(*h, *bid, part as i64, 0.0);
                }
            }
            moved += n;
        }
        // The company: they step out; the children own it, Town Hall runs it
        // until the oldest is grown up.
        let mut bnote = String::new();
        if let Some(b) = business {
            if let Some(bz) = self.businesses.get_mut(&b) {
                bz.founders.retain(|f| *f != from);
                let (bn, place) = (bz.name.clone(), bz.place);
                if let Some(a) = self.agents.get_mut(&from) {
                    if a.business == Some(b) {
                        a.business = None;
                    }
                }
                if self.agents.get(&from).map(|a| a.workplace == Some(place)).unwrap_or(false) {
                    let a = self.agents[&from].clone();
                    let job = self.town_job(&a);
                    if let Some(x) = self.agents.get_mut(&from) {
                        x.workplace = Some(job);
                    }
                }
                self.civic.business_heirs.insert(b, kids.clone());
                bnote = format!(", and {bn} (run by Town Hall until the oldest turns 18, its profits shared equally)");
            }
        }
        let names: Vec<String> = kids.iter().map(|k| self.name(*k)).collect();
        if let Some(a) = self.agents.get_mut(&from) {
            a.remember(format!("Town Hall corrected {dn}'s estate: their children get it. I keep ${keep:.0} to remember them by."));
            a.mood = (a.mood - 0.1).max(0.0);
        }
        for k in &kids {
            if let Some(a) = self.agents.get_mut(k) {
                a.remember(format!("Town Hall made sure we got what {dn} left us."));
            }
        }
        let text = format!("Town Hall corrected {dn}'s estate: their children {} get ${back:.0} (kept for them until they turn 18), {moved} shares{bnote}. {fname}, who {dn} was seeing, keeps ${keep:.0} to remember them by.", names.join(", "));
        self.log("estate_corrected", kids[0], Some(dead), None, text.clone(), json!({"from": from, "kids": kids, "money": back, "shares": moved, "kept": keep}));
        Ok(text)
    }
}
