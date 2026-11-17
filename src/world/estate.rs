//! Private estates: a mansion or villa someone builds for themselves, out
//! past the edge of town. It earns nothing; it costs upkeep and household
//! staff, and it is home to the owner's family, who live well there. Now
//! and then the owner throws a party for their friends.
//! Also: bringing ideas and building sites from before budgets existed up
//! to date. All rule-based, no AI calls.

use super::ventures::{parse_budget, refine_category, Stage, VentureKind};
use super::*;
use serde_json::json;

/// Upkeep per day, as a share of what it cost to build.
const UPKEEP: f64 = 0.00008;
/// What each member of the household staff is paid a day.
const STAFF_PAY: f64 = 90.0;

impl World {
    /// The owner's household moves in: them, their spouse or partner, and
    /// their children still living at home.
    pub(super) fn move_into_estate(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let Some(pid) = v.place else { return };
        let Some(o) = self.agents.get(&v.owner) else { return };
        let old = o.home;
        let mut who: Vec<AgentId> = vec![v.owner];
        who.extend(o.spouse.into_iter().chain(o.partner));
        who.extend(o.children.iter().copied().filter(|c| self.agents.get(c).map(|k| k.alive() && k.home == old && !k.is_adult()).unwrap_or(false)));
        who.retain(|id| self.agents.get(id).map(|a| a.alive()).unwrap_or(false));
        who.dedup();
        let names: Vec<String> = who.iter().map(|id| self.name(*id)).collect();
        for id in &who {
            if let Some(a) = self.agents.get_mut(id) {
                a.home = pid;
                a.mood = lift(a.mood, 0.3);
                a.remember(format!("We moved into {}, out past the edge of town.", v.name));
            }
        }
        self.log("estate_moved_in", v.owner, None, Some(pid), format!("{} moved into {}.", names.join(", "), v.name), json!({"venture": v.id, "people": who.len()}));
    }

    /// A day at the estate.
    pub(super) fn estate_day(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let Some(pid) = v.place else { return };
        if !self.agents.get(&v.owner).map(|a| a.alive()).unwrap_or(false) {
            return;
        }
        // Household staff: a housekeeper, cooks, gardeners — more for a bigger house.
        let scale = v.custom.as_ref().map(|c| c.scale()).unwrap_or(1.0);
        let want = (1.0 + scale / 2.0).round() as usize;
        if v.staff.len() < want && rand::random_bool(0.2) {
            self.hire_venture_staff(i, want, "cooking");
        }
        let staff = self.civic.ventures.list[i].staff.clone();
        let wages = STAFF_PAY * staff.len() as f64;
        let upkeep = v.cost * UPKEEP;
        let paid = self.pay_from(v.owner, wages + upkeep);
        let home_now = self.agents.values().filter(|a| a.alive() && a.home == pid).count() as u32;
        let m = self.ops(i);
        m.staff_pay += paid.min(wages);
        m.costs += (paid - wages).max(0.0);
        m.tenants = home_now;
        let share = if wages + upkeep > 0.0 { paid / (wages + upkeep) } else { 1.0 };
        for s in &staff {
            if let Some(a) = self.agents.get_mut(s) {
                a.earn("wages", STAFF_PAY * share);
            }
        }
        // Upkeep goes to Eden's tradespeople, through the town.
        self.book("estate upkeep (rates)", (paid - wages * share).max(0.0) * 0.1);
        // Living there.
        let home: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.home == pid).map(|a| a.id).collect();
        for id in &home {
            if let Some(a) = self.agents.get_mut(id) {
                a.mood = lift(a.mood, 0.01);
                a.energy = (a.energy + 0.02).min(1.0);
            }
        }
        // Now and then, a party for their friends.
        if chance(0.005) {
            let mut friends: Vec<(AgentId, f32)> = self.rels.iter().filter_map(|(k, r)| {
                let other = if k.0 == v.owner { k.1 } else if k.1 == v.owner { k.0 } else { return None };
                (r.affinity > 0.4 && self.agents.get(&other).map(|a| a.alive()).unwrap_or(false)).then_some((other, r.affinity))
            }).collect();
            friends.sort_by(|a, b| b.1.total_cmp(&a.1));
            let guests: Vec<AgentId> = friends.into_iter().take(8).map(|f| f.0).collect();
            if guests.len() >= 2 {
                let cost = 2_000.0 + v.cost * 0.0005;
                self.pay_from(v.owner, cost);
                for g in &guests {
                    if let Some(a) = self.agents.get_mut(g) {
                        a.mood = lift(a.mood, 0.15);
                        a.remember(format!("I went to a party at {} — what a place.", v.name));
                    }
                }
                let on = self.name(v.owner);
                let names: Vec<String> = guests.iter().map(|g| self.name(*g)).collect();
                self.log("estate_party", v.owner, None, Some(pid), format!("{on} threw a party at {}: {} came out past the edge of town.", v.name, names.join(", ")), json!({"venture": v.id, "guests": guests.len(), "cost": cost}));
                self.feel(v.owner, "proud");
            }
        }
    }

    /// Once: ideas and building sites from before budgets and private homes
    /// existed get what God's words actually asked for.
    pub(super) fn migrate_budgets(&mut self) {
        if self.civic.ventures.budgets_migrated {
            return;
        }
        self.civic.ventures.budgets_migrated = true;
        for idea in self.civic.ventures.ideas.iter_mut() {
            if let Some(c) = idea.custom.as_mut() {
                c.category = refine_category(&c.what, &c.name, &c.category).to_string();
                if c.budget.is_none() {
                    c.budget = parse_budget(&idea.words);
                }
            }
        }
        // Sites still being built: a mansion filed as a hotel becomes a
        // private home (its town plots go back to Town Hall), and a site
        // whose budget was set grows to match it.
        for i in 0..self.civic.ventures.list.len() {
            let v = self.civic.ventures.list[i].clone();
            if v.stage != Stage::Building || v.kind != VentureKind::Custom {
                continue;
            }
            let Some(mut c) = v.custom.clone() else { continue };
            let was = c.category.clone();
            c.category = refine_category(&c.what, &c.name, &c.category).to_string();
            let became_home = c.category == "home" && was != "home";
            let (_, cost, days) = super::ventures::vplan(v.kind, &Some(c.clone()));
            let grows = c.budget.is_some() && (cost - v.cost).abs() > 1.0;
            let vm = &mut self.civic.ventures.list[i];
            vm.custom = Some(c);
            if became_home {
                self.civic.ventures.plots_sold = self.civic.ventures.plots_sold.saturating_sub(v.plots);
                self.civic.ventures.list[i].plots = 0;
            }
            if grows {
                let vm = &mut self.civic.ventures.list[i];
                vm.cost = cost;
                vm.build_days = days;
                let left = ((1.0 - vm.spent / cost) * days).round();
                let on = self.name(v.owner);
                let what = if became_home { " — a private home, out past the edge of town" } else { "" };
                self.log("venture_rescaled", v.owner, None, v.place, format!("{on} scaled {} up to the ${:.1}M God asked for{what}: {:.0}% built, about {left:.0} days of work left.", v.name, cost / 1e6, 100.0 * v.spent / cost), json!({"venture": v.id, "cost": cost}));
                if let Some(a) = self.agents.get_mut(&v.owner) {
                    a.remember(format!("I made {} the ${:.1}M project God asked for.", v.name, cost / 1e6));
                }
            }
        }
    }
}
