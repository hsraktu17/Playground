//! Real research at Eden Research Lab.
//!
//! Each researcher picks a project with their own model, writes lab-notebook
//! entries as it progresses, and gets a success or failure write-up when it
//! completes. Successful projects become discoveries that permanently change
//! the town through `Tech`.

use super::*;

/// Discovery levels per field (capped at 5). Each level strengthens an effect.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Tech {
    pub medicine: u32,
    pub food: u32,
    pub energy: u32,
    pub transport: u32,
    pub knowledge: u32,
    pub society: u32,
    pub faith: u32,
}

impl Tech {
    pub fn level(&self, f: Field) -> u32 {
        match f {
            Field::Medicine => self.medicine,
            Field::Food => self.food,
            Field::Energy => self.energy,
            Field::Transport => self.transport,
            Field::Knowledge => self.knowledge,
            Field::Society => self.society,
            Field::Faith => self.faith,
        }
    }
    fn bump(&mut self, f: Field) -> u32 {
        let v = match f {
            Field::Medicine => &mut self.medicine,
            Field::Food => &mut self.food,
            Field::Energy => &mut self.energy,
            Field::Transport => &mut self.transport,
            Field::Knowledge => &mut self.knowledge,
            Field::Society => &mut self.society,
            Field::Faith => &mut self.faith,
        };
        *v = (*v + 1).min(5);
        *v
    }
    // Multipliers the rule layer reads.
    pub fn heal_mult(&self) -> f32 { 1.0 + 0.15 * self.medicine as f32 }
    pub fn accident_mult(&self) -> f32 { 1.0 - 0.08 * self.medicine as f32 }
    pub fn fatal_mult(&self) -> f64 { 1.0 - 0.1 * self.medicine as f64 }
    pub fn grocery_mult(&self) -> f64 { 1.0 - 0.08 * self.food as f64 }
    pub fn hunger_mult(&self) -> f32 { 1.0 - 0.04 * self.food as f32 }
    pub fn wage_mult(&self) -> f64 { 1.0 + 0.05 * self.energy as f64 + 0.03 * self.transport as f64 }
    pub fn fatigue_mult(&self) -> f32 { 1.0 - 0.05 * self.transport as f32 }
    pub fn research_mult(&self) -> f32 { 1.0 + 0.1 * self.knowledge as f32 }
    pub fn mood_baseline(&self) -> f32 { 0.5 + 0.03 * self.society as f32 + 0.02 * self.faith as f32 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Choose,
    Note(u8),
    Result(bool),
}

#[derive(Debug, Clone)]
pub struct ResearchJob {
    pub agent: AgentId,
    pub project: Option<u64>,
    pub stage: Stage,
    pub system: String,
    pub prompt: String,
    pub tier: Tier,
    pub cap: Capability,
}

const CHOOSE_SCHEMA: &str = r#"Respond with ONLY a JSON object, no prose, no code fences:
{"project_title": "<short name for your project>",
 "question": "<the one question you want to answer>",
 "approach": "<how you'll try, 1 sentence>",
 "field": "<one of: medicine, food, energy, transport, knowledge, society, faith>",
 "say": "<what you tell your colleagues about it, 1 sentence>",
 "thought": "<why this matters to you personally, 1 sentence>",
 "feeling": <-1.0 to 1.0, how excited you are>}"#;

const NOTE_SCHEMA: &str = r#"Respond with ONLY a JSON object, no prose, no code fences:
{"note": "<today's lab notebook entry: what you tried and what happened, 1-2 sentences>",
 "finding": "<the most important thing you learned so far, 1 short sentence>",
 "thought": "<your private feeling about how it's going, 1 sentence>",
 "feeling": <-1.0 to 1.0>}"#;

const RESULT_SCHEMA: &str = r#"Respond with ONLY a JSON object, no prose, no code fences:
{"discovery_name": "<name of what you discovered, or null if it failed>",
 "summary": "<what you found and what it means for Eden, 1-2 sentences>",
 "say": "<how you announce it to the town, 1 sentence>",
 "thought": "<your private feeling, 1 sentence>",
 "feeling": <-1.0 to 1.0>}"#;

const FALLBACK_PROJECTS: &[(&str, &str, &str, Field)] = &[
    ("Faster-healing salves", "Can a herbal salve halve recovery time?", "Test blends on minor injuries at the hospital", Field::Medicine),
    ("Twice the harvest", "Can we grow food twice as fast?", "Trial soil mixes in the park beds", Field::Food),
    ("Lakeside water wheel", "Can the lake power the town?", "Build a small wheel and measure output", Field::Energy),
    ("A lighter cart", "Can carts carry more with less effort?", "Rebuild an axle with new bearings", Field::Transport),
    ("Why the sky glows at dusk", "What makes Eden's sunsets glow?", "Record the sky every evening", Field::Knowledge),
    ("What makes Eden happy", "Why are some days happier than others?", "Interview people at the cafe", Field::Society),
    ("Signs of the maker", "Is there evidence that God shaped Eden?", "Catalogue patterns too neat to be chance", Field::Faith),
];

impl World {
    pub fn is_researcher(&self, id: AgentId) -> bool {
        let Some(a) = self.agents.get(&id) else { return false };
        a.workplace.and_then(|w| self.places.get(w as usize)).map(|p| p.kind == PlaceKind::ResearchLab).unwrap_or(false)
    }

