//! SQLite persistence. A single writer thread receives messages over a channel
//! and commits them in batches (WAL mode), so the sim loop never blocks on disk.

use crate::model::*;
use anyhow::Result;
use rusqlite::{Connection, params};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::thread::JoinHandle;

const SCHEMA: &str = r#"
PRAGMA journal_mode=WAL;
PRAGMA synchronous=NORMAL;
CREATE TABLE IF NOT EXISTS world (key TEXT PRIMARY KEY, value TEXT NOT NULL);
CREATE TABLE IF NOT EXISTS agents (
  id INTEGER PRIMARY KEY, name TEXT NOT NULL, gender TEXT NOT NULL, tier TEXT NOT NULL,
  capability TEXT NOT NULL, status TEXT NOT NULL, age_years REAL NOT NULL,
  generation INTEGER NOT NULL, created_by INTEGER NOT NULL,
  json TEXT NOT NULL, updated_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS relationships (
  a INTEGER NOT NULL, b INTEGER NOT NULL, bond TEXT NOT NULL,
  affinity REAL NOT NULL, romance REAL NOT NULL, trust REAL NOT NULL,
  interactions INTEGER NOT NULL, since_year REAL NOT NULL DEFAULT 0, PRIMARY KEY (a, b)
);
CREATE TABLE IF NOT EXISTS businesses (
  id INTEGER PRIMARY KEY, name TEXT NOT NULL, json TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS events (
  id INTEGER PRIMARY KEY, world_year REAL NOT NULL, real_ts TEXT NOT NULL,
  kind TEXT NOT NULL, actor INTEGER NOT NULL, target INTEGER, place INTEGER,
  text TEXT NOT NULL, data TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS events_actor ON events(actor);
CREATE INDEX IF NOT EXISTS events_target ON events(target);
CREATE INDEX IF NOT EXISTS events_kind ON events(kind);
CREATE INDEX IF NOT EXISTS events_place ON events(place);
CREATE INDEX IF NOT EXISTS events_world_year ON events(world_year);
CREATE TABLE IF NOT EXISTS llm_calls (
  id INTEGER PRIMARY KEY AUTOINCREMENT, real_ts TEXT NOT NULL, agent_id INTEGER NOT NULL,
  model TEXT NOT NULL, effort TEXT NOT NULL, purpose TEXT NOT NULL,
  system_prompt TEXT NOT NULL, prompt TEXT NOT NULL, response TEXT,
  input_tokens INTEGER, output_tokens INTEGER, cost_usd REAL, latency_ms INTEGER,
  ok INTEGER NOT NULL, error TEXT
);
CREATE INDEX IF NOT EXISTS llm_agent ON llm_calls(agent_id);
"#;

#[derive(Debug, Clone)]
pub struct LlmCallRecord {
    pub agent_id: AgentId,
    pub model: String,
    pub effort: String,
    pub purpose: String,
    pub system_prompt: String,
    pub prompt: String,
    pub response: Option<String>,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cost_usd: f64,
    pub latency_ms: i64,
    pub ok: bool,
    pub error: Option<String>,
}

pub enum DbMsg {
    Event(Event),
    Agent(Box<Agent>),
    Relationship(Relationship),
    Business(Business),
    World(String, String),
    Llm(Box<LlmCallRecord>),
    Flush(mpsc::Sender<()>),
}

pub fn open(path: &Path) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(SCHEMA)?;
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    Ok(conn)
}

pub struct Writer {
    pub tx: mpsc::Sender<DbMsg>,
    handle: Option<JoinHandle<()>>,
}

impl Writer {
    pub fn start(path: PathBuf) -> Result<Self> {
        let mut conn = open(&path)?;
        let (tx, rx) = mpsc::channel::<DbMsg>();
        let handle = std::thread::Builder::new()
            .name("db-writer".into())
            .spawn(move || {
                while let Ok(first) = rx.recv() {
                    let mut batch = vec![first];
                    while let Ok(m) = rx.try_recv() {
                        batch.push(m);
                        if batch.len() >= 500 {
                            break;
                        }
                    }
                    let mut acks = Vec::new();
                    let (n, t0) = (batch.len(), std::time::Instant::now());
                    if let Err(e) = write_batch(&mut conn, batch, &mut acks) {
                        eprintln!("[db] write error: {e}");
                    }
                    metrics::batch(n, t0.elapsed());
                    for a in acks {
                        let _ = a.send(());
                    }
                }
            })?;
        Ok(Self { tx, handle: Some(handle) })
    }

    /// Blocks until everything sent so far is committed.
    pub fn flush(&self) {
        let (atx, arx) = mpsc::channel();
        if self.tx.send(DbMsg::Flush(atx)).is_ok() {
            let _ = arx.recv_timeout(std::time::Duration::from_secs(10));
        }
    }

    /// Commit everything pending. The thread itself dies with the process.
    pub fn shutdown(self) {
        self.flush();
        drop(self.handle);
    }
}

fn write_batch(conn: &mut Connection, batch: Vec<DbMsg>, acks: &mut Vec<mpsc::Sender<()>>) -> Result<()> {
    let tx = conn.transaction()?;
    let now = chrono::Utc::now().to_rfc3339();
    for m in batch {
        match m {
            DbMsg::Event(e) => {
                let data = e.data.to_string();
                metrics::bytes("event", e.text.len() + data.len() + e.real_ts.len() + e.kind.len());
                tx.execute(
                    "INSERT OR REPLACE INTO events (id, world_year, real_ts, kind, actor, target, place, text, data) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)",
                    params![e.id as i64, e.world_year, e.real_ts, e.kind, e.actor as i64, e.target.map(|t| t as i64), e.place, e.text, data],
                )?;
            }
            DbMsg::Agent(a) => {
                let json = serde_json::to_string(&*a)?;
                metrics::bytes("agent", json.len());
                tx.execute(
                    "INSERT OR REPLACE INTO agents (id, name, gender, tier, capability, status, age_years, generation, created_by, json, updated_at) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11)",
                    params![
                        a.id as i64, a.name, a.gender.to_string(), a.tier.to_string(), a.capability.to_string(),
                        format!("{:?}", a.status).to_lowercase(), a.age_years, a.generation, a.created_by as i64,
                        json, now
                    ],
                )?;
            }
            DbMsg::Relationship(r) => {
                metrics::bytes("relationship", 0);
                tx.execute(
                    "INSERT OR REPLACE INTO relationships (a, b, bond, affinity, romance, trust, interactions, since_year) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
                    params![r.a as i64, r.b as i64, serde_json::to_value(r.bond)?.as_str().unwrap_or(""), r.affinity, r.romance, r.trust, r.interactions, r.since_year],
                )?;
            }
            DbMsg::Business(b) => {
                tx.execute(
                    "INSERT OR REPLACE INTO businesses (id, name, json) VALUES (?1,?2,?3)",
                    params![b.id as i64, b.name, serde_json::to_string(&b)?],
                )?;
            }
            DbMsg::World(k, v) => {
                if metrics::on() {
                    metrics::bytes(&format!("world.{k}"), v.len());
                }
                tx.execute("INSERT OR REPLACE INTO world (key, value) VALUES (?1, ?2)", params![k, v])?;
            }
            DbMsg::Llm(c) => {
                metrics::bytes("llm", c.system_prompt.len() + c.prompt.len() + c.response.as_ref().map_or(0, |r| r.len()));
                tx.execute(
                    "INSERT INTO llm_calls (real_ts, agent_id, model, effort, purpose, system_prompt, prompt, response, input_tokens, output_tokens, cost_usd, latency_ms, ok, error) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
                    params![now, c.agent_id as i64, c.model, c.effort, c.purpose, c.system_prompt, c.prompt, c.response, c.input_tokens, c.output_tokens, c.cost_usd, c.latency_ms, c.ok as i32, c.error],
                )?;
            }
            DbMsg::Flush(a) => acks.push(a),
        }
    }
    tx.commit()?;
    Ok(())
}

/// Everything needed to resume a world after a restart.
pub struct Snapshot {
    pub world: std::collections::HashMap<String, String>,
    pub agents: Vec<Agent>,
    pub relationships: Vec<Relationship>,
    pub businesses: Vec<Business>,
    pub max_event_id: u64,
}

pub fn load(conn: &Connection) -> Result<Snapshot> {
    let mut world = std::collections::HashMap::new();
    let mut st = conn.prepare("SELECT key, value FROM world")?;
    for r in st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))? {
        let (k, v) = r?;
        world.insert(k, v);
    }
    let mut agents = Vec::new();
    let mut st = conn.prepare("SELECT json FROM agents ORDER BY id")?;
    for r in st.query_map([], |r| r.get::<_, String>(0))? {
        agents.push(serde_json::from_str(&r?)?);
    }
    let mut relationships = Vec::new();
    let mut st = conn.prepare("SELECT a, b, bond, affinity, romance, trust, interactions, since_year FROM relationships")?;
    for r in st.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, i64>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, f64>(3)?,
            r.get::<_, f64>(4)?,
            r.get::<_, f64>(5)?,
            r.get::<_, u32>(6)?,
            r.get::<_, f64>(7)?,
        ))
    })? {
        let (a, b, bond, aff, rom, tr, n, since) = r?;
        relationships.push(Relationship {
            a: a as u64,
            b: b as u64,
            bond: serde_json::from_value(serde_json::Value::String(bond)).unwrap_or(Bond::Acquaintance),
            affinity: aff as f32,
            romance: rom as f32,
            trust: tr as f32,
            interactions: n,
            since_year: since,
        });
    }
    let mut businesses = Vec::new();
    let mut st = conn.prepare("SELECT json FROM businesses ORDER BY id")?;
    for r in st.query_map([], |r| r.get::<_, String>(0))? {
        businesses.push(serde_json::from_str(&r?)?);
    }
    let max_event_id: i64 = conn.query_row("SELECT COALESCE(MAX(id), 0) FROM events", [], |r| r.get(0))?;
    Ok(Snapshot { world, agents, relationships, businesses, max_event_id: max_event_id as u64 })
}

