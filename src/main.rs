mod bench;
mod brain;
mod db;
mod model;
mod names;
mod quarters;
mod server;
mod tui;
mod world;

use clap::{Parser, Subcommand};
use serde_json::{Value, json};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "playground", about = "Eden: a living world of Claude agents, with you as God.")]
struct Cli {
    /// Address of a running Eden server.
    #[arg(long, global = true, env = "EDEN_URL", default_value = "http://127.0.0.1:7777")]
    url: String,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Start the world (daemon). Ctrl-C puts everyone to sleep.
    Serve {
        #[arg(long, default_value = "eden.db")]
        db: PathBuf,
        #[arg(long, default_value_t = 7777)]
        port: u16,
        /// Use canned replies instead of calling claude (no tokens).
        #[arg(long)]
        mock: bool,
        /// Run the world rule-only: nobody thinks with an LLM.
        #[arg(long)]
        no_llm: bool,
        /// 1 = real time (70 h lifespan). 3600 = one year per second.
        #[arg(long, default_value_t = 1.0)]
        time_scale: f64,
        #[arg(long, default_value_t = 2.0)]
        tick_secs: f64,
        /// Max concurrent claude processes (memory control).
        #[arg(long, default_value_t = 2)]
        llm_concurrency: usize,
        #[arg(long, default_value_t = 60)]
        llm_calls_per_hour: usize,
        /// Real seconds between LLM conversations for the same agent.
        #[arg(long, default_value_t = 180.0)]
        llm_cooldown_secs: f64,
        #[arg(long, default_value_t = 3_000_000)]
        token_budget: i64,
        #[arg(long, default_value_t = 40)]
        max_population: usize,
        /// Beings God creates at the dawn of a brand-new world.
        #[arg(long, default_value_t = 6)]
        seed_population: usize,
        /// Start asleep; `playground resume` to begin.
        #[arg(long)]
        paused: bool,
    },
    /// Terminal UI: watch Eden and act as God.
    Tui {
        /// Debug: print one frame (WxH) instead of running interactively.
        #[arg(long, hide = true)]
        snapshot: Option<String>,
        /// Debug: keys to press before the snapshot.
        #[arg(long, hide = true, default_value = "")]
        keys: String,
    },
    /// Create a new being.
    Spawn {
        #[arg(long)]
        name: Option<String>,
        /// male | female
        #[arg(long)]
        gender: Option<String>,
        /// haiku | sonnet | opus (default: random, opus is rare)
        #[arg(long)]
        tier: Option<String>,
        /// low | medium | high
        #[arg(long)]
        capability: Option<String>,
        #[arg(long)]
        age: Option<f64>,
        #[arg(long)]
        backstory: Option<String>,
        /// How many to create.
        #[arg(long, short, default_value_t = 1)]
        count: u32,
    },
    /// World summary.
    Status,
    /// List beings.
    Agents {
        #[arg(long)]
        all: bool,
    },
    /// Everything about one being.
    Inspect { id: u64 },
    /// Recent impressions.
    Events {
        #[arg(long, default_value_t = 30)]
        limit: usize,
    },
    /// Speak to a being (or a random one).
    Whisper {
        message: String,
        #[arg(long)]
        to: Option<u64>,
    },
    Smite { id: u64 },
    Bless { id: u64 },
    /// Freeze time: everyone sleeps, no tokens used.
    Pause,
    Resume,
    /// Save and shut the server down.
    Stop,
    /// Put a shop (FreshMart, Corner Grocery, the pub, cafe, a restaurant) up for sale.
    Sell { place: String },
    /// Town Hall: mayor, election, treasury, shop owners, festivals.
    Civic,
    /// Eden Savings Bank: savers, loans, reserves.
    Bank,
    /// Eden Court: the judge, open cases, verdicts, who's in jail.
    Court,
    /// Eden politics: parties, the Council, laws, protests.
    Politics,
    /// The mayor's budget report: where the town's money came from and went.
    Budget,
    /// Family tree of one being, or every family line in Eden.
    Family { id: Option<u64> },
    /// Storage benchmark: run the sim flat-out on a fresh scratch DB and
    /// report DB growth, commit latency, tick DB time and read latency (JSON).
    Bench {
        /// Must not exist yet; never point this at a live world.
        #[arg(long)]
        db: PathBuf,
        #[arg(long, default_value_t = 86)]
        agents: usize,
        #[arg(long, default_value_t = 10.0)]
        years: f64,
        /// Run brain jobs inline with canned replies.
        #[arg(long)]
        mock: bool,
        #[arg(long, default_value_t = 2.0)]
        tick_secs: f64,
        /// Keep 1.0 for live-comparable rows per sim year (1800 ticks/year).
        #[arg(long, default_value_t = 1.0)]
        time_scale: f64,
        #[arg(long, default_value_t = 30)]
        read_reps: usize,
        /// Write the JSON report here instead of stdout.
        #[arg(long)]
        out: Option<PathBuf>,
        /// Hold the population near --agents (no births at/above it).
        #[arg(long)]
        cap_births: bool,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    let c = Client::new(cli.url.clone());
    match cli.cmd {
        Cmd::Serve {
            db,
            port,
            mock,
            no_llm,
            time_scale,
            tick_secs,
            llm_concurrency,
            llm_calls_per_hour,
            llm_cooldown_secs,
            token_budget,
            max_population,
            seed_population,
            paused,
        } => {
            let cfg = world::Config {
                time_scale,
                tick_secs,
                llm_enabled: !no_llm,
                llm_concurrency,
                llm_calls_per_hour,
                llm_cooldown_secs,
                token_budget,
                max_population,
                seed_population,
                birth_cap: None,
            };
            let db_path = if db.is_absolute() { db } else { std::env::current_dir()?.join(db) };
            tokio::runtime::Runtime::new()?.block_on(server::serve(server::ServeOpts { db_path, port, cfg, mock, start_paused: paused }))?;
        }
        Cmd::Tui { snapshot, keys } => {
            let snap = snapshot.and_then(|s| {
                let (a, b) = s.split_once('x')?;
                Some((a.parse().ok()?, b.parse().ok()?, keys))
            });
            tui::run(c, snap)?
        }
        Cmd::Spawn { name, gender, tier, capability, age, backstory, count } => {
            for _ in 0..count {
                let r = c.post("/spawn", json!({"name": name, "gender": gender, "tier": tier, "capability": capability, "age": age, "backstory": backstory}))?;
                if r["ok"].as_bool() == Some(true) {
                    let a = &r["agent"];
                    println!("✨ Created #{} {} — {} {} ({} capability), age {:.0}", a["id"], s(&a["name"]), s(&a["gender"]), s(&a["tier"]), s(&a["capability"]), a["age_years"].as_f64().unwrap_or(0.0));
                } else {
                    println!("✗ {}", s(&r["error"]));
                }
            }
        }
        Cmd::Bench { db, agents, years, mock, tick_secs, time_scale, read_reps, out, cap_births } => {
            bench::run(bench::BenchOpts { db, agents, years, mock, tick_secs, time_scale, read_reps, out, cap_births })?
        }
        Cmd::Status => println!("{}", serde_json::to_string_pretty(&c.get("/status")?)?),
        Cmd::Agents { all } => {
            let r = c.get(if all { "/agents?all=true" } else { "/agents" })?;
            println!("{:>4} {:<20} {:<6} {:<6} {:<6} {:>5} {:<8} {:<12} {:<22} {}", "id", "name", "sex", "tier", "cap", "age", "status", "doing", "where", "partner");
            for a in r["agents"].as_array().cloned().unwrap_or_default() {
                println!(
                    "{:>4} {:<20} {:<6} {:<6} {:<6} {:>5.1} {:<8} {:<12} {:<22} {}",
                    a["id"], s(&a["name"]), s(&a["gender"]), s(&a["tier"]), s(&a["capability"]), a["age"].as_f64().unwrap_or(0.0),
                    s(&a["status"]), s(&a["activity"]), s(&a["place"]), s(&a["spouse"]).to_string() + &s(&a["partner"]).replace(&s(&a["spouse"]), "")
                );
            }
        }
        Cmd::Inspect { id } => println!("{}", serde_json::to_string_pretty(&c.get(&format!("/agents/{id}"))?)?),
        Cmd::Events { limit } => {
            let r = c.get(&format!("/events?limit={limit}"))?;
            for e in r["events"].as_array().cloned().unwrap_or_default() {
                println!("[y{:>6.2}] {:<16} {}", e["world_year"].as_f64().unwrap_or(0.0), s(&e["kind"]), s(&e["text"]));
            }
        }
        Cmd::Whisper { message, to } => println!("{}", c.post("/whisper", json!({"agent_id": to, "message": message}))?),
        Cmd::Smite { id } => println!("{}", c.post(&format!("/smite/{id}"), json!({}))?),
        Cmd::Bless { id } => println!("{}", c.post(&format!("/bless/{id}"), json!({}))?),
        Cmd::Pause => println!("{}", c.post("/pause", json!({}))?),
        Cmd::Resume => println!("{}", c.post("/resume", json!({}))?),
        Cmd::Stop => println!("{}", c.post("/stop", json!({}))?),
        Cmd::Sell { place } => {
            let r = c.post(&format!("/sell/{}", place.replace(' ', "%20")), json!({}))?;
            if r["ok"].as_bool() == Some(true) { println!("🏷  {}", s(&r["result"])) } else { println!("✗ {}", s(&r["error"])) }
        }
        Cmd::Bank => println!("{}", serde_json::to_string_pretty(&c.get("/bank")?)?),
        Cmd::Civic => println!("{}", serde_json::to_string_pretty(&c.get("/civic")?)?),
        Cmd::Court => println!("{}", serde_json::to_string_pretty(&c.get("/court")?)?),
        Cmd::Budget => {
            let v = c.get("/budget")?;
            println!("{}\n", v["statement"].as_str().unwrap_or(""));
            println!("Last {} days — income:", v["days"]);
            for x in v["income"].as_array().cloned().unwrap_or_default() {
                println!("  + ${:>9.0}  {}", x[1].as_f64().unwrap_or(0.0), x[0].as_str().unwrap_or(""));
            }
            println!("spending:");
            for x in v["spending"].as_array().cloned().unwrap_or_default() {
                println!("  - ${:>9.0}  {}", x[1].as_f64().unwrap_or(0.0), x[0].as_str().unwrap_or(""));
            }
            println!("net ${:.0} · treasury ${:.0} · dividends paid to owners ${:.0}", v["net"].as_f64().unwrap_or(0.0), v["treasury"].as_f64().unwrap_or(0.0), v["untaxed_dividends"].as_f64().unwrap_or(0.0));
        }
        Cmd::Politics => println!("{}", serde_json::to_string_pretty(&c.get("/politics")?)?),
        Cmd::Family { id } => match id {
            Some(id) => {
                let r = c.get(&format!("/family/{id}"))?;
                for l in r["lines"].as_array().cloned().unwrap_or_default() {
                    println!("{}", s(&l));
                }
            }
            None => {
                let r = c.get("/families")?;
                for f in r["families"].as_array().cloned().unwrap_or_default() {
                    for l in f.as_array().cloned().unwrap_or_default() {
                        println!("{}", s(&l));
                    }
                    println!();
                }
            }
        },
    }
    Ok(())
}

fn s(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        v => v.to_string(),
    }
}

#[derive(Clone)]
pub struct Client {
    base: String,
    agent: ureq::Agent,
}

impl Client {
    fn new(base: String) -> Self {
        let agent = ureq::Agent::config_builder().timeout_global(Some(std::time::Duration::from_secs(10))).build().new_agent();
        Self { base: base.trim_end_matches('/').to_string(), agent }
    }
    pub fn get(&self, path: &str) -> anyhow::Result<Value> {
        let r = self.agent.get(format!("{}{}", self.base, path)).call().map_err(|e| self.down(e))?;
        Ok(r.into_body().read_json()?)
    }
    pub fn post(&self, path: &str, body: Value) -> anyhow::Result<Value> {
        let r = self.agent.post(format!("{}{}", self.base, path)).send_json(body).map_err(|e| self.down(e))?;
        Ok(r.into_body().read_json()?)
    }
    fn down(&self, e: ureq::Error) -> anyhow::Error {
        anyhow::anyhow!("cannot reach Eden at {} ({e}). Is `playground serve` running?", self.base)
    }
}
