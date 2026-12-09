# Eden DB baseline (Phase 0, before any optimisation)

Measured on 2026-12-02, on branch `eden-city-expansion`, against SQLite bundled by rusqlite 0.41 (WAL, `synchronous=NORMAL`), on an Apple Silicon Mac (APFS SSD). No storage behaviour has been changed yet. The only code added is the measuring harness:

- `playground bench`, in `src/bench.rs`;
- no-op-unless-enabled counters in `db::metrics`;
- `let _t = tick_timer()` guards around each `persist_*`;
- `server::run_job`, which is `dispatch`'s body moved into a function so the bench can run mock jobs inline;
- `Config::birth_cap`, which is `None` everywhere except the bench. It did not hold population, because immigration spawns bypass it (§1). It is slated for removal.

## TL;DR

| | 86 agents → 521 | 250 → 825 | 1,000 → ? | Target |
|---|---|---|---|---|
| **MB per agent per sim year** (main file after checkpoint ÷ agent-years) | **0.75** | **0.83** | 0.75 (year 1) / _see §4_ | 15 MB ÷ 86 = **0.17**; 150 ÷ 1,000 = **0.15** |
| MB per sim year at the starting population (0.75–0.83 MB × N) | ~65–70 | ~200 | ~750 (year 1: 759 MB after checkpoint) | 15 / — / 150 |
| 70-year projection at constant population (**a floor**, see below) | ≥ 86 × 70 × 0.75 ≈ **4.5 GB** | ≥ 14 GB | ≥ **53 GB** | ~1 GB / ~10 GB |
| Events per agent per sim year | ~1,850 | ~1,800 | ~2,400 | |
| Tick time spent on DB work (mean) | 0.06 → 0.97 ms (3–9% of the tick) | 0.23 → 2.4 ms (2.5–5%) | 0.92 ms (1.6%) | "off the tick" |
| Commit latency p50 / p95 / p99 (whole run) | 18 / 86 / 274 ms | 21 / 80 / 374 ms | 19 / 54 / 80 ms (year 1) | |
| Worst read p95 at year 10 | `/agents/{id}` 3.6 s, `/map/traffic` 20.5 s, `/search` 16 s | `/map/traffic` 42.5 s, `/search` 32.7 s, `/agents/{id}` 6.5 s | | < 50 ms |
| Peak WAL file | 2.3 GB | 5.4 GB | | |
| Peak RSS of the process | 1.2 GB | 2.0 GB | | |

*The projection is a floor, not an estimate.* Purchase rows are two-thirds of payload, and their size grows with world age:

- bench: 553 B in year 1, ~2.6 KB averaged over 10 years;
- live: 725 → 1,335 B within one sim year.

So the cost per agent-year rises over time, and a linear 70-year extrapolation understates it.

**The verdict, in short:**

1. **Size is ~5× over target.** Two-thirds of the event payload is `purchase.data`: the full item names, categories and "reasons" text, **2.2–2.6 KB per row** by year 10. Activity rows are 20%. Indexes are ~18% of the file.
2. **Writes are already off the tick**: `db::Writer` is a single batched writer thread. On the tick, the DB costs **serialising world blobs**, mostly `world.civic`, which reaches ~1.4 MB and is serialised ~330 times per sim year. It also costs agent clones.
3. **Reads are the real failure.** Four routes polled by the UI grow linearly or worse with history and go from 100 ms to tens of seconds:
   - `/map/traffic`
   - `/search`
   - `/shops`
   - `/agents/{id}`
4. **The WAL never shrinks.** It reaches multiple GB whenever a long reader overlaps a burst of writes, and nothing sets `journal_size_limit`.

## 1. Method

```bash
CARGO_TARGET_DIR=<scratch>/target cargo build --release   # never rebuild ./target while the live server runs from it
playground bench --mock --cap-births --agents N --years 10 --db <scratch>/cN.db --out cN.json
```

