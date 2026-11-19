//! The "mind" of an agent. The real brain shells out to the local `claude` CLI
//! (uses your Claude Code login, no API key), with every tool disabled so an
//! agent can only talk, never touch your machine. The mock brain is for
//! testing whole lifetimes without spending tokens.

use crate::db::LlmCallRecord;
use crate::model::*;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct BrainRequest {
    pub agent_id: AgentId,
    pub tier: Tier,
    pub capability: Capability,
    pub purpose: String,
    pub system: String,
    pub prompt: String,
}

/// Universal reply schema every prompt asks for. All fields optional so a
/// sloppy haiku answer still parses.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Reply {
    #[serde(default)]
    pub say: String,
    #[serde(default)]
    pub thought: String,
    #[serde(default)]
    pub feeling: f32,
    #[serde(default)]
    pub intent: String,
    #[serde(default)]
    pub accept: Option<bool>,
    #[serde(default)]
    pub business_name: Option<String>,
    #[serde(default)]
    pub business_idea: Option<String>,
    // Research fields (only asked for in lab prompts).
    #[serde(default)]
    pub project_title: Option<String>,
    #[serde(default)]
    pub question: Option<String>,
    #[serde(default)]
    pub approach: Option<String>,
    #[serde(default)]
    pub field: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub finding: Option<String>,
    #[serde(default)]
    pub discovery_name: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub emotion: Option<String>,
    /// Only asked for after a whisper: the project they'd build, if any.
    #[serde(default)]
    pub venture: Option<serde_json::Value>,
}

pub const REPLY_SCHEMA: &str = r#"Respond with ONLY a JSON object, no prose, no code fences:
{"say": "<what you say out loud, 1-2 short sentences>",
 "thought": "<your private inner thought, 1 sentence>",
 "feeling": <number -1.0 (hate it) to 1.0 (love it) about this moment/person>,
 "emotion": "<how you feel right now, one of: happy, joyful, excited, playful, teasing, flirty, loving, proud, grateful, hopeful, calm, nostalgic, bored, lonely, anxious, jealous, guilty, ashamed, frustrated, angry, sad, crying, heartbroken, tired, irritable, moody, restless, vengeful, empathetic, sympathetic>",
 "intent": "<one of: none, befriend, flirt, tease, joke, confess_love, propose, break_up, pitch_business, collaborate, argue, comfort, help>",
 "accept": <true/false/null - only if you were asked a question like a proposal or business offer>,
 "business_name": <string or null - only if intent is pitch_business>,
 "business_idea": <string or null - one line, only if intent is pitch_business>}"#;

#[derive(Clone)]
pub enum Brain {
    Claude { cwd: PathBuf, timeout: Duration, max_usd_per_call: f64 },
    Mock,
}

pub struct BrainOutcome {
    pub reply: Option<Reply>,
    pub record: LlmCallRecord,
}

impl Brain {
    pub async fn think(&self, req: BrainRequest) -> BrainOutcome {
        let started = Instant::now();
        let mut rec = LlmCallRecord {
            agent_id: req.agent_id,
            model: req.tier.model_alias().into(),
            effort: req.capability.effort().into(),
            purpose: req.purpose.clone(),
            system_prompt: req.system.clone(),
            prompt: req.prompt.clone(),
            response: None,
            input_tokens: 0,
            output_tokens: 0,
            cost_usd: 0.0,
            latency_ms: 0,
            ok: false,
            error: None,
        };
        let result = match self {
            Brain::Mock => Ok(mock_reply(&req)),
            Brain::Claude { cwd, timeout, max_usd_per_call } => {
                call_claude(&req, cwd, *timeout, *max_usd_per_call, &mut rec).await
            }
        };
        rec.latency_ms = started.elapsed().as_millis() as i64;
        match result {
            Ok(text) => {
                rec.response = Some(text.clone());
                let reply = parse_reply(&text);
                rec.ok = reply.is_some();
                if reply.is_none() {
                    rec.error = Some("could not parse JSON reply".into());
                }
                BrainOutcome { reply, record: rec }
            }
            Err(e) => {
                rec.error = Some(e.to_string());
                BrainOutcome { reply: None, record: rec }
            }
        }
    }
}

/// Set once Fable has been refused (CLI too old, or the account has no usage
/// credits for it): Fable minds then think with Opus until Eden restarts.
static FABLE_REFUSED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

async fn call_claude(
    req: &BrainRequest,
    cwd: &PathBuf,
    timeout: Duration,
    max_usd: f64,
    rec: &mut LlmCallRecord,
) -> anyhow::Result<String> {
    use std::sync::atomic::Ordering;
    if req.tier != Tier::Fable {
        return call_claude_model(req, req.tier.model_alias(), cwd, timeout, max_usd, rec).await;
    }
    if !FABLE_REFUSED.load(Ordering::Relaxed) {
        match call_claude_model(req, req.tier.model_alias(), cwd, timeout, max_usd, rec).await {
            Err(e) if e.to_string().contains("does not support this model") || e.to_string().contains("requires usage credits") => {
                eprintln!("[brain] Fable isn't available here ({}); Fable minds use Opus until Eden restarts", if e.to_string().contains("credits") { "needs usage credits" } else { "update the claude CLI" });
                FABLE_REFUSED.store(true, Ordering::Relaxed);
            }
            r => return r,
        }
    }
    call_claude_model(req, Tier::Opus.model_alias(), cwd, timeout, max_usd, rec).await
}

