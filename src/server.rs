//! The daemon: tick loop + brain dispatch + HTTP control API (127.0.0.1 only).

use crate::brain::{Brain, BrainRequest};
use crate::db::{self, DbMsg, Writer};
use crate::model::*;
use crate::world::*;
use axum::extract::{Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::{Notify, mpsc};
use tokio::task::JoinHandle;

pub struct ServeOpts {
    pub db_path: PathBuf,
    pub port: u16,
    pub cfg: Config,
    pub mock: bool,
    pub start_paused: bool,
}

#[derive(Clone)]
struct App {
    world: Arc<Mutex<World>>,
    brain: Brain,
    db_tx: std::sync::mpsc::Sender<DbMsg>,
    results: mpsc::UnboundedSender<JobResult>,
    inflight: Arc<Mutex<Vec<JoinHandle<()>>>>,
    db_path: PathBuf,
    shutdown: Arc<Notify>,
    mock: bool,
}

pub async fn serve(opts: ServeOpts) -> anyhow::Result<()> {
    let writer = Writer::start(opts.db_path.clone())?;
    let snap = db::load(&db::open(&opts.db_path)?)?;
    let mut world = World::new(opts.cfg.clone(), writer.tx.clone());
    world.restore(snap);
    if world.is_new() {
        world.genesis();
    } else {
        world.wake_all();
    }
    world.persist_all();
    if opts.start_paused {
        world.sleep_all();
    }

    let brain_dir = opts.db_path.parent().map(|p| p.to_path_buf()).unwrap_or_default().join(".brain-cwd");
    std::fs::create_dir_all(&brain_dir)?;
    let brain = if opts.mock {
        Brain::Mock
    } else {
        Brain::Claude { cwd: brain_dir, timeout: Duration::from_secs(120), max_usd_per_call: 0.25 }
    };

    let (rtx, mut rrx) = mpsc::unbounded_channel::<JobResult>();
    let app = App {
        world: Arc::new(Mutex::new(world)),
        brain,
        db_tx: writer.tx.clone(),
        results: rtx,
        inflight: Arc::new(Mutex::new(Vec::new())),
        db_path: opts.db_path.clone(),
        shutdown: Arc::new(Notify::new()),
        mock: opts.mock,
    };

    // ---- tick loop ----
    let tick_app = app.clone();
    let tick_secs = opts.cfg.tick_secs;
    let ticker = tokio::spawn(async move {
        let mut iv = tokio::time::interval(Duration::from_secs_f64(tick_secs));
        iv.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            iv.tick().await;
            let jobs = {
                let mut w = tick_app.world.lock().unwrap();
                while let Ok(r) = rrx.try_recv() {
                    w.apply(r);
                }
                w.tick(tick_secs)
            };
            for j in jobs {
                tick_app.dispatch(j);
            }
        }
    });

    // ---- http ----
    let router = Router::new()
        .route("/", get(city_page))
        .route("/city", get(city_page))
        .route("/status", get(status))
        .route("/agents", get(agents))
        .route("/agents/{id}", get(agent_detail))
        .route("/events", get(events))
        .route("/events/{id}", get(event_detail))
        .route("/search", get(city_search))
        .route("/map/events", get(map_events))
        .route("/map/traffic", get(map_traffic))
        .route("/conversations", get(conversations))
        .route("/places", get(places))
        .route("/businesses", get(businesses))
        .route("/research", get(research))
        .route("/shops", get(shops))
        .route("/products", get(products))
        .route("/spawn", post(spawn))
        .route("/pause", post(pause))
        .route("/resume", post(resume))
        .route("/stop", post(stop))
        .route("/smite/{id}", post(smite))
        .route("/bless/{id}", post(bless))
        .route("/whisper", post(whisper))
        .route("/civic", get(civic))
        .route("/sell/{place}", post(sell))
        .route("/family/{id}", get(family))
        .route("/families", get(families))
        .route("/bank", get(bank))
        .route("/court", get(court))
        .route("/police", get(police))
        .route("/utilities", get(utilities))
        .route("/land_prices", get(land_prices))
        .route("/mountains", get(mountains))
        .route("/growth", get(growth))
        .route("/market", get(market))
        .route("/gdp", get(gdp))
        .route("/transit", get(transit))
        .route("/trade", get(trade))
        .route("/mill", get(mill))
        .route("/rehab", get(rehab))
        .route("/education", get(education))
        .route("/politics", get(politics))
        .route("/budget", get(budget))
        .route("/place/{id}", get(place_detail))
        .route("/place/{id}/timeline", get(place_timeline))
        .route("/business/{id}", get(business_detail))
        .route("/school", get(school))
        .route("/school/hire", post(hire_teacher))
        .route("/school/hire_best", post(hire_best_teacher))
        .route("/school/recruit", post(recruit_teachers))
        .route("/school/release_weak", post(release_weak_teachers))
        .route("/growth_plan", get(growth_plan).post(set_growth_plan))
        .route("/airport_buyout", post(airport_buyout))
        .route("/airport_bonds", post(airport_bonds))
        .route("/election", get(election))
        .route("/techlab", get(techlab))
        .route("/ventures", get(ventures))
        .route("/wealth", get(wealth))
        .route("/estate/redo", post(redo_estate))
        .with_state(app.clone());
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", opts.port)).await?;
    println!(
        "Eden is alive on http://127.0.0.1:{}  (db: {}, brain: {}, time-scale: {}x)",
        opts.port,
        opts.db_path.display(),
        if opts.mock { "mock" } else { "claude CLI" },
        opts.cfg.time_scale
    );
    println!("Ctrl-C or `playground stop` puts everyone to sleep and saves the world.");

    let sd = app.shutdown.clone();
    let server = axum::serve(listener, router).with_graceful_shutdown(async move {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {},
            _ = sd.notified() => {},
        }
    });
    server.await?;

    // ---- graceful sleep ----
    ticker.abort();
    app.abort_inflight();
    {
        let mut w = app.world.lock().unwrap();
        w.sleep_all();
    }
    writer.shutdown();
    println!("Eden sleeps. Everything is saved.");
    Ok(())
}

