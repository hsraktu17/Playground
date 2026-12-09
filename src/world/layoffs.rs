//! Layoffs. Once a month every open venture and every product company with
//! staff looks at its books, and the boss may let people go: losing money,
//! a sales slump, too little work to go round, more staff than the work
//! needs, an owner out of cash, new machines on the line, new management,
//! poor performance, or a worker who is serving a long jail sentence.
//! Last in, first out. Leavers get a little severance, a hiring freeze
//! follows, and the same employer won't take them straight back.
//! All rule-based, no AI calls.

use super::ventures::{Stage, VentureKind};
use super::*;
use serde_json::json;

/// After a layoff, the employer hires nobody for this long.
const FREEZE_YEARS: f64 = 60.0 / 365.0;
/// Rounds of money-driven layoffs at least this far apart.
const COOLDOWN_YEARS: f64 = 90.0 / 365.0;
/// An employer won't rehire someone it let go for this long.
pub const NO_REHIRE_YEARS: f64 = 0.5;
/// Severance: days of the worker's town wage the owner pays out.
const SEVERANCE_DAYS: f64 = 10.0;

fn reason_text(r: &str) -> &'static str {
    match r {
        "losing_money" => "it has been losing money for two months running",
        "slump" => "sales have slumped",
        "thin_work" => "there isn't enough work to go round",
        "overstaffed" => "it has more people than the work needs",
        "owner_broke" => "the owner has run out of money",
        "automation" => "new machines on the line do the job",
        "new_management" => "new management is cutting costs",
        "performance" => "poor performance",
        "jailed" => "they are serving a long sentence in Eden Jail",
        _ => "hard times",
    }
}

/// Of these, the people to let go: last hired first.
fn last_in(staff: &[AgentId], hired: impl Fn(AgentId) -> f64, n: usize) -> Vec<AgentId> {
    let mut v: Vec<(AgentId, f64)> = staff.iter().map(|s| (*s, hired(*s))).collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v.into_iter().take(n).map(|x| x.0).collect()
}

impl World {
    /// Once a month (on the first day): should this venture let people go?
    pub(super) fn venture_layoff_review(&mut self, i: usize) {
        let month = (self.year * 12.0).floor();
        if ((self.year - 1.0 / 365.0) * 12.0).floor() >= month {
            return;
        }
        let v = self.civic.ventures.list[i].clone();
        if v.stage != Stage::Open || v.staff.is_empty() || v.merged_into.is_some() {
            return;
        }
        let now = self.year;
        // Anyone on the payroll who will be in jail for months is let go.
        let jailed: Vec<AgentId> = v.staff.iter().copied().filter(|s| self.agents.get(s).is_some_and(|a| a.jailed_until - now > 30.0 / 365.0)).collect();
        if !jailed.is_empty() {
            self.venture_lay_off(i, &jailed, "jailed", false);
        }
        // Airport staff are on bonded contracts.
        if v.kind == VentureKind::Airport {
            return;
        }
        let v = self.civic.ventures.list[i].clone();
        let n = v.staff.len();
        if n == 0 || now - v.last_layoff < COOLDOWN_YEARS {
            return;
        }
        // The last two full months of its books (the newest page is today's).
        let ms = &v.ops.months;
        if ms.len() < 3 {
            return;
        }
        let last = &ms[ms.len() - 2];
        let prev = &ms[ms.len() - 3];
        if last.days < 20 {
            return;
        }
        let perks = super::perks::perk_cost(&v) * n as f64;
        let net = |m: &super::vops::OpsMonth| m.owner - m.costs - perks * m.days as f64;
        let earlier: Vec<f64> = ms[..ms.len() - 2].iter().filter(|m| m.days >= 20).map(|m| m.takings).collect();
        let usual = if earlier.is_empty() { 0.0 } else { earlier.iter().sum::<f64>() / earlier.len() as f64 };
        let per_head_day = last.takings * 0.3 / n as f64 / last.days.max(1) as f64;
        let owner = self.agents.get(&v.owner);
        let owner_gone = v.owner != GOD_ID && owner.map(|a| !a.alive() || a.jailed_until > now).unwrap_or(true);
        let owner_broke = v.owner != GOD_ID && owner.is_some_and(|a| a.alive()) && self.agents[&v.owner].money + self.savings_of(v.owner) < 50.0 && perks > 0.0;
        let industry = v.custom.as_ref().is_some_and(|c| c.category == "industry");
        let tech = v.kind == VentureKind::Tech;
        let cut_quarter = (n as f64 * 0.25).ceil() as usize;
        let (reason, cut) = if net(last) < 0.0 && net(prev) < 0.0 && n > 1 {
            ("losing_money", cut_quarter)
        } else if owner_broke && n > 1 {
            ("owner_broke", 1)
        } else if tech && n > self.tech_headcount_target(i) + 1 {
            ("overstaffed", (n - self.tech_headcount_target(i)).min(cut_quarter))
        } else if usual > 100.0 && last.takings < usual * 0.65 && n > 1 {
            ("slump", 1)
        } else if per_head_day < 2.0 && n > 2 && !tech {
            ("thin_work", 1)
        } else if owner_gone && n > 2 && chance(0.3) {
            ("new_management", 1)
        } else if (industry || tech) && n > 3 && chance(0.03) {
            ("automation", 1)
        } else if n > 3 && chance(0.02) {
            ("performance", 1)
        } else {
            return;
        };
        // The boss's own nature: kind-hearted owners hold on longer.
        if let Some(o) = self.agents.get(&v.owner) {
            let t = &o.traits;
            let hold = (0.15 + 0.5 * t.agreeableness as f64 - 0.3 * t.conscientiousness as f64).clamp(0.0, 0.6);
            if reason != "losing_money" && reason != "owner_broke" && chance(hold) {
                return;
            }
        }
        let cut = cut.min(n.saturating_sub(1)).max(1).min(n);
        let who = if reason == "performance" {
            // The weakest at the job (by the venture's own talent), not the newest.
            let talent = v.custom.as_ref().map(|c| c.talent()).unwrap_or("science");
            let mut s: Vec<(AgentId, f32)> = v.staff.iter().filter_map(|s| self.agents.get(s)).map(|a| (a.id, a.talents.get(talent).copied().unwrap_or(0.0))).collect();
            s.sort_by(|a, b| a.1.total_cmp(&b.1));
            s.into_iter().take(1).map(|x| x.0).collect()
        } else {
            last_in(&v.staff, |s| v.hired.get(&s).copied().unwrap_or(0.0), cut)
        };
        self.venture_lay_off(i, &who, reason, true);
    }

