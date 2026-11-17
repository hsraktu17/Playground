//! Young founders' grants: when someone under 25 runs out of money building
//! their venture, Town Hall pays for the rest — once per venture — so a young
//! person's first big try isn't lost for want of the last few thousand. It
//! also revives sites they already had to abandon. All rule-based, no AI.

use super::ventures::Stage;
use super::*;
use serde_json::json;

/// Founders younger than this qualify.
const YOUNG: f64 = 25.0;
/// The most Town Hall gives toward one venture.
const GRANT_MAX: f64 = 40_000.0;
/// The treasury keeps at least this after a grant.
const KEEP: f64 = 150_000.0;
/// A site must be at least this far along to be worth reviving.
const REVIVE_FROM: f64 = 0.3;

impl World {
    /// Town Hall's grant toward venture `i`, if its owner qualifies. Returns
    /// true if it was given.
    pub(super) fn young_founder_grant(&mut self, i: usize) -> bool {
        let v = &self.civic.ventures.list[i];
        if v.young_grant > 0.0 {
            return false;
        }
        let owner = v.owner;
        let Some(a) = self.agents.get(&owner).filter(|a| a.alive()) else { return false };
        if a.age_years >= YOUNG {
            return false;
        }
        let need = (v.cost - v.spent).max(0.0) * (1.0 - v.partner_share);
        let grant = need.min(GRANT_MAX).round();
        if grant < 100.0 || self.austerity() || self.civic.treasury - grant < KEEP {
            return false;
        }
        let (vn, pl, pct, age) = (v.name.clone(), v.place, 100.0 * v.spent / v.cost, a.age_years);
        self.book("young founder grants", -grant);
        *self.bank.deposits.entry(owner).or_default() += grant;
        let vm = &mut self.civic.ventures.list[i];
        vm.young_grant = grant;
        vm.stalled_days = 0;
        let n = self.name(owner);
        let mayor = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        if let Some(a) = self.agents.get_mut(&owner) {
            a.note_income("young founder grant", grant);
            a.mood = lift(a.mood, 0.35);
            a.remember(format!("Town Hall gave me a young founder's grant of ${grant:.0} to finish {vn}. I won't waste it."));
        }
        self.feel(owner, "grateful");
        self.log("young_grant", owner, None, pl, format!("🎓 {mayor} gave {n} ({:.0}) a young founder's grant of ${grant:.0} to finish {vn} ({pct:.0}% built) — Eden backs its young builders.", age.floor()), json!({"venture": self.civic.ventures.list[i].id, "grant": grant}));
        true
    }

    /// Daily: a young founder's abandoned site gets a grant and work restarts.
    pub(super) fn revive_young_sites(&mut self) {
        for i in 0..self.civic.ventures.list.len() {
            let v = &self.civic.ventures.list[i];
            if v.stage != Stage::Abandoned || v.merged_into.is_some() || v.young_grant > 0.0 || v.spent / v.cost < REVIVE_FROM {
                continue;
            }
            if !self.young_founder_grant(i) {
                continue;
            }
            let vm = &mut self.civic.ventures.list[i];
            vm.stage = Stage::Building;
            let (vn, owner, pl, pct) = (vm.name.clone(), vm.owner, vm.place, 100.0 * vm.spent / vm.cost);
            let n = self.name(owner);
            if let Some(a) = self.agents.get_mut(&owner) {
                a.remember(format!("Work on {vn} has started again."));
            }
            self.site_note(i, format!("Work restarted with a young founder's grant ({pct:.0}% built)."));
            self.log("venture_revived", owner, None, pl, format!("Builders are back at {vn}: {n} restarted it at {pct:.0}% built."), json!({"venture": self.civic.ventures.list[i].id}));
        }
    }
}
