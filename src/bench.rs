//! `playground bench`: drive the real sim + DB writer in a tight loop on a
//! scratch database and measure the storage layer (Phase 0 baseline).
//!
//! The loop calls `World::tick(tick_secs)` back-to-back with no sleeping, so
//! ticks-per-sim-year match the live server (time_scale 1, 2 s ticks = 1800
//! ticks per sim year) and row volumes are comparable. Brain jobs run inline
//! through the mock brain. The LLM rate limiter is wall-clock based, so a fast
//! loop makes far fewer LLM calls per sim year than the live server does.

use crate::brain::Brain;
use crate::db::{self, Writer, metrics};
use crate::model::*;
use crate::world::{Config, World};
use anyhow::{Result, bail};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct BenchOpts {
    pub db: PathBuf,
    pub agents: usize,
    pub years: f64,
    pub mock: bool,
    pub tick_secs: f64,
    pub time_scale: f64,
    pub read_reps: usize,
    pub out: Option<PathBuf>,
    pub cap_births: bool,
}

fn file_len(p: &Path) -> u64 {
    std::fs::metadata(p).map(|m| m.len()).unwrap_or(0)
}

fn wal_path(db: &Path) -> PathBuf {
    let mut s = db.as_os_str().to_owned();
    s.push("-wal");
    PathBuf::from(s)
}

fn pct(v: &mut [f64], p: f64) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let i = ((v.len() as f64 - 1.0) * p).round() as usize;
    v[i.min(v.len() - 1)]
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// Inputs the read suite needs, taken from the live world.
#[derive(Clone)]
struct ReadCtx {
    year: f64,
    agents: Vec<AgentId>,
    places: Vec<u32>,
}

