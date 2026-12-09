//! Feelings: every being carries one current emotion, which events push around
//! and which slowly settles back toward their mood. Also the rule-based
//! emotional life that costs no tokens: teasing, playfulness, secret affairs
//! (and getting caught), and crying over dreams that never came true.

use super::*;
use serde_json::json;

pub const EMOTIONS: &[&str] = &[
    "happy", "joyful", "excited", "playful", "teasing", "flirty", "loving", "proud", "grateful", "hopeful", "calm", "nostalgic",
    "bored", "lonely", "anxious", "jealous", "guilty", "ashamed", "frustrated", "angry", "sad", "crying", "heartbroken",
    "tired", "irritable", "moody", "restless", "vengeful", "empathetic", "sympathetic",
];

pub fn emoji(e: &str) -> &'static str {
    match e {
        "happy" => "🙂",
        "joyful" => "😄",
        "excited" => "🤩",
        "playful" => "😜",
        "teasing" => "😏",
        "flirty" => "😉",
        "loving" => "🥰",
        "proud" => "😌",
        "grateful" => "🙏",
        "hopeful" => "🌱",
        "nostalgic" => "🕰",
        "bored" => "🥱",
        "lonely" => "🫥",
        "anxious" => "😰",
        "jealous" => "😒",
        "guilty" => "😣",
        "ashamed" => "😳",
        "frustrated" => "😤",
        "angry" => "😠",
        "sad" => "😢",
        "crying" => "😭",
        "heartbroken" => "💔",
        "tired" => "😩",
        "irritable" => "😾",
        "moody" => "🌦",
        "restless" => "🌀",
        "vengeful" => "😈",
        "empathetic" => "🤗",
        "sympathetic" => "🫂",
        _ => "😶",
    }
}

pub fn normalize(e: &str) -> Option<&'static str> {
    let e = e.trim().to_lowercase();
    EMOTIONS.iter().copied().find(|x| *x == e)
}

impl World {
    pub(super) fn feel(&mut self, id: AgentId, e: &str) {
        let year = self.year;
        if let (Some(e), Some(a)) = (normalize(e), self.agents.get_mut(&id)) {
            if a.status == Status::Alive {
                a.emotion = e.into();
                a.emotion_year = year;
            }
        }
    }

    /// A real cry, logged. Rate-limited so nobody sobs every tick.
    pub(super) fn cry(&mut self, id: AgentId, why: &str) -> bool {
        let year = self.year;
        let Some(a) = self.agents.get_mut(&id) else { return false };
        if a.status != Status::Alive || year - a.last_cry < 0.08 {
            return false;
        }
        a.last_cry = year;
        a.mood = (a.mood - 0.08).max(0.0);
        a.emotion = "crying".into();
        a.emotion_year = year;
        a.remember(format!("I cried over {why}."));
        let (n, loc) = (a.name.clone(), a.location);
        let how = pick(&["cried quietly", "broke down in tears", "cried into a pillow", "wept alone", "sobbed", "cried on the walk home"]);
        self.log("cry", id, None, Some(loc), format!("{n} {how} over {why}."), json!({"why": why}));
        true
    }

    /// How a logged event lands on the people in it.
    pub(super) fn react(&mut self, kind: &str, actor: AgentId, target: Option<AgentId>) {
        let t = target.unwrap_or(GOD_ID);
        match kind {
            "love" => {
                self.feel(actor, "loving");
                self.feel(t, "loving");
            }
            "engagement" => {
                self.feel(actor, "excited");
                self.feel(t, "excited");
            }
            "wedding" | "birth" => {
                self.feel(actor, "joyful");
                self.feel(t, "joyful");
            }
            "discovery" | "business_founded" => self.feel(actor, "proud"),
            "collaboration" => self.feel(actor, "hopeful"),
            "gift" | "blessing" => self.feel(t, "grateful"),
            "argument" => {
                self.feel(actor, "angry");
                self.feel(t, "angry");
            }
            "heartbreak" => {
                if !(chance(0.7) && self.cry(actor, "a broken heart")) {
                    self.feel(actor, "heartbroken");
                }
            }
            "proposal_declined" => {
                if !(chance(0.5) && self.cry(actor, "a turned-down proposal")) {
                    self.feel(actor, "ashamed");
                }
            }
            "research_failed" => {
                if !(chance(0.4) && self.cry(actor, "a failed experiment")) {
                    self.feel(actor, "frustrated");
                }
            }
            "business_closed" => {
                if !(chance(0.5) && self.cry(actor, "losing the business")) {
                    self.feel(actor, "frustrated");
                }
            }
            "cant_afford" => {
                if !(chance(0.2) && self.cry(actor, "an empty purse")) {
                    self.feel(actor, "anxious");
                }
            }
            "cry" | "job_rejected" | "miscarriage" | "diagnosis" => {
                let why = match kind {
                    "job_rejected" => "a job rejection",
                    "miscarriage" => "losing the pregnancy",
                    "diagnosis" => "a hard diagnosis",
                    _ => "a hard day",
                };
                if kind == "job_rejected" && !(chance(0.25) && self.cry(actor, "a job rejection")) {
                    self.feel(actor, "sad");
                }
                self.empathize(actor, why);
            }
            "accident" => {
                self.feel(actor, "anxious");
                self.empathize(actor, "getting hurt");
            }
            "cheating_discovered" => self.empathize(actor, "finding out about the cheating"),
            "grief" => {
                let who = self.name(t);
                if !(chance(0.8) && self.cry(actor, &format!("losing {who}"))) {
                    self.feel(actor, "sad");
                }
            }
            _ => {}
        }
    }

