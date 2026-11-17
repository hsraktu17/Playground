//! Jealousy. People in Eden get jealous of rivals for their partner's
//! affection (and of the lover once an affair comes out), and envious of
//! people they know who got rich or were promoted over them. Jealousy builds
//! up and fades with time; how it comes out depends on temperament:
//! sulking, rows, sabotage, fights — and, very rarely, for the most volatile
//! people at the very worst of it, murder. Fights and murders become police
//! and court cases. All rule-based.

use super::*;
use serde_json::json;

/// Town-wide: at most one attack on someone's life in this long.
const ATTACK_GAP: f64 = 1.0;
/// Unsolved murders go cold after this long.
const MURDER_COLD: f64 = 2.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenMurder {
    pub killer: AgentId,
    pub victim: AgentId,
    pub year: f64,
}

impl World {
    fn jealous(&mut self, me: AgentId, of: AgentId, amount: f32, why: &str) {
        if me == of || me == GOD_ID || of == GOD_ID {
            return;
        }
        let Some(a) = self.agents.get_mut(&me) else { return };
        let mult = 0.4 + 0.6 * a.traits.neuroticism + 0.3 * (1.0 - a.traits.agreeableness);
        let e = a.jealousy.entry(of).or_insert((0.0, why.to_string()));
        e.0 = (e.0 + amount * mult).min(1.0);
        e.1 = why.to_string();
    }

    /// How dangerous someone's temperament is when jealous, 0..1.
    fn volatility(&self, id: AgentId) -> f64 {
        let Some(a) = self.agents.get(&id) else { return 0.0 };
        let t = &a.traits;
        let base = 0.45 * (1.0 - t.agreeableness as f64) + 0.35 * t.neuroticism as f64 + 0.2 * (1.0 - t.conscientiousness as f64);
        let low = if a.mood < 0.3 { 0.1 } else { 0.0 };
        (base + low + if self.in_rehab(id) { 0.1 } else { 0.0 }).min(1.0)
    }

    /// Events that make people jealous straight away.
    pub(super) fn jealousy_react(&mut self, kind: &str, actor: AgentId, target: Option<AgentId>, data: &serde_json::Value) {
        match (kind, target) {
            ("cheating_discovered", Some(_)) => {
                if let Some(l) = data["lover"].as_u64() {
                    self.jealous(actor, l, 0.7, "sleeping with my partner");
                }
            }
            ("affair", Some(b)) => {
                // Someone who carried a torch for either of them minds.
                for (lover, other) in [(actor, b), (b, actor)] {
                    let fans: Vec<AgentId> = self.rels.values().filter(|r| r.romance > 0.5 && (r.a == lover || r.b == lover)).map(|r| if r.a == lover { r.b } else { r.a }).filter(|x| *x != other).collect();
                    for f in fans.into_iter().take(2) {
                        self.jealous(f, other, 0.2, "taking the one I love");
                    }
                }
            }
            _ => {}
        }
    }

