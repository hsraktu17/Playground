//! The inner and bodily life that makes a being feel human: temperament
//! (soft-spoken, blunt, helpful, hot-headed...), mood swings, the mid-life
//! crisis, a monthly cycle for women (periods, PMS, PCOD, late periods),
//! pregnancy (missed period, test, morning sickness, cravings, leave, birth,
//! and rarely a loss), empathy and sympathy for people who are hurting,
//! everyday helpfulness, and grudges that can turn into petty, non-violent
//! revenge or fade into forgiveness. All rule-based; it also feeds the prompt.

use super::*;
use serde_json::json;

const PREGNANCY_WEEKS: f64 = 39.0;

impl World {
    pub fn temperament(&self, id: AgentId) -> Vec<&'static str> {
        let Some(a) = self.agents.get(&id) else { return vec![] };
        let t = &a.traits;
        let mut v = vec![];
        if t.extraversion < 0.35 && t.agreeableness > 0.5 {
            v.push("soft-spoken");
        }
        if t.extraversion > 0.7 {
            v.push("loud and outgoing");
        }
        if t.agreeableness > 0.7 {
            v.push("helpful");
        }
        if t.agreeableness > 0.6 && t.neuroticism > 0.4 {
            v.push("deeply empathetic");
        }
        if t.agreeableness < 0.35 {
            v.push("blunt");
        }
        if t.agreeableness < 0.4 && t.neuroticism > 0.6 {
            v.push("hot-headed and slow to forgive");
        }
        if t.neuroticism > 0.7 {
            v.push("prone to mood swings");
        }
        if t.neuroticism < 0.25 {
            v.push("steady");
        }
        if t.openness > 0.75 {
            v.push("dreamy");
        }
        v
    }

    pub fn in_crisis(&self, id: AgentId) -> bool {
        self.agents.get(&id).map(|a| a.crisis_until > self.year).unwrap_or(false)
    }

    pub fn pregnancy_weeks(&self, id: AgentId) -> Option<f64> {
        self.agents.get(&id)?.pregnant_since.map(|s| (self.year - s) * 52.0)
    }

    /// On maternity leave: the last weeks before the birth.
    pub fn on_leave(&self, id: AgentId) -> bool {
        self.pregnancy_weeks(id).map(|w| w >= 35.0).unwrap_or(false)
    }

    fn menstruating_age(a: &Agent) -> bool {
        a.gender == Gender::Female && (12.0..50.0).contains(&a.age_years) && a.status == Status::Alive
    }

    /// Phase of the cycle, if any: "period", "pms" or None.
    pub fn cycle_phase(&self, id: AgentId) -> Option<&'static str> {
        let a = self.agents.get(&id)?;
        if !Self::menstruating_age(a) || a.pregnant_since.is_some() || a.period_late > 0 {
            return None;
        }
        match a.cycle_day {
            0..=4 => Some("period"),
            24..=27 => Some("pms"),
            _ => None,
        }
    }

    // ---------- conception & pregnancy ----------

    /// Called where a birth used to happen instantly: now a pregnancy begins.
    pub(super) fn conceive(&mut self, mom: AgentId, dad: AgentId) {
        let year = self.year;
        let pcod = self.agents.get(&mom).and_then(|a| a.pcod).unwrap_or(false);
        if pcod && chance(0.5) {
            return;
        }
        if let Some(a) = self.agents.get_mut(&mom) {
            if a.pregnant_since.is_some() {
                return;
            }
            a.pregnant_since = Some(year);
            a.baby_father = Some(dad);
            a.pregnancy_known = false;
        }
    }

    fn pregnancy_day(&mut self, id: AgentId) {
        let Some(w) = self.pregnancy_weeks(id) else { return };
        let (name, home, dad) = {
            let a = &self.agents[&id];
            (a.name.clone(), a.home, a.baby_father)
        };
        let dn = dad.map(|d| self.name(d)).unwrap_or_else(|| "her partner".into());
        if !self.agents[&id].pregnancy_known && w >= 5.0 {
            if let Some(a) = self.agents.get_mut(&id) {
                a.pregnancy_known = true;
                a.remember(format!("My period was late — I took a test, and I'm pregnant with {dn}'s baby."));
            }
            self.log("pregnancy", id, dad, Some(home), format!("{name}'s period was late. She took a test: she's pregnant! She told {dn} first."), json!({"weeks": w}));
            self.feel(id, "excited");
            if let Some(d) = dad {
                self.feel(d, "joyful");
                if let Some(x) = self.agents.get_mut(&d) {
                    x.remember(format!("{name} is pregnant with our baby."));
                }
            }
            return;
        }
        // Rarely, early on, a pregnancy is lost.
        if w < 12.0 && chance(0.0008) {
            if let Some(a) = self.agents.get_mut(&id) {
                a.pregnant_since = None;
                a.baby_father = None;
                a.mood = (a.mood - 0.35).max(0.0);
                a.remember("We lost the pregnancy.".to_string());
                a.cycle_day = 0;
            }
            if self.agents[&id].pregnancy_known {
                self.log("miscarriage", id, dad, Some(home), format!("{name} and {dn} lost their pregnancy. They are grieving quietly."), json!({"weeks": w}));
                self.cry(id, "losing the baby");
                if let Some(d) = dad {
                    self.feel(d, "heartbroken");
                }
            }
            return;
        }
        if (6.0..14.0).contains(&w) && chance(0.08) {
            if let Some(a) = self.agents.get_mut(&id) {
                a.energy = (a.energy - 0.2).max(0.0);
            }
            self.feel(id, "tired");
            if chance(0.3) {
                self.log("morning_sickness", id, None, Some(home), format!("{name} spent the morning sick — the first trimester is hard."), json!({}));
            }
        } else if (14.0..35.0).contains(&w) && chance(0.04) {
            let crave = pick(&["pickles and ice cream", "spicy noodles at midnight", "mangoes, lots of mangoes", "chocolate with chips"]);
            if let Some(a) = self.agents.get_mut(&id) {
                a.hunger = (a.hunger + 0.3).min(1.0);
            }
            if chance(0.4) {
                self.log("craving", id, dad, Some(home), format!("{name} is craving {crave}; {dn} went out to find some."), json!({}));
            }
        }
        if (35.0..35.14).contains(&w) {
            self.log("maternity_leave", id, None, Some(home), format!("{name} has started maternity leave."), json!({}));
        }
        if w >= PREGNANCY_WEEKS && chance(0.35) {
            if let Some(a) = self.agents.get_mut(&id) {
                a.pregnant_since = None;
                a.baby_father = None;
                a.pregnancy_known = false;
                a.cycle_day = 0;
                a.period_late = 0;
            }
            let father = dad.filter(|d| self.agents.get(d).is_some()).unwrap_or(id);
            self.birth(id, father);
        }
    }

    // ---------- the monthly cycle ----------

    fn cycle_day_tick(&mut self, id: AgentId) {
        let Some(a) = self.agents.get(&id) else { return };
        if a.pcod.is_none() && a.gender == Gender::Female {
            let has = chance(0.1);
            self.agents.get_mut(&id).unwrap().pcod = Some(has);
        }
        let a = &self.agents[&id];
        if !Self::menstruating_age(a) || a.pregnant_since.is_some() {
            return;
        }
        let pcod = a.pcod.unwrap_or(false);
        let stressed = a.mood < 0.22;
        let (name, home, partner) = (a.name.clone(), a.home, self.partner_of(id));
        // Advance the cycle; PCOD and stress delay it.
        let stressed = stressed || a.mood < 0.3;
        let advance = if a.cycle_day >= 27 {
            let hold = if pcod {
                0.85
            } else if a.period_late > 0 {
                0.8
            } else if stressed {
                0.3
            } else {
                0.08
            };
            !chance(hold)
        } else {
            !(pcod && chance(0.25))
        };
        let a = self.agents.get_mut(&id).unwrap();
        if !advance {
            if a.cycle_day >= 27 {
                a.period_late = a.period_late.saturating_add(1);
            }
        } else if a.cycle_day >= 27 {
            a.cycle_day = 0;
            a.period_late = 0;
        } else {
            a.cycle_day += 1;
        }
        let (late, day) = (a.period_late, a.cycle_day);
        if late == 6 {
            if let Some(a) = self.agents.get_mut(&id) {
                a.late_cycles += 1;
            }
            let worry = if partner.is_some() { " — she and her partner wonder if she might be pregnant" } else { "" };
            self.log("period_late", id, partner, Some(home), format!("{name}'s period is late{worry}."), json!({"pcod": pcod, "stressed": stressed}));
            self.feel(id, "anxious");
        }
        if late == 10 && partner.is_some() {
            let why = if pcod { "PCOD" } else if stressed { "stress" } else { "nothing serious" };
            self.log("negative_test", id, partner, Some(home), format!("{name} took a pregnancy test: negative. The late period was {why}."), json!({}));
        }
        if pcod && late == 12 && self.agents[&id].late_cycles >= 3 && !self.agents[&id].memories.iter().any(|m| m.contains("PCOD")) {
            let hosp = self.place_of(PlaceKind::Hospital);
            if let Some(a) = self.agents.get_mut(&id) {
                a.remember("The doctor diagnosed me with PCOD — that's why my periods are so irregular.".to_string());
                a.money -= 40.0;
            }
            self.log("diagnosis", id, None, Some(hosp), format!("{name} saw a doctor about her irregular periods and was diagnosed with PCOD. It explains a lot."), json!({"condition": "PCOD"}));
            self.feel(id, "anxious");
        }
        if late > 0 {
            return;
        }
        match day {
            0..=4 => {
                let bad = if day <= 1 { 0.18 } else { 0.08 };
                if let Some(a) = self.agents.get_mut(&id) {
                    a.energy = (a.energy - bad).max(0.0);
                    a.mood = (a.mood - bad * 0.4).max(0.0);
                    a.hunger = (a.hunger + 0.05).min(1.0);
                }
                if day == 0 {
                    self.feel(id, pick(&["tired", "irritable", "moody"]));
                    if chance(0.12) {
                        let how = pick(&["had bad cramps and stayed in with a hot water bottle", "felt drained and skipped the evening plans", "craved chocolate all day", "was snappy and just wanted to be left alone"]);
                        self.log("period", id, None, Some(home), format!("{name} {how} — her period started."), json!({}));
                    }
                    if let Some(p) = partner.filter(|p| !self.in_jail(*p) && !self.in_jail(id)) {
                        let caring = self.agents.get(&p).map(|x| x.traits.agreeableness).unwrap_or(0.0);
                        if chance(0.25 * caring as f64) {
                            let pn = self.name(p);
                            let what = pick(&["brought her a hot water bottle and tea", "made her favourite comfort food", "picked up chocolate and painkillers", "let her have the whole couch and the remote"]);
                            self.log("cared_for", p, Some(id), Some(home), format!("{pn} {what} while {name} had cramps."), json!({}));
                            let r = self.rel(p, id);
                            r.affinity = (r.affinity + 0.05).min(1.0);
                            r.trust = (r.trust + 0.03).min(1.0);
                            self.feel(id, "grateful");
                        }
                    }
                }
            }
            24..=27 => {
                if chance(0.25) {
                    self.mood_swing(id, true);
                }
            }
            _ => {}
        }
    }

    // ---------- mood swings & mid-life ----------

    fn mood_swing(&mut self, id: AgentId, pms: bool) {
        let Some(a) = self.agents.get_mut(&id) else { return };
        let up = chance(0.4);
        let d = rf(0.08, 0.2);
        a.mood = if up { (a.mood + d).min(1.0) } else { (a.mood - d).max(0.0) };
        let (name, loc) = (a.name.clone(), a.location);
        let e = if up { pick(&["joyful", "playful", "excited"]) } else { pick(&["irritable", "sad", "moody", "angry"]) };
        self.feel(id, e);
        if chance(0.08) {
            let why = if pms { " (PMS)" } else { "" };
            let text = if up { format!("{name} went from gloomy to giddy in an afternoon{why}.") } else { format!("{name} snapped at nobody in particular and then felt awful about it{why}.") };
            self.log("mood_swing", id, None, Some(loc), text, json!({"up": up, "pms": pms}));
        }
    }

    fn midlife(&mut self, id: AgentId) {
        let Some(a) = self.agents.get(&id) else { return };
        let (age, name, loc) = (a.age_years, a.name.clone(), a.location);
        if a.crisis_until > self.year {
            if chance(0.04) {
                let money = a.money;
                let (what, cost) = *[
                    ("bought a shiny motorbike nobody thinks they need", 900.0),
                    ("dyed their hair a bold new colour", 40.0),
                    ("took up the drums, loudly", 150.0),
                    ("got a tattoo", 120.0),
                    ("signed up for a marathon with no training", 30.0),
                    ("stayed up all night writing a novel they'll never finish", 0.0),
                    ("bought a sports car's worth of new clothes", 400.0),
                    ("announced they were 'finding themselves'", 0.0),
                ]
                .get(rand::random_range(0..8))
                .unwrap();
                if money >= cost {
                    if let Some(a) = self.agents.get_mut(&id) {
                        a.money -= cost;
                        a.mood = lift(a.mood, 0.1);
                        if what.contains("drums") {
                            let t = a.talents.entry("music".into()).or_insert(0.0);
                            *t = (*t + 0.05).min(1.0);
                        }
                    }
                    self.log("midlife", id, None, Some(loc), format!("Mid-life crisis: {name} {what}."), json!({"cost": cost}));
                    self.feel(id, "restless");
                }
            }
            return;
        }
        if a.crisis_until > 0.0 && !a.had_crisis {
            // Just ended.
            if let Some(a) = self.agents.get_mut(&id) {
                a.had_crisis = true;
                a.remember("I came out of my mid-life crisis knowing myself a little better.");
            }
            self.log("midlife_over", id, None, Some(loc), format!("{name} has come out the other side of their mid-life crisis, calmer."), json!({}));
            self.feel(id, "calm");
            return;
        }
        if a.had_crisis || !(40.0..52.0).contains(&age) {
            return;
        }
        let p = 0.3 / 365.0 * (0.5 + a.traits.neuroticism as f64) * (1.6 - a.mood as f64);
        if chance(p) {
            let until = self.year + rf(0.8, 2.0) as f64;
            let unmet = self.dreams(id).into_iter().filter(|d| !d.1).count();
            if let Some(a) = self.agents.get_mut(&id) {
                a.crisis_until = until;
                a.remember(format!("At {age:.0} I suddenly felt time slipping away."));
            }
            let why = if unmet > 0 { "staring at dreams they never reached" } else { "wondering if this is all there is" };
            self.log("midlife_start", id, None, Some(loc), format!("{name}, {age:.0}, is having a mid-life crisis — {why}."), json!({"age": age}));
            self.feel(id, "restless");
        }
    }

    // ---------- empathy, sympathy, helpfulness ----------

    /// Someone is hurting: the kind people nearby (or close friends) notice.
    pub(super) fn empathize(&mut self, who: AgentId, why: &str) {
        let Some(a) = self.agents.get(&who) else { return };
        if a.status != Status::Alive {
            return;
        }
        let loc = a.location;
        let mut near: Vec<AgentId> = self.agents.values().filter(|o| o.id != who && o.status == Status::Alive && o.location == loc && o.is_adult() && loc != self.agents[&who].home).map(|o| o.id).collect();
        near.extend(self.pals(who, 0.45, 3));
        near.sort();
        near.dedup();
        let helper = near
            .into_iter()
            .filter(|h| self.agents.get(h).map(|x| x.traits.agreeableness > 0.5 && x.status == Status::Alive).unwrap_or(false))
            .filter(|h| self.agents[&who].grudges.get(h).is_none())
            .max_by(|x, y| {
                let s = |w: &World, h: AgentId| w.agents[&h].traits.agreeableness + w.rels.get(&key(h, who)).map(|r| r.affinity).unwrap_or(0.0);
                s(self, *x).partial_cmp(&s(self, *y)).unwrap()
            });
        let Some(h) = helper else { return };
        let ag = self.agents[&h].traits.agreeableness as f64;
        if !chance(0.25 + 0.45 * ag) {
            return;
        }
        let (hn, wn) = (self.name(h), self.name(who));
        let soft = self.temperament(h).contains(&"soft-spoken");
        let close = self.rels.get(&key(h, who)).map(|r| r.affinity > 0.4).unwrap_or(false);
        let (kind, how) = if close {
            ("comfort", if soft { pick(&["sat quietly beside", "held the hand of", "listened, saying little, to"]) } else { pick(&["hugged", "stayed up late talking with", "made tea and sat with"]) })
        } else {
            ("sympathy", pick(&["left a kind note for", "brought soup to", "offered a shoulder to", "checked in on"]))
        };
        self.log(kind, h, Some(who), Some(loc), format!("{hn} {how} {wn} after {why}."), json!({"why": why}));
        if let Some(w) = self.agents.get_mut(&who) {
            w.mood = lift(w.mood, 0.1);
            w.remember(format!("{hn} was there for me after {why}."));
        }
        let r = self.rel(h, who);
        r.affinity = (r.affinity + 0.06).min(1.0);
        r.trust = (r.trust + 0.05).min(1.0);
        self.feel(h, if close { "empathetic" } else { "sympathetic" });
        self.feel(who, "grateful");
    }

    fn helpful_day(&mut self, id: AgentId) {
        let Some(a) = self.agents.get(&id) else { return };
        if a.traits.agreeableness < 0.62 || !chance(0.025 * a.traits.agreeableness as f64) || self.in_jail(id) {
            return;
        }
        let pals = self.pals(id, 0.15, 6);
        if pals.is_empty() {
            return;
        }
        let o = pals[rand::random_range(0..pals.len())];
        let (hn, on) = (self.name(id), self.name(o));
        let (my_money, their_money) = (self.agents[&id].money, self.agents[&o].money);
        let text = if their_money < 60.0 && my_money > 400.0 {
            if let Some(x) = self.agents.get_mut(&id) {
                x.money -= 60.0;
            }
            if let Some(x) = self.agents.get_mut(&o) {
                x.earn("gifts", 60.0);
            }
            format!("{hn} quietly lent {on} $60 to get through the week.")
        } else {
            let what = pick(&["helped {o} carry groceries home", "fixed {o}'s leaking tap", "babysat for {o}", "helped {o} move furniture", "walked {o}'s dog while they were ill", "helped {o} with a job application"]);
            format!("{hn} {}.", what.replace("{o}", &on))
        };
        let loc = self.agents[&o].home;
        self.log("helped", id, Some(o), Some(loc), text, json!({}));
        let r = self.rel(id, o);
        r.affinity = (r.affinity + 0.05).min(1.0);
        r.trust = (r.trust + 0.04).min(1.0);
        self.feel(o, "grateful");
    }

    // ---------- grudges & revenge ----------

    pub(super) fn grudge(&mut self, victim: AgentId, culprit: AgentId, amount: f32, why: &str) {
        if victim == culprit || victim == GOD_ID || culprit == GOD_ID {
            return;
        }
        let Some(v) = self.agents.get_mut(&victim) else { return };
        let mult = 1.4 - v.traits.agreeableness;
        let e = v.grudges.entry(culprit).or_insert((0.0, why.to_string()));
        e.0 = (e.0 + amount * mult).min(1.0);
        e.1 = why.to_string();
    }

    /// Wrongs recorded from events.
    pub(super) fn grudge_for(&mut self, kind: &str, actor: AgentId, target: Option<AgentId>, data: &serde_json::Value) {
        let Some(t) = target else { return };
        match kind {
            "cheating_discovered" => {
                self.grudge(actor, t, 0.8, "cheating on me");
                if let Some(l) = data["lover"].as_u64() {
                    self.grudge(actor, l, 0.6, "sleeping with my partner");
                }
            }
            "bar_fight" => self.grudge(t, actor, 0.5, "picking a fight with me at the pub"),
            "theft_caught" => self.grudge(t, actor, 0.6, "stealing from me"),
            "argument" => {
                self.grudge(t, actor, 0.12, "that argument");
            }
            "tease" if data["landed"] == false => self.grudge(t, actor, 0.15, "mocking me"),
            "breakup" => self.grudge(t, actor, 0.35, "dumping me"),
            "revenge" => self.grudge(t, actor, 0.3, "what they did to me"),
            _ => {}
        }
    }

    fn grudge_day(&mut self, id: AgentId) {
        let Some(a) = self.agents.get(&id) else { return };
        if a.grudges.is_empty() {
            return;
        }
        let (ag, ne) = (a.traits.agreeableness, a.traits.neuroticism);
        let list: Vec<(AgentId, f32, String)> = a.grudges.iter().map(|(k, (v, w))| (*k, *v, w.clone())).collect();
        for (c, amt, why) in list {
            let alive = self.agents.get(&c).map(|x| x.status == Status::Alive).unwrap_or(false);
            let fade = 0.003 * (1.0 + 2.0 * ag);
            let left = amt - fade;
            if !alive || left <= 0.0 {
                self.agents.get_mut(&id).unwrap().grudges.remove(&c);
                continue;
            }
            if ag > 0.6 && left < 0.15 && chance(0.05) {
                self.agents.get_mut(&id).unwrap().grudges.remove(&c);
                let (n, cn) = (self.name(id), self.name(c));
                self.log("let_go", id, Some(c), None, format!("{n} finally let go of their grudge against {cn} over {why}."), json!({}));
                self.feel(id, "calm");
                continue;
            }
            self.agents.get_mut(&id).unwrap().grudges.get_mut(&c).unwrap().0 = left;
            if left > 0.4 && chance(0.03 * (1.0 - ag as f64) * (0.5 + ne as f64)) {
                self.revenge(id, c, &why);
                if let Some(g) = self.agents.get_mut(&id).unwrap().grudges.get_mut(&c) {
                    g.0 -= 0.35;
                }
            }
        }
    }

    /// Petty, never violent.
    fn revenge(&mut self, me: AgentId, them: AgentId, why: &str) {
        let (n, tn) = (self.name(me), self.name(them));
        let shop = self.owned_by(them).first().copied();
        let roll = rand::random_range(0..5);
        let text = match (roll, shop) {
            (0, Some(s)) => {
                let sn = self.place_name(s);
                format!("{n} told everyone {sn} has gone downhill — revenge on {tn} for {why}.")
            }
            (1, _) | (0, None) => {
                for p in self.pals(me, 0.3, 3) {
                    if p != them {
                        let r = self.rel(p, them);
                        r.affinity = (r.affinity - 0.06).max(-1.0);
                    }
                }
                format!("{n} spread gossip about {tn} around town, still bitter over {why}.")
            }
            (2, _) => format!("{n} pointedly snubbed {tn} in front of everyone — payback for {why}."),
            (3, _) => format!("{n} 'accidentally' left {tn} off the party list, over {why}."),
            _ => format!("{n} pulled a petty prank on {tn} — eggs on the doorstep — for {why}."),
        };
        let loc = self.agents[&them].home;
        {
            let r = self.rel(me, them);
            r.affinity = (r.affinity - 0.1).max(-1.0);
        }
        self.log("revenge", me, Some(them), Some(loc), text, json!({"why": why}));
        self.feel(me, "vengeful");
        self.feel(them, "angry");
    }

    // ---------- daily driver & prompt ----------

    pub(super) fn psyche_day(&mut self) {
        let ids: Vec<AgentId> = self.agents.values().filter(|a| a.status == Status::Alive).map(|a| a.id).collect();
        for id in ids {
            self.cycle_day_tick(id);
            self.pregnancy_day(id);
            if !self.agents.get(&id).map(|a| a.is_adult()).unwrap_or(false) {
                continue;
            }
            let ne = self.agents[&id].traits.neuroticism as f64;
            let crisis = self.in_crisis(id);
            if chance(0.01 + 0.06 * ne + if crisis { 0.05 } else { 0.0 }) {
                self.mood_swing(id, false);
            }
            self.midlife(id);
            self.helpful_day(id);
            self.grudge_day(id);
        }
    }

    pub(super) fn psyche_lines(&self, me: AgentId) -> String {
        let Some(a) = self.agents.get(&me) else { return String::new() };
        let mut s = String::new();
        let t = self.temperament(me);
        if !t.is_empty() {
            s += &format!("Your temperament: {}.\n", t.join(", "));
        }
        match self.cycle_phase(me) {
            Some("period") => s += "You're on your period: crampy, tired, low on patience.\n",
            Some("pms") => s += "It's the week before your period: emotions run close to the surface.\n",
            _ => {}
        }
        if a.period_late >= 6 && a.pregnant_since.is_none() {
            s += "Your period is late and it's on your mind.\n";
        }
        if let Some(w) = self.pregnancy_weeks(me) {
            if a.pregnancy_known {
                s += &format!("You are {w:.0} weeks pregnant.\n");
            }
        }
        if self.in_crisis(me) {
            s += "You're in a mid-life crisis: time feels like it's slipping away and you crave something new and reckless.\n";
        }
        let mut g: Vec<(&AgentId, &(f32, String))> = a.grudges.iter().filter(|(_, v)| v.0 > 0.3).collect();
        g.sort_by(|x, y| y.1.0.partial_cmp(&x.1.0).unwrap());
        for (c, (_, why)) in g.into_iter().take(2) {
            s += &format!("You hold a grudge against {} for {why}.\n", self.name(*c));
        }
        s + &self.jealousy_lines(me)
    }
}