- **Cadence matches live.** `World::tick(2.0)` runs back-to-back at `time_scale 1`. That is 1,800 ticks per sim year, the same as `playground serve` with defaults. So rows per sim year are comparable to the live world, and only wall time is compressed (~600–40× faster than real time).
- **Real code paths.** The bench uses the real `World`, the real `db::Writer` and real `db::*` read functions on a fresh scratch file. Brain jobs run inline through the mock brain (`server::run_job`).
- **Sanity check against live.** A read-only `.backup` of the live `eden.db` (year 3.37, 99 agents) annualises to 157k events per sim year: activity 120k, small_talk 15k, purchase 12k. The bench's first year at 86–111 agents makes 207k: activity 144k, small_talk 27k, purchase 18k. **The bench is ~1.3× pessimistic.** The kind mix and per-row sizes match. Live purchase rows are already 1,335 B at year 3, against 725 B a year earlier.
- **LLM rows are under-represented.** The LLM rate limiter uses wall-clock time (`llm_calls_per_hour = 60`), so a flat-out loop makes only ~30 LLM calls per sim year. On live, `llm_calls` is 3.6 MB after 3.37 years: 758 rows, ~225 per sim year, so **~1 MB per sim year**. Each row carries 2.1 KB of system prompt and 1.6 KB of prompt, and there are only 286 distinct system prompts. The rate is above 60 per hour, plausibly because the in-memory window resets on restart and sleep/wake (live has 30 of those). It is small next to events either way. Prompt dedup would roughly halve the table.
- **Population is not constant.** `--cap-births` stops births at N, but Eden's immigration rules call `spawn_unchecked` and ignore `max_population`:
  - growth/growth plan;
  - ventures;
  - investors;
  - police;
  - lab staff;
  - utilities.

  So every run grows: 86 → 521, 250 → 825. Sim rules are out of scope, so the bench reports per agent-year, which stayed linear (~1,800–2,400 events per agent per year in every run).
- **Read measurement.** Reads are launched at years 1, 5 and 10 on a separate thread, each through `db::open()` exactly as the HTTP handlers do. `open` (connect + `SCHEMA` batch) and the query are timed separately. 30 reps (10 for 1,000 agents, each query capped at ~60 s there).
  - Year-1 and year-5 suites overlap the running sim; at 86 agents the year-1 suite spans several sim years.
  - Year-10 suites start after the sim loop ends, so they only overlap the writer draining its backlog.
  - Latencies are for whatever file size existed while each suite ran.
- **Lag probe.** Every 250 ms wall, a probe sends `DbMsg::Flush` and times the ack. That measures queue wait plus the commit it lands in.
  - It is **censored at 120 s** (`recv_timeout`).
  - Years where it never returned are n/a.
  - Per-year sizes are taken after a `flush()` that also times out at 10 s. Where the drain hit 10 s, the per-year Δ is understated.
  - **Only the after-checkpoint run total is used for MB per agent-year.**
- **Cleanup.** Scratch DBs and the live snapshot were deleted right after each run.

### Interpreting flat-out numbers

The writer is ~100% busy in every bench year, because the sim runs 40–600× faster than real time. Writer-seconds per sim year are the number that transfers to live, where one sim year takes 3,600 s:

| Population | Writer busy per sim year | Duty cycle at time_scale 1 |
|---|---|---|
| 111 | 3.5 s | 0.1% |
| 521 | 64 s | 1.8% |
| 825 | 184 s | 5.1% |

So at time_scale 1 the writer has 20× headroom at ~800 agents. **Lag and backlog become a problem only in fast-forward** (`--time-scale` ≫ 1) or at a few thousand agents. There the unbounded channel grows without limit: peak RSS reached 2 GB, and queue lag hit the probe's 120 s ceiling at 650+ agents.

## 2. Every SQL site

<!-- INVENTORY -->
All SQL lives in `src/db.rs`. Nothing else in `src/` issues SQL. The sim talks to the DB only by sending `DbMsg` values down an **unbounded** `std::sync::mpsc` channel to one `db-writer` thread. That thread drains up to 500 messages and commits them in a single transaction, using `tx.execute`, which re-prepares the statement on every row. So writes are already off the tick. What the tick pays for is building the messages: cloning, and in the case of world blobs, serialising JSON.

### Writes (the db-writer thread runs the SQL; the sim thread builds the message)

| Message, then SQL | Built by (file:fn) | Frequency at time_scale 1 (2 s ticks, 1800 ticks per sim year) | Cost on the tick thread |
|---|---|---|---|
| `Event`, then `INSERT OR REPLACE INTO events` | `world.rs: log()`, called from every sim system | ~1,800 rows per agent per sim year (measured): 1 activity row per agent per tick when the activity changes, plus purchases and talk | `Event` clone |
| `Agent`, then `INSERT OR REPLACE INTO agents` (full JSON, ~3 KB, growing) | `world.rs: tick()` every 15 ticks for **every** live agent; also `persist_all` (startup and sleep), `spawn_unchecked`, `die` | 120 full snapshots per agent per sim year | `Agent` clone (serialised on the writer thread) |
| `Relationship`, then `INSERT OR REPLACE INTO relationships` | `tick()` every 15 ticks (dirty set only); `persist_all` | ~100k rows per sim year at 86 agents | clone |
| `Business`, then `INSERT OR REPLACE INTO businesses` | `found_business`, `close_business` (`world.rs`), `transfer_company` (`market.rs`), `acquire` (`mergers.rs`), `persist_all` | rare | clone |
| `World(key, json)`, then `INSERT OR REPLACE INTO world` | `persist_world()` every 15 ticks writes `year`, `tokens_used`, `places`, `projects`, `tech`, `store_revenue`, `products`, `civic` and `bank`. Ad hoc: `persist_civic` (court verdicts, custody, alimony), `persist_research` (`finish_project`, `hear`, techlab) | 120+ times per sim year **per key**. `civic` runs ~235 times per sim year | **Full `serde_json::to_string` of each blob on the tick thread.** `civic` is 389 KB live and ~1 MB by bench year 10 |
| `Llm`, then `INSERT INTO llm_calls` | `server.rs: run_job` (formerly the inline arms of `dispatch`), from a tokio task, not the tick | ≤ `llm_calls_per_hour` (60 per **wall** hour), so ≤ ~60 per sim year at time_scale 1, whatever the agent count | none |
| `Flush`, then an ack | `Writer::flush` (shutdown) | on stop | blocks the caller ≤ 10 s |