/// Run one brain job (logging its LLM calls) and return the result to apply.
pub async fn run_job(brain: &Brain, db_tx: &std::sync::mpsc::Sender<DbMsg>, job: Job) -> JobResult {
    match job {
        Job::Convo(job) => {
            let oa = brain
                .think(BrainRequest {
                    agent_id: job.a,
                    tier: job.tier_a,
                    capability: job.cap_a,
                    purpose: "talk_open".into(),
                    system: job.system_a.clone(),
                    prompt: job.prompt_a.clone(),
                })
                .await;
            let mut tokens = oa.record.input_tokens + oa.record.output_tokens;
            let _ = db_tx.send(DbMsg::Llm(Box::new(oa.record)));
            let mut rb = None;
            if let Some(ra) = &oa.reply {
                let prompt = job
                    .prompt_b_template
                    .replace("{A_SAID}", &ra.say)
                    .replace("{A_INTENT}", World::intent_hint(&ra.intent));
                let ob = brain
                    .think(BrainRequest {
                        agent_id: job.b,
                        tier: job.tier_b,
                        capability: job.cap_b,
                        purpose: format!("talk_reply:{}", ra.intent),
                        system: job.system_b.clone(),
                        prompt,
                    })
                    .await;
                tokens += ob.record.input_tokens + ob.record.output_tokens;
                let _ = db_tx.send(DbMsg::Llm(Box::new(ob.record)));
                rb = ob.reply;
            }
            JobResult::Convo { job, a: oa.reply, b: rb, tokens }
        }
        Job::Research(job) => {
            let purpose = match job.stage {
                Stage::Choose => "research_choose".to_string(),
                Stage::Note(n) => format!("research_note:{n}"),
                Stage::Result(ok) => format!("research_result:{}", if ok { "success" } else { "failure" }),
            };
            let o = brain
                .think(BrainRequest {
                    agent_id: job.agent,
                    tier: job.tier,
                    capability: job.cap,
                    purpose,
                    system: job.system.clone(),
                    prompt: job.prompt.clone(),
                })
                .await;
            let tokens = o.record.input_tokens + o.record.output_tokens;
            let _ = db_tx.send(DbMsg::Llm(Box::new(o.record)));
            JobResult::Research { job, reply: o.reply, tokens }
        }
        Job::Dream(job) => {
            let o = brain
                .think(BrainRequest {
                    agent_id: job.agent,
                    tier: job.tier,
                    capability: job.cap,
                    purpose: "dream_venture".into(),
                    system: job.system.clone(),
                    prompt: job.prompt.clone(),
                })
                .await;
            let tokens = o.record.input_tokens + o.record.output_tokens;
            let _ = db_tx.send(DbMsg::Llm(Box::new(o.record)));
            JobResult::Dream { job, reply: o.reply, tokens }
        }
        Job::Whisper(job) => {
            let o = brain
                .think(BrainRequest {
                    agent_id: job.agent,
                    tier: job.tier,
                    capability: job.cap,
                    purpose: "god_whisper".into(),
                    system: job.system.clone(),
                    prompt: job.prompt.clone(),
                })
                .await;
            let tokens = o.record.input_tokens + o.record.output_tokens;
            let _ = db_tx.send(DbMsg::Llm(Box::new(o.record)));
            JobResult::Whisper { job, reply: o.reply, tokens }
        }
    }
}

impl App {
    fn dispatch(&self, job: Job) {
        let brain = self.brain.clone();
        let db_tx = self.db_tx.clone();
        let results = self.results.clone();
        let h = tokio::spawn(async move {
            let _ = results.send(run_job(&brain, &db_tx, job).await);
        });
        let mut v = self.inflight.lock().unwrap();
        v.retain(|h| !h.is_finished());
        v.push(h);
    }

    /// Kill every running `claude` subprocess (kill_on_drop) — sleeping minds use no tokens.
    fn abort_inflight(&self) {
        let mut v = self.inflight.lock().unwrap();
        for h in v.drain(..) {
            h.abort();
        }
    }
}

type R = Json<Value>;

fn err(msg: impl ToString) -> R {
    Json(json!({"ok": false, "error": msg.to_string()}))
}

async fn status(State(app): State<App>) -> R {
    let (base, ) = {
        let w = app.world.lock().unwrap();
        let alive = w.agents.values().filter(|a| a.status == Status::Alive).count();
        let asleep = w.agents.values().filter(|a| a.status == Status::Asleep).count();
        let dead = w.agents.values().filter(|a| a.status == Status::Dead).count();
        let count_tier = |t: Tier| w.agents.values().filter(|a| a.alive() && a.tier == t).count();
        let married = w.rels.values().filter(|r| r.bond == Bond::Married).count();
        let dating = w.rels.values().filter(|r| r.bond == Bond::Dating || r.bond == Bond::Engaged).count();
        (json!({
            "ok": true,
            "year": w.year,
            "paused": w.paused,
            "brain": if app.mock { "mock" } else { "claude" },
            "time_scale": w.cfg.time_scale,
            "population": {"alive": alive, "asleep": asleep, "dead": dead, "max": w.cfg.max_population},
            "tiers": {"haiku": count_tier(Tier::Haiku), "sonnet": count_tier(Tier::Sonnet), "opus": count_tier(Tier::Opus), "fable": count_tier(Tier::Fable)},
            "couples": {"married": married, "dating_or_engaged": dating},
            "businesses_open": w.businesses.values().filter(|b| !b.closed).count(),
            "research": {"active": w.projects.values().filter(|p| p.status == ProjectStatus::Active).count(),
                         "discoveries": w.projects.values().filter(|p| p.status == ProjectStatus::Succeeded).count(),
                         "failed": w.projects.values().filter(|p| p.status == ProjectStatus::Failed).count()},
            "events": w.next_event - 1,
            "river": w.river_state().map(|(p, word)| json!({"pollution": p, "state": word, "ice": w.ice_state()})),
            "air": {"aqi": w.air_state().0, "band": w.air_state().1},
            "rainy": w.is_rainy(), "season": w.season(), "weekday": WEEKDAYS[w.weekday()], "weekend": w.is_weekend(),
            "mayor": w.civic.mayor.map(|m| w.agents.get(&m).map(|a| a.name.clone()).unwrap_or_default()),
            "treasury": w.civic.treasury,
            "next_festival": w.upcoming_festivals().first().map(|(n, y)| json!({"name": n, "year": y})),
            "pregnant": w.agents.values().filter(|a| a.alive() && a.pregnancy_known).count(),
            "restaurants": w.restaurants().len(),
            "bank": {"deposits": w.bank.total_deposits(), "lent": w.bank.total_lent(), "reserves": w.bank.reserves()},
            "llm": {"in_flight": w.llm_in_flight, "calls_last_hour": w.llm_window.len(), "per_hour_cap": w.cfg.llm_calls_per_hour,
                    "tokens_used": w.tokens_used, "token_budget": w.cfg.token_budget, "enabled": w.cfg.llm_enabled},
        }),)
    };
    let path = app.db_path.clone();
    let stats = tokio::task::spawn_blocking(move || db::open(&path).and_then(|c| db::llm_stats(&c))).await.ok().and_then(|r| r.ok());
    let mut base = base;
    base["llm"]["db"] = serde_json::to_value(stats.unwrap_or_default()).unwrap();
    Json(base)
}

