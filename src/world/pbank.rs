//! Private banks: a bank someone in Eden built as a venture takes savings,
//! pays more interest than the town's Eden Savings Bank, and lends most of
//! what it holds. It earns the spread; bad loans eat into it. A bank whose
//! losses outrun its buffer fails, and its savers lose part of their money.
//! People choose where to save by the rate, who runs the bank and how
//! careful they are. All rule-based, no AI calls.

use super::ventures::{Stage, Venture};
use super::*;
use serde_json::json;

/// What a private bank charges its borrowers, per year.
const LOAN_RATE: f64 = 0.10;
/// Share of deposits a private bank lends out.
const LEND_SHARE: f64 = 0.7;
/// Smallest town balance worth moving.
const MIN_MOVE: f64 = 2_000.0;
/// What money a bank can't lend earns, invested outside Eden (as the town bank does).
const IDLE_RATE: f64 = 0.02;
/// How much Eden's people and firms will borrow from private banks, per resident.
const LOAN_DEMAND: f64 = 10_000.0;
/// What a bank keeps between its savers' rate and what its money earns.
const MARGIN: f64 = 0.005;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PrivBank {
    pub accounts: BTreeMap<AgentId, f64>,
    /// Interest paid on savings, per year.
    pub rate: f64,
    /// Out on loan right now.
    pub lent: f64,
    /// The bank's own buffer against bad loans.
    pub reserve: f64,
    pub interest_paid: f64,
    pub loan_income: f64,
    pub bad_loans: f64,
    /// Profit waiting to be counted in the venture's takings.
    pub pending: f64,
    pub failed: Option<f64>,
    #[serde(default)]
    pub savers_ever: u32,
}

impl PrivBank {
    pub fn total(&self) -> f64 {
        self.accounts.values().sum()
    }
}

/// A bank (not a fund) built as a venture.
pub fn is_private_bank(v: &Venture) -> bool {
    v.custom.as_ref().map(|c| c.category == "finance" && (c.what.to_lowercase().contains("bank") || v.name.to_lowercase().contains("bank"))).unwrap_or(false)
}

impl World {
    /// Everything someone has saved in private banks.
    pub(super) fn private_savings_of(&self, id: AgentId) -> f64 {
        self.civic.pbanks.values().filter(|b| b.failed.is_none()).filter_map(|b| b.accounts.get(&id)).sum()
    }

    /// Every account someone holds: the town bank first, then each private bank.
    pub fn accounts_of(&self, id: AgentId) -> Vec<(String, f64)> {
        let mut out = vec![];
        if let Some(d) = self.bank.deposits.get(&id).filter(|d| **d >= 1.0) {
            out.push(("Eden Savings Bank".to_string(), *d));
        }
        for (vid, b) in self.civic.pbanks.iter().filter(|(_, b)| b.failed.is_none()) {
            if let Some(d) = b.accounts.get(&id).filter(|d| **d >= 1.0) {
                let name = self.civic.ventures.list.iter().find(|v| v.id == *vid).map(|v| v.name.clone()).unwrap_or_else(|| "a private bank".into());
                out.push((name, *d));
            }
        }
        out
    }

    /// Take up to `amt` from someone's savings: the town bank first, then
    /// their private accounts. Returns what was taken.
    pub(super) fn take_savings(&mut self, id: AgentId, amt: f64) -> f64 {
        let mut owed = amt.max(0.0);
        if let Some(d) = self.bank.deposits.get_mut(&id) {
            let t = owed.min(d.max(0.0));
            *d -= t;
            owed -= t;
        }
        for b in self.civic.pbanks.values_mut().filter(|b| b.failed.is_none()) {
            if owed <= 0.0 {
                break;
            }
            if let Some(d) = b.accounts.get_mut(&id) {
                let t = owed.min(d.max(0.0));
                *d -= t;
                owed -= t;
                if *d < 1.0 {
                    b.accounts.remove(&id);
                }
            }
        }
        amt.max(0.0) - owed
    }