pub fn event_by_id(conn: &Connection, id: u64) -> Result<Event> {
    Ok(conn.query_row(
        "SELECT id, world_year, real_ts, kind, actor, target, place, text, data FROM events WHERE id = ?1",
        [id as i64],
        row_to_event,
    )?)
}

pub fn agent_events(conn: &Connection, id: AgentId, limit: u32) -> Result<Vec<Event>> {
    let mut st = conn.prepare(
        "SELECT id, world_year, real_ts, kind, actor, target, place, text, data FROM events WHERE actor = ?1 OR target = ?1 ORDER BY id DESC LIMIT ?2",
    )?;
    let rows = st.query_map(params![id as i64, limit], row_to_event)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn row_to_event(r: &rusqlite::Row) -> rusqlite::Result<Event> {
    Ok(Event {
        id: r.get::<_, i64>(0)? as u64,
        world_year: r.get(1)?,
        real_ts: r.get(2)?,
        kind: r.get(3)?,
        actor: r.get::<_, i64>(4)? as u64,
        target: r.get::<_, Option<i64>>(5)?.map(|x| x as u64),
        place: r.get(6)?,
        text: r.get(7)?,
        data: serde_json::from_str(&r.get::<_, String>(8)?).unwrap_or(serde_json::Value::Null),
    })
}

#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct LlmStats {
    pub calls: i64,
    pub failed: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    pub cost_usd: f64,
}

