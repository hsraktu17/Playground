//! Core data types for the world: agents, relationships, places, businesses, events.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;

pub type AgentId = u64;

/// The god's id. Not an agent; used as `actor` for divine events.
pub const GOD_ID: AgentId = 0;

/// Real seconds per sim year at time-scale 1. 70 real hours == 70 years.
pub const SECS_PER_YEAR: f64 = 3600.0;
pub const MAX_AGE_YEARS: f64 = 70.0;
pub const ADULT_AGE: f64 = 18.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gender {
    Male,
    Female,
}

impl fmt::Display for Gender {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Gender::Male => "male",
            Gender::Female => "female",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tier {
    Haiku,
    Sonnet,
    Opus,
    /// The strongest mind there is (Claude Fable). Only one, by invitation.
    Fable,
}

impl Tier {
    /// Alias passed to `claude --model`.
    pub fn model_alias(self) -> &'static str {
        match self {
            Tier::Haiku => "haiku",
            Tier::Sonnet => "sonnet",
            Tier::Opus => "opus",
            Tier::Fable => "claude-fable-5-1",
        }
    }
    /// Base "intelligence" used by the rule layer (research, business).
    pub fn smarts(self) -> f32 {
        match self {
            Tier::Haiku => 0.4,
            Tier::Sonnet => 0.65,
            Tier::Opus => 0.9,
            Tier::Fable => 1.0,
        }
    }
}

impl fmt::Display for Tier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.model_alias())
    }
}

/// How hard the agent "thinks" — maps to `claude --effort`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Capability {
    Low,
    Medium,
    High,
}

impl Capability {
    pub fn effort(self) -> &'static str {
        match self {
            Capability::Low => "low",
            Capability::Medium => "medium",
            Capability::High => "high",
        }
    }
    pub fn bonus(self) -> f32 {
        match self {
            Capability::Low => 0.0,
            Capability::Medium => 0.08,
            Capability::High => 0.15,
        }
    }
}

impl fmt::Display for Capability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.effort())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Alive,
    Asleep,
    Dead,
}

/// Big-Five style traits, each 0..1.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Traits {
    pub openness: f32,
    pub conscientiousness: f32,
    pub extraversion: f32,
    pub agreeableness: f32,
    pub neuroticism: f32,
}

