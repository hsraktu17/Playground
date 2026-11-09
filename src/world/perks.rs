//! Staff perks: a menu of thirty-odd perks, each with a daily cost per
//! person. Every venture's owner chooses its own: generous, warm owners pick
//! more, careful ones watch the cost, and each picks what suits the trade.
//! Once a month the owner looks again: cut a perk when money is tight, add
//! one when times are good. No bond (only the airport has one); just reasons
//! to stay. All rule-based, no AI calls.

use super::ventures::{Venture, VentureKind};
use super::*;
use serde_json::json;

/// A perk: (name, what it means for staff).
type Perk = (&'static str, &'static str);

/// (name, what it means, cost per staff member per day, trades it suits;
/// "all" suits anyone).
const MENU: &[(&str, &str, f64, &[&str])] = &[
    ("Health cover", "the venture pays for clinic visits", 3.0, &["all"]),
    ("Paid holidays", "a few days off now and then, on full pay", 2.0, &["all"]),
    ("Profit bonus", "5% of each month's takings shared among the staff", 0.0, &["all"]),
    ("Pension", "$3 a day put into each person's savings", 3.0, &["all", "finance"]),
    ("Free coffee", "coffee and snacks on every shift", 1.0, &["all", "tech"]),
    ("Gym membership", "free gym: better health", 2.5, &["all", "leisure"]),
    ("Mental health days", "a day off when it all gets too much", 1.5, &["all"]),
    ("Childcare help", "help with childcare for working parents", 3.0, &["all"]),
    ("Housing allowance", "$5 a day toward rent", 5.0, &["all", "property"]),
    ("Team retreats", "trips away that bring the team closer", 2.0, &["all", "tech"]),
    ("Training", "courses that build skills", 1.5, &["all"]),
    ("Flexible hours", "less tiring days", 1.0, &["all", "tech", "finance"]),
    ("Birthday off", "a paid day off on your birthday", 0.5, &["all"]),
    ("Four-day week", "a long weekend every week", 6.0, &["tech", "finance"]),
    ("Learning budget", "courses that build science skills", 2.5, &["tech"]),
    ("Share options", "a bigger profit share: 7% instead of 5%", 0.0, &["tech"]),
    ("Free device", "staff get the company's own latest device", 1.5, &["tech"]),
    ("Free staff flights", "a short trip away now and then", 2.0, &["airport"]),
    ("Canteen meals", "free meals on every shift", 3.0, &["airport", "industry"]),
    ("Staff meals", "free meals from the kitchen", 2.0, &["hospitality", "shop"]),
    ("Guest tips", "a share of what guests leave", 0.0, &["hospitality"]),
    ("Free stays", "a night in a guest room now and then", 1.0, &["hospitality"]),
    ("Free entry", "staff and their families get in free", 0.5, &["leisure"]),
    ("Staff parties", "fun nights for the team", 1.5, &["leisure", "hospitality"]),
    ("Wellness days", "time off to rest", 1.0, &["leisure", "gym"]),
    ("Tools & training", "builds carpentry skills", 2.0, &["industry"]),
    ("Safety gear", "fewer injuries", 1.0, &["industry", "transport"]),
    ("Output bonus", "$8 extra on busy weekdays", 5.7, &["industry"]),
    ("Staff discount", "money off what they buy", 2.0, &["shop"]),
    ("Free travel", "free rides for staff", 1.0, &["transport"]),
    ("Uniform & kit", "no work costs", 2.0, &["transport", "airport"]),
    ("Staff flat discount", "cheaper rent in the owner's flats", 2.0, &["property"]),
    ("Investment advice", "free advice on growing their savings", 0.5, &["finance"]),
];

/// What trade a venture is in, for choosing perks.
fn trade(v: &Venture) -> &str {
    match v.kind {
        VentureKind::Tech => "tech",
        VentureKind::Airport => "airport",
        VentureKind::Property => "property",
        VentureKind::Custom => {
            let c = v.custom.as_ref();
            if c.map(|c| c.what.contains("gym")).unwrap_or(false) {
                "gym"
            } else {
                c.map(|c| c.category.as_str()).unwrap_or("")
            }
        }
    }
}

