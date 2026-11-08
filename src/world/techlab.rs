//! Eden Tech Lab: a second lab, built by Town Hall once the town is big
//! enough, that works only on technology (energy, transport, knowledge
//! machines). It is entirely rule-based — no model calls — so it adds
//! inventions without spending tokens. Its successes become discoveries and
//! products exactly like the main lab's, ready for companies to license.

use super::*;
use serde_json::{Value, json};

pub const TECH_LAB: &str = "Eden Tech Lab";
const BUILD_POP: usize = 50;
const BUILD_COST: f64 = 25_000.0;

const GADGETS: &[(Field, &str, &str)] = &[
    (Field::Energy, "Water-Wheel Dynamo", "Can the lake's current light every street?"),
    (Field::Energy, "Solar Mirror Array", "Can polished mirrors boil water for free?"),
    (Field::Energy, "Clockwork Battery", "Can a wound spring store a day's power?"),
    (Field::Energy, "Wind Pump", "Can the hill wind pump water uphill?"),
    (Field::Energy, "Copper Coil Lantern", "Can a coil make light last twice as long?"),
    (Field::Energy, "Peat Gas Burner", "Can bog peat heat homes cleanly?"),
    (Field::Transport, "Geared Hub", "Can gears make hills feel flat?"),
    (Field::Transport, "Pneumatic Tyre", "Can air-filled tyres end the bumpy ride?"),
    (Field::Transport, "Cargo Trike", "Can one rider carry a market stall?"),
    (Field::Transport, "Spring Suspension", "Can springs save backs on cobbles?"),
    (Field::Transport, "Folding Frame", "Can a bike fold small enough for a flat?"),
    (Field::Transport, "Rail Trolley", "Can a hand-pumped trolley run on the old rails?"),
    (Field::Knowledge, "Movable Type Press", "Can loose letters print a book in a day?"),
    (Field::Knowledge, "Abacus Engine", "Can a crank-driven abacus do the town's sums?"),
    (Field::Knowledge, "Telegraph Key", "Can a wire carry messages across town?"),
    (Field::Knowledge, "Lens Grinder", "Can better lenses show the very small?"),
    (Field::Knowledge, "Slide Rule", "Can two sticks multiply faster than a clerk?"),
    (Field::Knowledge, "Signal Lamp Code", "Can lamps talk across the lake at night?"),
];
const PREFIX: &[&str] = &["", "Improved ", "Compact ", "Twin ", "Quiet ", "Heavy-Duty ", "Pocket ", ""];

const NOTES: &[&str] = &[
    "The first prototype shook itself apart on the bench; the second held.",
    "Tolerances are better than expected — the mill's new lathe helped.",
    "A spark, a smell of hot copper, then it ran for an hour straight.",
    "Field trial by the lake road: promising, but the joints wear fast.",
    "Redrew the plans from scratch; simpler is stronger.",
    "Borrowed parts from the bus depot's scrap pile. It works better now.",
];

impl World {
    pub fn tech_lab(&self) -> Option<u32> {
        self.places.iter().find(|p| p.name == TECH_LAB).map(|p| p.id)
    }

    pub fn is_tech_staff(&self, id: AgentId) -> bool {
        let Some(t) = self.tech_lab() else { return false };
        self.agents.get(&id).map(|a| a.workplace == Some(t) && a.is_adult() && a.business.is_none()).unwrap_or(false)
    }

