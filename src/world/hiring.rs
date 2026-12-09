//! Who a venture hires when Eden has nobody free: the owner (its CEO)
//! decides. Some will pay to bring workers in from outside town; others
//! would rather keep the jobs for Eden and wait. They review it every six
//! months. All rule-based, no AI calls.

use super::*;
use serde_json::json;

/// What the owner pays to bring one worker in from outside (travel, moving).
const RELOCATION: f64 = 2_000.0;
/// How often an owner rethinks the choice.
const REVIEW_YEARS: f64 = 0.5;

impl World {
    /// Called when a venture is short-staffed and no local could be hired.
    pub(super) fn owner_hiring_choice(&mut self, i: usize, want: usize) {
        let now = self.year;
        let v = &self.civic.ventures.list[i];
        let (owner, n, opened) = (v.owner, v.staff.len(), v.opened);
        if n >= want || now < v.freeze_until || !self.agents.get(&owner).map(|a| a.alive()).unwrap_or(false) {
            return;
        }
        // Tech companies recruit from wherever the talent is: one that was
        // keeping its jobs local rethinks it straight away.
        let tech = v.kind == super::ventures::VentureKind::Tech;
        if v.hire_policy.is_empty() || now - v.policy_at > REVIEW_YEARS || (tech && v.hire_policy == "local") {
            self.decide_hire_policy(i, want);
        }
        // Doors open a month with nobody at all on staff: even an owner who
        // wanted to keep jobs local brings someone in rather than run it empty.
        let empty = n == 0 && opened.map(|o| now - o > 30.0 / 365.0).unwrap_or(false);
        if empty && self.civic.ventures.list[i].hire_policy != "outside" {
            let vm = &mut self.civic.ventures.list[i];
            vm.hire_policy = "outside".into();
            vm.policy_at = now;
            let (vn, pl) = (vm.name.clone(), vm.place);
            let on = self.name(owner);
            if let Some(a) = self.agents.get_mut(&owner) {
                a.remember(format!("{vn} has had nobody working there for a month. I'm bringing people in from outside."));
            }
            self.log("hire_policy", owner, None, pl, format!("{on} gave up waiting for Eden people: {vn} has run a month with no staff, so they'll recruit from outside and pay each move (${RELOCATION:.0})."), json!({"policy": "outside", "open": want, "empty": true}));
        }
        if self.civic.ventures.list[i].hire_policy != "outside" || !chance(0.35) {
            return;
        }
        // The owner pays the move: cash first, then savings.
        let cash = self.agents[&owner].money.max(0.0);
        if cash + self.savings_of(owner) < RELOCATION {
            return;
        }
        let from_cash = cash.min(RELOCATION);
        if let Some(a) = self.agents.get_mut(&owner) {
            a.money -= from_cash;
        }
        if from_cash < RELOCATION {
            self.take_savings(owner, RELOCATION - from_cash);
        }
        self.hire_venture_from_outside(i);
    }

    fn decide_hire_policy(&mut self, i: usize, want: usize) {
        let now = self.year;
        let v = self.civic.ventures.list[i].clone();
        let Some(a) = self.agents.get(&v.owner) else { return };
        let t = &a.traits;
        let wealth = a.money.max(0.0) + self.savings_of(v.owner);
        let open = want - v.staff.len();
        let short = open as f64 / want.max(1) as f64;
        // Open-minded, results-driven owners with jobs going begging look
        // outside; anxious or tight-pocketed ones keep it local and wait.
        let score = 0.35 * t.openness as f64 + 0.6 * short + 0.2 * t.conscientiousness as f64 - 0.3 * t.neuroticism as f64 + rf(-0.15, 0.15) as f64;
        let tech = v.kind == super::ventures::VentureKind::Tech;
        // Tech companies are always open to outside hires, as long as the
        // owner can pay for at least a couple of moves.
        let afford = if tech { wealth > RELOCATION * 2.0 } else { wealth > RELOCATION * open as f64 * 3.0 };
        let policy = if afford && (tech || score > 0.55) { "outside" } else { "local" };
        let first = v.hire_policy.is_empty();
        let changed = v.hire_policy != policy;
        let vm = &mut self.civic.ventures.list[i];
        vm.hire_policy = policy.to_string();
        vm.policy_at = now;
        if !first && !changed {
            return;
        }
        let on = self.name(v.owner);
        let jobs = if open == 1 { "1 job".to_string() } else { format!("{open} jobs") };
        let text = if policy == "outside" && tech {
            format!("{on}, who runs {}, is recruiting from outside Eden: {jobs} unfilled, and a tech company hires talent wherever it is. They'll pay each newcomer's move (${RELOCATION:.0}).", v.name)
        } else if policy == "outside" {
            format!("{on}, who runs {}, decided to recruit from outside Eden: {jobs} unfilled and nobody in town free. They'll pay each newcomer's move (${RELOCATION:.0}).", v.name)
        } else if !afford {
            format!("{on}, who runs {}, will hire only from Eden for now — {jobs} unfilled, but bringing people in from outside costs more than they want to spend.", v.name)
        } else {
            format!("{on}, who runs {}, decided to keep its jobs for Eden people and wait for someone local to come free — {jobs} unfilled.", v.name)
        };
        if let Some(a) = self.agents.get_mut(&v.owner) {
            a.remember(if policy == "outside" {
                format!("I couldn't find anyone in Eden for {}, so I'm bringing workers in from outside.", v.name)
            } else {
                format!("I'd rather {} hired Eden people, even if it means waiting.", v.name)
            });
        }
        self.log("hire_policy", v.owner, None, v.place, text, json!({"venture": v.id, "policy": policy, "open": open, "score": score}));
    }
}