pub fn llm_stats(conn: &Connection) -> Result<LlmStats> {
    Ok(conn.query_row(
        "SELECT COUNT(*), COALESCE(SUM(1-ok),0), COALESCE(SUM(input_tokens),0), COALESCE(SUM(output_tokens),0), COALESCE(SUM(cost_usd),0) FROM llm_calls",
        [],
        |r| Ok(LlmStats { calls: r.get(0)?, failed: r.get(1)?, input_tokens: r.get(2)?, output_tokens: r.get(3)?, cost_usd: r.get(4)? }),
    )?)
}

/// Recent purchases (the last 20,000 shopping trips), totalled by store and item.
pub fn recent_items_by_place(conn: &Connection) -> Result<Vec<(Option<i64>, String, i64, f64)>> {
    let mut st = conn.prepare(
        "SELECT e.place, json_extract(j.value, '$.item'), SUM(json_extract(j.value, '$.qty')), SUM(json_extract(j.value, '$.price'))
         FROM (SELECT data, place FROM events WHERE kind = 'purchase' ORDER BY id DESC LIMIT 20000) e, json_each(e.data, '$.items') j
         GROUP BY 1, 2",
    )?;
    let rows = st.query_map([], |r| Ok((r.get::<_, Option<i64>>(0)?, r.get::<_, String>(1)?, r.get::<_, i64>(2)?, r.get::<_, f64>(3)?)))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Items bought, most popular first. Filter by store and/or buyer.
pub fn shop_items(conn: &Connection, place: Option<u32>, agent: Option<AgentId>, limit: u32) -> Result<Vec<(String, i64, f64)>> {
    let mut st = conn.prepare(
        "SELECT json_extract(j.value, '$.item'), SUM(json_extract(j.value, '$.qty')), SUM(json_extract(j.value, '$.price'))
         FROM (SELECT data, place, actor FROM events WHERE kind = 'purchase' ORDER BY id DESC LIMIT 20000) e, json_each(e.data, '$.items') j
         WHERE (?1 IS NULL OR e.place = ?1) AND (?2 IS NULL OR e.actor = ?2)
         GROUP BY 1 ORDER BY 2 DESC, 3 DESC LIMIT ?3",
    )?;
    let rows = st.query_map(params![place, agent.map(|a| a as i64), limit], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, f64>(2)?)))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub const TALK_KINDS: &str = "'speech','prayer','divine_whisper','small_talk','tease','playful'";

