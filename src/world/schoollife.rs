//! School life beyond the timetable, all rule-based.
//!
//! - Lessons of the day: each class does something hands-on, shaped by the
//!   teacher's style (a storyteller acts out history, a creative teacher
//!   goes off-script). Fun lessons make pupils keener.
//! - Field trips to the lab, the park, Town Hall, the Tech Lab, the mill.
//! - After-school clubs (chess, robotics, choir, drama, art, football),
//!   picked by each pupil's best subject.
//! - Four houses, Oak, River, Lantern and Falcon. Pupils earn house points
//!   for good work, behaviour and contest wins; the House Cup goes to the top
//!   house every school year.
//! - Two contests a term (Maths Olympiad, Spelling Bee, Science Fair, Art
//!   Show, Music Contest, Sports Day) for juniors (under 10) and seniors.
//!   Pupils practise in the run-up, which helps that subject.
//!
//! Keenness ("engagement") speeds up how fast a pupil's marks climb.

use super::school::SUBJECTS;
use super::*;
use serde_json::{Value, json};

pub const HOUSES: [&str; 4] = ["Oak", "River", "Lantern", "Falcon"];

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Contest {
    pub year: f64,
    pub name: String,
    pub subject: String,
    /// (band, winner, runner-up)
    pub results: Vec<(String, AgentId, Option<AgentId>)>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SchoolLife {
    #[serde(default)]
    pub house_of: BTreeMap<AgentId, u8>,
    #[serde(default)]
    pub points: [i64; 4],
    /// (school year, house index, points)
    #[serde(default)]
    pub cups: Vec<(i64, u8, i64)>,
    #[serde(default)]
    pub engagement: BTreeMap<AgentId, f32>,
    #[serde(default)]
    pub club: BTreeMap<AgentId, String>,
    #[serde(default)]
    pub trophies: BTreeMap<AgentId, u32>,
    #[serde(default)]
    pub contests: Vec<Contest>,
    /// Contests scheduled this term: (subject, at year).
    #[serde(default)]
    pub upcoming: Vec<(String, f64)>,
    #[serde(default)]
    pub planned_term: i64,
    #[serde(default)]
    pub school_year: i64,
}

fn contest_name(subject: &str) -> &'static str {
    match subject {
        "Maths" => "Maths Olympiad",
        "Reading" => "Spelling Bee",
        "Science" => "Science Fair",
        "Art" => "Art Show",
        "Music" => "Music Contest",
        _ => "Sports Day",
    }
}

fn club_for(subject: &str) -> &'static str {
    match subject {
        "Maths" => "Chess Club",
        "Reading" => "Drama Club",
        "Science" => "Robotics Club",
        "Art" => "Art Club",
        "Music" => "Choir",
        _ => "Football Club",
    }
}

fn lesson(subject: &str, fun: bool) -> &'static str {
    let plain: &[&str] = match subject {
        "Maths" => &["did times-tables drills", "worked through fractions on the board"],
        "Reading" => &["read a chapter aloud", "practised spelling lists"],
        "Science" => &["copied the water cycle into their books", "labelled a plant diagram"],
        "Art" => &["practised shading", "drew a still life of fruit"],
        "Music" => &["practised scales", "learned to read notes"],
        _ => &["ran laps", "practised passing drills"],
    };
    let lively: &[&str] = match subject {
        "Maths" => &["ran a pretend market stall and made change for each other", "measured the playground to work out how many footballs would fit", "played a fractions relay race"],
        "Reading" => &["acted out a play with home-made costumes", "wrote and swapped spooky stories", "held a book-swap and argued about endings"],
        "Science" => &["made baking-soda volcanoes erupt", "grew crystals on string", "hunted for bugs and counted the legs"],
        "Art" => &["painted a mural on the playground wall", "made masks for the Night of Masks", "built a sculpture from scrap"],
        "Music" => &["formed a class band with pots and pans", "wrote a song about Eden", "played rhythm games with clapping"],
        _ => &["played a tournament with mixed teams", "invented a new playground game", "ran an obstacle course"],
    };
    let v = if fun { lively } else { plain };
    v[rand::random_range(0..v.len())]
}

impl World {
    fn lesson_fun(a: &Agent) -> f32 {
        let st = a.talents.get("storytelling").copied().unwrap_or(0.1);
        (0.35 * a.traits.extraversion + 0.35 * a.traits.openness + 0.3 * st).clamp(0.0, 1.0)
    }