    /// Life goals read from personality and backstory: (dream, achieved?).
    pub fn dreams(&self, id: AgentId) -> Vec<(String, bool)> {
        let Some(a) = self.agents.get(&id) else { return vec![] };
        let b = a.backstory.to_lowercase();
        let discovered = self.projects.values().any(|p| p.status == ProjectStatus::Succeeded && (p.lead == id || p.collaborators.contains(&id)));
        let loved = a.partner.is_some() || a.spouse.is_some();
        let mut v = Vec::new();
        if b.contains("family") {
            v.push(("a family of my own".to_string(), !a.children.is_empty()));
        }
        if b.contains("romantic") || (a.traits.extraversion > 0.6 && a.age_years > 25.0) {
            v.push(("finding true love".into(), loved));
        }
        if b.contains("ambitious") {
            v.push(("making something of myself".into(), a.business.is_some() || discovered));
        }
        if b.contains("forgotten") {
            v.push(("being remembered after I'm gone".into(), discovered || !a.children.is_empty()));
        }
        if self.is_researcher(id) {
            v.push(("a real discovery".into(), discovered));
        }
        if b.contains("god") {
            v.push(("proof that the god exists".into(), a.memories.iter().any(|m| m.contains("God spoke"))));
        }
        if a.traits.conscientiousness > 0.6 {
            v.push(("a comfortable, secure life".into(), a.money > 500.0));
        }
        v
    }

    /// Where this being's mood settles when nothing special is happening:
    /// loneliness, hunger, poverty, heartbreak and unmet dreams pull it down;
    /// love and purposeful work hold it up; anxious temperaments sit lower.
    pub(super) fn mood_target(&self, id: AgentId) -> f32 {
        let Some(a) = self.agents.get(&id) else { return 0.5 };
        let mut t = self.tech.mood_baseline() + 0.1;
        t -= 0.3 * ((0.4 - a.social).max(0.0) / 0.4);
        t -= 0.25 * ((a.hunger - 0.6).max(0.0) / 0.4);
        t -= 0.12 * a.traits.neuroticism;
        t -= 0.04 * a.heartbreaks.min(3) as f32;
        if a.money < 50.0 {
            t -= 0.1;
        }
        if a.spouse.is_some() || a.partner.is_some() {
            t += 0.12;
        }
        if a.business.is_some() || a.project.is_some() {
            t += 0.05;
        }
        if a.health < 0.6 {
            t -= 0.1;
        }
        if a.age_years > 24.0 {
            let unmet = self.dreams(id).iter().filter(|d| !d.1).count();
            t -= (0.07 * unmet as f32).min(0.21);
        }
        t.clamp(0.1, 0.9)
    }

    /// Per-being emotional upkeep, every substep.
    pub(super) fn emotion_tick(&mut self, id: AgentId, dy: f64) {
        let Some(a) = self.agents.get(&id) else { return };
        if a.status != Status::Alive || !a.is_adult() {
            return;
        }
        // Settle back toward a baseline from mood and needs.
        if self.year - a.emotion_year > 0.04 {
            let base = if a.affair.is_some() && chance(0.3) {
                "guilty"
            } else if a.mood > 0.8 {
                "happy"
            } else if a.social < 0.15 {
                "lonely"
            } else if a.mood < 0.25 {
                "sad"
            } else if a.energy < 0.15 {
                "bored"
            } else {
                "calm"
            };
            let year = self.year;
            let a = self.agents.get_mut(&id).unwrap();
            a.emotion = base.into();
            a.emotion_year = year;
        }
        // Brooding over dreams, roughly once a year.
        if chance(dy * 1.0) {
            let age = self.agents[&id].age_years;
            let (neuro, mood) = (self.agents[&id].traits.neuroticism as f64, self.agents[&id].mood as f64);
            let dreams = self.dreams(id);
            let unmet: Vec<&String> = dreams.iter().filter(|d| !d.1).map(|d| &d.0).collect();
            if !unmet.is_empty() && age > 24.0 {
                let d = unmet[rand::random_range(0..unmet.len())].clone();
                if chance(0.2 + 0.6 * neuro) && mood < 0.8 {
                    self.cry(id, &format!("still not having {d} at {age:.0}"));
                } else {
                    self.feel(id, pick(&["frustrated", "hopeful", "nostalgic"]));
                }
            } else if !dreams.is_empty() && chance(0.4) {
                self.feel(id, "proud");
            }
        }
        self.affair_tick(id, dy);
    }