### Reads

| Function | HTTP route, then the poller | Poll rate | Plan on the live copy (EXPLAIN QUERY PLAN) |
|---|---|---|---|
| `load` (world, agents, relationships, businesses, `MAX(id)`) | server start | once | full scans, fine |
| `conversations(since, limit)` | `/conversations`: TUI every ~1 s (`since=last`, limit 2000); web3d Panels (limit 300) | 1 Hz | `events_kind (kind=? AND rowid>?)` plus a temp B-tree sort |
| `events_of_kinds(kinds, limit)` | `/events?kinds=`: about 10 web3d widgets (`KindFeed`, ReturnVisit, Timeline, Panels) and TUI election/board views | every 8–10 s each | `events_kind (kind=?)` per kind, then a temp B-tree sort |
| `agent_events` + `shop_items(agent)` | `/agents/{id}`: TUI detail, web3d Panels and Discovery | every 10–12 s | MULTI-INDEX OR on `events_actor`/`events_target`, then a sort. `shop_items` scans the newest 20,000 purchase rows and runs `json_each` over each one |
| `recent_arrival_counts(since)` | `/map/traffic`: web3d CityMap | every 10 s | `events_kind (kind=?)`: it walks **every activity row ever written**, then filters `world_year`, plus a correlated "previous activity" subquery per row |
| `map_events(start, end, places)` | `/map/events`: CityMap | every 8–10 s | `events_world_year` range |
| `place_timeline(place, activity)` | `/place/{id}/timeline` | on demand | `events_place (place=?)` plus a correlated subquery |
| `events_at(place, 120)` | `/place/{id}`: TUI inside view, web3d Vehicle | every 8 s while open | `events_place` |
| `recent_items_by_place` | `/shops`: TUI shops screen | per refresh on that screen | newest 20,000 purchases, `json_each`, GROUP BY |
| `search_events(q, people, places)` | `/search`: web3d CitySearch | on keypress | **full table scan** (`instr(lower(text))`) |
| `event_by_id` | `/events/{id}` when not in the in-memory feed | on demand | rowid lookup |
| `llm_stats` | `/status`: TUI every ~1 s, web3d | 1 Hz | **full scan of `llm_calls`** |

Every read handler calls `db::open(path)`. That opens a new connection **and re-runs the whole `SCHEMA` batch**: `journal_mode=WAL`, `synchronous`, and 8 `CREATE … IF NOT EXISTS` statements. The bench times this separately as `open`.

Not DB reads: `/wealth`, kind-less `/events`, `/status` (apart from `llm_stats`), `/agents`, `/places`, `/civic`, `/bank`, `/growth`, `/utilities`, `/budget`, `/transit` and `/ventures` are all served from the in-memory `World` under its mutex.

<!-- /INVENTORY -->

## 3. Results

### 3.1 Growth per sim year

(MB per agent-year for each year uses the main-file delta, which is noisy because the WAL holds unflushed pages. The run total after `wal_checkpoint(TRUNCATE)` is the reliable figure.)

<!-- GROWTH -->

**Start 86** (wall 10 min; final file after checkpoint 1,704 MB)