    /// Once a day: jealousy builds, fades, and sometimes boils over.
    pub(super) fn jealousy_day(&mut self) {
        let day = self.day_number() as u64;
        // Who has eyes for whom, and who knows whom (one pass over relationships).
        let mut admirers: BTreeMap<AgentId, Vec<(AgentId, f32)>> = BTreeMap::new();
        let mut known: BTreeMap<AgentId, Vec<AgentId>> = BTreeMap::new();
        for r in self.rels.values() {
            if r.romance > 0.5 {
                admirers.entry(r.a).or_default().push((r.b, r.romance));
                admirers.entry(r.b).or_default().push((r.a, r.romance));
            }
            if r.interactions >= 5 {
                known.entry(r.a).or_default().push(r.b);
                known.entry(r.b).or_default().push(r.a);
            }
        }
        let ids: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.is_adult() && !self.in_jail(a.id)).map(|a| a.id).collect();
        for me in ids {
            // A seventh of the town each day looks around.
            if (me as u64 + day) % 7 == 0 {
                self.jealousy_build(me, &admirers, &known);
            }
            self.jealousy_fade(me);
            self.jealousy_act(me);
        }
        self.murder_investigations();
    }

    fn jealousy_build(&mut self, me: AgentId, admirers: &BTreeMap<AgentId, Vec<(AgentId, f32)>>, known: &BTreeMap<AgentId, Vec<AgentId>>) {
        // Rivals for my partner.
        if let Some(p) = self.partner_of(me).filter(|p| self.agents.get(p).map(|x| x.alive()).unwrap_or(false)) {
            let pn = if self.agents[&me].spouse == Some(p) { "my wife/husband" } else { "my partner" };
            for (r, rom) in admirers.get(&p).cloned().unwrap_or_default() {
                if r == me || !self.agents.get(&r).map(|x| x.alive()).unwrap_or(false) {
                    continue;
                }
                // The closer they seem, the worse it is.
                let mutual = self.rels.get(&key(p, r)).map(|x| x.affinity.max(0.0)).unwrap_or(0.0);
                if chance(0.15 + 0.25 * mutual as f64) {
                    self.jealous(me, r, 0.02 + 0.06 * rom + 0.03 * mutual, &format!("getting close to {pn}"));
                }
            }
            if let Some(l) = self.agents[&p].affair {
                if l != me && chance(0.15) {
                    self.jealous(me, l, 0.15, &format!("the way they look at {pn}"));
                }
            }
        }
        // Envy of people I know.
        let my_worth = self.wealth_of(me);
        let my = self.agents[&me].clone();
        let mut pool = known.get(&me).cloned().unwrap_or_default();
        pool.truncate(25);
        for k in pool {
            let Some(o) = self.agents.get(&k).filter(|o| o.alive() && o.is_adult()) else { continue };
            let (o_rank, o_work, o_age) = (o.job_rank, o.workplace, o.age_years);
            let theirs = self.wealth_of(k);
            if my_worth < 20_000.0 && theirs > (my_worth * 8.0).max(my_worth + 60_000.0) && chance(0.3) {
                self.jealous(me, k, 0.03, "having everything while I scrape by");
            }
            if o_work.is_some() && o_work == my.workplace && o_rank > my.job_rank && o_age < my.age_years && chance(0.3) {
                self.jealous(me, k, 0.05, "being promoted over me");
            }
        }
    }

    fn jealousy_fade(&mut self, me: AgentId) {
        let Some(a) = self.agents.get(&me) else { return };
        if a.jealousy.is_empty() {
            return;
        }
        let ag = a.traits.agreeableness;
        let list: Vec<AgentId> = a.jealousy.keys().copied().collect();
        for k in list {
            let alive = self.agents.get(&k).map(|x| x.alive()).unwrap_or(false);
            let a = self.agents.get_mut(&me).unwrap();
            let e = a.jealousy.get_mut(&k).unwrap();
            e.0 -= 0.006 * (1.0 + 2.0 * ag);
            if !alive || e.0 <= 0.0 {
                a.jealousy.remove(&k);
            }
        }
    }

    fn jealousy_act(&mut self, me: AgentId) {
        let Some(a) = self.agents.get(&me) else { return };
        let Some((rival, (amt, why))) = a.jealousy.iter().max_by(|x, y| x.1.0.total_cmp(&y.1.0)).map(|(k, v)| (*k, v.clone())) else { return };
        if amt < 0.3 {
            return;
        }
        let vol = self.volatility(me);
        let mine = why.clone();
        let why = why.replace("my wife/husband", "their spouse").replace("my ", "their ").replace(" me", " them").replace(" I ", " they ");
        let (n, rn) = (self.name(me), self.name(rival));
        let here = self.agents[&me].location;
        let amt = amt as f64;
        let cut = |w: &mut World, by: f32| {
            if let Some(e) = w.agents.get_mut(&me).and_then(|a| a.jealousy.get_mut(&rival)) {
                e.0 = (e.0 - by).max(0.0);
            }
        };
        // The worst of it: a few people, at their lowest, try to kill.
        if amt > 0.9 && vol > 0.65 && self.year - self.civic.last_attack >= ATTACK_GAP && chance(0.003 * vol) {
            self.attempt_murder(me, rival, &why);
            cut(self, 1.0);
            return;
        }
        // A fight.
        if amt > 0.75 && chance(0.002 * vol * vol) {
            let hurt = rf(0.1, 0.3);
            if let Some(v) = self.agents.get_mut(&rival) {
                v.health = (v.health - hurt).max(0.05);
            }
            let rloc = self.agents[&rival].location;
            let text = format!("{n} attacked {rn} in a jealous rage over {why} — {rn} was hurt{}.", if hurt > 0.2 { " badly" } else { "" });
            self.log("jealous_fight", me, Some(rival), Some(rloc), text, json!({"why": why, "hurt": hurt}));
            self.grudge(rival, me, 0.6, "attacking me");
            {
                let r = self.rel(me, rival);
                r.affinity = (r.affinity - 0.3).max(-1.0);
                r.trust = (r.trust - 0.3).max(0.0);
            }
            self.feel(me, "angry");
            self.feel(rival, "anxious");
            self.karma(me, -0.08);
            cut(self, 0.3);
            return;
        }
        // Sabotage or a row.
        if amt > 0.55 && chance(0.005 * vol) {
            let shop = self.owned_by(rival).first().copied();
            let (kind, text) = match shop {
                Some(s) if why.contains("having everything") || why.contains("promoted") => {
                    let sn = self.place_name(s);
                    ("jealous_sabotage", format!("Eaten up with envy, {n} smashed the windows of {sn} — {rn}'s place."))
                }
                _ => ("jealous_row", format!("{n} confronted {rn} in a jealous fury over {why}; it ended in shouting.")),
            };
            self.log(kind, me, Some(rival), Some(here), text, json!({"why": why}));
            self.grudge(rival, me, 0.2, "that jealous scene");
            {
                let r = self.rel(me, rival);
                r.affinity = (r.affinity - 0.15).max(-1.0);
            }
            // A jealous row about a partner often hits the couple too.
            if let Some(p) = self.partner_of(me) {
                if why.contains("partner") || why.contains("spouse") {
                    let r = self.rel(me, p);
                    r.trust = (r.trust - 0.1).max(0.0);
                    if chance(0.1 * vol) {
                        let pn = self.name(p);
                        if let Some(a) = self.agents.get_mut(&p) {
                            a.remember(format!("I left {n} — I couldn't take the jealousy any more."));
                        }
                        let _ = pn;
                        self.break_up(p, me);
                    }
                }
            }
            self.feel(me, "jealous");
            cut(self, 0.15);
            return;
        }
        // Sulking.
        if chance(0.03) {
            let last = self.civic.jealous_logged.get(&me).copied().unwrap_or(-1.0);
            self.feel(me, "jealous");
            if self.year - last > 30.0 / 365.0 {
                self.civic.jealous_logged.insert(me, self.year);
                let text = match rand::random_range(0..3) {
                    0 => format!("{n} can't stop thinking about {rn} — jealous of them for {why}."),
                    1 => format!("{n} made a snide remark about {rn}, still jealous over {why}."),
                    _ => format!("{n} lay awake stewing over {rn} and {why}."),
                };
                self.log("jealousy", me, Some(rival), Some(here), text, json!({"why": why, "strength": amt}));
                if let Some(a) = self.agents.get_mut(&me) {
                    a.remember(format!("I'm so jealous of {rn} for {mine}."));
                }
            }
        }
    }

    fn attempt_murder(&mut self, me: AgentId, victim: AgentId, why: &str) {
        self.civic.last_attack = self.year;
        let (n, vn) = (self.name(me), self.name(victim));
        let vloc = self.agents[&victim].location;
        let police = self.civic.police.iter().filter(|p| self.agents.get(p).map(|a| a.alive()).unwrap_or(false)).count() as f64;
        // Who else is around makes it harder, and makes a witness likelier.
        let around = self.agents.values().filter(|a| a.alive() && a.location == vloc && a.id != me && a.id != victim).count() as f64;
        let success = (0.6 - 0.04 * police.min(6.0) - 0.03 * around.min(5.0)).max(0.2);
        let witness = (0.15 + 0.08 * around.min(5.0)).min(0.6);
        if chance(success) {
            self.die(victim, "murdered");
            let place = self.place_name(vloc);
            self.log("murder", GOD_ID, Some(victim), Some(vloc), format!("{vn} was found dead at {place} — murdered. The police have opened an investigation."), json!({"killer": me, "why": why}));
            if let Some(a) = self.agents.get_mut(&me) {
                a.remember(format!("I killed {vn} — I couldn't bear the jealousy any more. Nobody can ever know."));
            }
            self.feel(me, "guilty");
            self.karma(me, -0.6);
            if chance(witness) {
                self.log("murder_arrest", me, Some(victim), Some(vloc), format!("A witness saw it: {n} was arrested for the murder of {vn}, out of jealousy over {why}."), json!({}));
                self.file_case_pub("murder", None, me, 0.0, 0.95);
                self.family_grudge(victim, me);
            } else {
                self.civic.open_murders.push(OpenMurder { killer: me, victim, year: self.year });
            }
            // Fear in town.
            for a in self.agents.values_mut().filter(|a| a.alive() && a.location == vloc) {
                a.mood = (a.mood - 0.2).max(0.0);
            }
        } else {
            if let Some(v) = self.agents.get_mut(&victim) {
                v.health = (v.health - 0.4).max(0.05);
            }
            self.log("attempted_murder", me, Some(victim), Some(vloc), format!("{n} tried to kill {vn} in a jealous rage over {why}; {vn} survived, badly hurt, and named their attacker."), json!({"why": why}));
            self.grudge(victim, me, 1.0, "trying to kill me");
            self.file_case_pub("attempted_murder", Some(victim), me, 0.0, 0.85);
            self.feel(victim, "anxious");
            self.feel(me, "ashamed");
            self.karma(me, -0.4);
        }
    }

    fn family_grudge(&mut self, victim: AgentId, killer: AgentId) {
        let fam: Vec<AgentId> = self.agents.get(&victim).map(|a| a.children.iter().chain(a.parents.iter()).copied().chain(a.spouse).chain(a.partner).collect()).unwrap_or_default();
        let vn = self.name(victim);
        for f in fam {
            self.grudge(f, killer, 1.0, &format!("killing {vn}"));
        }
    }

    fn murder_investigations(&mut self) {
        if self.civic.open_murders.is_empty() {
            return;
        }
        let officers = self.civic.police.iter().filter(|p| self.agents.get(p).map(|a| a.alive()).unwrap_or(false) && !self.in_jail(**p)).count() as f64;
        let cases = std::mem::take(&mut self.civic.open_murders);
        let mut keep = vec![];
        let court = self.courthouse();
        for c in cases {
            let (kn, vn) = (self.name(c.killer), self.name(c.victim));
            let killer_free = self.agents.get(&c.killer).map(|a| a.alive()).unwrap_or(false);
            if !killer_free {
                continue;
            }
            if chance(0.008 + 0.005 * officers.min(8.0)) {
                self.log("murder_solved", GOD_ID, Some(c.killer), Some(court), format!("The police solved the murder of {vn}: {kn} was arrested and charged."), json!({"victim": c.victim}));
                self.file_case_pub("murder", None, c.killer, 0.0, 0.9);
                self.family_grudge(c.victim, c.killer);
                self.feel(c.killer, "anxious");
            } else if self.year - c.year > MURDER_COLD {
                self.log("cold_case", GOD_ID, None, Some(court), format!("The murder of {vn} went unsolved — the case is cold."), json!({}));
            } else {
                keep.push(c);
            }
        }
        self.civic.open_murders = keep;
    }

    pub(super) fn jealousy_lines(&self, me: AgentId) -> String {
        let Some(a) = self.agents.get(&me) else { return String::new() };
        let mut j: Vec<(&AgentId, &(f32, String))> = a.jealousy.iter().filter(|(_, v)| v.0 > 0.25).collect();
        j.sort_by(|x, y| y.1.0.total_cmp(&x.1.0));
        j.into_iter().take(2).map(|(k, (v, why))| format!("You are {} jealous of {} for {why}.\n", if *v > 0.7 { "consumed with" } else if *v > 0.45 { "very" } else { "a bit" }, self.name(*k))).collect()
    }
}