#[derive(Deserialize)]
struct AgentsQ {
    #[serde(default)]
    all: bool,
}

async fn agents(State(app): State<App>, Query(q): Query<AgentsQ>) -> R {
    let w = app.world.lock().unwrap();
    let list: Vec<Value> = w
        .agents
        .values()
        .filter(|a| q.all || a.status != Status::Dead)
        .map(|a| {
            json!({
                "id": a.id, "name": a.name, "gender": a.gender, "tier": a.tier, "capability": a.capability,
                "age": a.age_years, "lifespan": a.lifespan_years, "status": a.status, "mood": a.mood, "health": a.health,
                "money": a.money, "activity": a.activity, "home": a.home, "workplace": a.workplace, "place": w.places.get(a.location as usize).map(|p| p.name.clone()),
                "partner": a.partner.and_then(|p| w.agents.get(&p)).map(|p| p.name.clone()),
                "spouse": a.spouse.and_then(|p| w.agents.get(&p)).map(|p| p.name.clone()),
                "children": a.children.len(), "business": a.business.and_then(|b| w.businesses.get(&b)).map(|b| b.name.clone()),
                "generation": a.generation, "heartbreaks": a.heartbreaks, "busy": a.busy, "cause_of_death": a.cause_of_death, "emotion": a.emotion, "affair": a.affair.is_some(), "karma": a.karma, "title": w.job_title(a.id),
                "talents": w.best_talents(a.id, 3), "pregnant": a.pregnancy_known, "crisis": w.in_crisis(a.id), "satisfaction": w.job_satisfaction(a.id), "savings": w.savings_of(a.id), "debt": w.debt_of(a.id),
                "temperament": w.temperament(a.id), "commute": w.commute_json(a.id), "parents": a.parents, "kids": a.children,
            })
        })
        .collect();
    Json(json!({"ok": true, "agents": list}))
}

async fn agent_detail(State(app): State<App>, Path(id): Path<u64>) -> R {
    let base = {
        let w = app.world.lock().unwrap();
        let Some(a) = w.agents.get(&id) else { return err("no such agent") };
        let rels: Vec<Value> = w
            .rels
            .values()
            .filter(|r| r.a == id || r.b == id)
            .map(|r| {
                let other = if r.a == id { r.b } else { r.a };
                json!({"with": other, "name": w.agents.get(&other).map(|o| o.name.clone()), "bond": r.bond,
                       "affinity": r.affinity, "romance": r.romance, "trust": r.trust, "interactions": r.interactions})
            })
            .collect();
        let project = a.project.and_then(|p| w.projects.get(&p)).map(|p| project_json(&w, p));
        let past: Vec<Value> = w.projects.values().filter(|p| p.status != ProjectStatus::Active && (p.lead == id || p.collaborators.contains(&id))).map(|p| project_json(&w, p)).collect();
        json!({"ok": true, "agent": a, "place": w.places.get(a.location as usize).map(|p| p.name.clone()), "relationships": rels, "project": project, "past_projects": past,
            "daily_pay": if a.business.is_some() { 0.0 } else { crate::world::job_pay(a.workplace.and_then(|p| w.places.get(p as usize)).map(|p| p.kind), a) * crate::world::rank_pay_mult(a.job_rank) * w.tech.wage_mult() },
            "job": a.workplace.and_then(|p| w.places.get(p as usize)).map(|p| p.name.clone()),
            "title": w.job_title(id),
            "dreams": w.dreams(id).iter().map(|(d, ok)| json!({"dream": d, "achieved": ok})).collect::<Vec<_>>(),
            "talents": w.best_talents(id, 11), "temperament": w.temperament(id), "satisfaction": w.job_satisfaction(id),
            "crisis": w.in_crisis(id), "cycle": w.cycle_phase(id), "pregnancy_weeks": if a.pregnancy_known { w.pregnancy_weeks(id) } else { None },
            "jealousy": a.jealousy.iter().map(|(k, (v, why))| json!({"of": w.agents.get(k).map(|x| x.name.clone()), "strength": v, "why": why})).collect::<Vec<_>>(),
            "grudges": a.grudges.iter().map(|(k, (v, why))| json!({"against": w.agents.get(k).map(|x| x.name.clone()), "strength": v, "why": why})).collect::<Vec<_>>(),
            "owns": w.owned_by(id).iter().map(|p| w.places.get(*p as usize).map(|x| x.name.clone())).collect::<Vec<_>>(),
            "savings": w.savings_of(id), "accounts": w.accounts_of(id).iter().map(|(b, x)| json!({"bank": b, "balance": x})).collect::<Vec<_>>(), "debt": w.debt_of(id), "locked": w.child_trust_of(id),
            "loans": w.bank.loans.iter().filter(|l| l.borrower == id).collect::<Vec<_>>(),
            "alimony": w.alimony_of(id), "business_income": w.business_income(id), "deals": w.deals_of(id), "custody": w.custody_of(id), "court": w.court_of(id), "politics": w.politics_of(id), "education": w.education_of(id), "stocks": w.stocks_of(id), "commute": w.commute_json(id),
            "family": w.tree_lines(id)})
    };
    let path = app.db_path.clone();
    let (evs, top) = tokio::task::spawn_blocking(move || {
        let c = db::open(&path).ok();
        let evs = c.as_ref().and_then(|c| db::agent_events(c, id, 40).ok()).unwrap_or_default();
        let top = c.as_ref().and_then(|c| db::shop_items(c, None, Some(id), 6).ok()).unwrap_or_default();
        (evs, top)
    })
    .await
    .unwrap_or_default();
    let mut base = base;
    base["events"] = serde_json::to_value(evs).unwrap();
    base["top_items"] = json!(top.iter().map(|(n, q, p)| json!({"item": n, "qty": q, "spent": p})).collect::<Vec<_>>());
    Json(base)
}

