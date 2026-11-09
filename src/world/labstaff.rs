//! Keeping Eden's Research Lab alive.
//!
//! - The lab hires: when it's short of scientists it offers good pay and a
//!   signing bonus to the best science minds in town — the jobless first,
//!   then anyone whose job doesn't use their gift — and brings one in from
//!   outside town if nobody will come.
//! - Hobby scientists: anyone with a real gift for science who works
//!   elsewhere gives some evenings and weekends to the lab, unpaid, helping
//!   with a project (or starting one if the benches are empty).
//! - Rotation: after a couple of years at the bench and a finished project,
//!   a researcher may move on to other work — and keep coming in as a hobby
//!   scientist — making room for someone new.
//! All rule-based, no AI calls.

use super::*;
use serde_json::json;

/// A gift for science this strong makes someone a hobby scientist.
const HOBBY_MIN: f32 = 0.45;
/// Signing bonus for a new researcher.
const SIGN_ON: f64 = 500.0;
/// Years at the bench before a researcher may move on.
const STINT: f64 = 2.0;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct LabStaff {
    /// When each current researcher joined.
    pub joined: BTreeMap<AgentId, f64>,
    pub hired: u32,
    pub from_outside: u32,
    pub rotated: u32,
    /// Hobby scientists who have helped, and how many sessions each.
    pub hobby_sessions: BTreeMap<AgentId, u32>,
}

impl World {
    fn science(&self, id: AgentId) -> f32 {
        self.agents.get(&id).and_then(|a| a.talents.get("science").copied()).unwrap_or(0.0)
    }

    /// A researcher still in their first stint at the lab.
    pub(super) fn lab_bound(&self, id: AgentId) -> bool {
        self.civic.lab_staff.joined.get(&id).map(|since| self.year - since < STINT).unwrap_or(false) && self.is_researcher(id)
    }

    /// Someone with a gift for science who works somewhere other than the lab.
    pub(super) fn is_lab_hobbyist(&self, id: AgentId) -> bool {
        let Some(a) = self.agents.get(&id) else { return false };
        a.alive() && a.is_adult() && !self.is_researcher(id) && self.science(id) >= HOBBY_MIN && !self.in_jail(id)
    }

    /// Is today one of this hobby scientist's lab days? (About one in three
    /// weekend days, and one weekday evening in four.)
    pub(super) fn lab_day_for(&self, id: AgentId, weekend: bool, hour: f64) -> bool {
        if !self.is_lab_hobbyist(id) {
            return false;
        }
        let day = self.day_number() as u64;
        let h = id.wrapping_mul(2654435761).wrapping_add(day.wrapping_mul(40503)) >> 5;
        if weekend { (10.0..16.0).contains(&hour) && h % 3 == 0 } else { (18.0..20.5).contains(&hour) && h % 4 == 0 }
    }

    /// A hobby scientist at the lab with no project: join a bench, or start
    /// one if the lab is empty. Returns true if handled.
    pub(super) fn hobby_research_start(&mut self, id: AgentId) -> bool {
        if self.is_researcher(id) || self.agents.get(&id).map(|a| a.project.is_some()).unwrap_or(true) {
            return false;
        }
        let lab = self.place_of(PlaceKind::ResearchLab);
        let open: Vec<u64> = self.projects.values().filter(|p| p.status == ProjectStatus::Active && p.lab.is_none() && p.collaborators.len() < 3 && p.lead != id).map(|p| p.id).collect();
        let n = self.name(id);
        if !open.is_empty() {
            let pid = open[rand::random_range(0..open.len())];
            let (lead, title) = { let p = &self.projects[&pid]; (p.lead, p.title.clone()) };
            self.projects.get_mut(&pid).unwrap().collaborators.push(id);
            let ln = self.name(lead);
            if let Some(a) = self.agents.get_mut(&id) {
                a.project = Some(pid);
                a.remember(format!("I give some of my spare time to {ln}'s research \"{title}\" at the lab."));
            }
            self.log("hobby_research", id, Some(lead), Some(lab), format!("{n} started giving their evenings and weekends to {ln}'s research \"{title}\" — science is their hobby."), json!({"project_id": pid}));
        } else {
            self.start_project_fallback(id);
            let lab = self.place_of(PlaceKind::ResearchLab);
            self.log("hobby_research", id, None, Some(lab), format!("{n} found the lab benches empty and started a project of their own in their spare time."), json!({}));
        }
        *self.civic.lab_staff.hobby_sessions.entry(id).or_default() += 1;
        true
    }

