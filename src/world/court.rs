//! Eden Court. A judge, appointed by the mayor for being dependable, fair and
//! well regarded, hears the town's cases: theft, assault after a bar fight,
//! harassment, unpaid rent, unpaid alimony or child support, and the bank's
//! bad debts. Victims decide for themselves whether to go to court. Before a
//! hearing a civil case may settle; a defendant who can afford it hires a
//! lawyer. The verdict weighs the evidence, both sides' records, the lawyer
//! and the judge's own character, and a judge close to either side steps
//! aside. Sentences are repayment, fines to the treasury and, for repeat
//! offenders or those who can't pay, a few days in jail (no work, no pub).
//! The judge also rules on alimony and custody after a split.
//!
//! The bench is a Chief Justice, who always sits, and three associate judges.
//! A case goes to a judge with no tie to either side, the Chief Justice first;
//! criminal cases are heard by a panel of up to three, deciding by majority.
//! Nobody ever judges a case they are a party to.

use super::*;
use serde_json::json;

const COURTHOUSE: &str = "Eden Courthouse";
pub const ASSOCIATES: usize = 3;
pub const JAIL: &str = "Eden Jail";
pub const STATION: &str = "Eden Police Station";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Case {
    pub id: u64,
    pub kind: String,
    /// None means the town (or the bank) brings the case.
    pub plaintiff: Option<AgentId>,
    pub defendant: AgentId,
    pub claim: f64,
    pub evidence: f64,
    pub filed: f64,
    pub hearing: f64,
    /// pending, guilty, not_guilty, settled, dropped
    pub status: String,
    #[serde(default)]
    pub lawyer: Option<AgentId>,
    #[serde(default)]
    pub judge: Option<AgentId>,
    #[serde(default)]
    pub ruling: Option<String>,
    #[serde(default)]
    pub panel: Vec<AgentId>,
}

impl Case {
    fn criminal(&self) -> bool {
        matches!(self.kind.as_str(), "theft" | "assault" | "harassment" | "disorder" | "murder" | "attempted_murder")
    }
    fn label(&self) -> &'static str {
        match self.kind.as_str() {
            "theft" => "theft",
            "assault" => "assault",
            "murder" => "murder",
            "attempted_murder" => "attempted murder",
            "harassment" => "harassment",
            "disorder" => "public disorder",
            "rent" => "unpaid rent",
            "support" => "unpaid support",
            "debt" => "an unpaid bank loan",
            _ => "a dispute",
        }
    }
}

impl World {
    /// Where prisoners serve their time (the courthouse until the jail is built).
    pub fn jail(&self) -> u32 {
        self.places.iter().find(|p| p.name == JAIL).map(|p| p.id).unwrap_or_else(|| self.courthouse())
    }

    pub fn police_station(&self) -> u32 {
        self.places.iter().find(|p| p.name == STATION).map(|p| p.id).unwrap_or_else(|| self.courthouse())
    }

    /// Build a named place once.
    pub(super) fn ensure_named(&mut self, name: &str, kind: PlaceKind, opening: &str) -> bool {
        if self.places.iter().any(|p| p.name == name) {
            return false;
        }
        let id = self.places.len() as u32;
        self.places.push(Place { id, name: name.into(), kind });
        self.log("place_opened", GOD_ID, None, Some(id), opening.into(), json!({}));
        true
    }

    pub fn courthouse(&self) -> u32 {
        self.places.iter().find(|p| p.name == COURTHOUSE).map(|p| p.id).unwrap_or_else(|| self.town_hall())
    }

    pub(super) fn ensure_courthouse(&mut self) {
        if !self.places.iter().any(|p| p.name == COURTHOUSE) {
            let id = self.places.len() as u32;
            self.places.push(Place { id, name: COURTHOUSE.into(), kind: PlaceKind::Office });
            self.log("court_opened", GOD_ID, None, Some(id), "Eden Courthouse opens: from now on, disputes and crimes go before a judge.".into(), json!({}));
        }
    }

    /// The mayor and the judge hold office; nobody poaches them for other jobs.
    pub fn is_official(&self, id: AgentId) -> bool {
        self.civic.mayor == Some(id) || self.is_judge(id) || self.civic.police.contains(&id) || self.civic.utilities.power.staff.contains(&id) || self.civic.utilities.water.staff.contains(&id) || self.civic.utilities.waste.board.staff.contains(&id) || self.civic.utilities.fire.staff.contains(&id) || self.civic.transit.drivers.contains(&id) || self.civic.mill.crew.contains(&id) || self.is_teacher(id) || self.is_tech_staff(id) || self.is_venture_staff(id) || self.is_rail_staff(id) || self.is_tourism_staff(id)
    }