| Year | Alive | Events this year | Events/agent | Main file MB | Δ MB | Δ MB/agent | Events/s (wall) | Drain at boundary |
|---|---|---|---|---|---|---|---|---|
| 1 | 111 | 207,321 | 2,105 | 56 | 56 | 0.57 | 58,950 | 2.2 s |
| 2 | 121 | 215,766 | 1,860 | 123 | 67 | 0.58 | 40,175 | 1.8 s |
| 3 | 144 | 242,485 | 1,830 | 211 | 88 | 0.66 | 28,729 | 2.5 s |
| 4 | 171 | 281,053 | 1,784 | 330 | 119 | 0.76 | 26,522 | 2.1 s |
| 5 | 203 | 345,666 | 1,848 | 470 | 139 | 0.75 | 22,487 | 3.9 s |
| 6 | 221 | 390,244 | 1,841 | 608 | 139 | 0.65 | 13,748 | **≥10 s timeout, Δ understated** |
| 7 | 247 | 429,190 | 1,834 | 785 | 177 | 0.76 | 13,248 | 9.5 s |
| 8 | 329 | 552,146 | 1,917 | 928 | 142 | 0.49 | 15,892 | **≥10 s timeout, Δ understated** |
| 9 | 416 | 723,084 | 1,941 | 1,095 | 168 | 0.45 | 15,804 | **≥10 s timeout, Δ understated** |
| 10 | 521 | 909,739 | 1,942 | 1,310 | 214 | 0.46 | 14,191 | **≥10 s timeout, Δ understated** |

Agent-years 2,266 → **0.75 MB per agent-year**.

**Start 250** (wall 38 min; final file after checkpoint 3,630 MB)

| Year | Alive | Events this year | Events/agent | Main file MB | Δ MB | Δ MB/agent | Events/s (wall) | Drain at boundary |
|---|---|---|---|---|---|---|---|---|
| 1 | 274 | 573,240 | 2,188 | 125 | 125 | 0.48 | 31,465 | **≥10 s timeout, Δ understated** |
| 2 | 282 | 542,782 | 1,952 | 271 | 146 | 0.52 | 19,449 | **≥10 s timeout, Δ understated** |
| 3 | 292 | 555,528 | 1,936 | 404 | 133 | 0.46 | 19,770 | **≥10 s timeout, Δ understated** |
| 4 | 350 | 615,490 | 1,917 | 595 | 191 | 0.60 | 14,770 | **≥10 s timeout, Δ understated** |
| 5 | 402 | 726,383 | 1,932 | 798 | 203 | 0.54 | 15,531 | **≥10 s timeout, Δ understated** |
| 6 | 448 | 815,113 | 1,918 | 1,011 | 213 | 0.50 | 12,058 | **≥10 s timeout, Δ understated** |
| 7 | 525 | 944,654 | 1,942 | 1,325 | 314 | 0.65 | 11,356 | **≥10 s timeout, Δ understated** |
| 8 | 601 | 1,108,929 | 1,970 | 1,662 | 336 | 0.60 | 10,288 | **≥10 s timeout, Δ understated** |
| 9 | 689 | 1,289,020 | 1,998 | 2,085 | 423 | 0.66 | 9,209 | **≥10 s timeout, Δ understated** |
| 10 | 825 | 1,511,378 | 1,997 | 2,591 | 507 | 0.67 | 8,217 | **≥10 s timeout, Δ understated** |

Agent-years 4,400 → **0.82 MB per agent-year**.
<!-- /GROWTH -->

### 3.2 Per-table and per-index size (dbstat after the 10-year run, 250 → 825 agents, 3.63 GB)

| Object | MB | % of file |
|---|---|---|
| events (table) | 2,958 | 81.5% |
| events_world_year | 170 | 4.7% |
| events_kind | 166 | 4.6% |
| events_actor | 105 | 2.9% |
| events_place | 99 | 2.7% |
| events_target | 92 | 2.5% |
| relationships (+ PK autoindex) | 29 | 0.8% |
| agents | 5 | 0.1% |
| world | 3 | 0.1% |
| llm_calls | 2 | 0.1% |

The 86 → 521 run gives the same shape: events 80.7%, the five indexes 18.3%. On the live copy at year 3.37 (105 MB), `events` is 77 MB and its indexes 23 MB.

Event payload (`text` + `data`) by kind, 250-agent run:

| Kind | Rows | MB | Share of payload | Bytes per row |
|---|---|---|---|---|
| purchase | 531,854 | 1,408 | **68.4%** | **2,647** |
| activity | 5,930,322 | 402 | 19.5% | 68 |
| small_talk | 1,486,539 | 174 | 8.5% | 117 |
| bond | 220,645 | 20 | 0.9% | 88 |
| everything else (~100 kinds) | | ~60 | ~3% | |

Per-row overhead not counted above:

- `real_ts`: a 32-byte RFC 3339 string. 11 MB on the live copy, about 7% of the table.
- `kind`: a text value of 8–12 bytes.
- The per-row header.

### 3.3 Volume the writer has to handle (bytes serialised, 250 → 825 agents, 10 years)