    /// Profit a private bank made since it was last counted.
    pub(super) fn collect_bank_profit(&mut self, vid: u64) -> f64 {
        self.civic.pbanks.get_mut(&vid).map(|b| std::mem::take(&mut b.pending)).unwrap_or(0.0)
    }

    /// Daily: every private bank pays its savers, lends, takes its losses,
    /// and people decide where to keep their money.
    pub(super) fn pbanks_day(&mut self) {
        let banks: Vec<usize> = (0..self.civic.ventures.list.len()).filter(|i| {
            let v = &self.civic.ventures.list[*i];
            v.stage == Stage::Open && is_private_bank(v)
        }).collect();
        // Eden only borrows so much: the banks share it by their size.
        let pop = self.agents.values().filter(|a| a.alive()).count() as f64;
        let all: f64 = banks.iter().filter_map(|i| self.civic.pbanks.get(&self.civic.ventures.list[*i].id)).filter(|b| b.failed.is_none()).map(|b| b.total()).sum();
        for &i in &banks {
            let mine = self.civic.pbanks.get(&self.civic.ventures.list[i].id).map(|b| b.total()).unwrap_or(0.0);
            let demand = pop * LOAN_DEMAND * mine / all.max(1.0);
            self.pbank_step(i, demand);
        }
        self.choose_banks(&banks);
    }