    pub fn in_jail(&self, id: AgentId) -> bool {
        self.agents.get(&id).map(|a| a.jailed_until > self.year).unwrap_or(false)
    }

    pub fn is_judge(&self, id: AgentId) -> bool {
        self.civic.judge == Some(id) || self.civic.associates.contains(&id)
    }

    /// Chief Justice first, then the associates.
    fn bench(&self) -> Vec<AgentId> {
        self.civic.judge.into_iter().chain(self.civic.associates.iter().copied()).filter(|j| self.agents.get(j).map(|a| a.alive()).unwrap_or(false)).collect()
    }

    fn judge_title(&self, j: AgentId) -> String {
        if self.civic.judge == Some(j) { format!("Chief Justice {}", self.name(j)) } else { format!("Judge {}", self.name(j)) }
    }

    /// Who speaks for the court in rulings.
    pub(super) fn court_voice(&self) -> String {
        match self.civic.judge {
            Some(j) if self.agents.get(&j).map(|a| a.alive()).unwrap_or(false) => format!("Chief Justice {}", self.name(j)),
            _ => "Town Hall".into(),
        }
    }

    fn judge_candidates(&self) -> Vec<(AgentId, f64)> {
        self.agents
            .values()
            .filter(|a| a.alive() && a.age_years >= 30.0 && a.age_years < 66.0 && a.business.is_none() && !self.is_official(a.id) && !self.is_company_staff(a.id) && !self.in_jail(a.id) && !self.civic.politics.council.contains(&a.id))
            .filter(|a| self.owned_by(a.id).is_empty() && self.tenancy_of(a.id).is_none() && self.civic.convictions.get(&a.id).copied().unwrap_or(0) == 0)
            .map(|a| (a.id, 0.35 * a.traits.conscientiousness as f64 + 0.25 * a.traits.agreeableness as f64 + 0.25 * a.karma as f64 + 0.25 * Self::smarts(a)))
            .collect()
    }

    fn seat_judge(&mut self, j: AgentId, chief: bool) {
        let court = self.courthouse();
        if let Some(a) = self.agents.get_mut(&j) {
            a.workplace = Some(court);
            a.job_rank = if chief { career::TOP_RANK } else { career::TOP_RANK.saturating_sub(1) };
            a.project = None;
            a.remember(if chief { "I am Eden's Chief Justice. I must be fair to everyone." } else { "I was appointed a judge of Eden. I must be fair to everyone." });
        }
        self.feel(j, "proud");
    }

    fn appoint_judge(&mut self) {
        let court = self.courthouse();
        let by = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        // The longest-serving associate steps up first.
        if !self.civic.associates.is_empty() {
            let j = self.civic.associates.remove(0);
            self.civic.judge = Some(j);
            self.seat_judge(j, true);
            let jn = self.name(j);
            self.log("judge_appointed", j, self.civic.mayor, Some(court), format!("{by} named Judge {jn} Chief Justice of Eden."), json!({"chief": true}));
            return;
        }
        let cands = self.judge_candidates();
        let Some(&(j, _)) = cands.iter().max_by(|x, y| x.1.total_cmp(&y.1)) else { return };
        let jn = self.name(j);
        self.civic.judge = Some(j);
        self.seat_judge(j, true);
        self.log("judge_appointed", j, self.civic.mayor, Some(court), format!("{by} appointed {jn} Chief Justice of Eden, for their fairness and good name."), json!({"chief": true}));
    }

    fn appoint_associate(&mut self) {
        let cands = self.judge_candidates();
        let Some(&(j, _)) = cands.iter().max_by(|x, y| x.1.total_cmp(&y.1)) else { return };
        let court = self.courthouse();
        let by = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        self.civic.associates.push(j);
        self.seat_judge(j, false);
        let jn = self.name(j);
        self.log("judge_appointed", j, self.civic.mayor, Some(court), format!("{by} appointed {jn} a judge of Eden, joining the bench."), json!({"chief": false}));
    }

