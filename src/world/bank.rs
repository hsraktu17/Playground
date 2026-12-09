//! Eden Savings Bank, chartered by Town Hall. Beings with spare cash deposit
//! it and earn interest; anyone short of money (or saving for a restaurant or
//! a shop) can apply for a loan. Approval depends on income, karma, existing
//! debt and past defaults. Repayments come out of wages daily; months of
//! missed payments end in default. The bank's spread (loan rate minus savings
//! rate) is its profit; if its reserves run low it stops lending.

use super::*;
use serde_json::json;

pub const SAVINGS_RATE: f64 = 0.015; // per year, on the first $20k
const BIG_BALANCE: f64 = 20000.0;
const BIG_RATE: f64 = 0.005;
/// Idle reserves are invested in local business lending.
const INVEST_RATE: f64 = 0.02;
pub const BASE_LOAN_RATE: f64 = 0.09;
const CHARTER_CAPITAL: f64 = 5000.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Loan {
    pub id: u64,
    pub borrower: AgentId,
    pub principal: f64,
    pub balance: f64,
    pub rate: f64,
    pub daily_payment: f64,
    pub taken: f64,
    pub purpose: String,
    #[serde(default)]
    pub missed: u32,
    #[serde(default)]
    pub total: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Bank {
    #[serde(default)]
    pub open: bool,
    #[serde(default)]
    pub deposits: BTreeMap<AgentId, f64>,
    #[serde(default)]
    pub loans: Vec<Loan>,
    #[serde(default)]
    pub equity: f64,
    #[serde(default)]
    pub next_loan: u64,
    #[serde(default)]
    pub interest_paid: f64,
    #[serde(default)]
    pub interest_earned: f64,
    #[serde(default)]
    pub defaults: BTreeMap<AgentId, u32>,
    #[serde(default)]
    pub written_off: f64,
    #[serde(default)]
    pub repaid: u32,
    #[serde(default)]
    pub rejected: u32,
    #[serde(default)]
    pub last_ask: BTreeMap<AgentId, f64>,
    #[serde(default)]
    pub invest_income: f64,
    /// Town Hall's borrowing.
    #[serde(default)]
    pub town_loan: Option<TownLoan>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TownLoan {
    pub balance: f64,
    pub rate: f64,
    pub daily_payment: f64,
    pub taken: f64,
    /// Everything borrowed over the life of this loan.
    pub borrowed: f64,
    #[serde(default)]
    pub missed: u32,
    #[serde(default)]
    pub last_draw: f64,
}

/// Town Hall borrows when the treasury falls below this.
pub(super) const TOWN_BORROW_BELOW: f64 = 8000.0;
/// The most Town Hall may owe the bank.
const TOWN_DEBT_CAP: f64 = 40000.0;
/// Town Hall borrows cheaper than a person: the rate the bank charges it.
const TOWN_RATE: f64 = 0.06;
/// Town loans are repaid over this many days.
const TOWN_TERM_DAYS: f64 = 730.0;

impl Bank {
    pub fn total_deposits(&self) -> f64 {
        self.deposits.values().sum()
    }
    pub fn total_lent(&self) -> f64 {
        self.loans.iter().map(|l| l.balance).sum()
    }
    /// Cash in the vault: deposits + capital, minus money out on loan.
    pub fn reserves(&self) -> f64 {
        self.total_deposits() + self.equity - self.total_lent() - self.town_loan.as_ref().map(|l| l.balance).unwrap_or(0.0)
    }
}

impl World {
    pub fn bank_place(&self) -> Option<u32> {
        self.places.iter().find(|p| p.kind == PlaceKind::Bank).map(|p| p.id)
    }

    pub fn savings_of(&self, id: AgentId) -> f64 {
        self.bank.deposits.get(&id).copied().unwrap_or(0.0) + self.private_savings_of(id)
    }

    pub fn debt_of(&self, id: AgentId) -> f64 {
        self.bank.loans.iter().filter(|l| l.borrower == id).map(|l| l.balance).sum()
    }

    pub(super) fn ensure_bank(&mut self) {
        self.ensure_place("Eden Savings Bank", PlaceKind::Bank);
        if !self.bank.open {
            self.bank.open = true;
            self.bank.equity = CHARTER_CAPITAL;
            self.bank.next_loan = 1;
            let place = self.bank_place();
            self.log("bank_opened", self.civic.mayor.unwrap_or(GOD_ID), None, place, format!("Eden Savings Bank opens its doors, chartered by Town Hall with ${CHARTER_CAPITAL:.0}: {:.1}% a year on savings, loans from {:.0}%.", SAVINGS_RATE * 100.0, BASE_LOAN_RATE * 100.0), json!({}));
        }
    }

    pub(super) fn daily_wage(&self, id: AgentId) -> f64 {
        let Some(a) = self.agents.get(&id) else { return 0.0 };
        if a.business.is_some() || a.workplace.is_none() {
            return 0.0;
        }
        let kind = a.workplace.and_then(|w| self.places.get(w as usize)).map(|p| p.kind);
        job_pay(kind, a) * career::rank_pay_mult(a.job_rank) * self.tech.wage_mult() * self.degree_mult(id) * self.teacher_pay_mult(id)
    }

    /// Ask for a loan. Returns true if approved (money is handed over).
    pub(super) fn apply_for_loan(&mut self, id: AgentId, amount: f64, purpose: &str) -> bool {
        if !self.bank.open || self.debt_of(id) > 0.0 || self.bank.last_ask.get(&id).map(|t| self.year - t < 30.0 / 365.0).unwrap_or(false) {
            return false;
        }
        self.bank.last_ask.insert(id, self.year);
        let Some(a) = self.agents.get(&id) else { return false };
        if !a.is_adult() || a.status != Status::Alive || a.jailed_until > self.year {
            return false;
        }
        let wage = self.daily_wage(id);
        let biz_income = if a.business.is_some() || !self.owned_by(id).is_empty() { 120.0 } else { 0.0 };
        let income = wage + biz_income;
        let defaults = self.bank.defaults.get(&id).copied().unwrap_or(0);
        let karma = a.karma as f64;
        // Can repay within ~200 days using a third of income?
        let affordable = income * 0.33 * 200.0;
        let score = 0.5 + 0.3 * karma + 0.2 * a.traits.conscientiousness as f64 - 0.4 * defaults as f64 + if amount <= affordable { 0.2 } else { -0.4 };
        let reserves = self.bank.reserves();
        let name = a.name.clone();
        let place = self.bank_place();
        if score < 0.45 || amount > reserves * 0.5 || income <= 0.0 {
            let why = if income <= 0.0 {
                "no steady income"
            } else if defaults > 0 {
                "a past default"
            } else if amount > reserves * 0.5 {
                "the bank is short of reserves"
            } else if amount > affordable {
                "it's more than their income can repay"
            } else {
                "a poor reputation in town"
            };
            self.bank.rejected += 1;
            self.log("loan_rejected", id, None, place, format!("{name} asked Eden Savings Bank for ${amount:.0} ({purpose}) and was turned down — {why}."), json!({"amount": amount, "purpose": purpose, "why": why}));
            self.feel(id, "frustrated");
            return false;
        }
        let rate = (BASE_LOAN_RATE + 0.06 * (1.0 - score.clamp(0.0, 1.0)) + 0.03 * (1.0 - karma.max(0.0))).clamp(0.08, 0.2);
        let days = (amount / (income * 0.25)).clamp(30.0, 365.0);
        let total = amount * (1.0 + rate * days / 365.0);
        let daily = total / days;
        let lid = self.bank.next_loan;
        self.bank.next_loan += 1;
        self.bank.loans.push(Loan { id: lid, borrower: id, principal: amount, balance: total, rate, daily_payment: daily, taken: self.year, purpose: purpose.into(), missed: 0, total });
        if let Some(a) = self.agents.get_mut(&id) {
            a.money += amount;
            a.remember(format!("I borrowed ${amount:.0} from the bank for {purpose}."));
        }
        self.log(
            "loan_approved",
            id,
            None,
            place,
            format!("Eden Savings Bank lent {name} ${amount:.0} for {purpose} at {:.0}% — ${daily:.0} a day for {days:.0} days.", rate * 100.0),
            json!({"amount": amount, "rate": rate, "days": days, "purpose": purpose}),
        );
        self.feel(id, "hopeful");
        true
    }

    /// Daily: interest, saving habits, loan requests, repayments, defaults.
    pub(super) fn bank_day(&mut self) {
        if !self.bank.open {
            return;
        }
        let place = self.bank_place();
        // Interest on savings, paid from the bank's capital.
        let mut paid = 0.0;
        let mut earned: Vec<(AgentId, f64)> = Vec::new();
        for (id, v) in self.bank.deposits.iter_mut() {
            let i = (v.min(BIG_BALANCE) * SAVINGS_RATE + (*v - BIG_BALANCE).max(0.0) * BIG_RATE) / 365.0;
            *v += i;
            paid += i;
            earned.push((*id, i));
        }
        for (id, i) in earned {
            if let Some(a) = self.agents.get_mut(&id) {
                a.note_income("savings interest", i);
            }
        }
        let invest = self.bank.reserves().max(0.0) * INVEST_RATE / 365.0;
        self.bank.equity += invest - paid;
        self.bank.invest_income += invest;
        self.bank.interest_paid += paid;

        // Staff the bank with careful people who'd like a change.
        if let Some(bp) = place {
            let staff = self.agents.values().filter(|a| a.alive() && a.workplace == Some(bp)).count();
            if staff < 2 && chance(0.1) {
                let pick = self
                    .agents
                    .values()
                    .filter(|a| a.alive() && a.is_adult() && a.business.is_none() && a.project.is_none() && a.workplace != Some(bp))
                    .filter(|a| !self.is_official(a.id) && !self.is_venture_owner(a.id) && !self.is_company_staff(a.id) && a.workplace.map(|w| !self.civic.owners.contains_key(&w)).unwrap_or(true))
                    .filter(|a| self.job_satisfaction(a.id).map(|s| s < 0.8).unwrap_or(true))
                    .max_by(|x, y| x.traits.conscientiousness.partial_cmp(&y.traits.conscientiousness).unwrap())
                    .map(|a| a.id);
                if let Some(h) = pick {
                    let n = self.name(h);
                    if let Some(a) = self.agents.get_mut(&h) {
                        a.workplace = Some(bp);
                        a.job_rank = 0;
                        a.remember("I started work at Eden Savings Bank.".to_string());
                    }
                    self.log("hired", GOD_ID, Some(h), place, format!("Eden Savings Bank hired {n} as a teller."), json!({}));
                }
            }
        }
        let ids: Vec<AgentId> = self.agents.values().filter(|a| a.status == Status::Alive && a.is_adult()).map(|a| a.id).collect();
        for id in ids {
            let (money, consc, neuro, name) = {
                let a = &self.agents[&id];
                (a.money, a.traits.conscientiousness as f64, a.traits.neuroticism as f64, a.name.clone())
            };
            let saved = self.savings_of(id);
            // Savers keep a cash cushion and bank the rest.
            let cushion = 800.0 + 1500.0 * (1.0 - consc);
            if money > cushion * 1.5 && chance(0.1 + 0.3 * consc) {
                let amt = ((money - cushion) * (0.3 + 0.5 * consc)).floor();
                if amt >= 50.0 {
                    if let Some(a) = self.agents.get_mut(&id) {
                        a.money -= amt;
                    }
                    *self.bank.deposits.entry(id).or_default() += amt;
                    if saved == 0.0 {
                        self.log("bank_account", id, None, place, format!("{name} opened a savings account with ${amt:.0}."), json!({"amount": amt}));
                    }
                }
            }
            // Running low: withdraw savings first.
            if money < 60.0 && saved > 0.0 {
                let amt = saved.min(300.0 + rand::random::<f64>() * 200.0);
                let amt = self.take_savings(id, amt);
                if let Some(a) = self.agents.get_mut(&id) {
                    a.money += amt;
                }
                if self.bank.deposits.get(&id).map(|v| *v < 1.0).unwrap_or(false) {
                    self.bank.deposits.remove(&id);
                }
                continue;
            }
            // Broke with nothing saved: some will ask for a loan.
            if money < 30.0 && saved <= 0.0 && self.debt_of(id) == 0.0 && chance(0.15 + 0.2 * neuro) {
                let wage = self.daily_wage(id);
                let amount = (wage * rf(8.0, 20.0) as f64).clamp(150.0, 2500.0).round();
                self.apply_for_loan(id, amount, "getting through a hard month");
            }
        }

        // Repayments.
        let mut done: Vec<u64> = vec![];
        let loans: Vec<Loan> = self.bank.loans.clone();
        for l in loans {
            let alive = self.agents.get(&l.borrower).map(|a| a.status != Status::Dead).unwrap_or(false);
            let name = self.name(l.borrower);
            if !alive {
                // Debt dies with them; the bank writes it off.
                self.bank.equity -= l.balance.min(l.principal);
                self.bank.written_off += l.balance;
                done.push(l.id);
                continue;
            }
            let pay = l.daily_payment.min(l.balance);
            let cash = self.agents[&l.borrower].money;
            let savings = self.savings_of(l.borrower);
            let ok = if cash >= pay + 10.0 {
                self.agents.get_mut(&l.borrower).unwrap().money -= pay;
                true
            } else if savings >= pay {
                self.take_savings(l.borrower, pay);
                true
            } else {
                false
            };
            let lp = self.bank.loans.iter_mut().find(|x| x.id == l.id).unwrap();
            if ok {
                // Share of each payment that is interest.
                let interest = pay * (1.0 - l.principal / l.total.max(l.principal));
                lp.balance -= pay;
                lp.missed = lp.missed.saturating_sub(1);
                self.bank.interest_earned += interest;
                self.bank.equity += interest;
                if lp.balance <= 0.01 {
                    done.push(l.id);
                    self.bank.repaid += 1;
                    self.log("loan_repaid", l.borrower, None, place, format!("{name} paid off their ${:.0} loan ({}). Debt-free!", l.principal, l.purpose), json!({"amount": l.principal}));
                    self.feel(l.borrower, "proud");
                    self.karma(l.borrower, 0.03);
                }
            } else {
                lp.missed += 1;
                let missed = lp.missed;
                if missed == 10 {
                    self.log("loan_overdue", l.borrower, None, place, format!("{name} has missed ten days of loan payments; the bank sent a stern letter."), json!({"balance": l.balance}));
                    self.feel(l.borrower, "anxious");
                }
                if missed >= 45 {
                    done.push(l.id);
                    let lost = l.balance;
                    self.bank.equity -= lost.min(l.principal);
                    self.bank.written_off += lost;
                    *self.bank.defaults.entry(l.borrower).or_default() += 1;
                    self.karma(l.borrower, -0.1);
                    if let Some(a) = self.agents.get_mut(&l.borrower) {
                        a.mood = (a.mood - 0.15).max(0.0);
                        a.remember("I defaulted on my bank loan. Nobody will lend to me now.".to_string());
                    }
                    self.log("loan_default", l.borrower, None, place, format!("{name} defaulted on ${lost:.0} owed to Eden Savings Bank; their credit is ruined."), json!({"balance": lost}));
                    self.cry(l.borrower, "drowning in debt");
                }
            }
        }
        self.bank.loans.retain(|l| !done.contains(&l.id));
    }

    pub(super) fn bank_lines(&self, me: AgentId) -> String {
        let mut s = String::new();
        let saved = self.savings_of(me);
        if saved > 0.0 {
            s += &format!("You have ${saved:.0} saved at Eden Savings Bank.\n");
        }
        let debt = self.debt_of(me);
        if debt > 0.0 {
            s += &format!("You owe the bank ${debt:.0}.\n");
        }
        s
    }

    pub fn persist_bank(&self) {
        let _t = crate::db::metrics::tick_timer();
        let _ = self.db.send(DbMsg::World("bank".into(), serde_json::to_string(&self.bank).unwrap_or_default()));
    }

    pub fn town_debt(&self) -> f64 {
        self.bank.town_loan.as_ref().map(|l| l.balance).unwrap_or(0.0)
    }

    /// The treasury net of what Town Hall owes the bank.
    pub fn town_net(&self) -> f64 {
        self.civic.treasury - self.town_debt()
    }

    /// Once a day: Town Hall repays its loan, or borrows when the treasury is low.
    pub(super) fn town_loan_day(&mut self) {
        if !self.bank.open {
            return;
        }
        let place = self.bank_place();
        let mayor = self.civic.mayor.unwrap_or(GOD_ID);
        let who = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        // Repay.
        if let Some(mut l) = self.bank.town_loan.take() {
            let interest = l.balance * l.rate / 365.0;
            let due = l.daily_payment.min(l.balance + interest);
            if self.civic.treasury >= due + 200.0 {
                self.book("bank loan repayment", -due);
                l.balance = (l.balance + interest - due).max(0.0);
                self.bank.equity += interest;
                self.bank.interest_earned += interest;
                l.missed = 0;
            } else {
                l.balance += interest;
                l.missed += 1;
                if l.missed % 30 == 0 {
                    self.log("town_loan_missed", mayor, None, place, format!("Town Hall is behind on its bank loan: ${:.0} owed to Eden Savings Bank.", l.balance), json!({"balance": l.balance}));
                }
            }
            if l.balance < 1.0 {
                self.log("town_loan_repaid", mayor, None, place, format!("Town Hall paid off its loan from Eden Savings Bank (${:.0} borrowed in all).", l.borrowed), json!({"borrowed": l.borrowed}));
            } else {
                self.bank.town_loan = Some(l);
            }
        }
        // Borrow when the treasury runs low, once a month at most.
        let owed = self.town_debt();
        let last = self.bank.town_loan.as_ref().map(|l| l.last_draw).unwrap_or(-1.0);
        if self.civic.treasury >= TOWN_BORROW_BELOW || self.year - last < 30.0 / 365.0 || owed >= TOWN_DEBT_CAP {
            return;
        }
        let room = TOWN_DEBT_CAP - owed;
        let amount = (12000.0f64).min(room).min(self.bank.reserves() * 0.25).floor();
        if amount < 1000.0 {
            if chance(0.05) {
                self.log("town_loan_refused", mayor, None, place, format!("Eden Savings Bank turned down Town Hall's request for a loan — it already owes ${owed:.0}."), json!({"owed": owed}));
            }
            return;
        }
        self.book("bank loan", amount);
        let year = self.year;
        let l = self.bank.town_loan.get_or_insert(TownLoan { balance: 0.0, rate: TOWN_RATE, daily_payment: 0.0, taken: year, borrowed: 0.0, missed: 0, last_draw: year });
        l.balance += amount;
        l.borrowed += amount;
        l.last_draw = year;
        l.daily_payment = l.balance * (1.0 + l.rate * TOWN_TERM_DAYS / 365.0 / 2.0) / TOWN_TERM_DAYS;
        let (bal, daily) = (l.balance, l.daily_payment);
        self.log(
            "town_loan",
            mayor,
            None,
            place,
            format!("{who} borrowed ${amount:.0} from Eden Savings Bank to keep the town running — Town Hall now owes ${bal:.0} at {:.0}%, repaying ${daily:.0} a day.", TOWN_RATE * 100.0),
            json!({"amount": amount, "balance": bal, "daily": daily}),
        );
    }
}