    fn tech_staff(&self) -> Vec<AgentId> {
        let Some(t) = self.tech_lab() else { return vec![] };
        let mut v: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.is_adult() && a.workplace == Some(t) && a.business.is_none()).map(|a| a.id).collect();
        v.sort();
        v
    }

    fn engineer_skill(a: &Agent) -> f32 {
        let tal = |k: &str| a.talents.get(k).copied().unwrap_or(0.1);
        let smarts = ((a.tier.smarts() + a.capability.bonus()) / 1.05).clamp(0.0, 1.0);
        (0.35 * tal("science") + 0.2 * tal("carpentry") + 0.25 * smarts + 0.1 * a.traits.openness + 0.1 * a.traits.conscientiousness).clamp(0.0, 1.0)
    }

    fn engineer_candidates(&self) -> Vec<(AgentId, f32)> {
        let t = self.tech_lab();
        let mut v: Vec<(AgentId, f32)> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.age_years >= 20.0 && a.age_years < 62.0 && a.jailed_until <= self.year && a.business.is_none() && a.project.is_none() && a.workplace != t)
            .filter(|a| !self.is_official(a.id) && !self.is_venture_owner(a.id) && !self.is_company_staff(a.id) && !self.is_student(a.id) && !self.civic.politics.council.contains(&a.id))
            .filter(|a| self.owned_by(a.id).is_empty() && a.workplace.map(|w| self.operator_of(w) != Some(a.id)).unwrap_or(true))
            .map(|a| (a.id, Self::engineer_skill(a) + if a.workplace.is_none() { 0.2 } else { 0.0 }))
            .filter(|x| x.1 > 0.35)
            .collect();
        v.sort_by(|x, y| y.1.total_cmp(&x.1));
        v
    }

    pub(super) fn tech_lab_day(&mut self) {
        let pop = self.agents.values().filter(|a| a.alive()).count();
        // Town Hall builds it once Eden is big enough and can afford it.
        if self.tech_lab().is_none() {
            if pop >= BUILD_POP && self.civic.treasury > BUILD_COST * 2.0 {
                let id = self.places.len() as u32;
                self.places.push(Place { id, name: TECH_LAB.into(), kind: PlaceKind::Office });
                self.book("tech lab built", -BUILD_COST);
                let mayor = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
                self.log("tech_lab_opened", GOD_ID, None, Some(id), format!("{mayor} opened {TECH_LAB} (${BUILD_COST:.0}): a workshop-laboratory for engines, wheels and machines. Its inventions are free for any company to license."), json!({}));
            }
            return;
        }
        let lab = self.tech_lab().unwrap();
        // Staff it.
        let plan = self.plan_on();
        let target = if plan { (4 + pop / 15).min(12) } else { (2 + pop / 30).min(6) };
        if self.tech_staff().len() < target && chance(if plan { 0.25 } else { 0.08 }) {
            if let Some((id, _)) = self.engineer_candidates().first().copied() {
                let from = self.agents[&id].workplace.map(|w| self.place_name(w));
                let skill = Self::engineer_skill(&self.agents[&id]);
                if let Some(a) = self.agents.get_mut(&id) {
                    a.workplace = Some(lab);
                    a.job_rank = if skill > 0.6 { 1 } else { 0 };
                    a.remember(format!("I joined {TECH_LAB} as an engineer."));
                }
                self.feel(id, "excited");
                let n = self.name(id);
                let left = from.map(|f| format!(", leaving {f}")).unwrap_or_default();
                self.log("tech_hired", id, None, Some(lab), format!("{n} joined {TECH_LAB} as an engineer{left} (skill {:.0}/10).", skill * 10.0), json!({"skill": skill}));
            }
        }
        if self.is_weekend() {
            return;
        }
        let staff = self.tech_staff();
        for id in staff {
            let Some(a) = self.agents.get(&id) else { continue };
            if a.jailed_until > self.year || a.health < 0.3 {
                continue;
            }
            match a.project {
                None => {
                    let active: Vec<u64> = self.projects.values().filter(|p| p.status == ProjectStatus::Active && p.lab == Some(lab)).map(|p| p.id).collect();
                    if active.len() >= 3 {
                        // Join the bench with the fewest hands.
                        let pid = *active.iter().min_by_key(|p| self.projects[p].collaborators.len()).unwrap();
                        let (title, lead) = (self.projects[&pid].title.clone(), self.projects[&pid].lead);
                        self.projects.get_mut(&pid).unwrap().collaborators.push(id);
                        if let Some(x) = self.agents.get_mut(&id) {
                            x.project = Some(pid);
                        }
                        let (n, ln) = (self.name(id), self.name(lead));
                        self.log("collaboration", lead, Some(id), Some(lab), format!("{n} joined {ln}'s build \"{title}\" at {TECH_LAB}."), json!({"project_id": pid}));
                    } else {
                        self.start_tech_project(id, lab);
                    }
                }
                Some(pid) => self.tech_progress(id, pid, lab),
            }
        }
    }

    fn start_tech_project(&mut self, id: AgentId, lab: u32) {
        // Work where Eden is weakest.
        let lvl = |f: Field| self.tech.level(f) as f64;
        let weights: Vec<f64> = GADGETS.iter().map(|g| 1.0 / (1.0 + lvl(g.0))).collect();
        let total: f64 = weights.iter().sum();
        let mut roll = rand::random::<f64>() * total;
        let mut k = 0;
        for (i, w) in weights.iter().enumerate() {
            if roll < *w {
                k = i;
                break;
            }
            roll -= w;
        }
        let (field, gadget, q) = GADGETS[k];
        let done = self.projects.values().filter(|p| p.lab == Some(lab) && p.title.contains(gadget)).count();
        let title = if done < PREFIX.len() - 1 { format!("{}{gadget}", PREFIX[done]) } else { format!("{gadget} Mark {}", done - PREFIX.len() + 3) };
        let pid = self.new_project(id, title.clone(), q.into(), "Build prototypes in the workshop and test them around town".into(), field);
        if let Some(p) = self.projects.get_mut(&pid) {
            p.lab = Some(lab);
        }
        let n = self.name(id);
        if let Some(a) = self.agents.get_mut(&id) {
            a.remember(format!("I started building the {title} at the Tech Lab."));
        }
        self.log("research_started", id, None, Some(lab), format!("{n} started building the {title} at {TECH_LAB} ({}): {q}", field.label()), json!({"project_id": pid, "field": field, "rule_based": true}));
        self.persist_research();
    }

    fn tech_progress(&mut self, id: AgentId, pid: u64, lab: u32) {
        let Some(p) = self.projects.get(&pid) else {
            self.agents.get_mut(&id).unwrap().project = None;
            return;
        };
        if p.status != ProjectStatus::Active {
            self.agents.get_mut(&id).unwrap().project = None;
            return;
        }
        if p.awaiting || self.civic.tech_ai_queue.iter().any(|q| q.1 == pid) {
            return;
        }
        let helper = p.lead != id;
        // The lead left or died: the helper takes over.
        let lead_gone = !self.is_tech_staff(p.lead) || !self.agents.get(&p.lead).map(|a| a.alive()).unwrap_or(false);
        if helper && lead_gone {
            let old = p.lead;
            let p = self.projects.get_mut(&pid).unwrap();
            p.lead = id;
            p.collaborators.retain(|c| *c != id);
            if let Some(a) = self.agents.get_mut(&old) {
                if a.project == Some(pid) {
                    a.project = None;
                }
            }
        }
        let a = &self.agents[&id];
        let rate = 0.006 * (0.4 + Self::engineer_skill(a)) * (0.6 + 0.6 * a.traits.conscientiousness) * self.tech.research_mult() * self.plan_research_mult() * rf(0.6, 1.4);
        let lead = self.projects[&pid].lead;
        let p = self.projects.get_mut(&pid).unwrap();
        p.progress = (p.progress + rate * if lead != id { 0.6 } else { 1.0 }).min(1.0);
        if lead != id {
            return;
        }
        let (progress, notes_done, title) = (p.progress, p.notes_done, p.title.clone());
        let due = if progress >= 0.67 { 2 } else if progress >= 0.34 { 1 } else { 0 };
        if due > notes_done && progress < 1.0 {
            let note = NOTES[rand::random_range(0..NOTES.len())].to_string();
            let p = self.projects.get_mut(&pid).unwrap();
            p.notes_done = due;
            p.notes.push(note.clone());
            let n = self.name(id);
            self.log("lab_note", id, None, Some(lab), format!("{n}'s workbook, \"{title}\" ({:.0}%): {note}", progress * 100.0), json!({"project_id": pid, "entry": due}));
        }
        if progress >= 1.0 {
            let a = &self.agents[&id];
            let helpers = self.projects[&pid].collaborators.len() as f64;
            let pr = (0.4 + 0.45 * Self::engineer_skill(a) as f64 + 0.1 * a.traits.openness as f64 + 0.05 * helpers).min(0.92);
            let ok = chance(pr);
            // Once a month the Tech Lab gets an AI write-up of a finished build.
            if self.lab_ai_ready("tech") {
                self.mark_lab_ai("tech");
                self.projects.get_mut(&pid).unwrap().outcome = Some(ok);
                self.civic.tech_ai_queue.push((id, pid, ok));
                return;
            }
            let q = self.projects[&pid].question.trim_end_matches('?').to_string();
            let summary = if ok {
                format!("the prototype works — \"{q}?\" Yes. It's ready to be made and sold")
            } else {
                format!("the prototype never held up, so \"{q}?\" stays unanswered for now")
            };
            let reply = crate::brain::Reply { summary: Some(summary), discovery_name: if ok { Some(format!("The {title}")) } else { None }, ..Default::default() };
            self.finish_project(pid, ok, Some(reply));
        }
    }

    pub fn tech_lab_json(&self) -> Value {
        let Some(lab) = self.tech_lab() else {
            return json!({"open": false, "opens_at_population": BUILD_POP, "cost": BUILD_COST});
        };
        let staff: Vec<Value> = self
            .tech_staff()
            .iter()
            .map(|id| {
                let a = &self.agents[id];
                json!({"name": a.name, "title": self.job_title(*id), "skill": Self::engineer_skill(a), "building": a.project.and_then(|p| self.projects.get(&p)).map(|p| p.title.clone())})
            })
            .collect();
        let mine: Vec<&Project> = self.projects.values().filter(|p| p.lab == Some(lab)).collect();
        let active: Vec<Value> = mine
            .iter()
            .filter(|p| p.status == ProjectStatus::Active)
            .map(|p| json!({"name": p.title, "field": p.field.label(), "lead": self.name(p.lead), "progress": p.progress, "helpers": p.collaborators.len()}))
            .collect();
        let inventions: Vec<Value> = mine
            .iter()
            .filter(|p| p.status == ProjectStatus::Succeeded)
            .map(|p| {
                let prod = self.products.values().find(|x| x.project == p.id);
                json!({"name": p.discovery.clone().unwrap_or_default(), "field": p.field.label(), "year": p.finished_year,
                       "product": prod.map(|x| x.name.clone()), "sold_by": prod.and_then(|x| x.business).and_then(|b| self.businesses.get(&b)).map(|b| b.name.clone()).unwrap_or_else(|| "nobody yet".into())})
            })
            .collect();
        let failed = mine.iter().filter(|p| p.status == ProjectStatus::Failed).count();
        json!({"open": true, "engineers": staff, "building_now": active, "inventions": inventions, "failed_builds": failed,
               "candidates": self.engineer_candidates().iter().take(3).map(|(id, s)| json!({"name": self.name(*id), "skill": s})).collect::<Vec<_>>()})
    }
}