    fn venture_lay_off(&mut self, i: usize, who: &[AgentId], reason: &str, round: bool) {
        if who.is_empty() {
            return;
        }
        let now = self.year;
        let v = self.civic.ventures.list[i].clone();
        {
            let vm = &mut self.civic.ventures.list[i];
            vm.staff.retain(|s| !who.contains(s));
            for s in who {
                vm.hired.remove(s);
                vm.laid_off.insert(*s, now);
                vm.layoff_log.push((now, *s, reason.to_string()));
            }
            let extra = vm.layoff_log.len().saturating_sub(30);
            vm.layoff_log.drain(..extra);
            vm.laid_off.retain(|_, t| now - *t < 2.0);
            if round {
                vm.last_layoff = now;
                vm.freeze_until = now + FREEZE_YEARS;
            }
        }
        let boss = v.owner;
        let bn = self.venture_owner_name(&v);
        for s in who {
            self.let_go(*s, boss, &bn, &v.name, v.place, reason, json!({"venture": v.id}));
        }
        let left = self.civic.ventures.list[i].staff.clone();
        self.after_layoffs(boss, &bn, &v.name, v.place, who, &left, reason, json!({"venture": v.id}));
    }

    /// Product companies (growth.rs), at their monthly review. `g` is out of
    /// the map while the company runs its day.
    pub(super) fn company_layoff_review(&mut self, bid: u64, g: &mut super::growth::Growth, pay: f64) {
        let now = self.year;
        let Some(b) = self.businesses.get(&bid).cloned() else { return };
        let boss = self.biz_lead(bid).unwrap_or(GOD_ID);
        let bn = self.name(boss);
        let jailed: Vec<AgentId> = g.staff.iter().copied().filter(|s| self.agents.get(s).is_some_and(|a| a.jailed_until - now > 30.0 / 365.0)).collect();
        if !jailed.is_empty() {
            g.staff.retain(|s| !jailed.contains(s));
            for s in &jailed {
                self.let_go(*s, boss, &bn, &b.name, Some(b.place), "jailed", json!({"business_id": bid}));
            }
        }
        let n = g.staff.len();
        if n == 0 || now < g.freeze_until {
            return;
        }
        let month = g.monthly.last().copied().unwrap_or(0.0);
        let payroll = pay * 30.0 * n as f64;
        let usual = if g.monthly.len() >= 3 { g.monthly[..g.monthly.len() - 1].iter().sum::<f64>() / (g.monthly.len() - 1) as f64 } else { 0.0 };
        let (reason, cut) = if b.funds < 0.0 {
            ("losing_money", (n as f64 * 0.5).ceil() as usize)
        } else if b.funds < super::growth::FLOOR && month < payroll {
            ("losing_money", 1)
        } else if usual > 300.0 && month < usual * 0.6 && month < payroll * 2.0 {
            ("slump", 1)
        } else if g.capacity > 0 && n > 2 && chance(0.03) {
            ("automation", 1)
        } else {
            return;
        };
        if reason == "slump" {
            if let Some(o) = self.agents.get(&boss) {
                if chance((0.15 + 0.5 * o.traits.agreeableness as f64 - 0.3 * o.traits.conscientiousness as f64).clamp(0.0, 0.6)) {
                    return;
                }
            }
        }
        // Last in, first out: staff are kept in the order they were hired.
        let cut = cut.min(n);
        let who: Vec<AgentId> = g.staff[n - cut..].to_vec();
        g.staff.truncate(n - cut);
        g.freeze_until = now + FREEZE_YEARS;
        for s in &who {
            self.let_go(*s, boss, &bn, &b.name, Some(b.place), reason, json!({"business_id": bid}));
        }
        let left = g.staff.clone();
        self.after_layoffs(boss, &bn, &b.name, Some(b.place), &who, &left, reason, json!({"business_id": bid}));
    }