    fn pbank_step(&mut self, i: usize, demand: f64) {
        let v = self.civic.ventures.list[i].clone();
        let owner_alive = self.agents.get(&v.owner).map(|a| a.alive()).unwrap_or(false);
        let (open, consc) = self.agents.get(&v.owner).map(|a| (a.traits.openness as f64, a.traits.conscientiousness as f64)).unwrap_or((0.5, 0.5));
        // Skill at picking borrowers: the staff's leadership, or nobody's.
        let skill = if v.staff.is_empty() {
            0.0
        } else {
            v.staff.iter().filter_map(|s| self.agents.get(s)).map(|a| a.talents.get("leadership").copied().unwrap_or(0.0) as f64).sum::<f64>() / v.staff.len() as f64
        };
        let b = self.civic.pbanks.entry(v.id).or_default();
        if b.failed.is_some() {
            return;
        }
        if b.rate == 0.0 {
            b.rate = (0.02 + 0.01 * open).clamp(0.018, 0.035);
        }
        // Interest to living savers.
        let mut paid = 0.0;
        let mut earned: Vec<(AgentId, f64)> = Vec::new();
        for (id, bal) in b.accounts.iter_mut() {
            let i = *bal * b.rate / 365.0;
            *bal += i;
            paid += i;
            earned.push((*id, i));
        }
        let total = b.total();
        b.lent = (total * LEND_SHARE).min(demand);
        let idle = total - b.lent;
        let income = (b.lent * LOAN_RATE + idle * IDLE_RATE) / 365.0;
        // Bad loans: an ordinary trickle, worse with no skilled staff and a
        // careless owner, and now and then a borrower who takes a lot down.
        let trickle = b.lent * (0.006 + 0.02 * (1.0 - skill).max(0.0) + 0.01 * (1.0 - consc)) / 365.0;
        let shock = if chance(0.0006 * (1.5 - consc)) { b.lent * rf(0.02, 0.12) as f64 } else { 0.0 };
        let loss = trickle + shock;
        // The owner sets the rate to what the bank can afford to pay: a bank
        // flooded with money it can't lend has to pay less. Bolder owners
        // shave the margin a little.
        if total > 1_000.0 {
            let afford = (b.lent * LOAN_RATE + idle * IDLE_RATE - trickle * 365.0) / total - MARGIN + 0.004 * (open - 0.5);
            b.rate += (afford.clamp(0.012, 0.035) - b.rate) * 0.02;
        }
        let net = income - paid - loss;
        b.interest_paid += paid;
        b.loan_income += income;
        b.bad_loans += loss;
        if net > 0.0 {
            // Half stays as buffer until it covers 8% of savings.
            let keep = if b.reserve < total * 0.08 { net * 0.5 } else { 0.0 };
            b.reserve += keep;
            b.pending += net - keep;
        } else {
            b.reserve += net;
        }
        let reserve = b.reserve;
        for (id, i) in earned {
            if let Some(a) = self.agents.get_mut(&id) {
                a.note_income("savings interest", i);
            }
        }
        let on = self.name(v.owner);
        if shock > 0.0 {
            self.log("bank_bad_loan", v.owner, None, v.place, format!("A big borrower of {} couldn't pay: ${:.0}k of loans went bad.", v.name, shock / 1000.0), json!({"venture": v.id, "lost": shock}));
            self.feel(v.owner, "anxious");
            // Nervous savers pull their money out.
            let accts: Vec<(AgentId, f64)> = self.civic.pbanks[&v.id].accounts.iter().map(|(k, v)| (*k, *v)).collect();
            let mut fled = 0.0;
            for (id, bal) in accts {
                let neuro = self.agents.get(&id).map(|a| a.traits.neuroticism as f64).unwrap_or(0.5);
                if id != v.owner && chance(0.6 * neuro) {
                    self.civic.pbanks.get_mut(&v.id).unwrap().accounts.remove(&id);
                    *self.bank.deposits.entry(id).or_default() += bal;
                    fled += bal;
                }
            }
            if fled >= 10_000.0 {
                self.log("bank_run", v.owner, None, v.place, format!("Word of bad loans at {} got round: savers pulled ${:.0}k out and took it back to Eden Savings Bank.", v.name, fled / 1000.0), json!({"venture": v.id, "withdrawn": fled}));
            }
        }
        if reserve >= 0.0 {
            return;
        }
        // The owner covers a hole in the buffer if they can.
        let gap = -reserve;
        let covered = if owner_alive { self.pay_from(v.owner, gap) } else { 0.0 };
        let b = self.civic.pbanks.get_mut(&v.id).unwrap();
        b.reserve += covered;
        let total = b.total();
        if b.reserve >= 0.0 || -b.reserve < total * 0.03 {
            if covered >= 5_000.0 {
                self.log("bank_rescue", v.owner, None, v.place, format!("{on} put ${:.0}k of their own money into {} to cover bad loans.", covered / 1000.0, v.name), json!({"venture": v.id, "amount": covered}));
            }
            return;
        }
        // It fails: what's left is shared out and goes back to the town bank.
        let hole = -b.reserve;
        let keep = ((total - hole) / total.max(1.0)).clamp(0.0, 1.0);
        let accts = std::mem::take(&mut b.accounts);
        b.failed = Some(self.year);
        b.reserve = 0.0;
        b.lent = 0.0;
        b.pending = 0.0;
        let mut lost = 0.0;
        for (id, bal) in &accts {
            *self.bank.deposits.entry(*id).or_default() += bal * keep;
            lost += bal * (1.0 - keep);
            if let Some(a) = self.agents.get_mut(id) {
                a.remember(format!("{} went bust. I got back {:.0} cents on the dollar.", v.name, keep * 100.0));
                a.mood = lift(a.mood, -0.2);
            }
            self.feel(*id, "angry");
        }
        let n = accts.len();
        self.log("bank_failed", v.owner, None, v.place, format!("{} failed: its bad loans outran its buffer. {n} savers got back {:.0}% of their money (${:.0}k lost) through Eden Savings Bank.", v.name, keep * 100.0, lost / 1000.0), json!({"venture": v.id, "savers": n, "lost": lost, "kept": keep}));
        if let Some(a) = self.agents.get_mut(&v.owner) {
            a.remember(format!("My bank, {}, failed. People trusted me with their savings.", v.name));
        }
        self.feel(v.owner, "ashamed");
    }