    fn smarts(a: &Agent) -> f64 {
        (a.tier.smarts() + a.capability.bonus()) as f64
    }

    pub(super) fn file_case_pub(&mut self, kind: &str, plaintiff: Option<AgentId>, defendant: AgentId, claim: f64, evidence: f64) {
        self.file_case(kind, plaintiff, defendant, claim, evidence)
    }

    fn file_case(&mut self, kind: &str, plaintiff: Option<AgentId>, defendant: AgentId, claim: f64, evidence: f64) {
        if plaintiff == Some(defendant) || !self.agents.get(&defendant).map(|a| a.alive()).unwrap_or(false) {
            return;
        }
        // One open case per dispute.
        if self.civic.cases.iter().any(|c| c.status == "pending" && c.kind == kind && c.plaintiff == plaintiff && c.defendant == defendant) {
            return;
        }
        let id = self.civic.next_case;
        self.civic.next_case += 1;
        let hearing = self.year + rand::random_range(3..=14) as f64 / 365.0;
        let case = Case { id, kind: kind.into(), plaintiff, defendant, claim: claim.round(), evidence, filed: self.year, hearing, status: "pending".into(), lawyer: None, judge: None, ruling: None, panel: Vec::new() };
        let label = case.label();
        self.civic.cases.push(case);
        let dn = self.name(defendant);
        let who = match plaintiff {
            Some(p) => format!("{} took {dn} to court", self.name(p)),
            None if kind == "debt" => format!("Eden Savings Bank took {dn} to court"),
            None => format!("The town charged {dn}"),
        };
        let court = self.courthouse();
        let claim_s = if claim > 0.0 { format!(", claiming ${claim:.0}") } else { String::new() };
        self.log("case_filed", plaintiff.unwrap_or(GOD_ID), Some(defendant), Some(court), format!("{who} over {label}{claim_s}."), json!({"case": id, "kind": kind, "claim": claim}));
        self.feel(defendant, "anxious");
        if let Some(a) = self.agents.get_mut(&defendant) {
            a.remember(format!("I've been taken to court over {label}."));
        }
    }

    /// Called from World::log: some events become court cases.
    pub(super) fn court_react(&mut self, kind: &str, actor: AgentId, target: Option<AgentId>, data: &serde_json::Value) {
        let n = |k: &str| data.get(k).and_then(|v| v.as_f64()).unwrap_or(0.0);
        let wants_justice = |w: &World, v: AgentId| {
            w.agents.get(&v).map(|a| 0.15 + 0.3 * a.traits.neuroticism as f64 + 0.25 * (1.0 - a.traits.agreeableness as f64) + 0.2 * a.traits.conscientiousness as f64).unwrap_or(0.0)
        };
        match (kind, target) {
            ("theft_caught", Some(v)) => self.file_case("theft", Some(v), actor, n("amount"), 0.85),
            ("bar_fight", Some(v)) if chance(wants_justice(self, v)) => self.file_case("assault", Some(v), actor, 100.0, 0.6),
            ("jealous_fight", Some(v)) if chance(0.4 + wants_justice(self, v)) => self.file_case("assault", Some(v), actor, 300.0, 0.75),
            ("jealous_sabotage", Some(v)) if chance(0.3 + wants_justice(self, v)) => self.file_case("disorder", Some(v), actor, 500.0, 0.6),
            ("revenge", Some(v)) if chance(0.5 * wants_justice(self, v)) => self.file_case("harassment", Some(v), actor, 80.0, 0.45),
            ("evicted", Some(owner)) if chance(0.6) => self.file_case("rent", Some(owner), actor, n("rent") * 30.0, 0.95),
            ("alimony_missed" | "support_missed", Some(payee)) if n("arrears") > 100.0 && !self.civic.garnish.contains_key(&actor) && chance(0.5) => self.file_case("support", Some(payee), actor, n("arrears"), 0.95),
            ("loan_default", _) => self.file_case("debt", None, actor, n("balance"), 0.95),
            _ => {}
        }
    }

    /// Takes up to `amount` from cash, then savings. Returns what was taken.
    fn collect(&mut self, id: AgentId, amount: f64) -> f64 {
        let cash = self.agents.get(&id).map(|a| a.money.max(0.0)).unwrap_or(0.0);
        let from_cash = cash.min(amount);
        if let Some(a) = self.agents.get_mut(&id) {
            a.money -= from_cash;
        }
        let rest = amount - from_cash;
        let saved = self.savings_of(id).min(rest).max(0.0);
        if saved > 0.0 {
            self.take_savings(id, saved);
        }
        from_cash + saved
    }