#[derive(Deserialize)]
struct EventsQ {
    #[serde(default)]
    since: u64,
    #[serde(default = "default_limit")]
    limit: usize,
    #[serde(default)]
    kinds: Option<String>,
}
fn default_limit() -> usize {
    100
}

async fn events(State(app): State<App>, Query(q): Query<EventsQ>) -> R {
    if let Some(k) = q.kinds.clone() {
        let kinds: Vec<String> = k.split(',').map(|s| s.trim().to_string()).collect();
        let path = app.db_path.clone();
        let lim = q.limit.min(1000) as u32;
        let v = tokio::task::spawn_blocking(move || db::open(&path).and_then(|c| db::events_of_kinds(&c, &kinds, lim))).await.ok().and_then(|r| r.ok()).unwrap_or_default();
        return Json(json!({"ok": true, "events": v}));
    }
    let w = app.world.lock().unwrap();
    let mut v: Vec<&Event> = w.feed.iter().filter(|e| e.id > q.since).collect();
    if v.len() > q.limit {
        v = v.split_off(v.len() - q.limit);
    }
    Json(json!({"ok": true, "events": v}))
}

async fn event_detail(State(app): State<App>, Path(id): Path<u64>) -> R {
    if let Some(event) = app.world.lock().unwrap().feed.iter().find(|event| event.id == id) {
        return Json(json!({"ok": true, "event": event}));
    }
    let path = app.db_path.clone();
    match tokio::task::spawn_blocking(move || db::open(&path).and_then(|conn| db::event_by_id(&conn, id))).await {
        Ok(Ok(event)) => Json(json!({"ok": true, "event": event})),
        Ok(Err(error)) if error.downcast_ref::<rusqlite::Error>().is_some_and(|cause| matches!(cause, rusqlite::Error::QueryReturnedNoRows)) => err("no such event"),
        Ok(Err(error)) => err(error.to_string()),
        Err(error) => err(error.to_string()),
    }
}

#[derive(Deserialize)]
struct SearchQ {
    q: String,
}

async fn city_search(State(app): State<App>, Query(q): Query<SearchQ>) -> R {
    let needle: String = q.q.trim().to_lowercase().chars().take(120).collect();
    if needle.chars().count() < 2 {
        return Json(json!({"ok": true, "people": [], "places": [], "events": []}));
    }
    let (people, places, person_ids, place_ids) = {
        let w = app.world.lock().unwrap();
        let mut places: Vec<_> = w.places.iter().filter_map(|place| {
            let role = w.place_role(place.id);
            let name = place.name.to_lowercase();
            (name.contains(&needle) || role.replace('_', " ").contains(&needle))
                .then_some((name != needle, name, place, role))
        }).collect();
        places.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
        let place_ids: Vec<_> = places.iter().map(|entry| entry.2.id).collect();
        let mut people: Vec<_> = w.agents.values().filter_map(|agent| {
            let name = agent.name.to_lowercase();
            let title = w.job_title(agent.id);
            let matches_name = name.contains(&needle);
            let works_here = agent.workplace.is_some_and(|id| place_ids.contains(&id));
            (matches_name || works_here || title.as_ref().is_some_and(|title| title.to_lowercase().contains(&needle)))
                .then_some((name != needle, !matches_name, name, agent, title))
        }).collect();
        people.sort_by(|a, b| (&a.0, &a.1, &a.2).cmp(&(&b.0, &b.1, &b.2)));
        let person_ids: Vec<_> = people.iter().filter(|entry| !entry.1).map(|entry| entry.3.id).collect();
        let people: Vec<_> = people.into_iter().take(12).map(|(_, _, _, agent, title)| {
            json!({"id": agent.id, "name": agent.name, "title": title, "status": agent.status,
                   "workplace": agent.workplace.and_then(|id| w.places.get(id as usize)).map(|place| &place.name)})
        }).collect();
        let places: Vec<_> = places.into_iter().take(12).map(|(_, _, place, role)| {
            json!({"id": place.id, "name": place.name, "role": role})
        }).collect();
        (people, places, person_ids, place_ids)
    };
    let path = app.db_path.clone();
    match tokio::task::spawn_blocking(move || db::open(&path).and_then(|conn| db::search_events(&conn, &needle, &person_ids, &place_ids))).await {
        Ok(Ok(events)) => Json(json!({"ok": true, "people": people, "places": places, "events": events})),
        Ok(Err(error)) => err(error.to_string()),
        Err(error) => err(error.to_string()),
    }
}

#[derive(Deserialize)]
struct MapEventsQ {
    #[serde(default)]
    day: u32,
    quarter: Option<usize>,
}

