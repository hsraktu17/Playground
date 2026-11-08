//! Staff perks: every venture looks after the people who work there, each in
//! its own way. No bond (only the airport has one); just reasons to stay.
//! All rule-based, no AI calls.

use super::ventures::{Venture, VentureKind};
use super::*;
use serde_json::json;

/// A perk: (name, what it means for staff).
type Perk = (&'static str, &'static str);

const COMMON: &[Perk] = &[
    ("Health cover", "the venture pays for clinic visits"),
    ("Paid holidays", "a few days off now and then, on full pay"),
    ("Profit bonus", "5% of each month's takings shared among the staff"),
];

/// The perks a venture offers, by what it is.
pub fn perks_of(v: &Venture) -> Vec<Perk> {
    let mut p: Vec<Perk> = COMMON.to_vec();
    let what = v.custom.as_ref().map(|c| c.what.as_str()).unwrap_or("");
    let cat = v.custom.as_ref().map(|c| c.category.as_str()).unwrap_or("");
    let extra: &[Perk] = match v.kind {
        VentureKind::Airport => &[("Free staff flights", "a short trip away now and then"), ("Canteen meals", "free meals on every shift")],
        VentureKind::Tech => &[("Learning budget", "courses that build science skills"), ("Flexible hours", "less tiring days"), ("Share options", "a slice of the company's growth")],
        VentureKind::Property => &[("Staff flat discount", "cheaper rent in the owner's flats")],
        VentureKind::Custom => match cat {
            "hospitality" => &[("Staff meals", "free meals from the kitchen"), ("Guest tips", "a share of what guests leave"), ("Free stays", "a night in a guest room now and then")],
            "leisure" if what.contains("gym") => &[("Free gym", "train for free: better health"), ("Wellness days", "time off to rest")],
            "leisure" => &[("Free entry", "staff and their families get in free"), ("Staff parties", "fun nights for the team")],
            "industry" => &[("Tools & training", "builds carpentry skills"), ("Safety gear", "fewer injuries"), ("Output bonus", "extra pay when the works is busy")],
            "shop" => &[("Staff discount", "money off what they buy"), ("Staff meals", "free lunch on shift")],
            "transport" => &[("Free travel", "free rides for staff"), ("Uniform & kit", "no work costs")],
            _ => &[("Training", "courses that build skills"), ("Flexible hours", "less tiring days")],
        },
    };
    p.extend_from_slice(extra);
    p
}

impl World {
    /// Daily: what each perk does for a venture's staff.
    pub(super) fn venture_perks_day(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let Some(pid) = v.place else { return };
        if v.staff.is_empty() {
            return;
        }
        let perks: Vec<&str> = perks_of(&v).iter().map(|p| p.0).collect();
        let has = |p: &str| perks.contains(&p);
        let weekday = !self.is_weekend();
        let year = self.year;
        let month = (year * 12.0).floor();
        let new_month = ((year - 1.0 / 365.0) * 12.0).floor() < month;
        // Profit bonus: 5% of last month's takings, paid on the first of the month.
        if new_month && has("Profit bonus") {
            let pool = v.income_30.iter().sum::<f64>() * if has("Share options") { 0.07 } else { 0.05 };
            if pool >= 10.0 {
                let each = pool / v.staff.len() as f64;
                for s in &v.staff {
                    if let Some(a) = self.agents.get_mut(s) {
                        a.earn("bonuses", each);
                    }
                }
                self.log("staff_bonus", v.owner, None, Some(pid), format!("{} paid its staff a profit bonus: ${pool:.0} shared among {} (${each:.0} each).", v.name, v.staff.len()), json!({"pool": pool, "each": each}));
            }
        }
        for s in v.staff.clone() {
            let Some(a) = self.agents.get(&s) else { continue };
            if !a.alive() || a.workplace != Some(pid) {
                continue;
            }
            let n = self.name(s);
            let joined_today = v.hired.get(&s).map(|h| year - h < 1.0 / 365.0).unwrap_or(false);
            let a = self.agents.get_mut(&s).unwrap();
            if joined_today {
                a.remember(format!("My perks at {}: {}.", v.name, perks.join(", ")));
            }
            if has("Health cover") && a.health < 0.6 {
                a.health = (a.health + 0.02).min(1.0);
            }
            if has("Free gym") {
                a.health = (a.health + 0.008).min(1.0);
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
            if has("Staff discount") || has("Uniform & kit") {
                a.earn("perks", 2.0);
            }
            // A little treat now and then.
            let treat = if has("Free stays") {
                Some(("spent a free night in a guest room at", 0.006))
            } else if has("Staff parties") {
                Some(("had a staff party at", 0.008))
            } else if has("Free entry") {
                Some(("brought the family in free to", 0.008))
            } else if has("Wellness days") {
                Some(("took a wellness day from", 0.006))
            } else {
                None
            };
            let mut logged = None;
            if let Some((how, p)) = treat {
                if rand::random_bool(p) {
                    a.mood = lift(a.mood, 0.2);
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