    pub(super) fn partner_of(&self, id: AgentId) -> Option<AgentId> {
        self.agents.get(&id).and_then(|a| a.spouse.or(a.partner))
    }

    /// Teasing and playfulness during free small talk. Returns true if it happened.
    pub(super) fn banter(&mut self, a: AgentId, b: AgentId, place: u32, topic: &str) -> bool {
        let (ta, (na, nb)) = (self.agents[&a].traits.clone(), (self.name(a), self.name(b)));
        let p_tease = 0.025 + 0.1 * ta.extraversion as f64 * (1.0 - ta.agreeableness as f64 * 0.5);
        let p_play = 0.025 + 0.09 * (ta.extraversion + ta.openness) as f64 / 2.0;
        let romantic = self.can_romance(a, b);
        let (aff, bond) = {
            let r = self.rel(a, b);
            (r.affinity, r.bond)
        };
        let close = aff > 0.2 || matches!(bond, Bond::Dating | Bond::Engaged | Bond::Married | Bond::BestFriend | Bond::Family);
        if chance(p_tease) {
            let how = pick(&["teased", "poked fun at", "playfully mocked", "ribbed"]);
            let landed = close || chance(0.4);
            {
                let r = self.rel(a, b);
                if landed {
                    r.affinity = (r.affinity + 0.03).min(1.0);
                    if romantic {
                        r.romance = (r.romance + 0.03).min(1.0);
                    }
                } else {
                    r.affinity = (r.affinity - 0.06).max(-1.0);
                }
            }
            self.feel(a, "teasing");
            let text = if landed {
                self.feel(b, if romantic && matches!(bond, Bond::Dating | Bond::Engaged | Bond::Married) { "flirty" } else { "playful" });
                format!("{na} {how} {nb} about {topic}, and {nb} laughed it off.")
            } else {
                self.feel(b, "frustrated");
                format!("{na} {how} {nb} about {topic}. {nb} didn't find it funny.")
            };
            self.log("tease", a, Some(b), Some(place), text, json!({"landed": landed, "topic": topic}));
            if !landed && self.agents[&b].traits.neuroticism > 0.7 && chance(0.15) {
                self.cry(b, &format!("being teased by {na}"));
            }
            return true;
        }
        if chance(p_play) {
            let what = pick(&[
                "had a water fight by the lake",
                "played cards and laughed until late",
                "raced each other across the park",
                "made up a silly song together",
                "pulled a harmless prank on a passer-by",
                "danced badly to the cafe's radio",
                "had a pillow-soft snowball fight",
            ]);
            {
                let r = self.rel(a, b);
                r.affinity = (r.affinity + 0.05).min(1.0);
                if romantic {
                    r.romance = (r.romance + 0.02).min(1.0);
                }
            }
            self.feel(a, "playful");
            self.feel(b, pick(&["playful", "joyful"]));
            self.log("playful", a, Some(b), Some(place), format!("{na} and {nb} {what}."), json!({}));
            return true;
        }
        false
    }

    /// Someone already taken falls for someone else.
    pub(super) fn maybe_affair(&mut self, a: AgentId, b: AgentId, place: u32, romance: f32) {
        let Some(p) = self.partner_of(a) else { return };
        if p == b || self.agents[&a].affair.is_some() || !self.can_romance(a, b) || romance < 0.45 {
            return;
        }
        let ca = self.agents[&a].traits.conscientiousness as f64;
        let b_ok = self.partner_of(b).is_none() || self.agents[&b].traits.conscientiousness < 0.4;
        if b_ok && chance(0.02 * (1.2 - ca)) {
            self.start_affair(a, b, place);
        }
    }

    pub(super) fn start_affair(&mut self, a: AgentId, b: AgentId, place: u32) {
        let Some(p) = self.partner_of(a) else { return };
        if p == b || self.agents[&a].affair.is_some() || self.in_jail(a) || self.in_jail(b) {
            return;
        }
        let (na, nb, np) = (self.name(a), self.name(b), self.name(p));
        if let Some(x) = self.agents.get_mut(&a) {
            x.affair = Some(b);
            x.remember(format!("I've started secretly seeing {nb}. {np} can't know."));
        }
        if let Some(y) = self.agents.get_mut(&b) {
            if y.affair.is_none() {
                y.affair = Some(a);
                y.remember(format!("{na} and I are seeing each other in secret."));
            }
        }
        let r = self.rel(a, b);
        r.romance = (r.romance + 0.15).min(1.0);
        self.feel(a, "flirty");
        self.feel(b, "flirty");
        self.log("affair", a, Some(b), Some(place), format!("{na} is secretly seeing {nb} behind {np}'s back."), json!({"betrayed": p}));
    }