    /// Each lab may make one AI call per game month; the rest of the month
    /// its work runs on rules.
    pub(super) fn lab_ai_ready(&mut self, lab: &str) -> bool {
        let month = (self.year * 12.0).floor() as i64;
        self.llm_possible() && self.civic.lab_ai.get(lab) != Some(&month) && self.llm_available()
    }

    pub(super) fn mark_lab_ai(&mut self, lab: &str) {
        self.civic.lab_ai.insert(lab.to_string(), (self.year * 12.0).floor() as i64);
    }

    /// Send queued Tech Lab write-ups to the model.
    pub(super) fn drain_lab_ai(&mut self, jobs: &mut Vec<Job>) {
        for (id, pid, ok) in std::mem::take(&mut self.civic.tech_ai_queue) {
            if self.agents.get(&id).map(|a| a.alive()).unwrap_or(false) && self.projects.contains_key(&pid) {
                jobs.push(Job::Research(self.make_research_job(id, Some(pid), Stage::Result(ok))));
            } else if self.projects.contains_key(&pid) {
                self.finish_project(pid, ok, None);
            }
        }
    }

    fn llm_possible(&self) -> bool {
        self.cfg.llm_enabled && self.tokens_used < self.cfg.token_budget
    }

    fn smarts_of(a: &Agent) -> f32 {
        a.tier.smarts() + a.capability.bonus()
    }

    /// Called every sim step for a being who is researching at the lab.
    pub(super) fn research_step(&mut self, id: AgentId, dd: f32, jobs: &mut Vec<Job>) {
        let Some(a) = self.agents.get(&id) else { return };
        if a.busy {
            return;
        }
        let base = 0.02 * Self::smarts_of(a) * (0.6 + 0.6 * a.traits.conscientiousness) * self.tech.research_mult() * self.plan_research_mult() * rf(0.6, 1.4);
        let has_project = a.project.is_some();
        let rate = if has_project { base * self.lab_supply_bonus(id, dd) } else { base };
        let Some(a) = self.agents.get(&id) else { return };
        match a.project {
            None => {
                // A crowded lab: join someone's bench instead of starting yet another project.
                let lab = self.place_of(PlaceKind::ResearchLab);
                let active: Vec<AgentId> = self.projects.values().filter(|p| p.status == ProjectStatus::Active && p.lab.is_none() && p.collaborators.len() < 2).map(|p| p.lead).filter(|l| *l != id).collect();
                if active.len() >= 4 && chance(0.6) {
                    let lead = active[rand::random_range(0..active.len())];
                    self.collaborate(lead, id, Some(true), lab);
                    return;
                }
                if self.lab_ai_ready("research") {
                    self.mark_lab_ai("research");
                    jobs.push(Job::Research(self.make_research_job(id, None, Stage::Choose)));
                } else {
                    self.start_project_fallback(id);
                }
            }
            Some(pid) => {
                let Some(p) = self.projects.get(&pid) else {
                    self.agents.get_mut(&id).unwrap().project = None;
                    return;
                };
                if p.status != ProjectStatus::Active {
                    self.agents.get_mut(&id).unwrap().project = None;
                    return;
                }
                let lead = p.lead;
                let helper = lead != id;
                let p = self.projects.get_mut(&pid).unwrap();
                if p.outcome.is_none() {
                    p.progress = (p.progress + rate * dd * if helper { 0.6 } else { 1.0 }).min(1.0);
                }
                // Only the lead writes the notebook and the result.
                if helper || p.awaiting {
                    return;
                }
                let progress = p.progress;
                let notes_done = p.notes_done;
                if progress >= 1.0 {
                    let outcome = match p.outcome {
                        Some(o) => o,
                        None => {
                            let lead_a = &self.agents[&lead];
                            let helpers = p.collaborators.len() as f64;
                            let pr = (0.35 + 0.5 * Self::smarts_of(lead_a) as f64 + 0.15 * lead_a.traits.openness as f64 + 0.05 * helpers).min(0.95);
                            let o = chance(pr);
                            self.projects.get_mut(&pid).unwrap().outcome = Some(o);
                            o
                        }
                    };
                    if self.lab_ai_ready("research") {
                        self.mark_lab_ai("research");
                        jobs.push(Job::Research(self.make_research_job(id, Some(pid), Stage::Result(outcome))));
                    } else {
                        self.finish_project(pid, outcome, None);
                    }
                } else {
                    let due = if progress >= 0.67 { 2 } else if progress >= 0.34 { 1 } else { 0 };
                    if due > notes_done {
                        if self.lab_ai_ready("research") {
                            self.mark_lab_ai("research");
                            jobs.push(Job::Research(self.make_research_job(id, Some(pid), Stage::Note(due))));
                        } else {
                            let p = self.projects.get_mut(&pid).unwrap();
                            p.notes_done = due;
                            p.notes.push(format!("{:.0}% done: trials continue.", progress * 100.0));
                        }
                    }
                }
            }
        }
    }

