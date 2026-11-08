//! Education. Children go to nursery (3–5) and Eden School (6–17); at 18 those
//! who kept up their schooling get a diploma. Eden University takes school
//! leavers and adults going back to study: three years, a yearly fee paid into
//! the town's treasury, and a degree that raises pay for the rest of a career.
//! Weak students and those who can't pay drop out.

use super::*;
use serde_json::json;

pub const UNIVERSITY: &str = "Eden University";
/// A degree course lasts this many years.
const COURSE: f64 = 3.0;
/// Tuition, per day of the course, paid into the treasury.
const FEE: f64 = 1.5;
/// Weekdays in a school year, roughly.
const SCHOOL_DAYS: f64 = 260.0;
/// Pay bonus for degree holders.
pub const DEGREE_PAY: f64 = 1.25;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Student {
    pub field: String,
    pub since: f64,
    #[serde(default)]
    pub unpaid: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Degree {
    pub field: String,
    pub year: f64,
}

impl World {
    pub(super) fn ensure_university(&mut self) {
        if !self.places.iter().any(|p| p.name == UNIVERSITY) {
            let id = self.places.len() as u32;
            self.places.push(Place { id, name: UNIVERSITY.into(), kind: PlaceKind::Office });
            self.log("university_opened", GOD_ID, None, Some(id), "Eden University opens its doors: degrees in medicine, law, engineering, science, business and the arts.".into(), json!({}));
        }
    }

    pub(super) fn university(&self) -> u32 {
        self.places.iter().find(|p| p.name == UNIVERSITY).map(|p| p.id).unwrap_or(0)
    }

    pub fn is_student(&self, id: AgentId) -> bool {
        self.civic.students.contains_key(&id)
    }

    pub fn degree_mult(&self, id: AgentId) -> f64 {
        if self.civic.degrees.contains_key(&id) { DEGREE_PAY } else { 1.0 }
    }

    fn edu_smarts(a: &Agent) -> f64 {
        (a.tier.smarts() + a.capability.bonus()) as f64
    }

    fn pick_field(a: &Agent) -> &'static str {
        let t = &a.traits;
        let opts = [
            ("medicine", 0.6 * t.agreeableness + 0.6 * t.conscientiousness),
            ("law", 0.6 * t.conscientiousness + 0.5 * t.extraversion),
            ("engineering", 0.7 * t.conscientiousness + 0.4 * t.openness),
            ("science", 0.9 * t.openness + 0.3 * t.conscientiousness),
            ("business", 0.8 * t.extraversion + 0.3 * t.conscientiousness),
            ("the arts", 0.9 * t.openness + 0.3 * t.neuroticism),
        ];
        opts.iter().map(|(f, s)| (*f, *s as f64 + rf(0.0, 0.35) as f64)).max_by(|x, y| x.1.total_cmp(&y.1)).map(|x| x.0).unwrap_or("science")
    }

    pub(super) fn education_day(&mut self) {
        self.ensure_university();
        let uni = self.university();
        let weekday = !self.is_weekend();
        // School attendance.
        if weekday {
            let pupils: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.age_years >= 3.0 && a.age_years < 18.0 && a.jailed_until <= self.year).map(|a| a.id).collect();
            for p in pupils {
                *self.civic.schooling.entry(p).or_default() += 1.0;
            }
        }
        // School leavers at 18.
        let leavers: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.age_years >= 18.0 && self.civic.schooling.contains_key(&a.id) && !self.civic.diplomas.contains_key(&a.id)).map(|a| a.id).collect();
        for l in leavers {
            let days = self.civic.schooling.get(&l).copied().unwrap_or(0.0);
            let n = self.name(l);
            let sch = self.places.iter().find(|p| p.name.contains("School")).map(|p| p.id);
            // Weak marks cost the diploma even with good attendance.
            let marks = self.pupil_average(l).unwrap_or(50.0);
            if days >= 0.4 * SCHOOL_DAYS && marks >= 35.0 {
                self.civic.diplomas.insert(l, self.year);
                self.log("school_graduated", l, None, sch, format!("{n} finished Eden School and got their diploma."), json!({"days": days}));
                self.feel(l, "proud");
            } else {
                self.civic.diplomas.insert(l, -1.0);
            }
        }
        // Enrolment: school leavers first, then adults going back to study.
        let cands: Vec<AgentId> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.age_years >= 18.0 && a.age_years < 45.0 && a.business.is_none() && a.jailed_until <= self.year)
            .filter(|a| !self.civic.students.contains_key(&a.id) && !self.civic.degrees.contains_key(&a.id) && !self.is_official(a.id) && !self.civic.politics.council.contains(&a.id))
            .map(|a| a.id)
            .collect();
        for c in cands {
            let a = &self.agents[&c];
            let purse = a.money + self.savings_of(c);
            let fees = FEE * 365.0;
            if purse < fees {
                continue;
            }
            let fresh = self.civic.diplomas.get(&c).map(|y| *y > 0.0 && self.year - y < 1.0).unwrap_or(false);
            let idle = a.workplace.is_none();
            let keen = 0.5 * Self::edu_smarts(a) + 0.4 * a.traits.openness as f64 + 0.3 * a.traits.conscientiousness as f64 - 0.02 * (a.age_years as f64 - 18.0);
            let p = keen.max(0.0) * if fresh { 0.02 } else if idle { 0.004 } else { 0.0008 };
            if !chance(p) {
                continue;
            }
            let field = Self::pick_field(a).to_string();
            let n = a.name.clone();
            let kept = a.workplace.and_then(|w| self.places.get(w as usize)).map(|p| p.name.clone());
            self.civic.students.insert(c, Student { field: field.clone(), since: self.year, unpaid: 0 });
            if let Some(x) = self.agents.get_mut(&c) {
                x.project = None;
                x.remember(format!("I started a degree in {field} at Eden University."));
            }
            self.feel(c, "hopeful");
            let why = match kept {
                Some(w) => format!(", keeping a part-time job at {w}"),
                None => String::new(),
            };
            self.log("enrolled", c, None, Some(uni), format!("{n} enrolled at Eden University to study {field}{why}."), json!({"field": field}));
        }
        // Fees, drop-outs and graduations.
        let studs: Vec<(AgentId, Student)> = self.civic.students.iter().map(|(k, v)| (*k, v.clone())).collect();
        for (s, mut st) in studs {
            let n = self.name(s);
            if !self.agents.get(&s).map(|a| a.alive()).unwrap_or(false) {
                self.civic.students.remove(&s);
                continue;
            }
            // Pay the day's fee from cash, then savings.
            let cash = self.agents[&s].money;
            if cash >= FEE + 5.0 {
                self.agents.get_mut(&s).unwrap().money -= FEE;
                self.book("university fees", FEE);
                st.unpaid = 0;
            } else if self.savings_of(s) >= FEE {
                *self.bank.deposits.get_mut(&s).unwrap() -= FEE;
                self.book("university fees", FEE);
                st.unpaid = 0;
            } else {
                st.unpaid += 1;
            }
            let consc = self.agents[&s].traits.conscientiousness as f64;
            let why_out = if st.unpaid >= 30 {
                Some("couldn't pay the fees")
            } else if self.in_jail(s) {
                Some("were sent to jail")
            } else if chance(0.00015 * (1.2 - consc).max(0.1)) {
                Some("lost interest")
            } else {
                None
            };
            if let Some(why) = why_out {
                self.civic.students.remove(&s);
                if let Some(x) = self.agents.get_mut(&s) {
                    x.remember(format!("I dropped out of university — I {}.", why.replace("were sent", "was sent")));
                }
                self.feel(s, "disappointed");
                self.log("dropped_out", s, None, Some(uni), format!("{n} dropped out of a {} degree at Eden University — they {why}.", st.field), json!({"field": st.field}));
                continue;
            }
            if self.year - st.since >= COURSE {
                self.civic.students.remove(&s);
                self.civic.degrees.insert(s, Degree { field: st.field.clone(), year: self.year });
                if let Some(x) = self.agents.get_mut(&s) {
                    x.remember(format!("I graduated from Eden University with a degree in {}!", st.field));
                }
                self.feel(s, "proud");
                self.karma(s, 0.02);
                self.log("graduated", s, None, Some(uni), format!("{n} graduated from Eden University with a degree in {}.", st.field), json!({"field": st.field}));
                continue;
            }
            self.civic.students.insert(s, st);
        }
    }

    pub(super) fn education_lines(&self, me: AgentId) -> String {
        if let Some(s) = self.civic.students.get(&me) {
            format!("You are studying {} at Eden University ({:.1} of 3 years done).\n", s.field, self.year - s.since)
        } else if let Some(d) = self.civic.degrees.get(&me) {
            format!("You have a degree in {} from Eden University.\n", d.field)
        } else {
            String::new()
        }
    }

    pub fn education_of(&self, id: AgentId) -> serde_json::Value {
        json!({
            "school_days": self.civic.schooling.get(&id),
            "diploma": self.civic.diplomas.get(&id).filter(|y| **y > 0.0),
            "studying": self.civic.students.get(&id).map(|s| json!({"field": s.field, "since": s.since})),
            "degree": self.civic.degrees.get(&id).map(|d| json!({"field": d.field, "year": d.year})),
        })
    }

    pub fn education_json(&self) -> serde_json::Value {
        let pupils: Vec<serde_json::Value> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.age_years >= 3.0 && a.age_years < 18.0)
            .map(|a| json!({"name": a.name, "age": a.age_years, "stage": if a.age_years < 6.0 { "nursery" } else { "school" }, "days": self.civic.schooling.get(&a.id).copied().unwrap_or(0.0)}))
            .collect();
        json!({
            "pupils": pupils,
            "students": self.civic.students.iter().map(|(k, s)| json!({"name": self.name(*k), "field": s.field, "since": s.since})).collect::<Vec<_>>(),
            "graduates": self.civic.degrees.iter().map(|(k, d)| json!({"name": self.name(*k), "field": d.field, "year": d.year})).collect::<Vec<_>>(),
            "fee_per_year": FEE * 365.0,
        })
    }
}