    /// One person loses their job: off the payroll, a little severance, and
    /// it stings.
    #[allow(clippy::too_many_arguments)]
    fn let_go(&mut self, s: AgentId, boss: AgentId, bn: &str, firm: &str, place: Option<u32>, reason: &str, extra: serde_json::Value) {
        let Some(a) = self.agents.get(&s) else { return };
        if !a.alive() {
            return;
        }
        let jailed = reason == "jailed";
        let severance = if jailed || reason == "performance" { 0.0 } else { (self.daily_wage(s) * SEVERANCE_DAYS).min(400.0) };
        let paid = if severance > 0.0 { self.pay_from(boss, severance) } else { 0.0 };
        let sn = self.name(s);
        let why = reason_text(reason);
        if let Some(a) = self.agents.get_mut(&s) {
            a.workplace = None;
            a.job_rank = 0;
            if paid > 0.0 {
                a.earn("severance", paid);
            }
            if !jailed {
                a.mood = lift(a.mood, -0.2);
                a.energy = (a.energy - 0.1).max(0.0);
            }
            a.remember(if reason == "performance" {
                format!("I was fired from {firm}. They said my work wasn't good enough.")
            } else if jailed {
                format!("{firm} let me go while I'm in jail.")
            } else {
                format!("I was laid off from {firm}: {why}.")
            });
        }
        let text = if reason == "performance" {
            format!("{bn} fired {sn} from {firm} for poor performance.")
        } else if jailed {
            format!("{firm} let {sn} go: they are serving a long sentence in Eden Jail.")
        } else if paid > 0.0 {
            format!("{bn} laid off {sn} from {firm} — {why}. ${paid:.0} severance.")
        } else {
            format!("{bn} laid off {sn} from {firm} — {why}.")
        };
        let mut data = json!({"reason": reason, "severance": paid});
        if let (Some(d), Some(e)) = (data.as_object_mut(), extra.as_object()) {
            d.extend(e.clone());
        }
        self.log(if reason == "performance" { "fired" } else { "laid_off" }, boss, Some(s), place, text, data);
        if !jailed {
            self.feel(s, pick(&["devastated", "anxious", "angry", "worried"]));
            if let Some(p) = self.partner_of(s) {
                self.feel(p, "worried");
            }
            if reason == "performance" && chance(0.5) {
                self.grudge(s, boss, 0.15, "firing me");
            }
        }
    }

    /// The round as a whole: one line for the town, and the ones who stayed
    /// wonder if they're next.
    #[allow(clippy::too_many_arguments)]
    fn after_layoffs(&mut self, boss: AgentId, bn: &str, firm: &str, place: Option<u32>, who: &[AgentId], left: &[AgentId], reason: &str, extra: serde_json::Value) {
        if reason == "jailed" || reason == "performance" {
            return;
        }
        if who.len() > 1 {
            let mut data = json!({"reason": reason, "count": who.len(), "staff_left": left.len()});
            if let (Some(d), Some(e)) = (data.as_object_mut(), extra.as_object()) {
                d.extend(e.clone());
            }
            self.log("layoffs", boss, None, place, format!("{firm} cut {} jobs — {}. {} staff left, and no hiring for two months.", who.len(), reason_text(reason), left.len()), data);
        }
        if let Some(o) = self.agents.get_mut(&boss) {
            o.remember(format!("I had to let {} go at {firm}: {}.", if who.len() == 1 { "someone".to_string() } else { format!("{} people", who.len()) }, reason_text(reason)));
        }
        let _ = bn;
        self.feel(boss, if reason == "automation" { "relieved" } else { "guilty" });
        for s in left {
            if chance(0.5) {
                self.feel(*s, "anxious");
            }
        }
    }
}
