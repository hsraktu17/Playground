//! Intimacy, written fade-to-black: the log records that something happened,
//! never details. Consent is explicit: each person decides for themselves
//! from their own feelings and temperament, both must say yes, a no is
//! respected (and logged), and nobody who is drunk that night can consent.
//! Couples, married or not, can decide together to have a child.

use super::*;
use serde_json::json;

impl World {
    fn milestone(&mut self, a: AgentId, b: AgentId, what: &str) -> bool {
        let (x, y) = key(a, b);
        self.civic.firsts.insert((x, y, what.to_string()))
    }

    fn drunk_tonight(&self, id: AgentId) -> bool {
        self.civic.drunk_on.get(&id).map(|d| *d == (self.year * 365.0).floor() as i64).unwrap_or(false)
    }

    /// Does `who` want this, with `with`, right now? Their own call.
    fn wants(&self, who: AgentId, with: AgentId, act: &str) -> bool {
        let (Some(a), Some(r)) = (self.agents.get(&who), self.rels.get(&key(who, with))) else { return false };
        if !a.is_adult() || a.status != Status::Alive || self.in_jail(who) || self.in_jail(with) {
            return false;
        }
        let t = &a.traits;
        let committed = matches!(r.bond, Bond::Dating | Bond::Engaged | Bond::Married);
        let taken_elsewhere = self.partner_of(who).is_some_and(|p| p != with);
        let p = match act {
            "kiss" => r.romance as f64 * 1.2 + if committed { 0.3 } else { 0.0 } - 0.2,
            "night" => {
                if !committed {
                    return false;
                }
                0.3 + r.romance as f64 * 0.5 + 0.2 * r.trust as f64 + 0.1 * t.openness as f64
            }
            "casual" => {
                if taken_elsewhere && t.conscientiousness > 0.4 {
                    return false;
                }
                r.romance as f64 * 0.8 + 0.3 * t.openness as f64 + 0.2 * t.extraversion as f64 - 0.4 * t.conscientiousness as f64
            }
            "baby" => {
                let longs = a.backstory.to_lowercase().contains("family");
                // The Growth Plan's baby bonus and child benefit make a family feel affordable.
                let plan = self.plan_on();
                let base = if longs { 0.7 } else { 0.25 + 0.3 * t.agreeableness as f64 } + if plan { 0.15 } else { 0.0 };
                base * (0.5 + r.romance as f64 * 0.5) * if a.money > 300.0 || plan { 1.0 } else { 0.4 }
            }
            _ => 0.0,
        };
        chance(p.clamp(0.0, 0.95))
    }

    /// Both decide. Returns true only on two yeses; logs a respectful no.
    fn consent(&mut self, a: AgentId, b: AgentId, act: &str, place: u32) -> bool {
        if self.drunk_tonight(a) || self.drunk_tonight(b) {
            if act == "casual" && chance(0.5) {
                let (na, nb) = (self.name(a), self.name(b));
                self.log("waited", a, Some(b), Some(place), format!("{na} and {nb} were into each other but had both been drinking, so they agreed to wait until they were sober."), json!({"act": act}));
            }
            return false;
        }
        let (ya, yb) = (self.wants(a, b, act), self.wants(b, a, act));
        if ya && yb {
            return true;
        }
        if ya != yb && act != "kiss" && chance(0.4) {
            let (asker, decliner) = if ya { (a, b) } else { (b, a) };
            let (na, nd) = (self.name(asker), self.name(decliner));
            let what = match act {
                "baby" => "talked about having a baby",
                "casual" => "asked to go home together",
                _ => "wanted to stay over",
            };
            self.log("declined", decliner, Some(asker), Some(place), format!("{na} {what}; {nd} said not yet, and {na} respected that."), json!({"act": act}));
            self.feel(asker, if act == "baby" { "sad" } else { "calm" });
        }
        false
    }

    /// A moment between two people who are together right now.
    pub(super) fn tender_moment(&mut self, a: AgentId, b: AgentId, place: u32) {
        if !self.can_romance(a, b) {
            return;
        }
        let (bond, rom) = {
            let r = self.rel(a, b);
            (r.bond, r.romance)
        };
        if rom < 0.45 || !chance(0.25) {
            return;
        }
        if !self.consent(a, b, "kiss", place) {
            return;
        }
        let (na, nb) = (self.name(a), self.name(b));
        {
            let r = self.rel(a, b);
            r.romance = (r.romance + 0.05).min(1.0);
        }
        self.feel(a, "loving");
        self.feel(b, "loving");
        if self.milestone(a, b, "kiss") {
            let where_ = pick(&["by the lake", "under the oaks in the park", "on the walk home", "outside the cafe", "in the rain"]);
            self.log("kiss", a, Some(b), Some(place), format!("{na} and {nb} shared their first kiss {where_}."), json!({"first": true}));
            for (x, y) in [(a, &nb), (b, &na)] {
                if let Some(g) = self.agents.get_mut(&x) {
                    g.remember(format!("My first kiss with {y}."));
                }
            }
            if !matches!(bond, Bond::Dating | Bond::Engaged | Bond::Married) && self.partner_of(a).is_some_and(|p| p != b) {
                self.start_affair(a, b, place);
            }
        }
    }