fn menu(name: &str) -> Option<&'static (&'static str, &'static str, f64, &'static [&'static str])> {
    MENU.iter().find(|m| m.0 == name)
}

/// How well a perk suits a venture's trade: its own trade's perks first.
fn suits(m: &(&str, &str, f64, &[&str]), t: &str) -> f64 {
    if m.3.contains(&t) || (t == "gym" && m.3.contains(&"leisure")) {
        0.6
    } else if m.3.contains(&"all") {
        0.2
    } else {
        -1.0
    }
}

/// The perks a venture offers: what its owner chose, or (before they've
/// chosen) the usual ones for its trade.
pub fn perks_of(v: &Venture) -> Vec<Perk> {
    if !v.perks.is_empty() {
        return v.perks.iter().filter_map(|p| menu(p)).map(|m| (m.0, m.1)).collect();
    }
    let t = trade(v);
    MENU.iter().filter(|m| m.3.contains(&t) || ["Health cover", "Paid holidays", "Profit bonus"].contains(&m.0)).map(|m| (m.0, m.1)).collect()
}

/// What a venture's perks cost a day for each person on staff.
pub fn perk_cost(v: &Venture) -> f64 {
    v.perks.iter().filter_map(|p| menu(p)).map(|m| m.2).sum()
}

impl World {
    /// The owner's taste in perks: how much they'd like to give one.
    fn perk_wish(&self, v: &Venture, name: &str) -> f64 {
        let Some(m) = menu(name) else { return -9.0 };
        let (agree, consc) = self.agents.get(&v.owner).map(|a| (a.traits.agreeableness as f64, a.traits.conscientiousness as f64)).unwrap_or((0.5, 0.5));
        suits(m, trade(v)) + 0.3 * agree - m.2 * (0.04 + 0.08 * consc)
    }

    /// The owner picks the venture's perks for the first time.
    fn choose_perks(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let agree = self.agents.get(&v.owner).map(|a| a.traits.agreeableness as f64).unwrap_or(0.5);
        let n = 3 + (agree * 3.0).round() as usize;
        let mut ranked: Vec<(&str, f64)> = MENU.iter().map(|m| (m.0, self.perk_wish(&v, m.0) + rf(-0.25, 0.25) as f64)).filter(|x| x.1 > -0.5).collect();
        ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
        let chosen: Vec<String> = ranked.into_iter().take(n).map(|x| x.0.to_string()).collect();
        let on = self.name(v.owner);
        let list = chosen.join(", ");
        let cost: f64 = chosen.iter().filter_map(|p| menu(p)).map(|m| m.2).sum();
        self.civic.ventures.list[i].perks = chosen;
        self.log("perks_chosen", v.owner, None, v.place, format!("{on} chose the staff perks at {}: {list} (${cost:.1} a day per person).", v.name), json!({"venture": v.id, "cost_per_staff": cost}));
    }