| Message | Count | MB serialised | Avg |
|---|---|---|---|
| `World("civic")` | 3,308 | **4,555** | **1.38 MB** |
| `Agent` snapshot (every 15 ticks, all agents) | 529,514 | 1,933 | 3.7 KB |
| `Event` | 8,682,517 | 2,410 | 0.28 KB |
| `World("products")` | 1,201 | 373 | 311 KB |
| `World("projects")` | 1,764 | 265 | 150 KB |
| `World("bank")` | 1,201 | 46 | 38 KB |
| `Relationship` | 2,036,572 | (small) | |
| `Llm` | 346 | 2 | 6 KB |

On the **tick thread**, `civic`, `products`, `projects` and `bank` are serialised with `serde_json::to_string`. `civic` is also serialised ad hoc by `court`, `custody` and `alimony`. Agents and events are cloned on the tick and serialised on the writer.

Rewriting whole blobs produces as many bytes as the event log, but they overwrite in place, so this shows up as WAL churn and checkpoint I/O rather than file growth.

### 3.4 Tick time and DB share

<!-- TICK -->
| Run | Year | Alive | Tick mean ms | Tick DB mean ms | DB share of tick |
|---|---|---|---|---|---|
| 86 | 1 | 111 | 0.7 | 0.06 | 9.0% |
| 86 | 5 | 203 | 6.4 | 0.30 | 4.6% |
| 86 | 10 | 521 | 30.0 | 0.97 | 3.2% |
| 86 | all | | 10.4 (p95 34, p99 53) | total 7.4 s over 18,000 ticks | |
| 250 | 1 | 274 | 4.6 | 0.23 | 5.0% |
| 250 | 5 | 402 | 20.4 | 0.73 | 3.6% |
| 250 | 10 | 825 | 96.6 | 2.40 | 2.5% |
| 250 | all | | 35.8 (p95 107, p99 169) | total 18.8 s over 18,000 ticks | |
<!-- /TICK -->

`tick_db` is the time inside `persist_*`, the 15-tick agent/relationship snapshot block, and the `Event` clone and send in `log()`. All of it runs on the sim thread while it holds the `World` mutex, so HTTP handlers wait on it too.

### 3.5 Commit latency, lag, WAL

<!-- COMMIT -->
| Run | Year | Batches | Msgs/batch | Commit p50 / p95 / p99 / max ms | Lag p50 / p95 ms | Writer busy | WAL file MB |
|---|---|---|---|---|---|---|---|
| 86 | 1 | 564 | 452 | 4 / 14 / 18 / 23 | 1,592 / 1,592 | 99% | 6 |
| 86 | 3 | 616 | 487 | 11 / 27 / 44 / 430 | 1,156 / 2,199 | 100% | 1,403 |
| 86 | 5 | 912 | 467 | 13 / 36 / 44 / 55 | 1,798 / 3,393 | 100% | 2,298 |
| 86 | 8 | 1,686 | 268 | 8 / 47 / 77 / 2466 | 52 / 3,824 | 98% | 2,298 |
| 86 | 10 | 1,303 | 500 | 32 / 72 / 822 / 1771 | 49,681 / 49,681 | 100% | 2,298 |
| 250 | 1 | 1,120 | 497 | 10 / 30 / 45 / 945 | 2,723 / 11,721 | 100% | 7 |
| 250 | 3 | 848 | 500 | 22 / 46 / 196 / 1333 | 23,458 / 23,458 | 100% | 1,965 |
| 250 | 5 | 1,335 | 500 | 23 / 49 / 333 / 1304 | 49,870 / 49,870 | 100% | 1,965 |
| 250 | 8 | 2,065 | 500 | 33 / 71 / 1125 / 1324 | ≥120 s (probe timeout) / ≥120 s (probe timeout) | 100% | 5,381 |
| 250 | 10 | 2,946 | 500 | 39 / 97 / 979 / 1528 | ≥120 s (probe timeout) / ≥120 s (probe timeout) | 100% | 5,381 |
<!-- /COMMIT -->

- **Commit latency** grows with file size (index B-tree depth and checkpoints that run inside the commit). p99 reaches hundreds of ms once the WAL is in the GB range.
- **WAL peak** is the file's high-water mark. SQLite only resets the WAL when a checkpoint completes with no reader holding an old snapshot. A read suite that takes seconds per query (see §3.6) pins the WAL while the writer keeps appending. Without `journal_size_limit` the file never shrinks again. On live, `eden.db-wal` is 5 MB because writes are slow there; the same mechanism applies.

### 3.6 Read latency (ms, the query alone; `open` is shown separately)