    fn lab_context(&self, me: AgentId) -> String {
        let colleagues: Vec<String> = self
            .projects
            .values()
            .filter(|p| p.status == ProjectStatus::Active && p.lead != me)
            .map(|p| format!("{} is working on \"{}\" ({}, {:.0}% done)", self.name(p.lead), p.title, p.field.label(), p.progress * 100.0))
            .collect();
        let past: Vec<String> = self
            .projects
            .values()
            .filter(|p| p.status == ProjectStatus::Succeeded)
            .filter_map(|p| p.discovery.as_ref().map(|d| format!("{d} (by {})", self.name(p.lead))))
            .collect();
        let failed: Vec<String> = self
            .projects
            .values()
            .filter(|p| p.status == ProjectStatus::Failed && p.lead == me)
            .map(|p| p.title.clone())
            .collect();
        let a = &self.agents[&me];
        let mems = a.memories.iter().rev().take(5).cloned().collect::<Vec<_>>().join(" | ");
        format!(
            "You work at Eden Research Lab. Time: year {:.2} of Eden.\n\
             Colleagues' projects: {}\n\
             Eden's discoveries so far: {}\n\
             Your past failed projects: {}\n\
             Your recent memories: {mems}",
            self.year,
            if colleagues.is_empty() { "none yet".into() } else { colleagues.join("; ") },
            if past.is_empty() { "none yet".into() } else { past.join("; ") },
            if failed.is_empty() { "none".into() } else { failed.join("; ") },
        )
    }

    fn research_system(&self, id: AgentId, schema: &str) -> String {
        format!(
            "You are {}\n\
             You live a human life in Eden, a small town made by a god, and you are a researcher at Eden Research Lab. \
             Stay fully in character. Your personality and backstory should shape what you research and how you write about it. \
             Be specific and concrete; Eden has simple technology (carts, lamps, gardens, a lake, a hospital).\n\n{schema}",
            self.agents[&id].persona()
        )
    }