    fn affair_tick(&mut self, id: AgentId, dy: f64) {
        let Some(lover) = self.agents[&id].affair else { return };
        let Some(p) = self.partner_of(id) else {
            // Single now: the affair either becomes the real thing or fizzles.
            if let Some(x) = self.agents.get_mut(&id) {
                x.affair = None;
            }
            return;
        };
        let lover_alive = self.agents.get(&lover).map(|l| l.alive()).unwrap_or(false);
        if self.in_jail(id) || self.in_jail(lover) || self.in_jail(p) {
            return; // nothing to discover while one of them is behind bars
        }
        if !lover_alive || p == lover {
            if let Some(x) = self.agents.get_mut(&id) {
                x.affair = None;
            }
            return;
        }
        if chance(0.25 * dy) {
            let n = self.name(lover);
            if let Some(x) = self.agents.get_mut(&id) {
                x.remember(format!("I feel guilty about {n}."));
            }
            self.feel(id, "guilty");
        }
        if chance(0.7 * dy) {
            self.affair_discovered(id, lover, p);
        } else if chance(0.15 * dy) {
            // Ends quietly.
            for x in [id, lover] {
                if let Some(ag) = self.agents.get_mut(&x) {
                    if ag.affair == Some(if x == id { lover } else { id }) {
                        ag.affair = None;
                    }
                }
            }
            let (nc, nl) = (self.name(id), self.name(lover));
            self.feel(id, "ashamed");
            self.log("affair_ended", id, Some(lover), None, format!("{nc} quietly ended things with {nl}."), json!({}));
        }
    }

    fn affair_discovered(&mut self, cheater: AgentId, lover: AgentId, partner: AgentId) {
        let (nc, nl, np) = (self.name(cheater), self.name(lover), self.name(partner));
        let loc = self.agents.get(&partner).map(|a| a.location);
        let how = pick(&["found a love note", "saw them together at the park", "heard it from a neighbour", "caught them at the cafe"]);
        self.log("cheating_discovered", partner, Some(cheater), loc, format!("{np} {how}: {nc} has been seeing {nl} behind their back."), json!({"lover": lover}));
        {
            let r = self.rel(partner, cheater);
            r.trust = (r.trust - 0.5).max(0.0);
            r.affinity = (r.affinity - 0.4).max(-1.0);
        }
        {
            let r = self.rel(partner, lover);
            r.affinity = (r.affinity - 0.5).max(-1.0);
        }
        self.heartbreak(partner, cheater, "betrayal");
        if !self.cry(partner, &format!("{nc}'s betrayal")) {
            self.feel(partner, pick(&["angry", "jealous"]));
        }
        for x in [cheater, lover] {
            if let Some(ag) = self.agents.get_mut(&x) {
                ag.affair = None;
            }
        }
        self.feel(cheater, "ashamed");
        let forgiving = self.agents[&partner].traits.agreeableness as f64;
        if chance(0.75 - forgiving * 0.5) {
            self.break_up(partner, cheater);
        } else {
            self.log("forgiven", partner, Some(cheater), loc, format!("{np} forgave {nc}, but something broke."), json!({}));
        }
    }

    /// Lines added to an LLM prompt about how this being feels and what they hide.
    pub(super) fn heart_lines(&self, me: AgentId, other: AgentId) -> String {
        let a = &self.agents[&me];
        let o = &self.agents[&other];
        let mut s = format!("Right now you feel {}. They seem {}.\n", a.emotion, o.emotion);
        if let Some(p) = self.partner_of(me) {
            let rel = if a.spouse.is_some() { "married to" } else { "dating" };
            if p == other {
                s += &format!("You are {rel} them.\n");
            } else {
                s += &format!("You are {rel} {}.\n", self.name(p));
            }
        }
        if let Some(l) = a.affair {
            if l == other {
                s += "You are secretly having an affair with this person.\n";
            } else {
                s += &format!("You are secretly seeing {} on the side.\n", self.name(l));
            }
        }
        let unmet: Vec<String> = self.dreams(me).into_iter().filter(|d| !d.1).map(|d| d.0).collect();
        if !unmet.is_empty() {
            s += &format!("Dreams you haven't achieved yet: {}.\n", unmet.join("; "));
        }
        s
    }
}