impl Traits {
    pub fn describe(&self) -> String {
        let mut v = Vec::new();
        let pick = |x: f32, hi: &'static str, lo: &'static str| {
            if x > 0.66 {
                Some(hi)
            } else if x < 0.33 {
                Some(lo)
            } else {
                None
            }
        };
        v.extend(pick(self.openness, "curious", "traditional"));
        v.extend(pick(self.conscientiousness, "disciplined", "spontaneous"));
        v.extend(pick(self.extraversion, "outgoing", "introverted"));
        v.extend(pick(self.agreeableness, "kind", "blunt"));
        v.extend(pick(self.neuroticism, "anxious", "calm"));
        if v.is_empty() {
            "balanced".into()
        } else {
            v.join(", ")
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaceKind {
    Home,
    Supermarket,
    ResearchLab,
    Office,
    Workshop,
    Park,
    Cafe,
    Hospital,
    Chapel,
    Cemetery,
    Pub,
    Sports,
    Restaurant,
    Bank,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Place {
    pub id: u32,
    pub name: String,
    pub kind: PlaceKind,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Activity {
    Sleeping,
    Resting,
    Eating,
    Shopping,
    Working,
    Researching,
    Strolling,
    Socializing,
    Recovering,
    Studying,
    Playing,
}

impl fmt::Display for Activity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = serde_json::to_value(self).ok();
        f.write_str(s.as_ref().and_then(|v| v.as_str()).unwrap_or("?"))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Agent {
    pub id: AgentId,
    pub name: String,
    pub gender: Gender,
    pub tier: Tier,
    pub capability: Capability,
    pub traits: Traits,
    pub backstory: String,
    /// Age in sim years. Only advances while the server runs.
    pub age_years: f64,
    /// Fated maximum age (<= 70).
    pub lifespan_years: f64,
    pub status: Status,
    pub health: f32,
    pub mood: f32,
    pub money: f64,
    pub hunger: f32,
    pub energy: f32,
    pub social: f32,
    pub location: u32,
    pub home: u32,
    pub workplace: Option<u32>,
    pub activity: Activity,
    pub partner: Option<AgentId>,
    pub spouse: Option<AgentId>,
    pub business: Option<u64>,
    pub parents: Vec<AgentId>,
    pub children: Vec<AgentId>,
    /// Who made them: GOD_ID for divine creation, or a parent id.
    pub created_by: AgentId,
    pub generation: u32,
    pub heartbreaks: u32,
    pub cause_of_death: Option<String>,
    /// Short recent memories fed into prompts (persisted in events table too).
    pub memories: Vec<String>,
    /// Sim time (world years) of last LLM-driven interaction; used for cooldown.
    #[serde(default)]
    pub last_llm_at: f64,
    #[serde(default)]
    pub busy: bool,
    #[serde(default = "neg_inf")]
    pub last_business_closed: f64,
    /// Research project this being leads or helps with.
    #[serde(default)]
    pub project: Option<u64>,
    /// Things bought and kept: gifts, lab supplies.
    #[serde(default)]
    pub inventory: BTreeMap<String, u32>,
    #[serde(default)]
    pub fav_store: Option<u32>,
    /// Lifetime spending by category.
    #[serde(default)]
    pub spending: BTreeMap<String, f64>,
    /// Lifetime income by source (wages, dividends, ventures…).
    #[serde(default)]
    pub income: BTreeMap<String, f64>,
    #[serde(default)]
    pub trips: u32,
    /// Current feeling (see world::emotion::EMOTIONS).
    #[serde(default = "calm")]
    pub emotion: String,
    #[serde(default = "neg_inf")]
    pub emotion_year: f64,
    #[serde(default = "neg_inf")]
    pub last_cry: f64,
    /// Secret lover, if cheating.
    #[serde(default)]
    pub affair: Option<AgentId>,
    /// Good and bad deeds, -1..1. Bends luck.
    #[serde(default)]
    pub karma: f32,
    /// 0..=4 within the current job (see world::career).
    #[serde(default)]
    pub job_rank: u8,
    /// Performance banked toward the next promotion.
    #[serde(default)]
    pub merit: f32,
    /// Somewhere to be this evening (a party, an anniversary dinner, a fair).
    #[serde(default)]
    pub plan: Option<Plan>,
    #[serde(default)]
    pub pet: Option<String>,
    #[serde(default = "neg_inf")]
    pub last_pub: f64,
    #[serde(default)]
    pub promotions: u32,
    /// Talents 0..1 (cooking, music, sports, ...). Learned from each other.
    #[serde(default)]
    pub talents: BTreeMap<String, f32>,
    #[serde(default)]
    pub last_meal_out: i64,
    /// Psyche & body.
    #[serde(default)]
    pub grudges: BTreeMap<AgentId, (f32, String)>,
    /// Who they're jealous of, how much (0..1) and why (jealousy.rs).
    #[serde(default)]
    pub jealousy: BTreeMap<AgentId, (f32, String)>,
    #[serde(default)]
    pub crisis_until: f64,
    #[serde(default)]
    pub had_crisis: bool,
    #[serde(default)]
    pub pcod: Option<bool>,
    #[serde(default)]
    pub pregnant_since: Option<f64>,
    #[serde(default)]
    pub baby_father: Option<AgentId>,
    #[serde(default)]
    pub pregnancy_known: bool,
    #[serde(default)]
    pub cycle_day: u8,
    #[serde(default)]
    pub period_late: u8,
    #[serde(default)]
    pub late_cycles: u32,
    /// Serving a jail sentence until this year.
    #[serde(default)]
    pub jailed_until: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Plan {
    pub place: u32,
    pub until: f64,
    pub what: String,
    /// Hour the plan starts (evening plans 17, weekend day-outs ~10).
    #[serde(default = "evening")]
    pub from: f64,
}

fn evening() -> f64 {
    17.0
}

fn calm() -> String {
    "calm".into()
}

impl Agent {
    /// Money comes in from a named source: paid into their wallet and noted.
    pub fn earn(&mut self, source: &str, amount: f64) {
        self.money += amount;
        self.note_income(source, amount);
    }
    /// Note income that went somewhere other than the wallet (savings).
    pub fn note_income(&mut self, source: &str, amount: f64) {
        if amount > 0.0 {
            *self.income.entry(source.to_string()).or_default() += amount;
        }
    }
    pub fn is_adult(&self) -> bool {
        self.age_years >= ADULT_AGE
    }
    pub fn alive(&self) -> bool {
        self.status != Status::Dead
    }
    pub fn remember(&mut self, m: impl Into<String>) {
        self.memories.push(m.into());
        if self.memories.len() > 12 {
            self.memories.remove(0);
        }
    }
    pub fn persona(&self) -> String {
        format!(
            "{} ({}, {:.0} years old, {}). Personality: {}. Backstory: {}",
            self.name,
            self.gender,
            self.age_years,
            if self.spouse.is_some() {
                "married"
            } else if self.partner.is_some() {
                "in a relationship"
            } else {
                "single"
            },
            self.traits.describe(),
            self.backstory
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Bond {
    Stranger,
    Acquaintance,
    Friend,
    BestFriend,
    Dating,
    Engaged,
    Married,
    Ex,
    Family,
    Rival,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Relationship {
    pub a: AgentId,
    pub b: AgentId,
    /// -1..1 general liking.
    pub affinity: f32,
    /// 0..1 romantic attraction.
    pub romance: f32,
    pub trust: f32,
    pub bond: Bond,
    pub interactions: u32,
    /// World year the current bond began (used for engagement -> wedding).
    #[serde(default)]
    pub since_year: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Business {
    pub id: u64,
    pub name: String,
    pub pitch: String,
    pub founders: Vec<AgentId>,
    pub funds: f64,
    pub place: u32,
    pub founded_year: f64,
    pub closed: bool,
}

/// One captured impression. Everything that happens becomes one of these.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: u64,
    pub world_year: f64,
    pub real_ts: String,
    pub kind: String,
    pub actor: AgentId,
    pub target: Option<AgentId>,
    pub place: Option<u32>,
    pub text: String,
    pub data: serde_json::Value,
}

fn neg_inf() -> f64 {
    -1e9
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    Medicine,
    Food,
    Energy,
    Transport,
    Knowledge,
    Society,
    Faith,
}

impl Field {
    pub fn parse(s: &str) -> Field {
        match s.trim().to_lowercase().as_str() {
            s if s.contains("medic") || s.contains("health") || s.contains("bio") => Field::Medicine,
            s if s.contains("food") || s.contains("agri") || s.contains("farm") => Field::Food,
            s if s.contains("energy") || s.contains("power") || s.contains("battery") => Field::Energy,
            s if s.contains("transport") || s.contains("engine") || s.contains("travel") => Field::Transport,
            s if s.contains("faith") || s.contains("god") || s.contains("relig") || s.contains("spirit") => Field::Faith,
            s if s.contains("soci") || s.contains("psych") || s.contains("art") || s.contains("cultur") => Field::Society,
            _ => Field::Knowledge,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Field::Medicine => "medicine",
            Field::Food => "food",
            Field::Energy => "energy",
            Field::Transport => "transport",
            Field::Knowledge => "knowledge",
            Field::Society => "society",
            Field::Faith => "faith",
        }
    }
    /// What a breakthrough in this field does for the whole town.
    pub fn effect(self) -> &'static str {
        match self {
            Field::Medicine => "injuries heal faster and accidents are less deadly",
            Field::Food => "groceries are cheaper and people get hungry more slowly",
            Field::Energy => "everyone earns more for the same work",
            Field::Transport => "work tires people less and pays a little more",
            Field::Knowledge => "all research moves faster",
            Field::Society => "everyone's resting mood is a little higher",
            Field::Faith => "people feel calmer and more hopeful",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectStatus {
    Active,
    Succeeded,
    Failed,
    Abandoned,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Project {
    pub id: u64,
    pub lead: AgentId,
    pub title: String,
    pub question: String,
    pub approach: String,
    pub field: Field,
    pub progress: f32,
    /// The lab notebook: one entry per milestone.
    pub notes: Vec<String>,
    pub collaborators: Vec<AgentId>,
    pub started_year: f64,
    pub status: ProjectStatus,
    pub finished_year: Option<f64>,
    pub discovery: Option<String>,
    pub summary: Option<String>,
    /// Milestone notes written so far (0..=2).
    pub notes_done: u8,
    /// A brain call for this project is in flight or queued.
    #[serde(default)]
    pub awaiting: bool,
    /// Decided when progress hits 100%, before the write-up.
    #[serde(default)]
    pub outcome: Option<bool>,
    /// Which lab runs it: None = Eden Research Lab, Some(place) = another lab.
    #[serde(default)]
    pub lab: Option<u32>,
}
