//! Daydreams: now and then a well-off, open-minded resident asks their own
//! mind (one Claude call) for a business Eden has never seen — a balloon ride
//! company, an escape room, a floating sauna. Whatever they picture goes into
//! the ordinary idea pipeline (think it over, buy land, build, open), which is
//! all rule-based. One call per dream, at most one dream a month, and only
//! when the hourly cap and token budget have room to spare.

use super::ventures::{Custom, VentureKind};
use super::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// Sim days between dreams.
const DREAM_EVERY_DAYS: f64 = 30.0;
/// Eden needs this many people before anyone dreams of something new.
const DREAM_POP: usize = 60;
/// What a dreamer needs, in cash and savings, to be taken seriously.
const DREAM_WEALTH: f64 = 20_000.0;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Dreams {
    /// When the last dream was sent out (sim year).
    #[serde(default)]
    pub last: f64,
    /// The latest dreams, newest last: (year, dreamer, name, what, why).
    #[serde(default)]
    pub recent: Vec<(f64, String, String, String, String)>,
}

impl World {
    /// Called every tick: maybe send one resident off to daydream.
    pub(super) fn dream_tick(&mut self, jobs: &mut Vec<Job>) {
        if self.year - self.civic.dreams.last < DREAM_EVERY_DAYS / 365.0 || self.alive_count() < DREAM_POP {
            return;
        }
        // One call at most once a sim-month: it doesn't queue behind chit-chat for the
        // hourly cap or the concurrency limit, only the token budget can stop it.
        if !self.cfg.llm_enabled || self.paused || self.tokens_used >= self.cfg.token_budget {
            return;
        }
        let pool: Vec<(AgentId, f64)> = self
            .agents
            .values()
            .filter(|a| a.status == Status::Alive && !a.busy && a.is_adult() && a.age_years < 70.0 && a.activity != Activity::Sleeping)
            .filter(|a| !self.in_jail(a.id) && !self.is_official(a.id))
            .filter_map(|a| {
                let w = self.wealth_of(a.id);
                (w >= DREAM_WEALTH).then(|| (a.id, (0.2 + a.traits.openness as f64).powi(2) * w.ln() * rf(0.6, 1.4) as f64))
            })
            .collect();
        // Somebody among the likeliest few, and not whoever dreamed in the past year.
        let recent: Vec<String> = self.civic.dreams.recent.iter().filter(|d| self.year - d.0 < 1.0).map(|d| d.1.clone()).collect();
        let mut pool: Vec<(AgentId, f64)> = pool.into_iter().filter(|(id, _)| !recent.contains(&self.name(*id))).collect();
        pool.sort_by(|a, b| b.1.total_cmp(&a.1));
        if pool.is_empty() {
            return;
        }
        let who = pool[rand::random_range(0..pool.len().min(8))].0;
        self.civic.dreams.last = self.year;
        jobs.push(Job::Dream(self.make_dream_job(who)));
    }

    fn make_dream_job(&mut self, who: AgentId) -> WhisperJob {
        let pop = self.alive_count();
        // What Eden already has, so the dream is something new.
        let mut have: Vec<String> = vec![
            "lamp makers".into(), "bicycle makers".into(), "food staples".into(), "candle makers".into(), "apothecaries".into(), "printing presses".into(),
            "board-game makers".into(), "tech companies".into(), "blocks of flats".into(), "banks".into(), "a hotel".into(), "a gym".into(), "a cinema".into(),
            "a cafe".into(), "a pub".into(), "restaurants".into(), "a supermarket".into(), "a hospital".into(), "a school".into(), "a university".into(),
            "a stock exchange".into(), "an airport".into(), "a railway station".into(), "a river cruise".into(), "ski slopes".into(), "thermal baths".into(), "a museum".into(),
        ];
        for v in &self.civic.ventures.list {
            if let Some(c) = &v.custom {
                have.push(c.what.clone());
            }
        }
        for d in &self.civic.dreams.recent {
            have.push(d.3.clone());
        }
        have.sort();
        have.dedup();
        let wealth = self.wealth_of(who);
        let a = &self.agents[&who];
        let prompt = format!(
            "{}\n\nYou have about ${wealth:.0} in cash and savings. Lately you keep daydreaming about starting something in Eden that nobody here has ever thought of. \
             Eden is a town of {pop} people on a wide river (the Danube) with a lake, wooded hills and a mountain to the west, a railway, an airport and a stock exchange. \
             Eden already has: {}. \
             Picture one surprising, even a little crazy, business that could still really work and pay its way here — not one of those, and nothing that needs technology beyond a 1900s-style town (no rockets, robots or AI). \
             Say out loud what you're dreaming of, and add a key \"venture\" to your JSON: \
             {{\"what\": \"<what it is, a few words, e.g. hot-air balloon rides>\", \"name\": \"<what you'd call it>\", \"category\": \"<one of: hospitality, leisure, industry, shop, transport, finance, services>\", \
             \"size\": \"<small, medium or large>\", \"budget\": <dollars to build it, a number>, \"why\": \"<one sentence: why Eden would pay for it>\"}}.",
            self.context_for_self(who),
            have.join(", "),
        );
        let job = WhisperJob { agent: who, message: "dream".into(), system: self.system_for(who), prompt, tier: a.tier, cap: a.capability };
        self.agents.get_mut(&who).unwrap().busy = true;
        self.llm_in_flight += 1;
        self.llm_window.push_back(std::time::Instant::now());
        job
    }