    /// Once a month: cut a perk if they cost too much of what comes in, add
    /// one if times are good.
    fn review_perks(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let staff = v.staff.len().max(1) as f64;
        let monthly = perk_cost(&v) * staff * 30.0;
        let income: f64 = v.income_30.iter().sum();
        let on = self.name(v.owner);
        if v.perks.len() > 2 && monthly > income * 0.25 {
            let Some(drop) = v.perks.iter().filter(|p| menu(p).map(|m| m.2 > 0.0).unwrap_or(false)).min_by(|a, b| self.perk_wish(&v, a).total_cmp(&self.perk_wish(&v, b))).cloned() else { return };
            self.civic.ventures.list[i].perks.retain(|p| *p != drop);
            for s in &v.staff {
                if let Some(a) = self.agents.get_mut(s) {
                    a.mood = lift(a.mood, -0.05);
                    a.remember(format!("{} cut our {drop} perk to save money.", v.name));
                }
            }
            self.log("perks_changed", v.owner, None, v.place, format!("Money is tight at {}: {on} cut the staff's {drop}. The perks cost ${monthly:.0} a month against ${income:.0} coming in.", v.name), json!({"venture": v.id, "dropped": drop}));
            return;
        }
        let agree = self.agents.get(&v.owner).map(|a| a.traits.agreeableness as f64).unwrap_or(0.5);
        if v.perks.len() < 9 && income > monthly * 4.0 + 1500.0 && chance(0.2 + 0.4 * agree) {
            // Only a perk that still leaves a safe margin: after adding it,
            // perks must cost at most 15% of income (they're cut above 25%).
            let room = income * 0.15 - monthly;
            let add = MENU.iter().filter(|m| !v.perks.iter().any(|p| p == m.0) && m.2 * staff * 30.0 <= room).map(|m| (m.0, self.perk_wish(&v, m.0) + rf(-0.2, 0.2) as f64)).filter(|x| x.1 > -0.3).max_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0);
            let Some(add) = add else { return };
            let what = menu(add).map(|m| m.1).unwrap_or("");
            self.civic.ventures.list[i].perks.push(add.to_string());
            for s in &v.staff {
                if let Some(a) = self.agents.get_mut(s) {
                    a.mood = lift(a.mood, 0.06);
                    a.remember(format!("{} gave us a new perk: {add} ({what}).", v.name));
                }
            }
            self.log("perks_changed", v.owner, None, v.place, format!("Business is good at {}: {on} added a new staff perk — {add} ({what}).", v.name), json!({"venture": v.id, "added": add}));
        }
    }

    /// Daily: what each perk does for a venture's staff, and what it costs.
    pub(super) fn venture_perks_day(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let Some(pid) = v.place else { return };
        if v.staff.is_empty() {
            return;
        }
        if v.perks.is_empty() {
            self.choose_perks(i);
        }
        let year = self.year;
        let month = (year * 12.0).floor();
        let new_month = ((year - 1.0 / 365.0) * 12.0).floor() < month;
        if new_month {
            self.review_perks(i);
        }
        let v = self.civic.ventures.list[i].clone();
        let perks: Vec<&str> = v.perks.iter().map(|p| p.as_str()).collect();
        let has = |p: &str| perks.contains(&p);
        let weekday = !self.is_weekend();
        // The owner pays for them.
        let cost = perk_cost(&v) * v.staff.len() as f64;
        if cost > 0.0 {
            self.pay_from(v.owner, cost);
        }
        // Profit bonus: 5% of last month's takings, paid on the first of the month.
        if new_month && has("Profit bonus") {
            let pool = v.income_30.iter().sum::<f64>() * if has("Share options") { 0.07 } else { 0.05 };
            if pool >= 10.0 {
                let each = pool / v.staff.len() as f64;
                self.pay_from(v.owner, pool);
                for s in &v.staff {
                    if let Some(a) = self.agents.get_mut(s) {
                        a.earn("bonuses", each);
                    }
                }
                self.log("staff_bonus", v.owner, None, Some(pid), format!("{} paid its staff a profit bonus: ${pool:.0} shared among {} (${each:.0} each).", v.name, v.staff.len()), json!({"pool": pool, "each": each}));
            }
        }
        // A team retreat now and then: the team gets closer.
        if has("Team retreats") && chance(0.004) && v.staff.len() >= 2 {
            for (x, &a) in v.staff.iter().enumerate() {
                for &b in &v.staff[x + 1..] {
                    if let Some(r) = self.rels.get_mut(&key(a, b)) {
                        r.affinity = (r.affinity + 0.06).min(1.0);
                    }
                }
                if let Some(p) = self.agents.get_mut(&a) {
                    p.mood = lift(p.mood, 0.15);
                    p.remember(format!("{} took the whole team away on a retreat.", v.name));
                }
            }
            self.log("staff_perk", v.owner, None, Some(pid), format!("{} took its {} staff away on a team retreat.", v.name, v.staff.len()), json!({}));
        }
        // The company's own device, free, for anyone who hasn't got the latest.
        if has("Free device") {
            if let Some(t) = self.civic.tech.get_mut(&v.id) {
                let g = t.generation;
                for s in &v.staff {
                    if t.owners.get(s).map(|x| *x < g).unwrap_or(true) {
                        t.owners.insert(*s, g);
                    }
                }
            }
        }
        for s in v.staff.clone() {
            let Some(a) = self.agents.get(&s) else { continue };
            if !a.alive() || a.workplace != Some(pid) {
                continue;
            }
            let n = self.name(s);
            let joined_today = v.hired.get(&s).map(|h| year - h < 1.0 / 365.0).unwrap_or(false);
            let young_kids = a.children.iter().any(|c| self.agents.get(c).map(|k| k.alive() && k.age_years < 12.0).unwrap_or(false));
            let birthday = (a.age_years.fract() * 365.0) < 1.0;
            if has("Pension") {
                *self.bank.deposits.entry(s).or_default() += 3.0;
            }
            let a = self.agents.get_mut(&s).unwrap();
            if joined_today {
                a.remember(format!("My perks at {}: {}.", v.name, perks.join(", ")));
            }
            if has("Pension") {
                a.note_income("pension", 3.0);
            }
            if has("Health cover") && a.health < 0.6 {
                a.health = (a.health + 0.02).min(1.0);
            }
            if has("Gym membership") {
                a.health = (a.health + 0.006).min(1.0);
            }
            if has("Safety gear") {
                a.health = (a.health + 0.003).min(1.0);
            }
            if weekday && (has("Staff meals") || has("Canteen meals")) {
                a.hunger = a.hunger.min(0.35);
            }
            if has("Flexible hours") || has("Free travel") {
                a.energy = (a.energy + 0.03).min(1.0);
            }
            if has("Four-day week") {
                a.energy = (a.energy + 0.04).min(1.0);
                a.mood = lift(a.mood, 0.004);
            }
            if weekday && has("Free coffee") {
                a.energy = (a.energy + 0.01).min(1.0);
            }
            if has("Childcare help") && young_kids {
                a.energy = (a.energy + 0.03).min(1.0);
                a.mood = lift(a.mood, 0.005);
            }
            if weekday && has("Learning budget") {
                *a.talents.entry("science".into()).or_default() = (a.talents.get("science").copied().unwrap_or(0.0) + 0.0015).min(1.0);
            }
            if weekday && has("Tools & training") {
                *a.talents.entry("carpentry".into()).or_default() = (a.talents.get("carpentry").copied().unwrap_or(0.0) + 0.0015).min(1.0);
            }
            if weekday && has("Training") {
                *a.talents.entry("science".into()).or_default() = (a.talents.get("science").copied().unwrap_or(0.0) + 0.001).min(1.0);
            }
            if weekday && has("Guest tips") {
                a.earn("tips", rf(2.0, 12.0) as f64);
            }
            if weekday && has("Output bonus") {
                a.earn("bonuses", 8.0);
            }
            if has("Housing allowance") {
                a.earn("perks", 5.0);
            }
            if has("Staff discount") || has("Uniform & kit") || has("Staff flat discount") {
                a.earn("perks", 2.0);
            }
            // A little treat now and then.
            let treat = if has("Birthday off") && birthday {
                Some(("took their birthday off, on full pay, from", 1.0))
            } else if has("Mental health days") && a.mood < 0.3 {
                Some(("took a mental health day from", 0.03))
            } else if has("Free stays") {
                Some(("spent a free night in a guest room at", 0.006))
            } else if has("Staff parties") {
                Some(("had a staff party at", 0.008))
            } else if has("Free entry") {
                Some(("brought the family in free to", 0.008))
            } else if has("Wellness days") {
                Some(("took a wellness day from", 0.006))
            } else if has("Free staff flights") {
                Some(("took a free staff flight from", 0.004))
            } else {
                None
            };
            let mut logged = None;
            if let Some((how, p)) = treat {
                if rand::random_bool(p) {
                    a.mood = lift(a.mood, 0.2);
                    a.energy = (a.energy + 0.2).min(1.0);
                    a.remember(format!("I {how} {} — one of the staff perks.", v.name));
                    logged = Some(format!("{n} {how} {} — a staff perk.", v.name));
                }
            }
            if logged.is_none() && has("Paid holidays") && rand::random_bool(0.004) {
                a.mood = lift(a.mood, 0.25);
                a.energy = 1.0;
                logged = Some(format!("{n} took a few paid days off from {}.", v.name));
            }
            if let Some(t) = logged {
                self.log("staff_perk", s, None, Some(pid), t, json!({}));
            }
        }
    }
}