/// The DB-backed HTTP reads the TUI and web3d poll, each through a fresh
/// `db::open` exactly as `server.rs` does. Returns name -> {open, query} pcts.
fn read_suite(path: &Path, ctx: &ReadCtx, reps: usize) -> Value {
    type Q = Box<dyn Fn(&rusqlite::Connection, usize) -> Result<usize>>;
    let highlights: Vec<String> = [
        "birth", "death", "wedding", "divorce", "breakup", "new_business", "business_closed", "discovery", "election", "graduation",
        "crime", "arrest", "verdict", "festival", "fire", "engaged", "dating", "pregnant", "hired", "fired",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let a = ctx.agents.clone();
    let p = ctx.places.clone();
    let y = ctx.year;
    let pick_a = move |i: usize| a[i % a.len().max(1)];
    let pick_p = move |i: usize| p[i % p.len().max(1)];
    let (pa1, pa2, pp1, pp2, pp3) = (pick_a.clone(), pick_a, pick_p.clone(), pick_p.clone(), pick_p);
    let queries: Vec<(&str, Q)> = vec![
        ("conversations(since=0,limit=2000) [/conversations]", Box::new(|c, _| Ok(db::conversations(c, 0, 2000)?.len()))),
        ("events_of_kinds(20 kinds,limit=1000) [/events?kinds=]", Box::new(move |c, _| Ok(db::events_of_kinds(c, &highlights, 1000)?.len()))),
        (
            "agent_events+shop_items [/agents/{id}]",
            Box::new(move |c, i| Ok(db::agent_events(c, pa1(i), 40)?.len() + db::shop_items(c, None, Some(pa1(i)), 6)?.len())),
        ),
        ("recent_arrival_counts(1 day) [/map/traffic]", Box::new(move |c, _| Ok(db::recent_arrival_counts(c, y - 1.0 / 365.0)?.len()))),
        ("map_events(1 day) [/map/events]", Box::new(move |c, _| Ok(db::map_events(c, y - 1.0 / 365.0, y, None)?.len()))),
        ("place_timeline(activity=true) [/place/{id}/timeline]", Box::new(move |c, i| Ok(db::place_timeline(c, pp1(i), true)?.len()))),
        ("place_timeline(activity=false)", Box::new(move |c, i| Ok(db::place_timeline(c, pp2(i), false)?.len()))),
        ("events_at(place,120) [/place/{id}]", Box::new(move |c, i| Ok(db::events_at(c, pp3(i), 120)?.len()))),
        ("recent_items_by_place [/shops]", Box::new(|c, _| Ok(db::recent_items_by_place(c)?.len()))),
        ("search_events(no match) [/search]", Box::new(|c, _| Ok(db::search_events(c, "zzqx", &[], &[])?.len()))),
        ("llm_stats [/status]", Box::new(|c, _| Ok(db::llm_stats(c)?.calls as usize))),
        ("agent history all-time (actor/target, no limit)", Box::new(move |c, i| {
            let mut st = c.prepare_cached("SELECT COUNT(*) FROM events WHERE actor = ?1 OR target = ?1")?;
            Ok(st.query_row([pa2(i) as i64], |r| r.get::<_, i64>(0))? as usize)
        })),
    ];
    let mut out = serde_json::Map::new();
    for (name, q) in queries {
        let (mut open_ms, mut q_ms, mut rows) = (Vec::new(), Vec::new(), 0);
        let budget = Instant::now();
        for i in 0..reps {
            // At large sizes some queries take seconds: cap each at ~60 s total.
            if i >= 3 && budget.elapsed() > Duration::from_secs(60) {
                break;
            }
            let t0 = Instant::now();
            let Ok(c) = db::open(path) else { continue };
            let t1 = Instant::now();
            match q(&c, i) {
                Ok(n) => rows = n,
                Err(e) => {
                    eprintln!("[bench] {name}: {e}");
                    break;
                }
            }
            open_ms.push(ms(t1 - t0));
            q_ms.push(ms(t1.elapsed()));
        }
        out.insert(
            name.into(),
            json!({"rows": rows, "reps": q_ms.len(), "open_p50": pct(&mut open_ms, 0.5), "open_p95": pct(&mut open_ms, 0.95),
                   "q_p50": pct(&mut q_ms.clone(), 0.5), "q_p95": pct(&mut q_ms.clone(), 0.95), "q_max": pct(&mut q_ms, 1.0)}),
        );
    }
    Value::Object(out)
}

fn table_sizes(path: &Path) -> Value {
    let Ok(c) = db::open(path) else { return Value::Null };
    let mut st = match c.prepare("SELECT name, COUNT(*), SUM(pgsize), SUM(payload) FROM dbstat GROUP BY name ORDER BY 3 DESC") {
        Ok(s) => s,
        Err(e) => return json!({"error": e.to_string()}),
    };
    let rows = st
        .query_map([], |r| Ok(json!({"name": r.get::<_, String>(0)?, "pages": r.get::<_, i64>(1)?, "bytes": r.get::<_, i64>(2)?, "payload": r.get::<_, i64>(3)?})))
        .map(|it| it.filter_map(|r| r.ok()).collect::<Vec<_>>())
        .unwrap_or_default();
    let mut kinds = c.prepare("SELECT kind, COUNT(*), SUM(length(text)+length(data)) FROM events GROUP BY kind ORDER BY 2 DESC").unwrap();
    let k = kinds
        .query_map([], |r| Ok(json!([r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?])))
        .map(|it| it.filter_map(|r| r.ok()).collect::<Vec<_>>())
        .unwrap_or_default();
    json!({"tables": rows, "event_kinds": k})
}

pub fn run(o: BenchOpts) -> Result<()> {
    if o.db.exists() {
        bail!("{} already exists; bench only runs on a fresh scratch file", o.db.display());
    }
    metrics::enable();
    let writer = Writer::start(o.db.clone())?;
    let tx = writer.tx.clone();
    let cfg = Config {
        time_scale: o.time_scale,
        tick_secs: o.tick_secs,
        llm_enabled: o.mock,
        max_population: o.agents,
        seed_population: o.agents,
        token_budget: i64::MAX / 4,
        birth_cap: o.cap_births.then_some(o.agents),
        ..Config::default()
    };
    let mut world = World::new(cfg, tx.clone());
    world.genesis();
    world.persist_all();
    let brain = Brain::Mock;
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build()?;
    let wal = wal_path(&o.db);

    // Probe: every 250 ms, push a Flush marker and time its round trip
    // (= queue lag + the commit it rides in), and sample the WAL size.
    let stop = Arc::new(AtomicBool::new(false));
    let probe_samples: Arc<Mutex<Vec<(f64, f64, u64)>>> = Arc::default();
    let probe = {
        let (stop, samples, tx, wal) = (stop.clone(), probe_samples.clone(), tx.clone(), wal.clone());
        let started = Instant::now();
        std::thread::spawn(move || {
            while !stop.load(Relaxed) {
                std::thread::sleep(Duration::from_millis(250));
                let (atx, arx) = std::sync::mpsc::channel();
                let t = Instant::now();
                if tx.send(db::DbMsg::Flush(atx)).is_err() {
                    break;
                }
                let _ = arx.recv_timeout(Duration::from_secs(120));
                samples.lock().unwrap().push((started.elapsed().as_secs_f64(), ms(t.elapsed()), file_len(&wal)));
            }
        })
    };

    let t_start = Instant::now();
    let mut years = Vec::new();
    let mut reads = Vec::new();
    let mut read_threads = Vec::new();
    let (mut tick_ns, mut job_ns, mut ticks, mut jobs_run) = (0u128, 0u128, 0u64, 0u64);
    let mut tick_ms_all: Vec<f64> = Vec::new();
    let mut next_year = 1.0f64;
    let (mut y_tick_ns, mut y_db_ns, mut y_job_ns, mut y_ticks) = (0u128, 0u64, 0u128, 0u64);
    let mut y_wall = Instant::now();
    let mut y_events0 = 1u64;
    let mut y_probe_from = 0usize;
    let mut y_batch_from = 0usize;
    let read_years: Vec<f64> = [1.0, (o.years / 2.0).round(), o.years].into_iter().filter(|y| *y >= 1.0).collect();
    let mut prev_db_ns = 0u64;
    eprintln!("[bench] {} agents, {} sim years, tick {}s x{} → {}", o.agents, o.years, o.tick_secs, o.time_scale, o.db.display());
    while world.year < o.years {
        let t0 = Instant::now();
        let jobs = world.tick(o.tick_secs);
        let dt = t0.elapsed();
        tick_ns += dt.as_nanos();
        y_tick_ns += dt.as_nanos();
        tick_ms_all.push(ms(dt));
        ticks += 1;
        y_ticks += 1;
        let t1 = Instant::now();
        for j in jobs {
            let r = rt.block_on(crate::server::run_job(&brain, &tx, j));
            world.apply(r);
            jobs_run += 1;
        }
        let jd = t1.elapsed().as_nanos();
        job_ns += jd;
        y_job_ns += jd;

        if world.year >= next_year {
            let db_ns = metrics::TICK_DB_NS.load(Relaxed);
            y_db_ns += db_ns - prev_db_ns;
            prev_db_ns = db_ns;
            // Size at the boundary: let the writer drain first.
            let tf = Instant::now();
            writer.flush();
            let drain_ms = ms(tf.elapsed());
            let events = world.next_event - 1;
            let (lags, wals): (Vec<f64>, Vec<u64>) = {
                let s = probe_samples.lock().unwrap();
                let v = &s[y_probe_from.min(s.len())..];
                y_probe_from = s.len();
                (v.iter().map(|x| x.1).collect(), v.iter().map(|x| x.2).collect())
            };
            let mut lags = lags;
            let (mut commits, msgs): (Vec<f64>, u64) = {
                let b = metrics::BATCHES.lock().unwrap();
                let v = &b[y_batch_from.min(b.len())..];
                y_batch_from = b.len();
                (v.iter().map(|x| ms(x.1)).collect(), v.iter().map(|x| x.0 as u64).sum())
            };
            let nb = commits.len();
            let wall = y_wall.elapsed().as_secs_f64();
            let row = json!({
                "year": next_year,
                "alive": world.alive_count(),
                "events_total": events,
                "events_year": events - (y_events0 - 1),
                "db_bytes": file_len(&o.db),
                "wal_bytes": file_len(&wal),
                "wal_max": wals.iter().max().copied().unwrap_or(0),
                "wall_s": wall,
                "events_per_wall_s": (events - (y_events0 - 1)) as f64 / wall,
                "ticks": y_ticks,
                "tick_ms_mean": y_tick_ns as f64 / 1e6 / y_ticks.max(1) as f64,
                "tick_db_ms_mean": y_db_ns as f64 / 1e6 / y_ticks.max(1) as f64,
                "tick_db_share": y_db_ns as f64 / y_tick_ns.max(1) as f64,
                "jobs_ms_total": y_job_ns as f64 / 1e6,
                "batches": nb,
                "msgs": msgs,
                "msgs_per_batch": msgs as f64 / nb.max(1) as f64,
                "commit_p50": pct(&mut commits, 0.5), "commit_p95": pct(&mut commits, 0.95), "commit_p99": pct(&mut commits, 0.99), "commit_max": pct(&mut commits, 1.0),
                "writer_busy_share": commits.iter().sum::<f64>() / 1000.0 / wall,
                "lag_p50": pct(&mut lags, 0.5), "lag_p95": pct(&mut lags, 0.95), "lag_max": pct(&mut lags, 1.0),
                "drain_ms": drain_ms,
            });
            eprintln!("[bench] {}", row);
            years.push(row);
            if read_years.iter().any(|y| (*y - next_year).abs() < 1e-9) {
                let ctx = ReadCtx {
                    year: world.year,
                    agents: world.agents.values().filter(|a| a.alive()).map(|a| a.id).take(50).collect(),
                    places: world.places.iter().map(|p| p.id).collect(),
                };
                let (path, reps, yr) = (o.db.clone(), o.read_reps, next_year);
                // Run while the sim keeps writing, as the HTTP handlers would.
                read_threads.push(std::thread::spawn(move || json!({"year": yr, "queries": read_suite(&path, &ctx, reps)})));
            }
            next_year += 1.0;
            y_tick_ns = 0;
            y_db_ns = 0;
            y_job_ns = 0;
            y_ticks = 0;
            y_events0 = events + 1;
            y_wall = Instant::now();
        }
    }
    for h in read_threads {
        if let Ok(v) = h.join() {
            reads.push(v);
        }
    }
    writer.flush();
    stop.store(true, Relaxed);
    let _ = probe.join();
    let wal_end = file_len(&wal);
    let db_end = file_len(&o.db);
    let bytes: Value = metrics::BYTES.lock().unwrap().iter().map(|(k, (n, b))| (k.clone(), json!({"count": n, "bytes": b}))).collect::<serde_json::Map<_, _>>().into();
    let mut all_commits: Vec<f64> = metrics::BATCHES.lock().unwrap().iter().map(|x| ms(x.1)).collect();
    let mut lags: Vec<f64> = probe_samples.lock().unwrap().iter().map(|x| x.1).collect();
    drop(world);
    writer.shutdown();
    // Checkpoint so dbstat sees everything in the main file.
    if let Ok(c) = db::open(&o.db) {
        let _ = c.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);");
    }
    let sizes = table_sizes(&o.db);
    let result = json!({
        "agents": o.agents, "cap_births": o.cap_births, "years": o.years, "tick_secs": o.tick_secs, "time_scale": o.time_scale, "mock_jobs": o.mock,
        "wall_s": t_start.elapsed().as_secs_f64(),
        "ticks": ticks, "jobs_run": jobs_run,
        "tick_ms_mean": tick_ns as f64 / 1e6 / ticks.max(1) as f64,
        "tick_ms_p95": pct(&mut tick_ms_all.clone(), 0.95), "tick_ms_p99": pct(&mut tick_ms_all, 0.99),
        "tick_db_ms_total": metrics::TICK_DB_NS.load(Relaxed) as f64 / 1e6,
        "jobs_ms_total": job_ns as f64 / 1e6,
        "commit_p50": pct(&mut all_commits, 0.5), "commit_p95": pct(&mut all_commits, 0.95), "commit_p99": pct(&mut all_commits, 0.99),
        "lag_p50": pct(&mut lags, 0.5), "lag_p95": pct(&mut lags, 0.95), "lag_p99": pct(&mut lags, 0.99),
        "db_bytes_end_before_ckpt": db_end, "wal_bytes_end": wal_end,
        "db_bytes_after_ckpt": file_len(&o.db),
        "per_year": years,
        "reads": reads,
        "msg_bytes": bytes,
        "dbstat": sizes,
    });
    let s = serde_json::to_string_pretty(&result)?;
    match &o.out {
        Some(p) => std::fs::write(p, &s)?,
        None => println!("{s}"),
    }
    eprintln!("[bench] done in {:.0}s", t_start.elapsed().as_secs_f64());
    Ok(())
}