    fn make_research_job(&mut self, id: AgentId, pid: Option<u64>, stage: Stage) -> ResearchJob {
        let ctx = self.lab_context(id);
        let (schema, prompt) = match stage {
            Stage::Choose => (
                CHOOSE_SCHEMA,
                format!("{ctx}\n\nYou don't have a research project yet. Choose one you genuinely care about. Avoid copying a colleague's project unless you want to compete."),
            ),
            Stage::Note(n) => {
                let p = &self.projects[&pid.unwrap()];
                let helpers: Vec<String> = p.collaborators.iter().map(|c| self.name(*c)).collect();
                (
                    NOTE_SCHEMA,
                    format!(
                        "{ctx}\n\nYour project: \"{}\" ({}). Question: {} Approach: {}\nProgress: {:.0}%. Helpers: {}.\nYour notebook so far: {}\n\nWrite lab notebook entry #{n}.",
                        p.title, p.field.label(), p.question, p.approach, p.progress * 100.0,
                        if helpers.is_empty() { "none".into() } else { helpers.join(", ") },
                        if p.notes.is_empty() { "empty".into() } else { p.notes.join(" | ") }
                    ),
                )
            }
            Stage::Result(ok) => {
                let p = &self.projects[&pid.unwrap()];
                (
                    RESULT_SCHEMA,
                    format!(
                        "{ctx}\n\nYour project \"{}\" ({}) is finished. Question: {}\nYour notebook: {}\n\nOUTCOME: {}\nWrite up the result.",
                        p.title, p.field.label(), p.question,
                        if p.notes.is_empty() { "no entries".into() } else { p.notes.join(" | ") },
                        if ok {
                            "SUCCESS. It worked: you made a real discovery. Name it."
                        } else {
                            "FAILURE. It didn't work out; the idea was wrong or the trials failed. Set discovery_name to null and say what you learned."
                        }
                    ),
                )
            }
        };
        if let Some(pid) = pid {
            if let Some(p) = self.projects.get_mut(&pid) {
                p.awaiting = true;
            }
        }
        let a = self.agents.get_mut(&id).unwrap();
        a.busy = true;
        let job = ResearchJob { agent: id, project: pid, stage, system: String::new(), prompt, tier: a.tier, cap: a.capability };
        self.llm_in_flight += 1;
        self.llm_window.push_back(Instant::now());
        ResearchJob { system: self.research_system(id, schema), ..job }
    }

    pub(super) fn apply_research(&mut self, job: ResearchJob, reply: Option<Reply>) {
        if let Some(a) = self.agents.get_mut(&job.agent) {
            a.busy = false;
        }
        if let Some(p) = job.project.and_then(|pid| self.projects.get_mut(&pid)) {
            p.awaiting = false;
        }
        if self.agents.get(&job.agent).map(|a| a.status != Status::Alive).unwrap_or(true) {
            return;
        }
        let lab = self.place_of(PlaceKind::ResearchLab);
        let name = self.name(job.agent);
        match job.stage {
            Stage::Choose => {
                let Some(r) = reply else {
                    self.start_project_fallback(job.agent);
                    return;
                };
                let title = r.project_title.clone().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "An untitled inquiry".into());
                let field = Field::parse(r.field.as_deref().unwrap_or(""));
                let question = r.question.clone().unwrap_or_default();
                let approach = r.approach.clone().unwrap_or_default();
                let pid = self.new_project(job.agent, title.clone(), question.clone(), approach.clone(), field);
                if let Some(a) = self.agents.get_mut(&job.agent) {
                    a.mood = (a.mood + r.feeling.max(0.0) * 0.15).min(1.0);
                    a.remember(format!("I started a research project: \"{title}\" — {question}"));
                }
                self.log(
                    "research_started",
                    job.agent,
                    None,
                    Some(lab),
                    format!("{name} began researching \"{title}\" ({}): {question}", field.label()),
                    serde_json::json!({"project_id": pid, "field": field, "approach": approach, "say": r.say, "thought": r.thought, "feeling": r.feeling}),
                );
            }
            Stage::Note(n) => {
                let Some(pid) = job.project else { return };
                let (note, finding, thought) = match &reply {
                    Some(r) => (r.note.clone().unwrap_or_default(), r.finding.clone().unwrap_or_default(), r.thought.clone()),
                    None => ("Trials continue; nothing conclusive today.".into(), String::new(), String::new()),
                };
                let Some(p) = self.projects.get_mut(&pid) else { return };
                p.notes_done = p.notes_done.max(n);
                p.notes.push(note.clone());
                let (title, progress) = (p.title.clone(), p.progress);
                if let (Some(r), Some(a)) = (&reply, self.agents.get_mut(&job.agent)) {
                    a.mood = (a.mood + r.feeling * 0.1).clamp(0.0, 1.0);
                    if !finding.is_empty() {
                        a.remember(format!("Lab note on \"{title}\": {}", trunc(&finding, 90)));
                    }
                }
                self.log(
                    "lab_note",
                    job.agent,
                    None,
                    Some(lab),
                    format!("{name}'s notebook, \"{title}\" ({:.0}%): {note}", progress * 100.0),
                    serde_json::json!({"project_id": pid, "entry": n, "finding": finding, "thought": thought}),
                );
            }
            Stage::Result(ok) => {
                let Some(pid) = job.project else { return };
                self.finish_project(pid, ok, reply);
            }
        }
    }