async fn map_events(State(app): State<App>, Query(q): Query<MapEventsQ>) -> R {
    let (year, places) = {
        let w = app.world.lock().unwrap();
        let places: Option<Vec<u32>> = q.quarter.map(|quarter| {
            w.quarter_map().into_iter().filter_map(|(place, id)| (id == quarter).then_some(place)).collect()
        });
        (w.year, places)
    };
    let end = year - f64::from(q.day.min(30)) / 365.0;
    let start = end - if places.is_some() { 7.0 } else { 3.0 } / 365.0;
    let path = app.db_path.clone();
    match tokio::task::spawn_blocking(move || db::open(&path).and_then(|conn| db::map_events(&conn, start, end, places.as_deref()))).await {
        Ok(Ok(events)) => Json(json!({"ok": true, "events": events, "start": start, "end": end})),
        Ok(Err(error)) => err(error.to_string()),
        Err(error) => err(error.to_string()),
    }
}

async fn map_traffic(State(app): State<App>) -> R {
    let since = app.world.lock().unwrap().year - 1.0 / 365.0;
    let path = app.db_path.clone();
    match tokio::task::spawn_blocking(move || db::open(&path).and_then(|conn| db::recent_arrival_counts(&conn, since))).await {
        Ok(Ok(counts)) => Json(json!({"ok": true, "arrivals": counts})),
        Ok(Err(error)) => err(error.to_string()),
        Err(error) => err(error.to_string()),
    }
}

#[derive(Deserialize)]
struct TimelineQ {
    #[serde(default)]
    activity: bool,
}

async fn place_timeline(State(app): State<App>, Path(id): Path<u32>, Query(q): Query<TimelineQ>) -> R {
    if !app.world.lock().unwrap().places.get(id as usize).is_some_and(|place| place.id == id) {
        return err("no such place");
    }
    let path = app.db_path.clone();
    match tokio::task::spawn_blocking(move || db::open(&path).and_then(|conn| db::place_timeline(&conn, id, q.activity))).await {
        Ok(Ok(events)) => Json(json!({"ok": true, "events": events})),
        Ok(Err(error)) => err(error.to_string()),
        Err(error) => err(error.to_string()),
    }
}

/// Every conversation ever logged, straight from the database (the in-memory
/// feed only keeps the last few hundred events, mostly activity).
async fn conversations(State(app): State<App>, Query(q): Query<EventsQ>) -> R {
    let path = app.db_path.clone();
    let out = tokio::task::spawn_blocking(move || db::open(&path).and_then(|c| db::conversations(&c, q.since, q.limit as u32))).await;
    match out {
        Ok(Ok(v)) => Json(json!({"ok": true, "events": v})),
        Ok(Err(e)) => err(e),
        Err(e) => err(e),
    }
}

/// The 3D city in the browser. Read from disk when the server runs from the
/// project folder, so the page can be edited without a rebuild.
async fn city_page() -> axum::response::Html<String> {
    axum::response::Html(std::fs::read_to_string("web/city.html").unwrap_or_else(|_| include_str!("../web/city.html").to_string()))
}

async fn places(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v: Vec<Value> = w
        .places
        .iter()
        .filter(|p| !w.civic.ventures.merged_places.contains(&p.id))
        .map(|p| {
            let here: Vec<Value> = w
                .agents
                .values()
                .filter(|a| a.status != Status::Dead && a.location == p.id)
                .map(|a| json!({"id": a.id, "name": a.name, "gender": a.gender, "tier": a.tier, "activity": a.activity,
                                "status": a.status, "mood": a.mood, "age": a.age_years, "busy": a.busy, "emotion": a.emotion}))
                .collect();
            let mut here = here;
            here.sort_by_key(|h| h["id"].as_u64().unwrap_or(0));
            let residents = w.agents.values().filter(|a| a.status != Status::Dead && a.home == p.id).count();
            let graves = if p.kind == PlaceKind::Cemetery { w.agents.values().filter(|a| a.status == Status::Dead).count() } else { 0 };
            let business = w.businesses.values().find(|b| b.place == p.id).map(|b| json!({"name": b.name, "pitch": b.pitch, "funds": b.funds, "closed": b.closed}));
            let (badge, trend, money) = w.place_badge(p.id);
            let mood = if here.is_empty() { None } else { Some(here.iter().filter_map(|h| h["mood"].as_f64()).sum::<f64>() / here.len() as f64) };
            json!({"id": p.id, "name": p.name, "kind": p.kind, "role": w.place_role(p.id), "here": here, "residents": residents, "graves": graves, "business": business,
                   "badge": badge, "trend": trend, "money": money, "mood": mood, "site": w.site_json(p.id),
                   "airport": w.airport_at(p.id).map(|(r, t)| json!({"runways": r, "terminals": t}))})
        })
        .collect();
    // The quarter each place stands in: worked out here, once, for every map that draws the town.
    let quarters = w.quarter_map();
    for p in v.iter_mut() {
        let id = p["id"].as_u64().unwrap_or(0) as u32;
        p["quarter"] = json!(quarters.get(&id).copied().unwrap_or(7));
        p["power"] = json!(!w.blacked_out(id, &quarters));
        p["water"] = json!(!w.dried_up(id, &quarters));
        p["rubbish"] = json!(w.rubbish_days(id, &quarters));
        p["land_price"] = json!(w.land_price_at(quarters.get(&id).copied().unwrap_or(7)));
        p["fire"] = w.burning(id).map(|f| json!({"contained": f.contained, "severity": f.severity})).unwrap_or(Value::Null);
    }
    let river = w.river_state().map(|(p, word)| json!({"pollution": p, "state": word, "ice": w.ice_state()}));
    let (aqi, band) = w.air_state();
    Json(json!({"ok": true, "places": v, "quarters": crate::quarters::NAMES, "river": river, "air": {"aqi": aqi, "band": band}}))
}

fn project_json(w: &World, p: &Project) -> Value {
    let name = |id: u64| w.agents.get(&id).map(|a| a.name.clone()).unwrap_or_default();
    json!({
        "id": p.id, "title": p.title, "question": p.question, "approach": p.approach, "field": p.field,
        "lead": p.lead, "lead_name": name(p.lead),
        "collaborators": p.collaborators.iter().map(|c| json!({"id": c, "name": name(*c)})).collect::<Vec<_>>(),
        "progress": p.progress, "status": p.status, "notes": p.notes, "discovery": p.discovery, "summary": p.summary,
        "started_year": p.started_year, "finished_year": p.finished_year, "thinking": p.awaiting,
    })
}