    pub(super) fn apply_dream(&mut self, job: WhisperJob, reply: Option<Reply>) {
        let who = job.agent;
        if let Some(a) = self.agents.get_mut(&who) {
            a.busy = false;
        }
        if !self.agents.get(&who).map(|a| a.alive()).unwrap_or(false) {
            return;
        }
        let Some(r) = reply else { return };
        let Some(plan) = r.venture.as_ref().filter(|v| v.is_object()) else { return };
        let n = self.name(who);
        let family = n.split(' ').nth(1).unwrap_or("Eden").to_string();
        let Some(mut c) = Custom::from_plan(plan, &family) else { return };
        let why = plan["why"].as_str().unwrap_or("").trim().to_string();
        let text = format!("{} {} {}", c.what, c.name, why);
        if super::ventures::impossible_words(&text).is_some() || super::ventures::unfair_words(&text).is_some() {
            return;
        }
        c.what = c.what.trim_start_matches("a ").trim_start_matches("an ").to_string();
        // Something Eden already has, or someone already dreamed: let it go.
        let key = c.what.to_lowercase();
        let seen = self.civic.ventures.list.iter().filter_map(|v| v.custom.as_ref()).any(|o| o.what.to_lowercase() == key || o.name == c.name)
            || self.civic.ventures.ideas.iter().filter_map(|i| i.custom.as_ref()).any(|o| o.what.to_lowercase() == key)
            || self.civic.dreams.recent.iter().any(|d| d.3.to_lowercase() == key || d.2 == c.name);
        if seen {
            return;
        }
        c.budget = plan["budget"].as_f64().or_else(|| plan["budget"].as_str().and_then(super::ventures::parse_budget)).map(|b| b.clamp(20_000.0, 3_000_000.0));
        let loc = self.agents.get(&who).map(|a| a.location);
        let said = r.say.trim().to_string();
        self.log(
            "dream",
            who,
            None,
            loc,
            format!("💭 {n} has been daydreaming about something Eden has never seen: {} — {}.{}", c.name, c.what, if said.is_empty() { String::new() } else { format!(" \"{said}\"") }),
            serde_json::json!({"name": c.name, "what": c.what, "category": c.category, "size": c.size, "budget": c.budget, "why": why}),
        );
        if let Some(a) = self.agents.get_mut(&who) {
            a.remember(format!("I can't stop picturing it: {} — {}. {}", c.name, c.what, why));
        }
        let d = &mut self.civic.dreams.recent;
        d.push((self.year, n, c.name.clone(), c.what.clone(), why.clone()));
        if d.len() > 30 {
            d.remove(0);
        }
        let words = if why.is_empty() { "nothing like it exists in Eden yet".to_string() } else { why.trim_end_matches('.').to_string() };
        let feeling = (0.6 + 0.4 * r.feeling).clamp(0.5, 1.0);
        self.consider_idea_from(who, VentureKind::Custom, &words, feeling, Some(c), true);
    }

    /// Every recent daydream, newest first, with what became of it.
    pub fn dreams_json(&self) -> serde_json::Value {
        let vs = &self.civic.ventures;
        let list: Vec<serde_json::Value> = self.civic.dreams.recent.iter().rev().map(|(year, who, name, what, why)| {
            let key = what.to_lowercase();
            let venture = vs.list.iter().find(|v| v.name == *name || v.custom.as_ref().map(|c| c.what.to_lowercase() == key).unwrap_or(false));
            let idea = vs.ideas.iter().any(|i| i.custom.as_ref().map(|c| c.what.to_lowercase() == key || c.name == *name).unwrap_or(false));
            let declined = vs.decisions.iter().rev().find(|d| d.1 == *who && !d.3 && d.2.to_lowercase().contains(&key.chars().take(24).collect::<String>()));
            let (status, note) = match (venture, idea, declined) {
                (Some(v), _, _) => {
                    let st = if v.merged_into.is_some() { "merged".to_string() } else { serde_json::to_value(&v.stage).ok().and_then(|x| x.as_str().map(|s| s.to_lowercase())).unwrap_or_default() };
                    let note = if st == "building" { format!("{:.0}% built", (v.spent / v.cost).min(1.0) * 100.0) } else if st == "open" { format!("${:.0} in the last 30 days", v.income_30.iter().sum::<f64>()) } else { String::new() };
                    (st, note)
                }
                (None, true, _) => ("thinking it over".to_string(), String::new()),
                (None, false, Some(d)) => ("declined".to_string(), d.4.clone()),
                _ => ("dropped".to_string(), "never went ahead".to_string()),
            };
            json!({"year": year, "who": who, "name": name, "what": what, "why": why, "status": status, "note": note, "venture": venture.map(|v| v.id), "place": venture.and_then(|v| v.place)})
        }).collect();
        let next_in_days = ((self.civic.dreams.last + DREAM_EVERY_DAYS / 365.0 - self.year) * 365.0).max(0.0);
        json!({"list": list, "next_in_days": next_in_days, "every_days": DREAM_EVERY_DAYS})
    }
}