    /// How many paid researchers the lab wants: two, and one more for every
    /// dozen adults.
    fn lab_target(&self) -> usize {
        let adults = self.agents.values().filter(|a| a.alive() && a.is_adult()).count();
        (2 + adults / 12).min(8)
    }

    fn lab_staff_now(&self) -> Vec<AgentId> {
        let lab = self.place_of(PlaceKind::ResearchLab);
        self.agents.values().filter(|a| a.alive() && a.workplace == Some(lab)).map(|a| a.id).collect()
    }

    /// Daily: the lab hires when short-handed, and researchers who've done
    /// their stint may move on.
    pub(super) fn lab_staff_day(&mut self) {
        let lab = self.place_of(PlaceKind::ResearchLab);
        let now = self.year;
        let staff = self.lab_staff_now();
        self.civic.lab_staff.joined.retain(|k, _| staff.contains(k));
        for s in &staff {
            self.civic.lab_staff.joined.entry(*s).or_insert(now);
        }
        // Rotation: a finished stint and no project on the go.
        if staff.len() >= 2 {
            for s in staff.clone() {
                let since = self.civic.lab_staff.joined.get(&s).copied().unwrap_or(now);
                // Between projects, or early in a new one (which they carry on
                // as a hobby).
                let free = self.agents.get(&s).map(|a| !a.busy && a.project.map(|p| self.projects.get(&p).map(|p| p.progress < 0.3).unwrap_or(true)).unwrap_or(true)).unwrap_or(false);
                let open = self.agents.get(&s).map(|a| a.traits.openness as f64).unwrap_or(0.5);
                if now - since < STINT || !free || !chance(0.02 * (0.5 + open)) {
                    continue;
                }
                let a = self.agents[&s].clone();
                let mut job = self.town_job(&a);
                for _ in 0..5 {
                    if job != lab {
                        break;
                    }
                    job = self.town_job(&a);
                }
                if job == lab {
                    continue;
                }
                let (n, jn) = (self.name(s), self.place_name(job));
                let years = now - since;
                if let Some(x) = self.agents.get_mut(&s) {
                    x.workplace = Some(job);
                    x.remember(format!("After {years:.0} years at the lab I moved on to {jn}. I'll still go in on weekends."));
                }
                self.civic.lab_staff.joined.remove(&s);
                self.civic.lab_staff.rotated += 1;
                self.log("lab_rotation", s, None, Some(job), format!("{n} finished a {years:.0}-year stint at the Research Lab and moved on to {jn} — they'll keep going in as a hobby scientist, and the lab will hire someone new."), json!({"years": years}));
                break;
            }
        }
        // Hiring.
        let staff = self.lab_staff_now();
        if staff.len() >= self.lab_target() || !chance(if staff.is_empty() { 0.3 } else { 0.1 }) {
            return;
        }
        let pay = job_base(Some(PlaceKind::ResearchLab));
        let mut cands: Vec<(AgentId, f64)> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.age_years < 66.0 && a.business.is_none() && a.workplace != Some(lab))
            .filter(|a| !self.in_jail(a.id) && !self.is_official(a.id) && !self.is_venture_owner(a.id) && !self.is_teacher(a.id) && !self.civic.police.contains(&a.id))
            .filter(|a| a.workplace.map(|w| self.operator_of(w).is_none()).unwrap_or(true))
            .filter(|a| a.talents.get("science").copied().unwrap_or(0.0) >= 0.3)
            .map(|a| {
                let sci = a.talents.get("science").copied().unwrap_or(0.0) as f64;
                let jobless = a.workplace.is_none();
                // Will they come? The jobless always; others if the pay beats
                // theirs or their job wastes their gift.
                let theirs = job_pay(a.workplace.and_then(|w| self.places.get(w as usize)).map(|p| p.kind), a);
                let sat = self.job_satisfaction(a.id).unwrap_or(0.0) as f64;
                let pull = if jobless { 1.0 } else { (pay / theirs.max(1.0) - 1.0).max(0.0) + (1.0 - sat) * 0.6 + if self.job_talent(a.id) < 0.3 { 0.3 } else { 0.0 } };
                (a.id, sci + 0.5 * pull + rf(-0.1, 0.1) as f64)
            })
            .filter(|x| x.1 > 0.75)
            .collect();
        cands.sort_by(|a, b| b.1.total_cmp(&a.1));
        let hire = if let Some((h, _)) = cands.first().copied() {
            Some((h, false))
        } else if staff.is_empty() || chance(0.25) {
            // Nobody in Eden: bring a scientist in from outside.
            let age = rf(24.0, 45.0) as f64;
            let req = SpawnRequest { age: Some(age), backstory: Some("A scientist who moved to Eden for a post at its Research Lab.".into()), ..Default::default() };
            let id = self.spawn_unchecked(GOD_ID, req);
            if let Some(a) = self.agents.get_mut(&id) {
                let s = a.talents.entry("science".into()).or_default();
                *s = s.max(rf(0.55, 0.85));
                a.money = 400.0;
                a.project = None;
            }
            Some((id, true))
        } else {
            None
        };
        let Some((h, outside)) = hire else { return };
        let from = if outside { "from outside town".to_string() } else { self.agents[&h].workplace.map(|w| self.place_name(w)).unwrap_or_else(|| "looking for work".into()) };
        // Leaving a venture's staff for the lab.
        for v in self.civic.ventures.list.iter_mut() {
            v.staff.retain(|s| *s != h);
            v.hired.remove(&h);
        }
        if let Some(a) = self.agents.get_mut(&h) {
            a.workplace = Some(lab);
            a.job_rank = a.job_rank.max(1);
            a.earn("signing bonus", SIGN_ON);
            a.remember(format!("The Research Lab hired me at ${pay:.0} a day, with a ${SIGN_ON:.0} signing bonus."));
            a.mood = lift(a.mood, 0.15);
        }
        self.book("research lab hiring", -SIGN_ON);
        self.civic.lab_staff.joined.insert(h, now);
        self.civic.lab_staff.hired += 1;
        if outside {
            self.civic.lab_staff.from_outside += 1;
        }
        let n = self.name(h);
        let sci = self.science(h);
        let staff_n = self.lab_staff_now().len();
        self.log("lab_hired", h, None, Some(lab), format!("The Research Lab hired {n} ({from}) as a researcher: ${pay:.0} a day and a ${SIGN_ON:.0} signing bonus for their gift for science ({:.0}%). The lab now has {staff_n} on staff.", sci * 100.0), json!({"outside": outside, "science": sci}));
        self.feel(h, "excited");
    }

    pub fn lab_json(&self) -> serde_json::Value {
        let ls = &self.civic.lab_staff;
        let staff: Vec<serde_json::Value> = self.lab_staff_now().iter().map(|s| json!({"name": self.name(*s), "since": ls.joined.get(s), "science": self.science(*s), "project": self.agents.get(s).and_then(|a| a.project)})).collect();
        let mut hobby: Vec<(String, u32)> = ls.hobby_sessions.iter().filter(|(k, _)| self.is_lab_hobbyist(**k)).map(|(k, n)| (self.name(*k), *n)).collect();
        hobby.sort_by(|a, b| b.1.cmp(&a.1));
        json!({"staff": staff, "target": self.lab_target(), "pay_per_day": job_base(Some(PlaceKind::ResearchLab)), "hired": ls.hired, "from_outside": ls.from_outside, "rotated": ls.rotated,
               "hobby_scientists": hobby.iter().map(|h| json!({"name": h.0, "sessions": h.1})).collect::<Vec<_>>()})
    }
}