<!-- READS -->
| Query [route] | 86: y1 p50/p95 | 86: y5 p50/p95 | 86: y10 p50/p95 | 250: y1 p50/p95 | 250: y5 p50/p95 | 250: y10 p50/p95 |
|---|---|---|---|---|---|---|
| agent history all-time (actor/target, no limit) | 0.5 / 0.9 | 0.8 / 1.0 | 2.4 / 13.5 | 0.2 / 0.2 | 0.7 / 2.1 | 2.5 / 3.2 |
| agent_events+shop_items [/agents/{id}] | 16.6 / 22.8 | 80.4 / **163** | 1,056.9 / **3,613** | 23.9 / 34.4 | 57.0 / **267** | 457.8 / **6,532** |
| conversations(since=0,limit=2000) [/conversations] | 7.5 / 11.4 | 7.1 / 10.5 | 5.9 / 6.8 | 8.5 / 9.7 | 7.4 / 9.1 | 17.1 / **95** |
| events_at(place,120) [/place/{id}] | 0.7 / 2.0 | 0.7 / 2.8 | 0.6 / 5.6 | 0.9 / 1.4 | 0.6 / 1.9 | 3.0 / 30.2 |
| events_of_kinds(20 kinds,limit=1000) [/events?kinds=] | 0.6 / 1.0 | 2.6 / 4.9 | 4.3 / 5.8 | 0.8 / 0.9 | 4.1 / 6.2 | 13.1 / 28.0 |
| llm_stats [/status] | 0.2 / 0.5 | 0.3 / 0.6 | 0.5 / 0.6 | 0.1 / 0.3 | 0.4 / 7.3 | 2.6 / 3.2 |
| map_events(1 day) [/map/events] | 0.2 / 0.3 | 0.4 / 0.9 | 0.6 / 1.5 | 0.1 / 0.1 | 0.0 / 0.0 | 1.1 / 1.4 |
| place_timeline(activity=false) | 2.3 / 9.8 | 5.4 / 19.9 | 11.1 / **310** | 3.6 / 8.4 | 2.9 / 28.3 | 33.9 / **775** |
| place_timeline(activity=true) [/place/{id}/timeline] | 0.4 / 2.7 | 0.7 / 31.6 | 2.0 / **60** | 0.6 / 2.9 | 0.5 / 7.0 | 3.6 / **116** |
| recent_arrival_counts(1 day) [/map/traffic] | 87.7 / **143** | 391.3 / **892** | 1,824.5 / **20,550** | 62.7 / **81** | 410.0 / **1,061** | 17,456.0 / **42,506** |
| recent_items_by_place [/shops] | 321.0 / **392** | 359.5 / **523** | 593.2 / **807** | 301.7 / **982** | 509.7 / **896** | 698.4 / **1,411** |
| search_events(no match) [/search] | 201.3 / **376** | 385.9 / **1,250** | 1,026.1 / **15,971** | 137.9 / **564** | 782.1 / **4,961** | 25,551.0 / **32,679** |

Bold means over the 50 ms target.
<!-- /READS -->

`open` (a new connection plus the full `SCHEMA` batch on every request) costs a 0.1–4 ms p95, with spikes to 99–253 ms while the writer is busy.

#### Query plans (EXPLAIN QUERY PLAN on the live copy)

```
conversations         SEARCH events USING COVERING INDEX events_kind (kind=? AND rowid>?) ; TEMP B-TREE ORDER BY (x2)
events_of_kinds       SEARCH events USING COVERING INDEX events_kind (kind=?) ; TEMP B-TREE ORDER BY (x2)
agent_events          MULTI-INDEX OR events_actor (actor=?) + events_target (target=?) ; TEMP B-TREE ORDER BY
shop_items            SEARCH events USING INDEX events_kind (kind=?) -> newest 20000 purchases ; SCAN json_each ; TEMP B-TREE GROUP BY + ORDER BY
recent_arrival_counts SEARCH events USING INDEX events_kind (kind=?)   <-- every activity row ever, world_year filtered after
                      CORRELATED SCALAR SUBQUERY: SEARCH previous USING INDEX events_actor (actor=? AND rowid<?)  <-- per row
map_events            SEARCH events USING INDEX events_world_year (world_year>? AND world_year<?)
place_timeline        SEARCH events USING INDEX events_place (place=?) ; CORRELATED SCALAR SUBQUERY via events_actor
search_events         SCAN events   <-- full table, instr(lower(text))
llm_stats             SCAN llm_calls
```

Reasons for the four failing reads:

- **`/map/traffic`** uses `events_kind` rather than `events_world_year`. It visits *every activity row in history* (6M at year 10) and runs a correlated "previous activity" lookup for each one. This one runs every 10 s on web3d's CityMap.
- **`/search`** is a full scan with `lower()` over every row.
- **`/shops`** and **`/agents/{id}`** call `shop_items` and `recent_items_by_place`. Each walks the newest 20,000 purchase rows, ~2.6 KB each, so ~50 MB of JSON per call, through `json_each`. As purchases grow fatter the cost rises, even though the row count stays fixed.