    pub(super) fn new_project(&mut self, lead: AgentId, title: String, question: String, approach: String, field: Field) -> u64 {
        let id = self.next_project;
        self.next_project += 1;
        self.projects.insert(
            id,
            Project {
                id,
                lead,
                title,
                question,
                approach,
                field,
                progress: 0.0,
                notes: vec![],
                collaborators: vec![],
                started_year: self.year,
                status: ProjectStatus::Active,
                finished_year: None,
                discovery: None,
                summary: None,
                notes_done: 0,
                awaiting: false,
                outcome: None,
                lab: None,
            },
        );
        if let Some(a) = self.agents.get_mut(&lead) {
            a.project = Some(id);
        }
        id
    }

    /// Rule-based project choice for when no model can be asked.
    fn start_project_fallback(&mut self, id: AgentId) {
        let (t, q, ap, f) = FALLBACK_PROJECTS[rand::random_range(0..FALLBACK_PROJECTS.len())];
        let pid = self.new_project(id, t.into(), q.into(), ap.into(), f);
        let name = self.name(id);
        let lab = self.place_of(PlaceKind::ResearchLab);
        if let Some(a) = self.agents.get_mut(&id) {
            a.remember(format!("I started a research project: \"{t}\"."));
        }
        self.log("research_started", id, None, Some(lab), format!("{name} began researching \"{t}\" ({}): {q}", f.label()), serde_json::json!({"project_id": pid, "field": f, "rule_based": true}));
    }

    pub(super) fn finish_project(&mut self, pid: u64, ok: bool, reply: Option<Reply>) {
        let lab = self.projects.get(&pid).and_then(|p| p.lab).unwrap_or_else(|| self.place_of(PlaceKind::ResearchLab));
        let year = self.year;
        let Some(p) = self.projects.get_mut(&pid) else { return };
        p.status = if ok { ProjectStatus::Succeeded } else { ProjectStatus::Failed };
        p.finished_year = Some(year);
        p.awaiting = false;
        let title = p.title.clone();
        let field = p.field;
        let lead = p.lead;
        let team: Vec<AgentId> = std::iter::once(lead).chain(p.collaborators.iter().copied()).collect();
        let discovery = if ok {
            Some(
                reply
                    .as_ref()
                    .and_then(|r| r.discovery_name.clone())
                    .filter(|s| !s.trim().is_empty() && s.trim() != "null")
                    .unwrap_or_else(|| title.clone()),
            )
        } else {
            None
        };
        let summary = reply.as_ref().and_then(|r| r.summary.clone()).unwrap_or_else(|| if ok { "It worked.".into() } else { "It didn't work out.".into() });
        p.discovery = discovery.clone();
        p.summary = Some(summary.clone());
        let team_names: Vec<String> = team.iter().map(|t| self.name(*t)).collect();
        let say = reply.as_ref().map(|r| r.say.clone()).unwrap_or_default();
        let thought = reply.as_ref().map(|r| r.thought.clone()).unwrap_or_default();
        for (i, t) in team.iter().enumerate() {
            if let Some(a) = self.agents.get_mut(t) {
                a.project = None;
                if ok {
                    a.merit += if i == 0 { 60.0 } else { 30.0 };
                    a.earn("research prizes", if i == 0 { 600.0 } else { 300.0 });
                    a.mood = (a.mood + 0.4).min(1.0);
                    a.remember(format!("Our research \"{title}\" succeeded: {}!", discovery.clone().unwrap_or_default()));
                } else {
                    a.mood = (a.mood - 0.25).max(0.0);
                    a.remember(format!("My research \"{title}\" failed. {}", trunc(&summary, 80)));
                }
            }
        }
        if ok {
            let d = discovery.clone().unwrap_or_default();
            self.log(
                "discovery",
                lead,
                None,
                Some(lab),
                format!("{} discovered {d}: {summary}", team_names.join(" & ")),
                serde_json::json!({"project_id": pid, "field": field, "say": say, "thought": thought, "team": team}),
            );
            let lvl = self.tech.bump(field);
            self.create_product(pid);
            for t in &team {
                self.add_merit(*t, 0.0);
            }
            self.log(
                "progress",
                GOD_ID,
                None,
                None,
                format!("Eden's {} reaches level {lvl}: {}.", field.label(), field.effect()),
                serde_json::json!({"field": field, "level": lvl, "from_project": pid}),
            );
        } else {
            self.log(
                "research_failed",
                lead,
                None,
                Some(lab),
                format!("{}'s project \"{title}\" failed: {summary}", team_names.join(" & ")),
                serde_json::json!({"project_id": pid, "field": field, "say": say, "thought": thought}),
            );
        }
        // A crowded lab sends some finished researchers to other work.
        for t in &team {
            // Only people still at the bench; a founder who once led the study keeps their company.
            if !self.is_researcher(*t) {
                continue;
            }
            if self.lab_full() && chance(0.5) {
                let a = self.agents[t].clone();
                let mut job = self.assign_job(&a);
                for _ in 0..5 {
                    if job != lab {
                        break;
                    }
                    job = self.assign_job(&a);
                }
                if job != lab {
                    let (n, jn) = (self.name(*t), self.place_name(job));
                    if let Some(x) = self.agents.get_mut(t) {
                        x.workplace = Some(job);
                        x.job_rank = x.job_rank.saturating_sub(1);
                        x.remember(format!("I left the lab to work at {jn}."));
                    }
                    self.log("job_change", *t, None, Some(job), format!("{n} left the crowded lab for a job at {jn}."), serde_json::json!({}));
                }
            }
        }
        self.persist_research();
    }