async fn call_claude_model(
    req: &BrainRequest,
    model: &str,
    cwd: &PathBuf,
    timeout: Duration,
    max_usd: f64,
    rec: &mut LlmCallRecord,
) -> anyhow::Result<String> {
    use tokio::io::AsyncWriteExt;
    let mut cmd = tokio::process::Command::new("claude");
    cmd.arg("-p")
        .args(["--model", model])
        .args(["--effort", req.capability.effort()])
        .args(["--output-format", "json"])
        .arg("--no-session-persistence")
        .args(["--tools", ""])
        .arg("--strict-mcp-config")
        .args(["--setting-sources", ""])
        .args(["--max-budget-usd", &format!("{max_usd}")])
        .args(["--system-prompt", &req.system])
        .current_dir(cwd)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    // Haiku otherwise "thinks" for ~4,000 hidden tokens before a two-line
    // reply (12x the cost of the reply itself). Sonnet/Opus barely think here.
    if req.tier == Tier::Haiku {
        cmd.env("MAX_THINKING_TOKENS", "0");
    }
    let mut child = cmd.spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(req.prompt.as_bytes()).await?;
        drop(stdin);
    }
    let out = tokio::time::timeout(timeout, child.wait_with_output())
        .await
        .map_err(|_| anyhow::anyhow!("claude timed out after {:?}", timeout))??;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let v: serde_json::Value = serde_json::from_str(stdout.trim()).map_err(|e| {
        anyhow::anyhow!(
            "bad CLI output ({e}): {} {}",
            stdout.chars().take(300).collect::<String>(),
            String::from_utf8_lossy(&out.stderr).chars().take(300).collect::<String>()
        )
    })?;
    rec.input_tokens = v["usage"]["input_tokens"].as_i64().unwrap_or(0)
        + v["usage"]["cache_read_input_tokens"].as_i64().unwrap_or(0)
        + v["usage"]["cache_creation_input_tokens"].as_i64().unwrap_or(0);
    rec.output_tokens = v["usage"]["output_tokens"].as_i64().unwrap_or(0);
    rec.cost_usd = v["total_cost_usd"].as_f64().unwrap_or(0.0);
    if v["is_error"].as_bool().unwrap_or(false) {
        anyhow::bail!("claude error: {}", v["result"].as_str().unwrap_or("unknown"));
    }
    Ok(v["result"].as_str().unwrap_or("").to_string())
}

/// Pull the first {...} object out of the model's text.
pub fn parse_reply(text: &str) -> Option<Reply> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    if end <= start {
        return None;
    }
    let mut r: Reply = serde_json::from_str(&text[start..=end]).ok()?;
    r.feeling = r.feeling.clamp(-1.0, 1.0);
    r.intent = r.intent.trim().to_lowercase();
    Some(r)
}

fn mock_reply(req: &BrainRequest) -> String {
    let feeling: f32 = rand::random_range(-0.4..1.0);
    let intents = ["none", "none", "befriend", "befriend", "flirt", "tease", "joke", "confess_love", "propose", "pitch_business", "collaborate", "argue", "break_up"];
    let intent = intents[rand::random_range(0..intents.len())];
    let lines = [
        "Lovely weather today, isn't it?",
        "I've been thinking a lot about what we're all here for.",
        "Have you tried the new bread at the supermarket?",
        "Work at the lab has been intense lately.",
        "I like talking to you.",
        "Sometimes I wonder if someone is watching over us.",
    ];
    let accept = req.purpose.starts_with("decide") && rand::random_bool(0.6);
    let dreams = [
        ("hot-air balloon rides", "Sky over Eden Balloons", "leisure", "medium", 180000),
        ("a floating sauna on the river", "Danube Steam Raft", "leisure", "small", 90000),
        ("an escape room", "The Locked Lantern", "leisure", "small", 60000),
        ("a cat cafe", "Whiskers & Steam", "hospitality", "small", 45000),
        ("a night market under string lights", "Moonlight Bazaar", "shop", "medium", 120000),
    ];
    let d = dreams[rand::random_range(0..dreams.len())];
    let venture = if req.purpose == "dream_venture" {
        serde_json::json!({"what": d.0, "name": d.1, "category": d.2, "size": d.3, "budget": d.4, "why": "Nothing like it exists here, and people want something new to do."})
    } else {
        serde_json::Value::Null
    };
    serde_json::json!({
        "say": lines[rand::random_range(0..lines.len())],
        "thought": "(mock thought)",
        "feeling": feeling,
        "intent": intent,
        "accept": accept,
        "business_name": "Mock & Co",
        "business_idea": "A tiny shop that sells mock goods",
        "project_title": (["Why bread rises", "Faster healing salves", "Wind-driven pumps", "Mapping Eden's moods", "Signs of the god"][rand::random_range(0..5)]),
        "question": "Can we make this work in Eden?",
        "approach": "Careful trials at the lab bench",
        "field": (["medicine", "food", "energy", "transport", "knowledge", "society", "faith"][rand::random_range(0..7)]),
        "note": "Ran another trial today; results are noisy but promising.",
        "finding": "A small effect that might be real.",
        "discovery_name": "The Mock Effect",
        "summary": "It works, mostly, on Tuesdays.",
        "venture": venture,
        "emotion": (["happy", "playful", "teasing", "flirty", "sad", "crying", "jealous", "anxious", "proud"][rand::random_range(0..9)]),
    })
    .to_string()
}