`conversations`, `events_of_kinds`, `map_events`, `events_at` and the all-time agent history stay under 30 ms p95, and are bounded by their LIMIT. `/conversations` at 1 Hz from the TUI hits 95 ms p95 only at 825 agents, under heavy write load.

## 4. 1,000 agents

<!-- K1000 -->
_In progress._ Year 1 (`b1k1`, 1,000 → 1,023 agents):

- 2.43M events;
- **759 MB after checkpoint, i.e. 0.75 MB per agent-year**;
- tick 57 ms mean (p95 167 ms), of which DB work is 0.92 ms (1.6%);
- commit p50/p95/p99 19 / 54 / 80 ms;
- writer 100% busy at ~21.6k events/s wall;
- queue lag p95 54 s;
- year-1 drain hit the 10 s timeout.

The 10-year run (`c1000`) was stopped on request before it finished, so only the 1-year figures above exist for 1,000 agents.
<!-- /K1000 -->

## 5. What the baseline says to do (ranked by measured impact)

1. **Shrink and roll up purchases.**
   - Size: 66–68% of payload.
   - Reads: `/shops` and `/agents/{id}`.
   - Store `(item_key, qty, price)` and keep the names in a lookup table. Maintain a `purchase_items` rollup by (place, actor, item, sim_month) on the writer.
   - The rollup must exist **before** any purchase retention, or the `/shops` results change.
2. **Fix `/map/traffic`** with a `(kind, world_year)` index (or `(kind, actor, id)`), or an arrivals table on the writer. **Bound `/search`**, either with FTS5 over non-routine kinds or with a recent window.
3. **Activity retention plus rollups.**
   - Size: 20% of payload and most of the rows, so most of the index bytes.
   - `place_timeline(activity=true)` and `recent_arrival_counts` read raw activity, so their semantics have to be decided first.
4. **Get blob serialisation off the tick and stop rewriting `civic` whole.** It is ~1.4 MB, 330× per sim year, and grows without bound.
5. **Pragmas and WAL hygiene:**
   - `journal_size_limit`;
   - periodic `wal_checkpoint`;
   - `optimize`;
   - reader connections that don't re-run DDL.
6. **Bounded channel.** It only matters in fast-forward, but today it is unbounded RAM: 2 GB RSS.

## 6. Phase 1 plan (proposed, not implemented)

The brief's Phase 1 was "build a single batched writer thread". **That thread already exists** (`db::Writer`). So Phase 1 narrows to what the measurements say is wrong with it, plus the cheap read-path fixes. Each step is its own commit.

1. **Bounded channel with backpressure.** Replace the `mpsc::channel` with `sync_channel(N)`, with N ≈ 20k messages, about 1 s of writer capacity.
   - Why: in flat-out runs the queue lag p95 reached tens of seconds at 1,000 agents. The queue is unbounded, so that backlog sits in RAM, and on a crash all of it is lost.
   - At time_scale 1 the writer is idle more than 95% of the time, so backpressure never triggers live. It is a safety net for fast-forward.
   - Report the time the tick spends blocked in `send` in the bench.
2. **Time-based batching and `prepare_cached`.**
   - Commit when the batch reaches 2,000 messages **or** 250 ms after its first message, instead of "whatever is queued, at most 500".
   - Use `prepare_cached` for the six statements.
   - Why: at 500 messages per batch the writer runs at ~20k events/s, with commit p95 of 40–55 ms. Fewer, larger transactions and no per-row re-prepare should raise throughput. The bench will show by how much.
3. **`WriteBatch` coalescing on the writer.**
   - Within a batch, keep only the last `World(key)`, `Agent(id)` and `Relationship(a,b)`.
   - Why: every 15 ticks, all ~1,000 agents and every world blob are re-sent, and a batch often holds more than one copy.
   - This is the writer half of the brief's `agents_changed` / `world_changed`.
4. **Move blob serialisation off the tick.**
   - Send `World` blobs as `Arc` snapshots, or as `Box<dyn FnOnce() -> String>` over cloned data, so `serde_json::to_string` runs on the writer.
   - Why: `world.civic` alone costs ~1 MB of serialisation per send, ~235 times per sim year. That is the largest DB cost on the tick (tick DB share 2–9%).
   - Lowest-risk option: clone the `Civic` struct, then serialise on the writer.
   - Splitting civic into sub-keys is Phase 3.