    /// Extra speed for a pupil's marks in one subject today (1.0 = normal).
    pub(super) fn study_boost(&self, pupil: AgentId, subject: &str) -> f32 {
        let l = &self.civic.school_life;
        let eng = l.engagement.get(&pupil).copied().unwrap_or(0.4);
        let practice = l.upcoming.iter().any(|(s, at)| s == subject && *at > self.year && *at - self.year < 14.0 / 365.0);
        let club = l.club.get(&pupil).map(|c| c == club_for(subject)).unwrap_or(false);
        (0.6 + 1.0 * eng) * if practice { 1.5 } else { 1.0 } * if club { 1.25 } else { 1.0 }
    }

    pub(super) fn school_life_day(&mut self, sch: u32, classes: &BTreeMap<AgentId, (Option<AgentId>, usize)>) {
        let pupils: Vec<AgentId> = classes.keys().copied().collect();
        // Houses: everyone gets one, balanced.
        for p in &pupils {
            if !self.civic.school_life.house_of.contains_key(p) {
                let mut counts = [0usize; 4];
                for h in self.civic.school_life.house_of.values() {
                    counts[*h as usize] += 1;
                }
                let h = (0..4).min_by_key(|i| (counts[*i], *i)).unwrap() as u8;
                self.civic.school_life.house_of.insert(*p, h);
                let n = self.name(*p);
                if let Some(a) = self.agents.get_mut(p) {
                    a.remember(format!("I'm in {} house at school!", HOUSES[h as usize]));
                }
                let _ = n;
            }
        }
        let alive: Vec<AgentId> = pupils.clone();
        self.civic.school_life.house_of.retain(|k, _| alive.contains(k));
        self.civic.school_life.engagement.retain(|k, _| alive.contains(k));
        self.civic.school_life.club.retain(|k, _| alive.contains(k));

        // Plan this term's two contests and the school year's cup.
        let term = self.civic.school.term;
        if self.civic.school_life.planned_term != term {
            self.civic.school_life.planned_term = term;
            let start = term as f64 / 3.0;
            let mut subs: Vec<&str> = SUBJECTS.to_vec();
            let k = (term.rem_euclid(3)) as usize * 2;
            let n = subs.len();
            subs.rotate_left(k % n);
            self.civic.school_life.upcoming = vec![(subs[0].to_string(), start + 0.12), (subs[1].to_string(), start + 0.24)];
            // Clubs, chosen by each pupil's best subject.
            // Strength is measured against the school's average in each subject, and
            // each club has a cap, so not everyone piles into the same one.
            let mut avg: BTreeMap<String, (f32, f32)> = BTreeMap::new();
            for p in &pupils {
                if let Some(c) = self.civic.school.cards.get(p) {
                    for (k, v) in &c.scores {
                        let e = avg.entry(k.clone()).or_default();
                        e.0 += *v as f32;
                        e.1 += 1.0;
                    }
                }
            }
            let cap = pupils.len().div_ceil(SUBJECTS.len()) + 1;
            let mut taken: BTreeMap<&'static str, usize> = BTreeMap::new();
            for p in &pupils {
                let Some(c) = self.civic.school.cards.get(p) else { continue };
                let mut ranked: Vec<(String, f32)> = c.scores.iter().map(|(k, v)| {
                    let a = avg.get(k).map(|(s, n)| s / n.max(1.0)).unwrap_or(0.0);
                    (k.clone(), *v as f32 - a)
                }).collect();
                ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
                if let Some((sub, _)) = ranked.iter().find(|(k, _)| taken.get(club_for(k)).copied().unwrap_or(0) < cap) {
                    let cl = club_for(sub);
                    *taken.entry(cl).or_default() += 1;
                    self.civic.school_life.club.insert(*p, cl.to_string());
                }
            }
            let names: Vec<String> = self.civic.school_life.upcoming.iter().map(|(s, _)| contest_name(s).to_string()).collect();
            self.log("school_contest_planned", GOD_ID, None, Some(sch), format!("Eden School's term begins: this term's contests are the {} and the {}. Clubs are up and running.", names[0], names[1]), json!({"contests": names}));
            // House Cup at the start of each new school year.
            let sy = term.div_euclid(3);
            if sy != self.civic.school_life.school_year {
                let pts = self.civic.school_life.points;
                if pts.iter().any(|p| *p > 0) {
                    let (h, best) = pts.iter().enumerate().max_by_key(|x| *x.1).map(|(i, p)| (i as u8, *p)).unwrap();
                    self.civic.school_life.cups.push((self.civic.school_life.school_year, h, best));
                    let table: Vec<String> = {
                        let mut v: Vec<(usize, i64)> = pts.iter().copied().enumerate().collect();
                        v.sort_by_key(|x| -x.1);
                        v.iter().map(|(i, p)| format!("{} {p}", HOUSES[*i])).collect()
                    };
                    let members: Vec<AgentId> = self.civic.school_life.house_of.iter().filter(|(_, x)| **x == h).map(|(k, _)| *k).collect();
                    for m in members {
                        self.feel(m, "proud");
                        if let Some(a) = self.agents.get_mut(&m) {
                            a.mood = lift(a.mood, 0.1);
                            a.remember(format!("{} won the House Cup!", HOUSES[h as usize]));
                        }
                    }
                    self.log("house_cup", GOD_ID, None, Some(sch), format!("🏆 {} house won the Eden School House Cup with {best} points! ({}).", HOUSES[h as usize], table.join(" · ")), json!({"house": HOUSES[h as usize], "points": pts}));
                }
                self.civic.school_life.points = [0; 4];
                self.civic.school_life.school_year = sy;
            }
        }
        if self.is_weekend() {
            return;
        }

        // Lessons of the day, one class at a time; log one a day.
        let teachers: Vec<AgentId> = {
            let mut v: Vec<AgentId> = classes.values().filter_map(|c| c.0).collect();
            v.sort();
            v.dedup();
            v
        };
        let shown = if teachers.is_empty() { None } else { Some(teachers[rand::random_range(0..teachers.len())]) };
        for t in &teachers {
            let Some(ta) = self.agents.get(t) else { continue };
            let fun = Self::lesson_fun(ta);
            let lively = chance(0.25 + 0.7 * fun as f64);
            let subject = SUBJECTS[rand::random_range(0..SUBJECTS.len())];
            let class: Vec<AgentId> = classes.iter().filter(|(_, c)| c.0 == Some(*t)).map(|(k, _)| *k).collect();
            for p in &class {
                let e = self.civic.school_life.engagement.entry(*p).or_insert(0.4);
                *e = (*e + if lively { 0.03 * (1.0 - *e) } else { -0.012 }).clamp(0.05, 1.0);
                if lively {
                    if let Some(c) = self.civic.school.cards.get_mut(p) {
                        if let Some(s) = c.scores.get_mut(subject) {
                            *s = (*s + 0.25).min(100.0);
                        }
                    }
                }
            }
            if Some(*t) == shown && !class.is_empty() {
                let tn = self.name(*t);
                let what = lesson(subject, lively);
                self.log("lesson", *t, None, Some(sch), format!("{tn}'s class {what} ({subject}){}", if lively { " — the room was buzzing." } else { "." }), json!({"subject": subject, "lively": lively, "class": class.len()}));
            }
        }

        // House points for good work today.
        for p in &pupils {
            let Some(h) = self.civic.school_life.house_of.get(p).copied() else { continue };
            let avg = self.pupil_average(*p).unwrap_or(0.0);
            let beh = self.civic.school.cards.get(p).map(|c| c.behaviour).unwrap_or(0.5);
            let eng = self.civic.school_life.engagement.get(p).copied().unwrap_or(0.4);
            if chance((avg as f64 / 100.0) * 0.3 + eng as f64 * 0.2) {
                self.civic.school_life.points[h as usize] += 1;
            }
            if beh < 0.35 && chance(0.1) {
                self.civic.school_life.points[h as usize] -= 1;
            }
        }

        // Field trips: about once a fortnight, one class goes out.
        if !teachers.is_empty() && chance(0.1) {
            let t = teachers[rand::random_range(0..teachers.len())];
            let class: Vec<AgentId> = classes.iter().filter(|(_, c)| c.0 == Some(t)).map(|(k, _)| *k).collect();
            let trips: [(&str, &str, &str); 6] = [
                ("Eden Research Lab", "Science", "watched real experiments and asked a hundred questions"),
                ("Eden Tech Lab", "Science", "saw the engineers' prototypes and built a little motor"),
                ("Central Park", "Art", "sketched the ducks and the oak trees"),
                ("Town Hall Offices", "Reading", "held a mock council vote and wrote speeches"),
                ("Old Mill Workshop", "Maths", "measured planks and worked out what a shed costs"),
                ("Eden Sports Ground", "Sport", "trained with the town team"),
            ];
            let (place, subject, did) = trips[rand::random_range(0..trips.len())];
            let pid = self.places.iter().find(|p| p.name == place).map(|p| p.id);
            if let (Some(pid), false) = (pid, class.is_empty()) {
                for p in &class {
                    let e = self.civic.school_life.engagement.entry(*p).or_insert(0.4);
                    *e = (*e + 0.08 * (1.0 - *e)).min(1.0);
                    if let Some(c) = self.civic.school.cards.get_mut(p) {
                        if let Some(s) = c.scores.get_mut(subject) {
                            *s = (*s + 1.5).min(100.0);
                        }
                    }
                    if let Some(a) = self.agents.get_mut(p) {
                        a.mood = lift(a.mood, 0.06);
                    }
                }
                let tn = self.name(t);
                self.log("field_trip", t, None, Some(pid), format!("{tn} took {} pupils on a field trip to {place}: they {did}.", class.len()), json!({"subject": subject, "pupils": class.len()}));
            }
        }

        // Contests.
        let due: Vec<(String, f64)> = self.civic.school_life.upcoming.iter().filter(|(_, at)| *at <= self.year).cloned().collect();
        if !due.is_empty() {
            self.civic.school_life.upcoming.retain(|(_, at)| *at > self.year);
            for (subject, _) in due {
                self.hold_contest(sch, &subject, &pupils);
            }
        }
    }