    /// Once a day: couples' nights, and deciding about children.
    pub(super) fn intimacy_day(&mut self) {
        let couples: Vec<(AgentId, AgentId, Bond)> =
            self.rels.values().filter(|r| matches!(r.bond, Bond::Dating | Bond::Engaged | Bond::Married)).map(|r| (r.a, r.b, r.bond)).collect();
        for (a, b, bond) in couples {
            let ok = [a, b].iter().all(|x| self.agents.get(x).map(|g| g.status == Status::Alive && g.is_adult()).unwrap_or(false));
            if !ok {
                continue;
            }
            let home = self.agents[&a].home;
            // The Growth Plan's date-night vouchers give couples more evenings together;
            // a night still needs both to say yes, sober.
            let plan = self.plan_on();
            let p_night = match (bond == Bond::Married, plan) { (true, true) => 0.35, (true, false) => 0.25, (false, true) => 0.22, (false, false) => 0.15 };
            if chance(p_night) && self.consent(a, b, "night", home) {
                if plan {
                    self.book("date-night vouchers", -8.0);
                    *self.civic.growth_plan.spent.entry("date-night vouchers".into()).or_default() += 8.0;
                }
                let (na, nb) = (self.name(a), self.name(b));
                {
                    let r = self.rel(a, b);
                    r.romance = (r.romance + 0.03).min(1.0);
                    r.trust = (r.trust + 0.02).min(1.0);
                }
                for x in [a, b] {
                    if let Some(g) = self.agents.get_mut(&x) {
                        g.mood = lift(g.mood, 0.08);
                        g.social = (g.social + 0.2).min(1.0);
                    }
                }
                if self.milestone(a, b, "night") {
                    self.log("first_night", a, Some(b), Some(home), format!("{na} and {nb} spent their first night together."), json!({}));
                    self.feel(a, "loving");
                    self.feel(b, "loving");
                }
            }
            // Children: a joint decision, married or not.
            let k = key(a, b);
            let can_conceive = self.agents[&a].gender != self.agents[&b].gender;
            let expecting = [a, b].iter().any(|x| self.agents.get(x).map(|g| g.pregnant_since.is_some()).unwrap_or(false));
            if can_conceive && !expecting && !self.civic.trying.contains(&k) && chance(if self.plan_on() { 0.09 } else { 0.03 }) && self.consent(a, b, "baby", home) {
                self.civic.trying.insert(k);
                let (na, nb) = (self.name(a), self.name(b));
                let wed = if bond == Bond::Married { "" } else { " — no wedding needed" };
                self.log("baby_plans", a, Some(b), Some(home), format!("{na} and {nb} decided together to try for a baby{wed}."), json!({"married": bond == Bond::Married}));
                self.feel(a, "hopeful");
                self.feel(b, "hopeful");
            }
        }
        // Couples who split stop trying.
        let rels = &self.rels;
        self.civic.trying.retain(|k| rels.get(k).map(|r| matches!(r.bond, Bond::Dating | Bond::Engaged | Bond::Married)).unwrap_or(false));
    }

    /// After a night at the pub: two single (or careless) people might go home
    /// together, if both want to and neither is drunk.
    pub(super) fn maybe_one_night(&mut self, a: AgentId, b: AgentId, place: u32) {
        if !self.can_romance(a, b) || matches!(self.rel(a, b).bond, Bond::Dating | Bond::Engaged | Bond::Married) {
            return;
        }
        if self.civic.tonight.contains(&key(a, b)) || !chance(0.3) || !self.consent(a, b, "casual", place) {
            return;
        }
        self.civic.tonight.insert(key(a, b));
        let (na, nb) = (self.name(a), self.name(b));
        self.log("one_night_stand", a, Some(b), Some(place), format!("{na} went home with {nb} after the pub. Neither mentioned it the next day."), json!({}));
        let spark = chance(0.5);
        {
            let r = self.rel(a, b);
            if spark {
                r.romance = (r.romance + 0.2).min(1.0);
            } else {
                r.affinity = (r.affinity - 0.08).max(-1.0);
            }
        }
        for (x, y) in [(a, &nb), (b, &na)] {
            if let Some(g) = self.agents.get_mut(&x) {
                g.remember(format!("I spent a night with {y}. {}", if spark { "I can't stop thinking about it." } else { "It's a bit awkward now." }));
            }
            self.feel(x, if spark { "flirty" } else { "ashamed" });
        }
        for (x, y) in [(a, b), (b, a)] {
            if self.partner_of(x).is_some_and(|p| p != y) {
                self.start_affair(x, y, place);
            }
        }
    }

    /// Is this couple trying for a child (or married)?
    pub(super) fn wants_child(&self, mom: AgentId, dad: AgentId) -> bool {
        self.civic.trying.contains(&key(mom, dad))
    }
}