5. **Read path: one shared read-only connection pool, no `SCHEMA` on read.**
   - Keep a small pool of `SQLITE_OPEN_READ_ONLY` connections (`query_only=1`, `mmap_size`, `cache_size`) in `App`, instead of `db::open` per request.
   - Why: every poll re-runs 10 DDL/PRAGMA statements. Open p95 is 0.2–5 ms and becomes more expensive under write load.
   - This is a prerequisite for using `prepare_cached` on reads.
6. **WAL hygiene on the writer.**
   - Set `journal_size_limit` (64 MB).
   - Run `wal_checkpoint(PASSIVE)` after big batches and `TRUNCATE` on shutdown.
   - Run `PRAGMA optimize` on shutdown and every N batches.
   - Why: the WAL file reached 2–3.5 GB in the 10-year runs and never shrinks once a long reader overlaps the writer.
7. **Graceful SIGTERM.** Handle SIGTERM as well as Ctrl-C, then: sleep_all, flush, checkpoint.
   - Why: `playground stop` is fine today, but `kill` loses up to one queue's worth of events.
   - Add the test "graceful shutdown with no data loss".

**Phase 1 prerequisites: measurement fixes, so before/after comparisons are honest**

- Replace the blocking-flush lag probe with an enqueue timestamp per message, or sent/received counters. Today lag is censored at 120 s and per-year sizes at a 10 s drain.
- Time `Civic` **clone vs `serde_json::to_string`** on the tick. A deep clone of a 1.4 MB struct may cost about as much as serialising it. If it does, step 4 has to become "write only changed sub-keys" (Phase 3) rather than "serialise on the writer".

**Phase 1 exit criteria, re-run with the same bench**
- Tick DB time falls substantially. The target depends on the clone-vs-serialise measurement above.
- Commit p95 and lag p95 at 1,000 agents are at or below the baseline in this doc.
- Peak RSS is bounded.
- Read `open` p95 is under 0.1 ms.
- All reader endpoints return identical results on a copy of live `eden.db`.

### Decision needed: Phase 1 as rescoped, or pull the biggest wins forward?

The measured failures are **reads** (tens of seconds at year 10) and **size** (~5× over target). The rescoped Phase 1 above fixes neither.

**Recommendation:** keep Phase 1 small and do it first, because it is safe and low-risk. Its steps are:
- bounded channel;
- `prepare_cached` and batching;
- a reader pool without DDL;
- WAL limits;
- SIGTERM handling.

Then immediately pull two items forward, ahead of activity retention:
- purchase normalisation plus a purchase-items rollup;
- the `/map/traffic` index fix.

### Phase 1 deliberately won't fix size or slow reads

Those need Phases 2 and 3. The numbers say they matter most, so here is the ordering they imply:

- **Size: 0.53–0.56 MB per agent per sim year. The target is ≤ 0.15.**
  - Purchase `data` is ~54% of event payload. Every row embeds item names, categories and "reasons" text, ~2.3 KB per row by year 10.
  - Normalising purchases to `(item_key, qty, price)`, plus a purchase rollup, is the single largest win. It beats activity retention.
  - It also has to exist **before** purchase retention, because `/shops` and `/agents/{id}` read the newest 20k raw purchases.
  - Activity retention (7 sim-days) plus rollups is next.
  - Then come `real_ts` as an integer (11 MB of text on live), `kind` as an integer, and dropping redundant indexes:
    - indexes are ~25% of the file;
    - `events_kind` and `events_world_year` are the largest.
- **Reads over 50 ms p95:**
  - `/map/traffic` (`recent_arrival_counts`, up to 42 s): it walks all activity history and runs a per-row "previous activity" lookup.
    - Fix it with `(kind, world_year)` for the outer scan, plus `(actor, kind, id)` for the correlated lookup, or with an arrivals table maintained on the writer.
    - Prove the plan with EXPLAIN QUERY PLAN on a regenerated bench DB.
  - `/shops` and `/agents/{id}` (`shop_items`): 20k `json_each`. A purchase-items rollup fixes it.
  - `/search` (full scan, up to 4 s): needs FTS5 over non-routine kinds, or a bounded recent window.
  - `place_timeline(activity=true)` changes meaning under activity retention. It needs an explicit decision: "arrivals in the last 7 days" or a rollup.

## Appendix: raw data

The full JSON reports are in `docs/benchmarks/raw/`. Each holds, per year: alive, events, bytes, WAL, tick, commit and lag percentiles, read suites and dbstat.

- `c86.json`, `c250.json`, `c1000.json`: the 10-year runs;
- `b86.json`: an earlier 86-agent run without `--cap-births`, same results within noise;
- `b1k1.json`: 1,000 agents × 1 year.

Re-run with the commands in §1.
