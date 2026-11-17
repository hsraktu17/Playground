//! Public stakes: when a big venture is slow to pay back, its owner can ask
//! Town Hall to buy a share of it. The Council votes. If it passes, the town
//! pays the owner and takes that share of the venture's income from then on.
//! All rule-based, no AI calls.

use super::ventures::Stage;
use super::*;
use serde_json::json;

/// Only ventures at least this big can ask for public money.
const MIN_COST: f64 = 100_000.0;
/// Most of a venture the town will ever own.
const MAX_SHARE: f64 = 0.4;

impl World {
    pub(super) fn public_stake_day(&mut self) {
        let now = self.year;
        for i in 0..self.civic.ventures.list.len() {
            let v = &self.civic.ventures.list[i];
            if v.stage != Stage::Open || v.town_share > 0.0 || v.cost < MIN_COST {
                continue;
            }
            let Some(opened) = v.opened else { continue };
            if now - opened < 45.0 / 365.0 || v.last_petition.map(|t| now - t < 0.5).unwrap_or(false) {
                continue;
            }
            if !self.agents.get(&v.owner).map(|a| a.alive()).unwrap_or(false) {
                continue;
            }
            // Years to earn back the build at the current rate.
            let per_year = v.income_30.iter().sum::<f64>() * 365.0 / v.income_30.len().max(1) as f64;
            let payback = (v.cost - v.income).max(0.0) / per_year.max(1.0);
            // Slow but real earners only: a venture that earns next to nothing is not worth public money.
            if payback < 10.0 || payback > 40.0 || !chance(0.05) {
                continue;
            }
            self.petition_town(i, payback);
        }
    }