async fn research(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut projects: Vec<&Project> = w.projects.values().collect();
    projects.sort_by_key(|p| (p.status != ProjectStatus::Active, std::cmp::Reverse(p.id)));
    let fields = [Field::Medicine, Field::Food, Field::Energy, Field::Transport, Field::Knowledge, Field::Society, Field::Faith];
    let tech: Vec<Value> = fields.iter().map(|f| json!({"field": f, "level": w.tech.level(*f), "effect": f.effect()})).collect();
    Json(json!({"ok": true, "projects": projects.iter().map(|p| project_json(&w, p)).collect::<Vec<_>>(), "tech": tech, "lab": w.lab_json()}))
}

async fn products(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let nm = |id: AgentId| w.agents.get(&id).map(|a| a.name.clone()).unwrap_or_else(|| format!("#{id}"));
    let v: Vec<Value> = w
        .products
        .values()
        .map(|p| {
            let b = p.business.and_then(|b| w.businesses.get(&b));
            json!({"id": p.id, "name": p.name, "field": p.field, "discovery": p.discovery, "blurb": p.blurb,
                   "inventors": p.inventors.iter().map(|i| nm(*i)).collect::<Vec<_>>(),
                   "business": b.map(|b| b.name.clone()), "business_place": b.map(|b| b.place),
                   "maker": b.and_then(|b| b.founders.first().map(|f| nm(*f))), "open": b.map(|b| !b.closed).unwrap_or(false),
                   "funds": b.map(|b| b.funds), "exclusive_until": p.exclusive_until, "open_licence": p.open_licence, "copy_of": p.original, "price": p.price, "unit_cost": p.unit_cost, "units_sold": p.units_sold,
                   "revenue": p.revenue, "royalties": p.royalties, "contract": p.contract, "contract_income": p.contract_income,
                   "launched_year": p.launched_year})
        })
        .collect();
    Json(json!({"ok": true, "products": v}))
}

async fn shops(State(app): State<App>) -> R {
    let stores: Vec<(u32, String, f64, usize)> = {
        let w = app.world.lock().unwrap();
        w.places
            .iter()
            .filter(|p| p.kind == PlaceKind::Supermarket)
            .map(|p| (p.id, p.name.clone(), w.store_revenue.get(&p.id).copied().unwrap_or(0.0),
                      w.agents.values().filter(|a| a.alive() && a.fav_store == Some(p.id)).count()))
            .collect()
    };
    let path = app.db_path.clone();
    let out = tokio::task::spawn_blocking(move || -> anyhow::Result<Value> {
        let c = db::open(&path)?;
        // One pass over recent purchases, split by store here.
        let rows = db::recent_items_by_place(&c)?;
        let top = |filter: &dyn Fn(Option<i64>) -> bool, n: usize| -> Vec<(String, i64, f64)> {
            let mut m: std::collections::BTreeMap<String, (i64, f64)> = std::collections::BTreeMap::new();
            for (_, item, q, p) in rows.iter().filter(|r| filter(r.0)) {
                let e = m.entry(item.clone()).or_default();
                e.0 += q;
                e.1 += p;
            }
            let mut v: Vec<(String, i64, f64)> = m.into_iter().map(|(k, (q, p))| (k, q, p)).collect();
            v.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.total_cmp(&a.2)));
            v.truncate(n);
            v
        };
        let mut v = Vec::new();
        for (id, name, revenue, regulars) in stores {
            let t = top(&|pl| pl == Some(id as i64), 12);
            v.push(json!({"id": id, "name": name, "revenue": revenue, "regulars": regulars,
                "top_items": t.iter().map(|(n, q, p)| json!({"item": n, "qty": q, "spent": p})).collect::<Vec<_>>()}));
        }
        let all = top(&|_| true, 50);
        Ok(json!({"ok": true, "stores": v, "items": all.iter().map(|(n, q, p)| json!({"item": n, "qty": q, "spent": p})).collect::<Vec<_>>()}))
    })
    .await;
    match out {
        Ok(Ok(v)) => Json(v),
        Ok(Err(e)) => err(e),
        Err(e) => err(e),
    }
}

async fn businesses(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let list: Vec<_> = w
        .businesses
        .values()
        .map(|b| {
            let mut v = json!(b);
            v["owners"] = json!(b.founders.iter().map(|f| w.agents.get(f).map(|a| a.name.clone())).collect::<Vec<_>>());
            v["value"] = json!(w.company_value(b.id));
            v["for_sale"] = json!(w.civic.company_sales.get(&b.id).map(|l| l.price));
            v
        })
        .collect();
    Json(json!({"ok": true, "businesses": list}))
}

async fn spawn(State(app): State<App>, body: Option<Json<SpawnRequest>>) -> R {
    let req = body.map(|b| b.0).unwrap_or_default();
    let mut w = app.world.lock().unwrap();
    match w.spawn(GOD_ID, req) {
        Some(id) => Json(json!({"ok": true, "agent": w.agents.get(&id)})),
        None => err("population cap reached"),
    }
}

async fn pause(State(app): State<App>) -> R {
    app.abort_inflight();
    let mut w = app.world.lock().unwrap();
    if !w.paused {
        w.sleep_all();
    }
    Json(json!({"ok": true, "paused": true}))
}

async fn resume(State(app): State<App>) -> R {
    let mut w = app.world.lock().unwrap();
    if w.paused {
        w.wake_all();
    }
    Json(json!({"ok": true, "paused": false}))
}

async fn stop(State(app): State<App>) -> R {
    app.shutdown.notify_one();
    Json(json!({"ok": true, "stopping": true}))
}

async fn smite(State(app): State<App>, Path(id): Path<u64>) -> R {
    let mut w = app.world.lock().unwrap();
    match w.smite(id) {
        Ok(()) => Json(json!({"ok": true})),
        Err(e) => err(e),
    }
}