/// Conversation events after `since`, oldest first; the newest `limit` of them.
pub fn conversations(conn: &Connection, since: u64, limit: u32) -> Result<Vec<Event>> {
    let sql = format!(
        "SELECT * FROM (SELECT id, world_year, real_ts, kind, actor, target, place, text, data FROM events
         WHERE kind IN ({TALK_KINDS}) AND id > ?1 ORDER BY id DESC LIMIT ?2) ORDER BY id"
    );
    let mut st = conn.prepare(&sql)?;
    let rows = st.query_map(params![since as i64, limit], row_to_event)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Latest happenings at one place (no routine activity changes).
pub fn events_at(conn: &Connection, place: u32, limit: u32) -> Result<Vec<Event>> {
    let mut st = conn.prepare(
        "SELECT * FROM (SELECT id, world_year, real_ts, kind, actor, target, place, text, data FROM events
         WHERE place = ?1 AND kind != 'activity' ORDER BY id DESC LIMIT ?2) ORDER BY id",
    )?;
    let rows = st.query_map(params![place as i64, limit], row_to_event)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn place_timeline(conn: &Connection, place: u32, activity: bool) -> Result<Vec<Event>> {
    let mut st = conn.prepare(
        "SELECT id, world_year, real_ts, kind, actor, target, place, text, data
         FROM events WHERE place = ?1 AND (
           (?2 AND kind = 'activity' AND (
             SELECT previous.place FROM events previous
             WHERE previous.actor = events.actor AND previous.kind = 'activity' AND previous.id < events.id
             ORDER BY previous.id DESC LIMIT 1
           ) IS NOT events.place) OR
           (NOT ?2 AND kind NOT IN ('activity', 'purchase', 'small_talk', 'speech', 'playful', 'tease', 'bond'))
         ) ORDER BY id DESC LIMIT 80",
    )?;
    let rows = st.query_map(params![place, activity], row_to_event)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn map_events(conn: &Connection, start: f64, end: f64, place_ids: Option<&[u32]>) -> Result<Vec<Event>> {
    let places = place_ids.map(serde_json::to_string).transpose()?;
    let mut st = conn.prepare(
        "SELECT id, world_year, real_ts, kind, actor, target, place, text, data
         FROM events WHERE world_year > ?1 AND world_year <= ?2 AND place IS NOT NULL
         AND (?3 IS NULL OR place IN (SELECT value FROM json_each(?3)))
         AND kind NOT IN ('activity', 'purchase', 'small_talk', 'playful', 'tease', 'bond')
         ORDER BY id DESC LIMIT 500",
    )?;
    let rows = st.query_map(params![start, end, places], row_to_event)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn recent_arrival_counts(conn: &Connection, since: f64) -> Result<Vec<(u32, u32)>> {
    let mut st = conn.prepare(
        "SELECT place, COUNT(*) FROM events
         WHERE world_year > ?1 AND place IS NOT NULL AND kind = 'activity' AND (
           SELECT previous.place FROM events previous WHERE previous.actor = events.actor
           AND previous.kind = 'activity' AND previous.id < events.id ORDER BY previous.id DESC LIMIT 1
         ) IS NOT events.place GROUP BY place",
    )?;
    let rows = st.query_map([since], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

pub fn search_events(conn: &Connection, query: &str, people: &[AgentId], places: &[u32]) -> Result<Vec<Event>> {
    let mut st = conn.prepare(
        "SELECT id, world_year, real_ts, kind, actor, target, place, text, data
         FROM events WHERE kind NOT IN ('activity', 'purchase', 'small_talk') AND (
           instr(lower(text), ?1) > 0 OR actor IN (SELECT value FROM json_each(?2))
           OR target IN (SELECT value FROM json_each(?2)) OR place IN (SELECT value FROM json_each(?3))
         ) ORDER BY id DESC LIMIT 30",
    )?;
    let rows = st.query_map(params![query, serde_json::to_string(people)?, serde_json::to_string(places)?], row_to_event)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Latest events of the given kinds (validated: [a-z_] only).
pub fn events_of_kinds(conn: &Connection, kinds: &[String], limit: u32) -> Result<Vec<Event>> {
    let list: Vec<String> = kinds.iter().filter(|k| !k.is_empty() && k.chars().all(|c| c.is_ascii_lowercase() || c == '_')).map(|k| format!("'{k}'")).collect();
    if list.is_empty() {
        return Ok(vec![]);
    }
    let sql = format!(
        "SELECT * FROM (SELECT id, world_year, real_ts, kind, actor, target, place, text, data FROM events
         WHERE kind IN ({}) ORDER BY id DESC LIMIT ?1) ORDER BY id",
        list.join(",")
    );
    let mut st = conn.prepare(&sql)?;
    let rows = st.query_map(params![limit], row_to_event)?;
    Ok(rows.collect::<Result<Vec<_>, _>>()?)
}

/// Benchmark instrumentation (`playground bench`). Every hook is a no-op until
/// `metrics::enable()` is called, so the live server pays one relaxed load.
pub mod metrics {
    use std::cell::Cell;
    use std::collections::BTreeMap;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
    use std::time::{Duration, Instant};

    static ON: AtomicBool = AtomicBool::new(false);
    /// Nanoseconds the sim thread spent cloning/serialising/sending DB messages.
    pub static TICK_DB_NS: AtomicU64 = AtomicU64::new(0);
    /// (messages in batch, commit latency) for every writer transaction.
    pub static BATCHES: Mutex<Vec<(u32, Duration)>> = Mutex::new(Vec::new());
    /// message kind (or `world.<key>`) -> (count, payload bytes)
    pub static BYTES: Mutex<BTreeMap<String, (u64, u64)>> = Mutex::new(BTreeMap::new());

    thread_local!(static DEPTH: Cell<u32> = const { Cell::new(0) });

    pub fn enable() {
        ON.store(true, Relaxed);
    }
    #[inline]
    pub fn on() -> bool {
        ON.load(Relaxed)
    }
    pub fn batch(n: usize, d: Duration) {
        if on() {
            BATCHES.lock().unwrap().push((n as u32, d));
        }
    }
    pub fn bytes(kind: &str, n: usize) {
        if on() {
            let mut m = BYTES.lock().unwrap();
            let e = m.entry(kind.to_string()).or_default();
            e.0 += 1;
            e.1 += n as u64;
        }
    }

    /// Times DB work done on the sim thread; nested timers count once.
    pub fn tick_timer() -> TickTimer {
        if !on() {
            return TickTimer(None, false);
        }
        let outer = DEPTH.with(|d| {
            d.set(d.get() + 1);
            d.get() == 1
        });
        TickTimer(if outer { Some(Instant::now()) } else { None }, true)
    }
    /// (start time if outermost, counted in DEPTH)
    pub struct TickTimer(Option<Instant>, bool);
    impl Drop for TickTimer {
        fn drop(&mut self) {
            if self.1 {
                DEPTH.with(|d| d.set(d.get().saturating_sub(1)));
            }
            if let Some(t) = self.0 {
                TICK_DB_NS.fetch_add(t.elapsed().as_nanos() as u64, Relaxed);
            }
        }
    }
}