    /// Once a day: appoint a judge if needed, settle or hear due cases, release prisoners.
    pub(super) fn court_day(&mut self) {
        self.ensure_courthouse();
        self.ensure_named("Royal Palace", PlaceKind::Park, "The Royal Palace on Castle Hill opens its gates: anyone may stroll its courtyards and along the bastion walls above the river.");
        self.ensure_named("Danube River Cruise", PlaceKind::Park, "The Danube River Cruise opens on Margaret Island: sightseeing boats glide past the Royal Palace, the Parliament and the lit bridges, and anyone may hop aboard on a free afternoon.");
        let court = self.courthouse();
        let judge_ok = self.civic.judge.and_then(|j| self.agents.get(&j)).map(|a| a.alive() && a.age_years < 70.0).unwrap_or(false);
        if !judge_ok {
            if let Some(j) = self.civic.judge.take() {
                if self.agents.get(&j).map(|a| a.alive()).unwrap_or(false) {
                    let jn = self.name(j);
                    self.log("judge_retired", j, None, Some(court), format!("Judge {jn} has retired from the bench."), json!({}));
                }
            }
            self.appoint_judge();
        }
        // Associates who die, grow old or land in trouble leave the bench.
        let gone: Vec<AgentId> = self.civic.associates.iter().copied().filter(|j| !self.agents.get(j).map(|a| a.alive() && a.age_years < 70.0).unwrap_or(false) || self.in_jail(*j)).collect();
        for j in gone {
            self.civic.associates.retain(|x| *x != j);
            if self.agents.get(&j).map(|a| a.alive()).unwrap_or(false) {
                let jn = self.name(j);
                self.log("judge_retired", j, None, Some(court), format!("Judge {jn} has left the bench."), json!({}));
            }
        }
        if self.civic.associates.len() < ASSOCIATES && self.civic.judge.is_some() {
            self.appoint_associate();
        }
        self.garnish_day();
        // Prisoners whose time is up walk free.
        // The dead serve no sentence.
        for a in self.agents.values_mut().filter(|a| !a.alive() && a.jailed_until > 0.0) {
            a.jailed_until = 0.0;
        }
        // Town Hall pays for prisoners' meals.
        let inmates = self.agents.values().filter(|a| a.alive() && a.jailed_until > self.year).count();
        if inmates > 0 {
            self.book("prison meals", -4.0 * inmates as f64);
        }
        let free: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.jailed_until > 0.0 && a.jailed_until <= self.year).map(|a| a.id).collect();
        for id in free {
            let n = self.name(id);
            if let Some(a) = self.agents.get_mut(&id) {
                a.jailed_until = 0.0;
                a.remember("I got out of jail. I want to do better.");
            }
            self.log("released", id, None, Some(court), format!("{n} was released from jail."), json!({}));
            self.feel(id, "hopeful");
        }
        let due: Vec<usize> = (0..self.civic.cases.len()).filter(|i| self.civic.cases[*i].status == "pending").collect();
        for i in due {
            let c = self.civic.cases[i].clone();
            let alive = |w: &World, id: AgentId| w.agents.get(&id).map(|a| a.alive()).unwrap_or(false);
            if !alive(self, c.defendant) || c.plaintiff.is_some_and(|p| !alive(self, p)) {
                self.civic.cases[i].status = "dropped".into();
                continue;
            }
            let dn = self.name(c.defendant);
            // Lawyer up, if they can afford it.
            if c.lawyer.is_none() && self.agents[&c.defendant].money + self.savings_of(c.defendant) > 1500.0 && chance(0.3) {
                // The defendant picks among the town's best speakers, not always the same one.
                let mut pool: Vec<(AgentId, f64)> = self
                    .agents
                    .values()
                    .filter(|a| a.alive() && a.is_adult() && a.id != c.defendant && Some(a.id) != c.plaintiff && !self.is_official(a.id) && !self.in_jail(a.id))
                    .map(|a| (a.id, Self::smarts(a) + a.talents.get("storytelling").copied().unwrap_or(0.0) as f64 + 0.3 * a.traits.extraversion as f64 + 0.3 * self.rels.get(&key(a.id, c.defendant)).map(|r| r.affinity as f64).unwrap_or(0.0)))
                    .collect();
                pool.sort_by(|x, y| y.1.total_cmp(&x.1));
                pool.truncate(5);
                let lawyer = Self::pick_weighted_pub(&pool);
                if let Some(l) = lawyer {
                    let fee = (0.1 * c.claim).max(150.0).round();
                    let got = self.collect(c.defendant, fee);
                    if let Some(a) = self.agents.get_mut(&l) {
                        a.earn("court awards", got);
                    }
                    self.civic.cases[i].lawyer = Some(l);
                    let ln = self.name(l);
                    self.log("lawyer_hired", c.defendant, Some(l), Some(court), format!("{dn} hired {ln} to defend them for ${got:.0}."), json!({"case": c.id}));
                }
            }
            // A civil case may settle out of court.
            if let Some(p) = c.plaintiff {
                if !c.criminal() && c.claim > 0.0 {
                    let a = &self.agents[&c.defendant];
                    if a.money + self.savings_of(c.defendant) >= c.claim * 0.7 && chance(0.04 * (0.5 + a.traits.agreeableness as f64)) {
                        let amt = self.collect(c.defendant, (c.claim * 0.7).round());
                        if let Some(x) = self.agents.get_mut(&p) {
                            x.earn("court awards", amt);
                        }
                        self.clear_arrears(c.defendant, p, amt);
                        self.civic.cases[i].status = "settled".into();
                        let pn = self.name(p);
                        self.log("settled", c.defendant, Some(p), Some(court), format!("{dn} settled with {pn} out of court for ${amt:.0}."), json!({"case": c.id}));
                        continue;
                    }
                }
            }
            if self.year < c.hearing {
                continue;
            }
            self.hear(i);
        }
        // Keep the docket from growing forever.
        let n = self.civic.cases.len();
        if n > 300 {
            let mut done = 0;
            self.civic.cases.retain(|c| {
                if c.status != "pending" && done < n - 300 {
                    done += 1;
                    false
                } else {
                    true
                }
            });
        }
    }

    /// Paying a support claim also clears the order's arrears.
    /// Take a third of each garnished payer's daily wage for the person owed.
    fn garnish_day(&mut self) {
        if self.is_weekend() {
            return;
        }
        let court = self.courthouse();
        for (payer, (payee, owed)) in self.civic.garnish.clone() {
            let alive = |w: &World, id: AgentId| w.agents.get(&id).map(|a| a.alive()).unwrap_or(false);
            if !alive(self, payer) || !alive(self, payee) {
                self.civic.garnish.remove(&payer);
                continue;
            }
            // From wages if they have a job; otherwise a third of what cash they have above $50.
            let cash = self.agents[&payer].money.max(0.0);
            let wage = self.daily_wage(payer);
            let take = if wage > 0.0 { wage / 3.0 } else { (cash - 50.0).max(0.0) / 3.0 }.min(owed).min(cash);
            if take <= 0.0 {
                continue;
            }
            self.agents.get_mut(&payer).unwrap().money -= take;
            self.agents.get_mut(&payee).unwrap().earn("court awards", take);
            self.clear_arrears(payer, payee, take);
            let left = owed - take;
            if left <= 0.5 {
                self.civic.garnish.remove(&payer);
                let (a, b) = (self.name(payer), self.name(payee));
                self.log("garnish_done", payer, Some(payee), Some(court), format!("{a} has paid off the support they owed {b} through their wages."), json!({}));
                self.feel(payer, "relieved");
            } else {
                self.civic.garnish.insert(payer, (payee, left));
            }
        }
    }

    fn clear_arrears(&mut self, payer: AgentId, payee: AgentId, mut amt: f64) {
        for o in self.civic.alimony.iter_mut().filter(|o| o.payer == payer && o.payee == payee) {
            let x = o.arrears.min(amt);
            o.arrears -= x;
            amt -= x;
        }
        for c in self.civic.custody.iter_mut().filter(|c| c.payer == Some(payer) && c.primary == payee) {
            let x = c.arrears.min(amt);
            c.arrears -= x;
            amt -= x;
        }
    }

    fn hear(&mut self, i: usize) {
        let c = self.civic.cases[i].clone();
        let court = self.courthouse();
        // A hard conflict (a party, family, partner, ex or rival) bars a judge;
        // a close friendship is a soft conflict, declared if nobody else is free.
        let hard = |w: &World, j: AgentId, x: AgentId| j == x || w.rels.get(&key(j, x)).map(|r| matches!(r.bond, Bond::Family | Bond::Married | Bond::Dating | Bond::Engaged | Bond::Ex | Bond::Rival)).unwrap_or(false);
        let soft = |w: &World, j: AgentId, x: AgentId| w.rels.get(&key(j, x)).map(|r| r.affinity > 0.85 || r.bond == Bond::BestFriend).unwrap_or(false);
        let close = |w: &World, j: AgentId, x: AgentId| hard(w, j, x) || soft(w, j, x);
        let parties: Vec<AgentId> = std::iter::once(c.defendant).chain(c.plaintiff).collect();
        let mut note = String::new();
        let bench = self.bench();
        let neutral: Vec<AgentId> = bench.iter().copied().filter(|j| !parties.iter().any(|x| close(self, *j, *x))).collect();
        let want = if c.criminal() && neutral.len() >= 3 { 3 } else { 1 };
        let mut panel: Vec<AgentId> = neutral.iter().copied().take(want).collect();
        if panel.is_empty() {
            // No fully neutral judge: the one with no hard conflict and the weakest
            // friendship sits and declares it; failing that, a neutral stand-in.
            let aff = |j: AgentId| parties.iter().map(|x| self.rels.get(&key(j, *x)).map(|r| r.affinity).unwrap_or(0.0)).fold(f32::MIN, f32::max);
            if let Some(j) = bench.iter().copied().filter(|j| !parties.iter().any(|x| hard(self, *j, *x))).min_by(|a, b| aff(*a).total_cmp(&aff(*b))) {
                let friend = parties.iter().copied().filter(|x| soft(self, j, *x)).map(|x| self.name(x)).collect::<Vec<_>>().join(" and ");
                note = format!(" ({} declared a friendship with {friend}; no other judge was free)", self.judge_title(j));
                panel.push(j);
            } else if let Some(s) = [self.civic.clerk, self.civic.mayor].into_iter().flatten().find(|s| !parties.iter().any(|x| hard(self, *s, *x)) && self.agents.get(s).map(|a| a.alive()).unwrap_or(false)) {
                note = " (every judge was tied to the case, so a stand-in sat)".into();
                panel.push(s);
            }
        } else if let Some(cj) = self.civic.judge.filter(|cj| !panel.contains(cj) && bench.contains(cj)) {
            let why = if parties.contains(&cj) { "a party to the case" } else { "too close to the case" };
            note = format!(" (Chief Justice {} stepped aside — {why})", self.name(cj));
        }
        let judge = panel.first().copied();
        let title = match panel.len() {
            0 => "The town elders".to_string(),
            1 => if self.is_judge(panel[0]) { self.judge_title(panel[0]) } else { self.name(panel[0]) },
            _ => {
                let names: Vec<String> = panel.iter().map(|j| self.judge_title(*j)).collect();
                format!("A panel of {} and {}", names[..names.len() - 1].join(", "), names[names.len() - 1])
            }
        };
        let d = self.agents[&c.defendant].clone();
        let pk = c.plaintiff.and_then(|p| self.agents.get(&p)).map(|a| a.karma as f64).unwrap_or(0.0);
        let priors = self.civic.convictions.get(&c.defendant).copied().unwrap_or(0) as f64;
        let base = c.evidence - if c.lawyer.is_some() { 0.15 } else { 0.0 } - 0.1 * d.karma as f64 + 0.05 * pk + 0.05 * priors.min(3.0);
        let votes: Vec<bool> = if panel.is_empty() { vec![chance(base.clamp(0.05, 0.97))] } else {
            panel.iter().map(|j| {
                let rigor = self.agents.get(j).map(|a| a.traits.conscientiousness as f64).unwrap_or(0.5);
                chance((base + rf(-0.1, 0.1) as f64 * (1.0 - rigor)).clamp(0.05, 0.97))
            }).collect()
        };
        let ayes = votes.iter().filter(|v| **v).count();
        let guilty = ayes * 2 > votes.len();
        if votes.len() > 1 {
            let (w, l) = if guilty { (ayes, votes.len() - ayes) } else { (votes.len() - ayes, ayes) };
            note = format!(", {w}–{l}{note}");
        }
        let dn = d.name.clone();
        let against = c.plaintiff.map(|p| format!(" against {}", self.name(p))).unwrap_or_default();
        self.civic.cases[i].judge = judge;
        self.civic.cases[i].panel = panel.clone();
        if !guilty {
            self.civic.cases[i].status = "not_guilty".into();
            let text = format!("{title} found {dn} not liable for {}{against} — not enough evidence{note}.", c.label());
            let text = if c.criminal() { text.replace("not liable for", "not guilty of") } else { text };
            self.civic.cases[i].ruling = Some(text.clone());
            if let Some(p) = c.plaintiff {
                let fee = self.collect(p, 30.0);
                self.book("court fees", fee);
                self.feel(p, "frustrated");
            }
            self.feel(c.defendant, "grateful");
            self.log("verdict", judge.unwrap_or(GOD_ID), Some(c.defendant), Some(court), text, json!({"case": c.id, "guilty": false}));
            return;
        }
        // Guilty / liable: make the victim whole, then punish.
        let owed = c.claim;
        let paid = if owed > 0.0 { self.collect(c.defendant, owed) } else { 0.0 };
        match c.plaintiff {
            Some(p) => {
                if let Some(x) = self.agents.get_mut(&p) {
                    x.earn("court awards", paid);
                }
                if c.kind == "support" {
                    self.clear_arrears(c.defendant, p, paid);
                }
                self.feel(p, "calm");
            }
            None if c.kind == "debt" => {
                self.bank.equity += paid;
                self.bank.written_off = (self.bank.written_off - paid).max(0.0);
            }
            None => self.book("court collections", paid),
        }
        let fine = if c.criminal() { self.collect(c.defendant, rf(50.0, 200.0).round() as f64) } else { 0.0 };
        self.book("court fines", fine);
        let short = owed - paid;
        // Unpaid support is taken from wages, not punished with jail: a parent in
        // jail can't earn, and the debt only grows.
        let garnished = c.kind == "support" && short > 1.0 && c.plaintiff.is_some();
        if garnished {
            let payee = c.plaintiff.unwrap();
            let e = self.civic.garnish.entry(c.defendant).or_insert((payee, 0.0));
            e.0 = payee;
            e.1 += short;
        }
        let jail_days = if c.kind == "murder" {
            365.0 * rand::random_range(15..=25) as f64
        } else if c.kind == "attempted_murder" {
            365.0 * rand::random_range(3..=7) as f64
        } else if c.criminal() && priors >= 1.0 {
            (3.0 + 4.0 * priors).min(30.0)
        } else if short > 50.0 && c.criminal() {
            (short / 40.0).clamp(2.0, 14.0).round()
        } else {
            0.0
        };
        *self.civic.convictions.entry(c.defendant).or_default() += 1;
        self.karma(c.defendant, if c.criminal() { -0.1 } else { -0.04 });
        if let Some(p) = c.plaintiff {
            self.grudge(c.defendant, p, 0.1, "taking me to court");
        }
        let mut parts = Vec::new();
        if paid > 0.0 {
            parts.push(format!("${paid:.0} {}", if c.plaintiff.is_some() { "paid back" } else { "recovered" }));
        }
        if short > 1.0 {
            parts.push(format!("${short:.0} still owed"));
        }
        if fine > 0.0 {
            parts.push(format!("a ${fine:.0} fine"));
        }
        if jail_days > 0.0 {
            parts.push(format!("{jail_days:.0} days in jail"));
        }
        if garnished {
            parts.push("a third of their wages taken each day until it's paid".into());
        }
        let verdict = if c.criminal() { "guilty of" } else { "liable for" };
        let text = format!("{title} found {dn} {verdict} {}{against}: {}{note}.", c.label(), if parts.is_empty() { "a warning".into() } else { parts.join(", ") });
        self.civic.cases[i].status = "guilty".into();
        self.civic.cases[i].ruling = Some(text.clone());
        self.log("verdict", judge.unwrap_or(GOD_ID), Some(c.defendant), Some(court), text, json!({"case": c.id, "guilty": true, "paid": paid, "fine": fine, "jail_days": jail_days}));
        self.feel(c.defendant, if jail_days > 0.0 { "ashamed" } else { "frustrated" });
        if matches!(c.kind.as_str(), "assault" | "disorder") || (c.criminal() && priors >= 2.0) {
            self.order_rehab(c.defendant);
        }
        if jail_days > 0.0 {
            let until = self.year + jail_days / 365.0;
            let cell = self.jail();
            if let Some(a) = self.agents.get_mut(&c.defendant) {
                a.jailed_until = until;
                a.location = cell;
                a.remember(format!("I was sentenced to {jail_days:.0} days in jail for {}.", c.label()));
            }
            self.log("jailed", c.defendant, None, Some(self.jail()), format!("{dn} was led away to serve {jail_days:.0} days in {JAIL}."), json!({"days": jail_days}));
        }
        self.persist_civic();
    }

    pub(super) fn court_lines(&self, me: AgentId) -> String {
        let mut s = String::new();
        if self.civic.judge == Some(me) {
            s += "You are Eden's Chief Justice; people trust you to be fair.\n";
        } else if self.civic.associates.contains(&me) {
            s += "You are a judge of Eden; people trust you to be fair.\n";
        }
        if let Some(a) = self.agents.get(&me) {
            if a.jailed_until > self.year {
                s += &format!("You are in jail for another {:.0} days.\n", (a.jailed_until - self.year) * 365.0);
            }
        }
        for c in self.civic.cases.iter().filter(|c| c.status == "pending") {
            let days = ((c.hearing - self.year) * 365.0).max(0.0).round();
            if c.defendant == me {
                let by = c.plaintiff.map(|p| self.name(p)).unwrap_or_else(|| if c.kind == "debt" { "the bank".into() } else { "the town".into() });
                s += &format!("You've been taken to court by {by} over {}; the hearing is in {days} days.\n", c.label());
            } else if c.plaintiff == Some(me) {
                s += &format!("You've taken {} to court over {}; the hearing is in {days} days.\n", self.name(c.defendant), c.label());
            }
        }
        let priors = self.civic.convictions.get(&me).copied().unwrap_or(0);
        if priors > 0 {
            s += &format!("You have {priors} court judgment(s) against you.\n");
        }
        s
    }

    pub fn court_json(&self) -> serde_json::Value {
        let nm = |id: AgentId| self.name(id);
        let case = |c: &Case| {
            json!({"id": c.id, "kind": c.label(), "plaintiff": c.plaintiff.map(nm).unwrap_or_else(|| if c.kind == "debt" { "Eden Savings Bank".into() } else { "the town".into() }),
                   "defendant": nm(c.defendant), "claim": c.claim, "filed": c.filed, "hearing": c.hearing, "status": c.status,
                   "lawyer": c.lawyer.map(nm), "judge": c.judge.map(nm), "panel": c.panel.iter().map(|j| nm(*j)).collect::<Vec<_>>(), "ruling": c.ruling})
        };
        json!({
            "chief_justice": self.civic.judge.map(nm),
            "judges": self.civic.associates.iter().map(|j| nm(*j)).collect::<Vec<_>>(),
            "pending": self.civic.cases.iter().filter(|c| c.status == "pending").map(case).collect::<Vec<_>>(),
            "recent": self.civic.cases.iter().rev().filter(|c| c.status != "pending").take(30).map(case).collect::<Vec<_>>(),
            "police": self.police_json(),
            "jailed": self.agents.values().filter(|a| a.jailed_until > self.year).map(|a| json!({"name": a.name, "until": a.jailed_until})).collect::<Vec<_>>(),
            "convictions": self.civic.convictions.iter().map(|(id, n)| json!({"name": nm(*id), "count": n})).collect::<Vec<_>>(),
        })
    }

    pub fn court_of(&self, id: AgentId) -> serde_json::Value {
        json!({
            "jailed_until": self.agents.get(&id).map(|a| a.jailed_until).filter(|t| *t > self.year),
            "pending": self.civic.cases.iter().filter(|c| c.status == "pending" && (c.defendant == id || c.plaintiff == Some(id))).map(|c| json!({"kind": c.label(), "role": if c.defendant == id { "defendant" } else { "plaintiff" }, "other": if c.defendant == id { c.plaintiff.map(|p| self.name(p)) } else { Some(self.name(c.defendant)) }})).collect::<Vec<_>>(),
            "convictions": self.civic.convictions.get(&id).copied().unwrap_or(0),
            "is_judge": self.is_judge(id),
            "is_chief_justice": self.civic.judge == Some(id),
        })
    }
}
