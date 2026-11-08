//! Eden School's classrooms. Teachers work at the school; each takes a class
//! of pupils by age. How well a teacher teaches comes from who they are
//! (storytelling talent, diligence, patience, curiosity, experience, mood)
//! and how big their class is. Every school day, pupils' marks in six
//! subjects drift toward what their aptitude and their teaching allow. Each
//! term (three a year) the marks become a report card. Good marks help
//! pupils get a diploma and go on to university.

use super::*;
use serde_json::{Value, json};

pub const SUBJECTS: [&str; 6] = ["Maths", "Reading", "Science", "Art", "Music", "Sport"];
/// A teacher's pay against an ordinary office job.
pub const TEACHER_PAY: f64 = 1.6;
/// Software jobs pay this many times a teacher's salary.
pub const SOFTWARE_VS_TEACHER: f64 = 2.0;

/// Pupils one teacher can teach well.
const CLASS: f64 = 14.0;
const TERMS_PER_YEAR: f64 = 3.0;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Term {
    pub term: i64,
    pub year: f64,
    pub grades: BTreeMap<String, f32>,
    pub average: f32,
    pub attendance: f32,
    pub behaviour: f32,
    pub teacher: Option<String>,
    pub comment: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Card {
    pub scores: BTreeMap<String, f32>,
    pub behaviour: f32,
    pub present: u32,
    pub possible: u32,
    pub teacher: Option<AgentId>,
    pub history: Vec<Term>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct School {
    pub cards: BTreeMap<AgentId, Card>,
    pub term: i64,
    pub hired: u32,
    /// Teacher -> pupils taught well (class average) last term.
    #[serde(default)]
    pub last_term_avg: BTreeMap<AgentId, f32>,
}

pub fn letter(s: f32) -> &'static str {
    match s {
        s if s >= 85.0 => "A*",
        s if s >= 75.0 => "A",
        s if s >= 65.0 => "B",
        s if s >= 55.0 => "C",
        s if s >= 45.0 => "D",
        s if s >= 35.0 => "E",
        _ => "F",
    }
}

fn talent(a: &Agent, k: &str) -> f32 {
    a.talents.get(k).copied().unwrap_or(0.1)
}

fn aptitude(a: &Agent, subject: &str) -> f32 {
    let t = &a.traits;
    let smarts = ((a.tier.smarts() + a.capability.bonus()) / 1.05).clamp(0.0, 1.0);
    let v = match subject {
        "Maths" => 0.5 * smarts + 0.3 * t.conscientiousness + 0.2 * talent(a, "science"),
        "Reading" => 0.4 * t.openness + 0.35 * talent(a, "storytelling") + 0.25 * smarts,
        "Science" => 0.4 * talent(a, "science") + 0.3 * t.openness + 0.3 * smarts,
        "Art" => 0.6 * talent(a, "painting") + 0.4 * t.openness,
        "Music" => 0.7 * talent(a, "music") + 0.3 * t.extraversion,
        _ => 0.6 * talent(a, "sports") + 0.4 * a.energy,
    };
    v.clamp(0.0, 1.0)
}

/// How good someone is at teaching, 0..1, before class size.
pub fn teaching_skill(a: &Agent) -> f32 {
    let t = &a.traits;
    (0.35 * talent(a, "storytelling") + 0.2 * t.conscientiousness + 0.15 * t.agreeableness + 0.15 * t.openness + 0.1 * a.job_rank as f32 / 4.0 + 0.05 * a.mood).clamp(0.0, 1.0)
}

pub fn teaching_style(a: &Agent) -> String {
    let t = &a.traits;
    let mut s: Vec<&str> = Vec::new();
    if talent(a, "storytelling") > 0.6 {
        s.push("a born storyteller");
    }
    if t.conscientiousness > 0.65 {
        s.push("strict and well-organised");
    } else if t.conscientiousness < 0.35 {
        s.push("disorganised, lessons wander");
    }
    if t.agreeableness > 0.65 {
        s.push("patient and kind");
    } else if t.agreeableness < 0.3 {
        s.push("short-tempered");
    }
    if t.extraversion > 0.65 {
        s.push("lively, makes lessons fun");
    } else if t.extraversion < 0.3 {
        s.push("quiet, speaks to the board");
    }
    if t.openness > 0.7 {
        s.push("creative, goes off-script");
    }
    if t.neuroticism > 0.7 {
        s.push("nervous, loses the class at times");
    }
    if a.mood < 0.3 {
        s.push("tired and unhappy lately");
    }
    if s.is_empty() {
        s.push("steady, by the book");
    }
    s.join(", ")
}

impl World {
    pub(super) fn school_place(&self) -> Option<u32> {
        self.places.iter().find(|p| p.name.contains("School")).map(|p| p.id)
    }

    pub fn is_teacher(&self, id: AgentId) -> bool {
        let Some(a) = self.agents.get(&id) else { return false };
        a.workplace.is_some() && a.workplace == self.school_place() && a.is_adult() && a.business.is_none()
    }

    /// Teachers are paid well above a normal office wage, so the good ones stay.
    /// Software engineers at Eden's tech companies earn double what a teacher
    /// of the same age, rank and degree would.
    pub fn teacher_pay_mult(&self, id: AgentId) -> f64 {
        if self.is_teacher(id) {
            return TEACHER_PAY;
        }
        if self.is_software_staff(id) {
            let Some(a) = self.agents.get(&id) else { return 1.0 };
            let school_kind = self.school_place().and_then(|s| self.places.get(s as usize)).map(|p| p.kind);
            let as_teacher = crate::world::job_pay(school_kind, a) * TEACHER_PAY;
            let here = crate::world::job_pay(Some(PlaceKind::Workshop), a);
            return SOFTWARE_VS_TEACHER * as_teacher / here.max(1.0);
        }
        if self.is_airport_staff(id) {
            return super::ventures::AIRPORT_PAY;
        }
        1.0
    }

    /// Highest rank this person may be promoted to. The school has one
    /// Headteacher and one Deputy Head; everyone else tops out at Senior Teacher.
    pub fn rank_cap(&self, id: AgentId) -> u8 {
        if !self.is_teacher(id) {
            return super::career::TOP_RANK;
        }
        let others: Vec<u8> = self.teachers().iter().filter(|t| **t != id).filter_map(|t| self.agents.get(t)).map(|a| a.job_rank).collect();
        if !others.iter().any(|r| *r >= 4) {
            4
        } else if !others.iter().any(|r| *r == 3) {
            3
        } else {
            2
        }
    }

    /// Keep one Headteacher and one Deputy Head: the most senior (rank, then
    /// teaching skill) keep those posts; anyone else above Senior Teacher steps back.
    fn school_ranks(&mut self) {
        let Some(sch) = self.school_place() else { return };
        let mut ts: Vec<(AgentId, u8, f32)> = self.teachers().iter().filter_map(|t| self.agents.get(t).map(|a| (*t, a.job_rank, teaching_skill(a)))).collect();
        ts.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.total_cmp(&a.2)));
        let head = ts.first().map(|t| t.0);
        for (i, (t, rank, _)) in ts.into_iter().enumerate() {
            let cap = match i { 0 => 4, 1 => 3, _ => 2 };
            if rank > cap {
                let from = super::career::rank_title("Eden School", None, rank);
                let to = super::career::rank_title("Eden School", None, cap);
                let hn = head.map(|h| self.name(h)).unwrap_or_default();
                if let Some(a) = self.agents.get_mut(&t) {
                    a.job_rank = cap;
                    a.remember(format!("Eden School can only have one {from}. I'm {to} now, with {hn} leading the school."));
                }
                let n = self.name(t);
                self.log("school_reshuffle", t, head, Some(sch), format!("Eden School has one Headteacher and one Deputy Head: {n} is now {to} (was {from}), with {hn} as Headteacher."), json!({"from": rank, "to": cap}));
            }
        }
    }

    pub fn teachers(&self) -> Vec<AgentId> {
        let Some(s) = self.school_place() else { return vec![] };
        let mut v: Vec<&Agent> = self.agents.values().filter(|a| a.alive() && a.is_adult() && a.workplace == Some(s) && a.business.is_none()).collect();
        v.sort_by(|x, y| y.job_rank.cmp(&x.job_rank).then(x.id.cmp(&y.id)));
        v.iter().map(|a| a.id).collect()
    }

    fn pupils(&self) -> Vec<AgentId> {
        let mut v: Vec<&Agent> = self.agents.values().filter(|a| a.alive() && a.age_years >= 6.0 && a.age_years < 18.0).collect();
        v.sort_by(|x, y| x.age_years.total_cmp(&y.age_years));
        v.iter().map(|a| a.id).collect()
    }

    /// Pupil -> (teacher, class size). Classes are cut by age.
    fn classes(&self) -> BTreeMap<AgentId, (Option<AgentId>, usize)> {
        let pupils = self.pupils();
        let teachers = self.teachers();
        let mut out = BTreeMap::new();
        if teachers.is_empty() {
            for p in &pupils {
                out.insert(*p, (None, pupils.len()));
            }
            return out;
        }
        let nt = teachers.len();
        let np = pupils.len();
        for (i, p) in pupils.iter().enumerate() {
            let c = i * nt / np.max(1);
            let size = (0..np).filter(|j| j * nt / np == c).count();
            out.insert(*p, (Some(teachers[c]), size));
        }
        out
    }

    /// Teaching that actually reaches a pupil: the teacher's skill, cut down
    /// by a crowded class. With no teacher at all, pupils teach themselves badly.
    fn teaching(&self, teacher: Option<AgentId>, size: usize) -> f32 {
        match teacher.and_then(|t| self.agents.get(&t)) {
            Some(t) => teaching_skill(t) * (CLASS / size.max(1) as f64).min(1.0).sqrt() as f32,
            None => 0.12,
        }
    }

    pub fn pupil_average(&self, id: AgentId) -> Option<f32> {
        let c = self.civic.school.cards.get(&id)?;
        if c.scores.is_empty() {
            return None;
        }
        Some(c.scores.values().sum::<f32>() / c.scores.len() as f32)
    }

    pub(super) fn school_day(&mut self) {
        let Some(sch) = self.school_place() else { return };
        let pupils = self.pupils();
        // Keep enough teachers.
        let class = if self.plan_on() { 10.0 } else { CLASS };
        let need = ((pupils.len() as f64 / class).ceil() as usize).max(1);
        if self.teachers().len() < need && chance(if self.plan_on() { 0.15 } else { 0.04 }) {
            let _ = self.hire_teacher(false);
        }
        self.school_ranks();
        let term = (self.year * TERMS_PER_YEAR).floor() as i64;
        if self.civic.school.term != term {
            if self.civic.school.term != 0 {
                self.close_school_term(sch);
            }
            self.civic.school.term = term;
        }
        if self.is_weekend() {
            return;
        }
        let classes = self.classes();
        self.school_life_day(sch, &classes);
        if self.is_weekend() {
            return;
        }
        for p in pupils {
            let (teacher, size) = classes.get(&p).copied().unwrap_or((None, 1));
            let q = self.teaching(teacher, size);
            let Some(a) = self.agents.get(&p) else { continue };
            let present = a.jailed_until <= self.year && a.health > 0.35;
            let apts: Vec<(&str, f32)> = SUBJECTS.iter().map(|s| (*s, aptitude(a, s))).collect();
            let boosts: Vec<f32> = SUBJECTS.iter().map(|s| self.study_boost(p, s)).collect();
            let consc = a.traits.conscientiousness;
            let beh_target = (0.55 + 0.3 * a.traits.agreeableness - 0.3 * a.traits.neuroticism + 0.2 * consc + 0.2 * a.karma + 0.15 * q).clamp(0.0, 1.0);
            let card = self.civic.school.cards.entry(p).or_default();
            card.teacher = teacher;
            card.possible += 1;
            if !present {
                continue;
            }
            card.present += 1;
            for ((s, apt), boost) in apts.into_iter().zip(boosts) {
                // Keen pupils (and those practising for a contest) push a little past
                // what the classroom alone gives, and get there faster.
                let target = (100.0 * (0.15 + 0.45 * apt + 0.4 * q) * (0.85 + 0.3 * consc) * (0.92 + 0.12 * boost)).clamp(5.0, 99.0);
                let cur = card.scores.entry(s.to_string()).or_insert(35.0 + 30.0 * apt);
                *cur = (*cur + (target - *cur) * 0.015 * boost + rf(-0.8, 0.8)).clamp(0.0, 100.0);
            }
            card.behaviour = if card.behaviour == 0.0 { beh_target } else { card.behaviour + (beh_target - card.behaviour) * 0.02 };
        }
    }

    fn close_school_term(&mut self, sch: u32) {
        let year = self.year;
        let term = self.civic.school.term;
        let ids: Vec<AgentId> = self.civic.school.cards.keys().copied().collect();
        let mut by_teacher: BTreeMap<AgentId, Vec<f32>> = BTreeMap::new();
        let mut best: Option<(AgentId, f32)> = None;
        let mut all: Vec<f32> = Vec::new();
        for id in ids {
            if !self.agents.get(&id).map(|a| a.alive() && a.age_years < 18.5).unwrap_or(false) {
                self.civic.school.cards.remove(&id);
                continue;
            }
            let tname = self.civic.school.cards[&id].teacher.map(|t| self.name(t));
            let card = self.civic.school.cards.get_mut(&id).unwrap();
            if card.scores.is_empty() || card.possible == 0 {
                continue;
            }
            let avg = card.scores.values().sum::<f32>() / card.scores.len() as f32;
            let att = card.present as f32 / card.possible.max(1) as f32;
            let mut ranked: Vec<(&String, &f32)> = card.scores.iter().collect();
            ranked.sort_by(|x, y| y.1.total_cmp(x.1));
            let (top, low) = (ranked[0].0.clone(), ranked[ranked.len() - 1].0.clone());
            let prev = card.history.last().map(|h| h.average);
            let mut c = vec![format!("Shines in {top}"), format!("needs work in {low}")];
            if let Some(p) = prev {
                if avg > p + 3.0 {
                    c.push("a real step up this term".into());
                } else if avg < p - 3.0 {
                    c.push("slipped since last term".into());
                }
            }
            if att < 0.8 {
                c.push(format!("missed {:.0}% of school", (1.0 - att) * 100.0));
            }
            if card.behaviour < 0.4 {
                c.push("disruptive in class".into());
            } else if card.behaviour > 0.8 {
                c.push("a pleasure to teach".into());
            }
            card.history.push(Term { term, year, grades: card.scores.clone(), average: avg, attendance: att, behaviour: card.behaviour, teacher: tname, comment: c.join("; ") + "." });
            if card.history.len() > 12 {
                card.history.remove(0);
            }
            card.present = 0;
            card.possible = 0;
            if let Some(t) = card.teacher {
                by_teacher.entry(t).or_default().push(avg);
            }
            all.push(avg);
            if best.map(|b| avg > b.1).unwrap_or(true) {
                best = Some((id, avg));
            }
        }
        if all.is_empty() {
            return;
        }
        // Teachers whose classes do well earn merit toward promotion.
        self.civic.school.last_term_avg.clear();
        for (t, v) in by_teacher {
            let m = v.iter().sum::<f32>() / v.len() as f32;
            self.civic.school.last_term_avg.insert(t, m);
            if let Some(a) = self.agents.get_mut(&t) {
                a.merit += ((m - 50.0) / 5.0).max(0.0);
            }
        }
        let mean = all.iter().sum::<f32>() / all.len() as f32;
        let (bid, bavg) = best.unwrap();
        let bn = self.name(bid);
        let nt = self.teachers().len();
        self.log(
            "school_report",
            GOD_ID,
            Some(bid),
            Some(sch),
            format!("Eden School's term reports are out: {} pupils, {nt} teacher{}, school average {} ({mean:.0}). Top of the school: {bn} ({}).", all.len(), if nt == 1 { "" } else { "s" }, letter(mean), letter(bavg)),
            json!({"average": mean, "pupils": all.len(), "teachers": nt}),
        );
        self.feel(bid, "proud");
    }

    fn teacher_candidates(&self) -> Vec<(AgentId, f32)> {
        let sch = self.school_place();
        let mut v: Vec<(AgentId, f32)> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.age_years >= 22.0 && a.age_years < 64.0 && a.jailed_until <= self.year && a.business.is_none() && a.workplace != sch)
            .filter(|a| !self.is_official(a.id) && !self.is_venture_owner(a.id) && !self.is_company_staff(a.id) && !self.is_student(a.id) && !self.civic.politics.council.contains(&a.id))
            .filter(|a| self.owned_by(a.id).is_empty() && a.workplace.map(|w| self.operator_of(w) != Some(a.id)).unwrap_or(true))
            .map(|a| (a.id, teaching_skill(a) + if a.workplace.is_none() { 0.25 } else { 0.0 }))
            .collect();
        v.sort_by(|x, y| y.1.total_cmp(&x.1));
        v
    }

    /// Bring a new teacher into Eden School. `by_god` is a hire the player asked for.
    pub fn hire_teacher(&mut self, by_god: bool) -> Result<String, String> {
        let sch = self.school_place().ok_or("Eden has no school")?;
        let (id, _) = *self.teacher_candidates().first().ok_or("nobody free to teach")?;
        let from = self.agents[&id].workplace.map(|w| self.place_name(w));
        let skill = teaching_skill(&self.agents[&id]);
        let style = teaching_style(&self.agents[&id]);
        if let Some(a) = self.agents.get_mut(&id) {
            a.workplace = Some(sch);
            a.job_rank = if skill > 0.6 { 1 } else { 0 };
            a.remember("I became a teacher at Eden School.".to_string());
        }
        self.civic.school.hired += 1;
        self.feel(id, "hopeful");
        let n = self.name(id);
        let left = from.map(|f| format!(", leaving {f}")).unwrap_or_default();
        let who = if by_god { "Answering a call from above, Eden School" } else { "Eden School" };
        let text = format!("{who} hired {n} as a teacher{left}: {style} (teaching {}/10).", (skill * 10.0).round());
        self.log("teacher_hired", id, None, Some(sch), text.clone(), json!({"skill": skill}));
        Ok(text)
    }

    pub fn report_card_json(&self, id: AgentId) -> Value {
        let Some(c) = self.civic.school.cards.get(&id) else { return Value::Null };
        let avg = self.pupil_average(id).unwrap_or(0.0);
        json!({
            "id": id, "name": self.name(id), "age": self.agents.get(&id).map(|a| a.age_years),
            "teacher": c.teacher.map(|t| self.name(t)),
            "scores": c.scores.iter().map(|(k, v)| json!({"subject": k, "score": v, "grade": letter(*v), "last": c.history.last().and_then(|h| h.grades.get(k))})).collect::<Vec<_>>(),
            "average": avg, "grade": letter(avg), "life": self.pupil_life_json(id),
            "attendance": if c.possible > 0 { Some(c.present as f32 / c.possible as f32) } else { c.history.last().map(|h| h.attendance) },
            "behaviour": c.behaviour,
            "comment": c.history.last().map(|h| h.comment.clone()),
            "history": c.history.iter().rev().take(6).map(|h| json!({"year": h.year, "average": h.average, "grade": letter(h.average), "teacher": h.teacher, "comment": h.comment})).collect::<Vec<_>>(),
        })
    }

    pub fn school_json(&self) -> Value {
        let classes = self.classes();
        let hour = (self.year * 365.0 * 24.0) % 24.0;
        let sch = self.school_place();
        let teachers: Vec<Value> = self
            .teachers()
            .iter()
            .enumerate()
            .map(|(i, t)| {
                let a = &self.agents[t];
                let class: Vec<AgentId> = classes.iter().filter(|(_, v)| v.0 == Some(*t)).map(|(k, _)| *k).collect();
                let ages: Vec<f64> = class.iter().filter_map(|p| self.agents.get(p).map(|x| x.age_years)).collect();
                let avg: Vec<f32> = class.iter().filter_map(|p| self.pupil_average(*p)).collect();
                let here = a.location == sch.unwrap_or(u32::MAX);
                let doing = if here && !self.is_weekend() && (8.0..15.0).contains(&hour) {
                    format!("teaching {} to {} pupils", SUBJECTS[(hour as usize + i) % SUBJECTS.len()], class.len())
                } else if here {
                    "marking homework".into()
                } else {
                    format!("away — at {}", self.place_name(a.location))
                };
                json!({"id": t, "name": a.name, "title": self.job_title(*t), "skill": teaching_skill(a),
                       "effective": self.teaching(Some(*t), class.len().max(1)), "style": teaching_style(a),
                       "class_size": class.len(), "ages": [ages.iter().cloned().fold(f64::MAX, f64::min), ages.iter().cloned().fold(0.0, f64::max)],
                       "class_average": if avg.is_empty() { None } else { Some(avg.iter().sum::<f32>() / avg.len() as f32) },
                       "last_term": self.civic.school.last_term_avg.get(t), "doing": doing, "mood": a.mood})
            })
            .collect();
        let mut cards: Vec<Value> = self.pupils().iter().map(|p| self.report_card_json(*p)).filter(|v| !v.is_null()).collect();
        cards.sort_by(|x, y| y["average"].as_f64().unwrap_or(0.0).total_cmp(&x["average"].as_f64().unwrap_or(0.0)));
        let nursery = self.agents.values().filter(|a| a.alive() && a.age_years >= 3.0 && a.age_years < 6.0).map(|a| json!({"name": a.name, "age": a.age_years})).collect::<Vec<_>>();
        let avgs: Vec<f32> = self.pupils().iter().filter_map(|p| self.pupil_average(*p)).collect();
        let n = self.pupils().len();
        json!({
            "teachers": teachers,
            "pupils": n,
            "nursery": nursery,
            "needed": ((n as f64 / CLASS).ceil() as usize).max(1),
            "spare_teachers": self.teachers().len().saturating_sub(((n as f64 / CLASS).ceil() as usize).max(1)),
            "class_target": CLASS,
            "average": if avgs.is_empty() { None } else { Some(avgs.iter().sum::<f32>() / avgs.len() as f32) },
            "report_cards": cards,
            "life": self.school_life_json(),
            "term": self.civic.school.term % 3 + 1,
            "candidates": self.teacher_candidates().iter().take(3).map(|(id, _)| json!({"name": self.name(*id), "skill": teaching_skill(&self.agents[id]), "job": self.job_title(*id)})).collect::<Vec<_>>(),
        })
    }
}