async fn bless(State(app): State<App>, Path(id): Path<u64>) -> R {
    let mut w = app.world.lock().unwrap();
    match w.bless(id) {
        Ok(()) => Json(json!({"ok": true})),
        Err(e) => err(e),
    }
}

#[derive(Deserialize)]
struct WhisperReq {
    agent_id: Option<u64>,
    message: String,
}

async fn whisper(State(app): State<App>, Json(req): Json<WhisperReq>) -> R {
    let job = {
        let mut w = app.world.lock().unwrap();
        let id = match req.agent_id {
            Some(id) => id,
            None => {
                let alive: Vec<u64> = w.agents.values().filter(|a| a.status == Status::Alive && !a.busy).map(|a| a.id).collect();
                if alive.is_empty() {
                    return err("nobody is awake to hear you");
                }
                alive[rand::random_range(0..alive.len())]
            }
        };
        match w.whisper(id, req.message) {
            Ok(j) => j,
            Err(e) => return err(e),
        }
    };
    let id = job.agent;
    app.dispatch(Job::Whisper(job));
    Json(json!({"ok": true, "agent_id": id, "note": "they will answer shortly; watch the event feed"}))
}

async fn civic(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let nm = |id: AgentId| w.agents.get(&id).map(|a| a.name.clone()).unwrap_or_default();
    let shops: Vec<Value> = w
        .places
        .iter()
        .filter(|p| crate::world::civic_sale_price(p.kind).is_some())
        .map(|p| {
            let staff: Vec<String> = w.agents.values().filter(|a| a.alive() && a.workplace == Some(p.id)).map(|a| a.name.clone()).collect();
            let lease = w.civic.leases.get(&p.id);
            json!({"id": p.id, "name": p.name, "kind": p.kind, "owner": w.owner_of(p.id).map(nm), "for_sale": w.civic.for_sale.contains(&p.id),
                   "tenant": lease.map(|l| nm(l.tenant)), "rent": lease.map(|l| l.rent), "lease_until": lease.map(|l| l.until),
                   "price": w.shop_price(p.id), "takings": w.store_revenue.get(&p.id).copied().unwrap_or(0.0),
                   "owner_income": w.civic.owner_income.get(&p.id).copied().unwrap_or(0.0), "staff": staff, "cuisine": w.cuisine_of(p.id)})
        })
        .collect();
    let c = &w.civic;
    Json(json!({"ok": true,
        "mayor": c.mayor.map(nm), "mayor_since": c.mayor_since, "policy": c.policy, "policy_label": c.policy.as_deref().map(policy_label),
        "approval": c.approval, "treasury": c.treasury, "next_election": c.next_election, "clerk": c.clerk.map(nm),
        "candidates": c.candidates.iter().map(|k| json!({"name": nm(k.id), "policy": k.policy, "slogan": k.slogan})).collect::<Vec<_>>(),
        "court": w.court_json(),
        "politics": w.politics_json(),
        "company_sales": c.company_sales.iter().map(|(b, l)| json!({"business": w.businesses.get(b).map(|x| x.name.clone()), "seller": nm(l.seller), "price": l.price, "since": l.since, "why": l.why})).collect::<Vec<_>>(),
        "alimony": c.alimony.iter().map(|o| json!({"payer": nm(o.payer), "payee": nm(o.payee), "daily": o.daily, "from": o.from, "until": o.until, "paid": o.paid, "arrears": o.arrears})).collect::<Vec<_>>(),
        "past_mayors": c.past_mayors.iter().map(|(m, a, b)| json!({"name": nm(*m), "from": a, "to": b})).collect::<Vec<_>>(),
        "shops": shops,
        "ads": c.ads.iter().filter(|(_, u)| **u > w.year).map(|(b, u)| json!({"business": w.businesses.get(b).map(|x| x.name.clone()), "until": u})).collect::<Vec<_>>(),
        "weekday": WEEKDAYS[w.weekday()], "weekend": w.is_weekend(),
        "festivals": w.upcoming_festivals().iter().map(|(n, y)| json!({"name": n, "year": y})).collect::<Vec<_>>(),
        "cuisines_open": w.restaurants().iter().filter_map(|r| w.cuisine_of(*r)).collect::<Vec<_>>(),
        "cuisines_all": CUISINES.iter().map(|c| c.0).collect::<Vec<_>>(),
    }))
}

async fn sell(State(app): State<App>, Path(place): Path<String>) -> R {
    let mut w = app.world.lock().unwrap();
    let id = place.parse::<u32>().ok().or_else(|| {
        let q = place.to_lowercase();
        w.places.iter().find(|p| p.name.to_lowercase().contains(&q)).map(|p| p.id)
    });
    let Some(id) = id else { return err("no such place") };
    // A company's premises: sell the company itself.
    if let Some(bid) = w.businesses.values().find(|b| b.place == id && !b.closed).map(|b| b.id) {
        return match w.list_company_for_sale(bid) {
            Ok(m) => Json(json!({"ok": true, "result": m})),
            Err(e) => err(e),
        };
    }
    match w.list_for_sale(id) {
        Ok(m) => Json(json!({"ok": true, "result": m})),
        Err(e) => err(e),
    }
}

async fn budget(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.budget_rca();
    v["ok"] = json!(true);
    Json(v)
}