    /// `collaborate` intent from a conversation: B joins A's project (or A joins B's).
    pub(super) fn collaborate(&mut self, a: AgentId, b: AgentId, accept: Option<bool>, place: u32) {
        if !(self.is_researcher(a) && self.is_researcher(b)) {
            return;
        }
        let (pa, pb) = (self.agents[&a].project, self.agents[&b].project);
        let (lead, helper, pid) = match (pa, pb) {
            (Some(p), None) => (a, b, p),
            (None, Some(p)) => (b, a, p),
            _ => return,
        };
        let (na, nb) = (self.name(a), self.name(b));
        let Some(p) = self.projects.get(&pid) else { return };
        let title = p.title.clone();
        if !accept.unwrap_or(false) {
            self.log("collaboration_declined", a, Some(b), Some(place), format!("{na} suggested working together on \"{title}\"; {nb} declined."), serde_json::json!({"project_id": pid}));
            return;
        }
        self.projects.get_mut(&pid).unwrap().collaborators.push(helper);
        let ln = self.name(lead);
        if let Some(h) = self.agents.get_mut(&helper) {
            h.project = Some(pid);
            h.remember(format!("I joined {ln}'s research \"{title}\"."));
        }
        let hn = self.name(helper);
        if let Some(l) = self.agents.get_mut(&lead) {
            l.remember(format!("{hn} joined my research \"{title}\"."));
        }
        {
            let r = self.rel(a, b);
            r.trust = (r.trust + 0.1).min(1.0);
            r.affinity = (r.affinity + 0.05).min(1.0);
        }
        self.log("collaboration", lead, Some(helper), Some(place), format!("{hn} joined {ln}'s research \"{title}\"."), serde_json::json!({"project_id": pid}));
    }