    /// Now and then a saver weighs moving money between the town bank and a
    /// private one: a better rate, a banker they like, friends who work
    /// there; careful and anxious people stay with the safe town bank.
    fn choose_banks(&mut self, banks: &[usize]) {
        let open: Vec<(u64, AgentId, String, Option<u32>, Vec<AgentId>, f64)> = banks.iter().filter_map(|&i| {
            let v = &self.civic.ventures.list[i];
            let b = self.civic.pbanks.get(&v.id)?;
            b.failed.is_none().then(|| (v.id, v.owner, v.name.clone(), v.place, v.staff.clone(), b.rate))
        }).collect();
        if open.is_empty() {
            return;
        }
        self.leave_banks(&open);
        let savers: Vec<AgentId> = self.bank.deposits.iter().filter(|(_, d)| **d >= MIN_MOVE).map(|(k, _)| *k).collect();
        for id in savers {
            let Some(a) = self.agents.get(&id) else { continue };
            if !a.alive() || !a.is_adult() || !chance(0.0015) {
                continue;
            }
            let t = &a.traits;
            let (o, c, n) = (t.openness as f64, t.conscientiousness as f64, t.neuroticism as f64);
            let family = |x: AgentId| x == id || a.spouse == Some(x) || a.partner == Some(x);
            // Careful savers don't keep it all in one place: a bank already holding much of
            // their savings counts for less, so the next move tends to open a new account.
            let total = self.savings_of(id).max(1.0);
            let spread = 0.6 + 0.8 * (c + n) / 2.0;
            let best = open.iter().map(|(vid, owner, _, _, staff, rate)| {
                let held = self.civic.pbanks.get(vid).and_then(|b| b.accounts.get(&id)).copied().unwrap_or(0.0) / total;
                if held >= 0.6 {
                    return (*vid, f64::MIN);
                }
                let trust = self.rels.get(&key(id, *owner)).map(|r| r.affinity as f64).unwrap_or(0.0);
                let friends = staff.iter().filter(|s| self.rels.get(&key(id, **s)).map(|r| r.affinity > 0.4).unwrap_or(false)).count() as f64;
                let s = (rate - super::bank::SAVINGS_RATE) * 40.0 + 0.5 * trust + 0.15 * friends.min(2.0) + 0.3 * o - 0.35 * c - 0.3 * n + if family(*owner) || staff.contains(&id) { 0.8 } else { 0.0 } - spread * held + rf(-0.2, 0.2) as f64;
                (*vid, s)
            }).max_by(|x, y| x.1.total_cmp(&y.1));
            let Some((vid, score)) = best else { continue };
            if score < 0.3 {
                continue;
            }
            let have = self.bank.deposits.get(&id).copied().unwrap_or(0.0);
            let held = self.civic.pbanks.get(&vid).and_then(|b| b.accounts.get(&id)).copied().unwrap_or(0.0);
            let amt = (have * rf(0.3, 0.7) as f64).min(total * 0.6 - held).floor();
            if amt < 500.0 {
                continue;
            }
            self.take_savings(id, amt);
            let b = self.civic.pbanks.get_mut(&vid).unwrap();
            let new = !b.accounts.contains_key(&id);
            *b.accounts.entry(id).or_default() += amt;
            if new {
                b.savers_ever += 1;
            }
            let rate = b.rate;
            let (_, _, bname, place, _, _) = open.iter().find(|x| x.0 == vid).unwrap().clone();
            if let Some(a) = self.agents.get_mut(&id) {
                a.remember(format!("I moved ${amt:.0} of my savings to {bname} for {:.1}% interest.", rate * 100.0));
            }
            if new {
                let who = self.name(id);
                let n_acc = self.accounts_of(id).len();
                self.log("bank_account", id, None, place, format!("{who} opened an account at {bname} with ${amt:.0} — their {} bank account.", ordinal(n_acc)), json!({"venture": vid, "amount": amt, "accounts": n_acc}));
            } else if amt >= 10_000.0 {
                let who = self.name(id);
                self.log("bank_switch", id, None, place, format!("{who} moved ${:.0}k of savings from Eden Savings Bank to {bname} ({:.1}% a year against the town's {:.1}%).", amt / 1000.0, rate * 100.0, super::bank::SAVINGS_RATE * 100.0), json!({"venture": vid, "amount": amt}));
            }
        }
    }