    fn petition_town(&mut self, i: usize, payback: f64) {
        let now = self.year;
        self.civic.ventures.list[i].last_petition = Some(now);
        let v = self.civic.ventures.list[i].clone();
        let th = self.town_hall();
        let on = self.name(v.owner);
        let treasury = self.civic.treasury;
        let ask = (v.cost * 0.35).min(treasury * 0.4).round();
        let share = (ask / v.cost).min(MAX_SHARE);
        self.log(
            "stake_petition",
            v.owner,
            None,
            Some(th),
            format!("{on} asked Town Hall to buy a share of {}: it cost ${:.0}k and at this rate takes about {payback:.0} years to pay back. The ask: ${:.0}k for {:.0}% of its income.", v.name, v.cost / 1000.0, ask / 1000.0, share * 100.0),
            json!({"venture": v.id, "ask": ask, "share": share, "payback_years": payback}),
        );
        if ask < 20_000.0 {
            self.log("stake_refused", GOD_ID, Some(v.owner), Some(th), format!("Town Hall told {on} it can't spare the money for {} right now: the treasury is too thin.", v.name), json!({"venture": v.id}));
            return;
        }
        // Who gains: the airport brings visitors and newcomers; flats house people.
        let benefit = (v.newcomers as f64 * 0.04).min(0.4) + (v.passengers as f64 / 20_000.0).min(0.3) + (v.staff.len() as f64 * 0.03).min(0.2);
        let strain = (ask / treasury.max(1.0)) * 0.8 + self.fiscal_stress() * 0.5;
        let mut voters: Vec<AgentId> = self.civic.politics.council.iter().copied().filter(|c| *c != v.owner && self.agents.get(c).map(|a| a.alive()).unwrap_or(false)).collect();
        if voters.is_empty() {
            voters.extend(self.civic.mayor.filter(|m| *m != v.owner));
        }
        let (mut yes, mut no) = (Vec::new(), Vec::new());
        for c in &voters {
            let lean = match self.party_of(*c).and_then(|p| self.party(p)).map(|p| p.focus.as_str()) {
                Some("business") => 0.4,
                Some("low_taxes") => 0.3,
                Some("science") => 0.2,
                Some("festivals") => 0.15,
                Some("health") => -0.15,
                Some("parks") => -0.35,
                _ => 0.0,
            };
            let regard = self.rels.get(&key(*c, v.owner)).map(|r| r.affinity as f64).unwrap_or(0.0);
            let careful = self.agents[c].traits.conscientiousness as f64;
            let s = lean + benefit + 0.3 * regard - strain * (0.6 + careful) + rf(-0.25, 0.25) as f64;
            if s > 0.0 { yes.push(*c) } else { no.push(*c) }
        }
        // The mayor can veto a deal the council passes if the town can't take it.
        let mayor_blocks = self.civic.mayor.filter(|m| *m != v.owner && !voters.contains(m)).map(|_| strain > 0.6).unwrap_or(false);
        let passed = yes.len() > no.len() && !mayor_blocks;
        let tally = format!("{}–{}", yes.len(), no.len());
        if passed {
            let vm = &mut self.civic.ventures.list[i];
            vm.town_share = share;
            vm.town_paid = ask;
            self.book(&format!("public stake in {}", v.name), -ask);
            *self.bank.deposits.entry(v.owner).or_default() += ask;
            if let Some(a) = self.agents.get_mut(&v.owner) {
                a.note_income("sold a venture stake", ask);
                a.remember(format!("Town Hall bought {:.0}% of {} for ${:.0}k. I don't carry it alone any more.", share * 100.0, v.name, ask / 1000.0));
                a.mood = lift(a.mood, 0.15);
            }
            self.feel(v.owner, "grateful");
            self.log(
                "stake_approved",
                GOD_ID,
                Some(v.owner),
                Some(th),
                format!("The Council voted {tally} to buy {:.0}% of {} from {on} for ${:.0}k. The town now gets {:.0}% of its income.", share * 100.0, v.name, ask / 1000.0, share * 100.0),
                json!({"venture": v.id, "paid": ask, "share": share, "yes": yes.len(), "no": no.len()}),
            );
        } else {
            let why = if mayor_blocks && yes.len() > no.len() { "the mayor vetoed it to protect the treasury".to_string() } else { format!("the Council said no, {tally}") };
            if let Some(a) = self.agents.get_mut(&v.owner) {
                a.remember(format!("I asked Town Hall to share the cost of {}, but {why}.", v.name));
            }
            self.feel(v.owner, "frustrated");
            self.log("stake_refused", GOD_ID, Some(v.owner), Some(th), format!("No public money for {}: {why}. {on} can ask again in six months.", v.name), json!({"venture": v.id, "yes": yes.len(), "no": no.len(), "veto": mayor_blocks}));
        }
    }

    /// Town Hall pays the owner of a venture that grows Eden (visitors who
    /// spend in town, newcomers who settle) a royalty on that growth.
    /// Halved while the town is tightening its belt; nothing if it's broke.
    pub(super) fn growth_royalty(&mut self, i: usize, base: f64, why: &str) {
        if base <= 0.0 || self.civic.treasury < 20_000.0 {
            return;
        }
        let amt = if self.austerity() { base * 0.5 } else { base };
        let v = &self.civic.ventures.list[i];
        let owner = v.owner;
        let name = v.name.clone();
        self.book("growth royalties", -amt);
        if let Some(a) = self.agents.get_mut(&owner) {
            a.earn("growth royalty", amt);
        }
        let now = self.year;
        let vm = &mut self.civic.ventures.list[i];
        vm.royalty += amt;
        vm.royalty_30.retain(|r| now - r.0 < 30.0 / 365.0);
        vm.royalty_30.push((now, amt));
        // A note in the town log once a month, not every day.
        let month = (now * 12.0).floor();
        let last = vm.royalty_30.iter().map(|r| (r.0 * 12.0).floor()).filter(|m| *m == month).count();
        let total = vm.royalty;
        if last == 1 && why == "visitors" {
            let on = self.name(owner);
            let th = self.town_hall();
            self.log("growth_royalty", GOD_ID, Some(owner), Some(th), format!("Town Hall's growth royalty to {on} for bringing visitors and new neighbours through {name}: ${total:.0} so far."), json!({"total": total}));
        }
    }
}