async fn politics(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.politics_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn education(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.education_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn place_detail(State(app): State<App>, Path(id): Path<u32>) -> R {
    let mut v = {
        let w = app.world.lock().unwrap();
        w.place_interior_json(id)
    };
    if v.is_null() {
        return err("no such place");
    }
    let path = app.db_path.clone();
    let evs = tokio::task::spawn_blocking(move || db::open(&path).and_then(|c| db::events_at(&c, id, 120))).await;
    v["events"] = match evs {
        Ok(Ok(e)) => json!(e),
        _ => json!([]),
    };
    v["ok"] = json!(true);
    Json(v)
}

async fn business_detail(State(app): State<App>, Path(id): Path<u64>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.business_json(id);
    if v.is_null() {
        return err("no such business");
    }
    v["ok"] = json!(true);
    Json(v)
}

async fn school(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.school_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn hire_teacher(State(app): State<App>) -> R {
    let mut w = app.world.lock().unwrap();
    match w.hire_teacher(true) {
        Ok(t) => Json(json!({"ok": true, "result": t})),
        Err(e) => err(e),
    }
}

async fn hire_best_teacher(State(app): State<App>) -> R {
    let mut w = app.world.lock().unwrap();
    match w.hire_best_teacher() {
        Ok(t) => Json(json!({"ok": true, "result": t})),
        Err(e) => err(e),
    }
}

#[derive(Deserialize)]
struct WantQ {
    want: Option<usize>,
}

async fn recruit_teachers(State(app): State<App>, Query(q): Query<WantQ>) -> R {
    let mut w = app.world.lock().unwrap();
    match w.recruit_top_teachers(q.want.unwrap_or(5).clamp(1, 12)) {
        Ok(t) => Json(json!({"ok": true, "result": t})),
        Err(e) => err(e),
    }
}

async fn release_weak_teachers(State(app): State<App>) -> R {
    let mut w = app.world.lock().unwrap();
    let t = w.release_weak_teachers(0.6);
    Json(json!({"ok": true, "result": t}))
}

async fn growth_plan(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.growth_plan_json();
    v["ok"] = json!(true);
    Json(v)
}

#[derive(serde::Deserialize)]
struct PlanBody {
    active: bool,
}

async fn set_growth_plan(State(app): State<App>, Json(b): Json<PlanBody>) -> R {
    let mut w = app.world.lock().unwrap();
    let t = w.set_growth_plan(b.active);
    Json(json!({"ok": true, "result": t}))
}

async fn airport_buyout(State(app): State<App>) -> R {
    let mut w = app.world.lock().unwrap();
    match w.airport_buyout() {
        Ok(t) => Json(json!({"ok": true, "result": t})),
        Err(e) => Json(json!({"ok": false, "error": e})),
    }
}

async fn airport_bonds(State(app): State<App>) -> R {
    let mut w = app.world.lock().unwrap();
    match w.issue_airport_bonds() {
        Ok(t) => Json(json!({"ok": true, "result": t})),
        Err(e) => Json(json!({"ok": false, "error": e})),
    }
}

async fn ventures(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.ventures_json();
    v["dreams"] = w.dreams_json();
    Json(v)
}

#[derive(Deserialize)]
struct RedoEstate {
    dead: u64,
    from: u64,
    money: f64,
    #[serde(default)]
    shares: std::collections::BTreeMap<u64, u64>,
    business: Option<u64>,
}

async fn redo_estate(State(app): State<App>, Json(b): Json<RedoEstate>) -> R {
    let mut w = app.world.lock().unwrap();
    match w.redo_estate(b.dead, b.from, b.money, &b.shares, b.business) {
        Ok(t) => Json(json!({"ok": true, "result": t})),
        Err(e) => err(e),
    }
}

async fn wealth(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    Json(w.wealth_json())
}

async fn techlab(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.tech_lab_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn election(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.election_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn rehab(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.rehab_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn growth(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.growth_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn mill(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.mill_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn transit(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.transit_json();
    let r = w.rail_json();
    v["rail"] = r["rail"].clone();
    v["signals"] = r["signals"].clone();
    v["mountains"] = w.mountains_json();
    v["port"] = w.port_json();
    v["farms"] = w.farms_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn trade(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.trade_json();
    v["farms"] = w.farms_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn gdp(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.gdp_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn market(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.market_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn mountains(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.mountains_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn land_prices(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.land_prices_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn utilities(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.utilities_json();
    let more = w.services_json();
    v["ice"] = w.ice_state();
    for k in ["waste", "fire", "air"] {
        v[k] = more[k].clone();
    }
    v["ok"] = json!(true);
    Json(v)
}

async fn police(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.police_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn court(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let mut v = w.court_json();
    v["ok"] = json!(true);
    Json(v)
}

async fn family(State(app): State<App>, Path(id): Path<u64>) -> R {
    let w = app.world.lock().unwrap();
    if !w.agents.contains_key(&id) {
        return err("no such agent");
    }
    let mut v = w.family_tree(id);
    v["ok"] = json!(true);
    Json(v)
}

async fn families(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    Json(json!({"ok": true, "families": w.all_families()}))
}

async fn bank(State(app): State<App>) -> R {
    let w = app.world.lock().unwrap();
    let nm = |id: AgentId| w.agents.get(&id).map(|a| a.name.clone()).unwrap_or_default();
    let b = &w.bank;
    let mut savers: Vec<(String, f64)> = b.deposits.iter().map(|(k, v)| (nm(*k), *v)).collect();
    savers.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap());
    let staff: Vec<String> = w.bank_place().map(|p| w.agents.values().filter(|a| a.alive() && a.workplace == Some(p)).map(|a| a.name.clone()).collect()).unwrap_or_default();
    Json(json!({"ok": true, "open": b.open, "savings_rate": SAVINGS_RATE, "base_loan_rate": BASE_LOAN_RATE,
        "deposits": b.total_deposits(), "lent": b.total_lent(), "reserves": b.reserves(), "equity": b.equity,
        "interest_paid": b.interest_paid, "invest_income": b.invest_income, "interest_earned": b.interest_earned, "written_off": b.written_off,
        "loans_repaid": b.repaid, "loans_rejected": b.rejected, "staff": staff, "private_banks": w.pbanks_json(), "children_locked": w.child_trust_json(),
        "savers": savers.iter().map(|(n, v)| json!({"name": n, "balance": v})).collect::<Vec<_>>(),
        "loans": b.loans.iter().map(|l| json!({"borrower": nm(l.borrower), "principal": l.principal, "balance": l.balance, "rate": l.rate,
            "daily": l.daily_payment, "purpose": l.purpose, "missed": l.missed, "taken": l.taken})).collect::<Vec<_>>(),
        "defaulters": b.defaults.iter().map(|(k, v)| json!({"name": nm(*k), "defaults": v})).collect::<Vec<_>>()}))
}