    /// Savers in a private bank weigh it again now and then: if the rate has
    /// fallen or the bank looks shaky, they take their money back to the town.
    fn leave_banks(&mut self, open: &[(u64, AgentId, String, Option<u32>, Vec<AgentId>, f64)]) {
        for (vid, owner, bname, place, staff, rate) in open {
            let Some(b) = self.civic.pbanks.get(vid) else { continue };
            let total = b.total();
            let shaky = (-b.reserve / total.max(1.0)).max(0.0) * 30.0;
            let accts: Vec<(AgentId, f64)> = b.accounts.iter().map(|(k, x)| (*k, *x)).collect();
            for (id, bal) in accts {
                if !chance(0.0015) {
                    continue;
                }
                let Some(a) = self.agents.get(&id) else { continue };
                if !a.alive() || id == *owner || a.spouse == Some(*owner) || a.partner == Some(*owner) || staff.contains(&id) {
                    continue;
                }
                let t = &a.traits;
                let trust = self.rels.get(&key(id, *owner)).map(|r| r.affinity as f64).unwrap_or(0.0);
                let s = (rate - super::bank::SAVINGS_RATE) * 40.0 + 0.5 * trust + 0.3 * t.openness as f64 - 0.35 * t.conscientiousness as f64 - 0.3 * t.neuroticism as f64 - shaky + rf(-0.2, 0.2) as f64;
                if s >= 0.0 {
                    continue;
                }
                let amt = (bal * rf(0.5, 1.0) as f64).floor();
                self.take_from_pbank(*vid, id, amt);
                *self.bank.deposits.entry(id).or_default() += amt;
                if let Some(a) = self.agents.get_mut(&id) {
                    a.remember(format!("I moved ${amt:.0} back from {bname} to Eden Savings Bank."));
                }
                if amt >= 10_000.0 {
                    let who = self.name(id);
                    self.log("bank_switch", id, None, *place, format!("{who} moved ${:.0}k of savings out of {bname} and back to Eden Savings Bank ({:.1}% there now against the town's {:.1}%).", amt / 1000.0, rate * 100.0, super::bank::SAVINGS_RATE * 100.0), json!({"venture": vid, "amount": -amt}));
                }
            }
        }
    }

    fn take_from_pbank(&mut self, vid: u64, id: AgentId, amt: f64) {
        if let Some(b) = self.civic.pbanks.get_mut(&vid) {
            if let Some(d) = b.accounts.get_mut(&id) {
                *d -= amt;
                if *d < 1.0 {
                    b.accounts.remove(&id);
                }
            }
        }
    }

    pub fn pbanks_json(&self) -> serde_json::Value {
        let list: Vec<serde_json::Value> = self.civic.pbanks.iter().map(|(vid, b)| {
            let v = self.civic.ventures.list.iter().find(|v| v.id == *vid);
            let mut top: Vec<(String, f64)> = b.accounts.iter().map(|(k, x)| (self.name(*k), *x)).collect();
            top.sort_by(|a, b| b.1.total_cmp(&a.1));
            top.truncate(5);
            json!({"venture": vid, "name": v.map(|v| v.name.clone()), "owner": v.map(|v| self.name(v.owner)), "rate": b.rate, "deposits": b.total(), "savers": b.accounts.len(), "savers_ever": b.savers_ever,
                   "lent": b.lent, "reserve": b.reserve, "interest_paid": b.interest_paid, "loan_income": b.loan_income, "bad_loans": b.bad_loans, "failed": b.failed,
                   "top_savers": top.iter().map(|t| json!({"name": t.0, "balance": t.1})).collect::<Vec<_>>()})
        }).collect();
        json!(list)
    }
}

fn ordinal(n: usize) -> &'static str {
    match n { 1 => "first", 2 => "second", 3 => "third", 4 => "fourth", _ => "fifth" }
}