    fn hold_contest(&mut self, sch: u32, subject: &str, pupils: &[AgentId]) {
        let name = contest_name(subject);
        let mut results = vec![];
        let mut lines = vec![];
        for (band, lo, hi) in [("Juniors", 0.0, 10.0), ("Seniors", 10.0, 99.0)] {
            let mut entrants: Vec<(AgentId, f32)> = pupils
                .iter()
                .filter(|p| self.agents.get(p).map(|a| (lo..hi).contains(&a.age_years) && a.health > 0.35).unwrap_or(false))
                .map(|p| {
                    let score = self.civic.school.cards.get(p).and_then(|c| c.scores.get(subject).copied()).unwrap_or(40.0);
                    let eng = self.civic.school_life.engagement.get(p).copied().unwrap_or(0.4);
                    let nerve = 1.0 - self.agents[p].traits.neuroticism;
                    (*p, score + 15.0 * eng + 6.0 * nerve + rf(-10.0, 10.0))
                })
                .collect();
            if entrants.is_empty() {
                continue;
            }
            entrants.sort_by(|a, b| b.1.total_cmp(&a.1));
            let w = entrants[0].0;
            let r = entrants.get(1).map(|x| x.0);
            for (i, (p, _)) in entrants.iter().enumerate() {
                let pts = match i {
                    0 => 30,
                    1 => 15,
                    2 => 8,
                    _ => 2,
                };
                if let Some(h) = self.civic.school_life.house_of.get(p).copied() {
                    self.civic.school_life.points[h as usize] += pts;
                }
                let e = self.civic.school_life.engagement.entry(*p).or_insert(0.4);
                *e = (*e + if i < 3 { 0.12 } else { 0.04 } * (1.0 - *e)).min(1.0);
            }
            *self.civic.school_life.trophies.entry(w).or_default() += 1;
            for (who, txt) in [(w, format!("I won the {name} ({band})! 🏆")), ].into_iter().chain(r.map(|r| (r, format!("I came second in the {name}.")))) {
                if let Some(a) = self.agents.get_mut(&who) {
                    a.mood = lift(a.mood, 0.15);
                    a.remember(txt);
                }
            }
            self.feel(w, "proud");
            // Proud parents.
            for parent in self.agents.get(&w).map(|a| a.parents.clone()).unwrap_or_default() {
                if self.agents.get(&parent).map(|a| a.alive()).unwrap_or(false) {
                    let wn = self.name(w);
                    if let Some(a) = self.agents.get_mut(&parent) {
                        a.mood = lift(a.mood, 0.08);
                        a.remember(format!("{wn} won the {name} at school!"));
                    }
                }
            }
            let hw = self.civic.school_life.house_of.get(&w).map(|h| HOUSES[*h as usize]).unwrap_or("");
            lines.push(format!("{band}: {} ({hw}){}", self.name(w), r.map(|r| format!(", runner-up {}", self.name(r))).unwrap_or_default()));
            results.push((band.to_string(), w, r));
        }
        if results.is_empty() {
            return;
        }
        let pts = self.civic.school_life.points;
        let lead = pts.iter().enumerate().max_by_key(|x| *x.1).map(|(i, _)| HOUSES[i]).unwrap_or("");
        self.log("school_contest", results[0].1, None, Some(sch), format!("🏅 Eden School's {name}: {}. {lead} leads the House Cup.", lines.join("; ")), json!({"contest": name, "subject": subject}));
        self.civic.school_life.contests.push(Contest { year: self.year, name: name.to_string(), subject: subject.to_string(), results });
        if self.civic.school_life.contests.len() > 30 {
            self.civic.school_life.contests.remove(0);
        }
    }