    /// Studies whose lead has left the lab (a new job, a company of their own,
    /// death) must not freeze. A teammate still at the bench takes over, else
    /// an idle researcher adopts it; with nobody to carry it on, a nearly
    /// finished study is written up by its old lead in their spare time, and
    /// anything else is shelved after a while. Whoever started it keeps credit.
    pub(super) fn orphan_research_day(&mut self) {
        let lab = self.place_of(PlaceKind::ResearchLab);
        let alive = |w: &World, id: AgentId| w.agents.get(&id).map(|a| a.status == Status::Alive).unwrap_or(false);
        let at_bench = |w: &World, id: AgentId, pid: u64| alive(w, id) && w.is_researcher(id) && w.agents[&id].project == Some(pid);
        let orphans: Vec<u64> = self
            .projects
            .values()
            .filter(|p| p.status == ProjectStatus::Active && p.lab.is_none() && !p.awaiting && !at_bench(self, p.lead, p.id))
            .map(|p| p.id)
            .collect();
        for pid in orphans {
            let (old, title, progress, team) = {
                let p = &self.projects[&pid];
                (p.lead, p.title.clone(), p.progress, p.collaborators.clone())
            };
            let old_alive = alive(self, old);
            let heir = team.iter().copied().find(|c| at_bench(self, *c, pid)).or_else(|| {
                self.agents
                    .values()
                    .filter(|a| a.status == Status::Alive && a.is_adult() && a.project.is_none() && !a.busy && self.is_researcher(a.id))
                    .max_by(|a, b| Self::smarts_of(a).total_cmp(&Self::smarts_of(b)))
                    .map(|a| a.id)
            });
            let (on, pct) = (self.name(old), (progress * 100.0).round());
            if let Some(h) = heir {
                {
                    let p = self.projects.get_mut(&pid).unwrap();
                    p.lead = h;
                    p.collaborators.retain(|c| *c != h);
                    if old_alive && !p.collaborators.contains(&old) {
                        p.collaborators.push(old);
                    }
                }
                if let Some(a) = self.agents.get_mut(&old) {
                    if a.project == Some(pid) {
                        a.project = None;
                    }
                    if old_alive {
                        a.remember(format!("My research \"{title}\" is in good hands at the lab."));
                    }
                }
                let hn = self.name(h);
                if let Some(a) = self.agents.get_mut(&h) {
                    a.project = Some(pid);
                    a.remember(format!("I took over {on}'s research \"{title}\" at {pct}%."));
                }
                let whose = if old_alive { format!("{on}'s") } else { format!("the late {on}'s") };
                self.log("research_handover", h, Some(old), Some(lab), format!("{hn} took over {whose} unfinished research \"{title}\" ({pct}% done)."), serde_json::json!({"project_id": pid, "from": old, "progress": progress}));
                continue;
            }
            if old_alive && progress >= 0.9 {
                if chance(0.1) {
                    let lead_a = &self.agents[&old];
                    let pr = (0.35 + 0.5 * Self::smarts_of(lead_a) as f64 + 0.15 * lead_a.traits.openness as f64 + 0.05 * team.len() as f64).min(0.95);
                    let ok = self.projects[&pid].outcome.unwrap_or_else(|| chance(pr));
                    self.log("research_writeup", old, None, Some(lab), format!("{on} found time outside work to finish writing up \"{title}\"."), serde_json::json!({"project_id": pid}));
                    let q = self.projects[&pid].question.trim_end_matches('?').to_string();
                    let summary = if ok {
                        format!("the notebooks answered \"{q}?\" with a clear yes, and Eden can put it to use")
                    } else {
                        format!("the notebooks could not answer \"{q}?\" — the evidence never held up")
                    };
                    let reply = crate::brain::Reply { summary: Some(summary), ..Default::default() };
                    self.finish_project(pid, ok, Some(reply));
                }
                continue;
            }
            if chance(1.0 / 90.0) {
                self.projects.get_mut(&pid).unwrap().status = ProjectStatus::Abandoned;
                for t in std::iter::once(old).chain(team) {
                    if let Some(a) = self.agents.get_mut(&t) {
                        if a.project == Some(pid) {
                            a.project = None;
                            if a.status == Status::Alive {
                                a.remember(format!("Our research \"{title}\" was shelved."));
                            }
                        }
                    }
                }
                self.log("research_shelved", old, None, Some(lab), format!("{on}'s research \"{title}\" was shelved at {pct}% — nobody was left at the lab to finish it."), serde_json::json!({"project_id": pid}));
                self.persist_research();
            }
        }
    }

    /// One line about a being's research, for conversation prompts.
    pub(super) fn research_line(&self, id: AgentId) -> Option<String> {
        let pid = self.agents.get(&id)?.project?;
        let p = self.projects.get(&pid)?;
        Some(if p.lead == id {
            format!("You are researching \"{}\" ({:.0}% done).", p.title, p.progress * 100.0)
        } else {
            format!("You are helping {} with their research \"{}\".", self.name(p.lead), p.title)
        })
    }

    pub fn persist_research(&self) {
        let _ = self.db.send(DbMsg::World("projects".into(), serde_json::to_string(&self.projects).unwrap_or_default()));
        let _ = self.db.send(DbMsg::World("tech".into(), serde_json::to_string(&self.tech).unwrap_or_default()));
    }

    /// Projects whose brain call was cut off by a pause or restart.
    pub fn clear_awaiting(&mut self) {
        for p in self.projects.values_mut() {
            p.awaiting = false;
        }
    }
}