    /// A pupil's name, with their age when another living person shares it.
    fn pupil_label(&self, id: AgentId) -> String {
        let n = self.name(id);
        if self.agents.values().filter(|a| a.alive() && a.name == n).count() > 1 {
            format!("{n} ({:.0})", self.agents.get(&id).map(|a| a.age_years).unwrap_or(0.0))
        } else {
            n
        }
    }

    pub fn school_life_json(&self) -> Value {
        let l = &self.civic.school_life;
        let houses: Vec<Value> = (0..4)
            .map(|i| {
                let members: Vec<String> = l.house_of.iter().filter(|(_, h)| **h as usize == i).map(|(p, _)| self.pupil_label(*p)).collect();
                json!({"name": HOUSES[i], "points": l.points[i], "members": members, "cups": l.cups.iter().filter(|c| c.1 as usize == i).count()})
            })
            .collect();
        let contests: Vec<Value> = l
            .contests
            .iter()
            .rev()
            .take(10)
            .map(|c| json!({"year": c.year, "name": c.name, "subject": c.subject, "results": c.results.iter().map(|(b, w, r)| json!({"band": b, "winner": self.name(*w), "runner_up": r.map(|x| self.name(x))})).collect::<Vec<_>>()}))
            .collect();
        let upcoming: Vec<Value> = l.upcoming.iter().map(|(s, at)| json!({"name": contest_name(s), "subject": s, "in_days": ((at - self.year) * 365.0).max(0.0)})).collect();
        let mut clubs: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (p, c) in &l.club {
            clubs.entry(c.clone()).or_default().push(self.name(*p));
        }
        let mut trophies: Vec<(String, u32)> = l.trophies.iter().filter(|(p, _)| self.agents.get(p).map(|a| a.alive()).unwrap_or(false)).map(|(p, n)| (self.name(*p), *n)).collect();
        trophies.sort_by_key(|x| std::cmp::Reverse(x.1));
        let eng: Vec<f32> = l.engagement.values().copied().collect();
        json!({
            "houses": houses, "contests": contests, "upcoming": upcoming, "clubs": clubs, "trophies": trophies,
            "cups": l.cups.iter().map(|(y, h, p)| json!({"school_year": y, "house": HOUSES[*h as usize], "points": p})).collect::<Vec<_>>(),
            "engagement": if eng.is_empty() { None } else { Some(eng.iter().sum::<f32>() / eng.len() as f32) },
        })
    }

    /// For a report card: house, club, keenness, trophies, rank.
    pub fn pupil_life_json(&self, id: AgentId) -> Value {
        let l = &self.civic.school_life;
        let mut avgs: Vec<(AgentId, f32)> = self.civic.school.cards.keys().filter_map(|p| self.pupil_average(*p).map(|a| (*p, a))).collect();
        avgs.sort_by(|a, b| b.1.total_cmp(&a.1));
        let rank = avgs.iter().position(|x| x.0 == id).map(|i| i + 1);
        json!({
            "house": l.house_of.get(&id).map(|h| HOUSES[*h as usize]),
            "club": l.club.get(&id),
            "engagement": l.engagement.get(&id),
            "trophies": l.trophies.get(&id).copied().unwrap_or(0),
            "rank": rank, "of": avgs.len(),
        })
    }
}
