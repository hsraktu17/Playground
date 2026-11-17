# Eden — a playground where Claude agents live

You are God. You create beings; they work, shop, research, stroll in parks, make
friends, fall in love, get their hearts broken, marry, have children, start
businesses, have accidents, grow old and die. Every impression is captured in
SQLite.

## Run it

```bash
cargo build --release
./target/release/playground serve          # the world (Ctrl-C = everyone sleeps, saved)
./target/release/playground tui            # God's view, in another terminal
```

Fast-forward test with no tokens (one sim year per real second):

```bash
./target/release/playground serve --mock --time-scale 3600 --tick-secs 0.25 --db test.db
```

## Time & life
- 1 sim year = 1 real hour while the server runs (`--time-scale 1`). Max age 70 → 70 real hours.
- Age only advances while the server is up. `stop` / Ctrl-C / `pause` puts every
  being to sleep: no ticks, in-flight `claude` processes are killed, zero tokens.
- Minds: haiku ~68%, sonnet ~30%, **opus ~2%** (very rare). Capability (claude `--effort`):
  low 60%, medium 35%, high 5%. Children inherit with a nudge from smarter parents.

## God's powers
| CLI | TUI key | |
|---|---|---|
| `playground spawn [-c N] [--gender] [--tier] [--name]` | `s` `m` `f` `O` | create beings |
| `playground whisper "msg" --to ID` | `w` | speak to a being (they answer via their model) |
| `playground bless ID` / `smite ID` | `b` / `x` | |
| `playground pause` / `resume` / `stop` | `p` | |
| `playground status`, `agents`, `inspect ID`, `events` | | |

TUI: the map opens as a **3D city** — every building a solid with its own roof, sun
shadows, lit windows at night — seen from a camera that circles the selected building:
drag or `,` `.` to turn, `PgUp`/`PgDn` to tilt, `+`/`-` or the wheel to zoom, `o` to
orbit, `r` to reset, `g` for the flat map. The **town map** shows every house and place as a tile with who is inside and
what they're doing — click a tile (or arrows) to see the people there, their
activity, mood, and what was recently said there; click a name to open their soul
(traits, needs, relationships, memories, life story). `v` toggles the beings list,
`Tab` cycles the feed (highlights / conversations / life events / raw), `?` help.

## The city in the browser (React + three.js)
`web3d/` is a React app that draws Eden as a 3D city with react-three-fiber, with a
2D map of the same town, day and night, search, and crowd / mood / money colouring.

It also has every screen the terminal has, as tabs with the same keys: People, Love,
Town Hall, Economy, Family, Calendar, Bank, Politics, Stocks, Transit, Wealth, Ventures,
Election and Research. Click a name to open a person (whisper, bless, smite), click a
building and "go inside" to stand in it; "create" and "pause" are in the top bar.

```bash
npm --prefix web3d install
npm --prefix web3d run dev      # http://localhost:5199
```

It finds the Eden server on port 7777 or 7778 by itself; set `EDEN_URL` for anywhere
else. `web/city.html` is the same city as one plain page, served by the Eden server at `/`.

## Claude desktop panel
A mod at `~/.claude/dev-mods/<session>/eden/` adds an **Eden** pane beside the chat
with **Add being / + Man / + Woman / + Opus** buttons, live population and a
sleep/wake button, plus `/eden` and `/eden-spawn [count] [male|female] [haiku|sonnet|opus]`.
It talks to `http://127.0.0.1:7777`.

## How minds work (and cost)
Most of life is a free rule engine (needs, schedule, small talk, affinity, romance,
accidents, births, business P&L). An LLM is used only for meaningful moments: a
conversation between two beings is two calls (each speaker on **their own model**),
and the reply's `intent` (`confess_love`, `propose`, `pitch_business`, `break_up`, …)
plus the other's `accept` drive life events. God's whispers are one call.

Each call runs `claude -p --model <tier> --effort <cap> --tools "" --no-session-persistence
--setting-sources "" --strict-mcp-config` from an empty dir: agents cannot touch your
machine and don't pollute your session history. Limits: `--llm-concurrency 2`
(memory: each call is a node process), `--llm-calls-per-hour 60`,
`--llm-cooldown-secs 180`, `--token-budget 3000000`, `--max-population 40`,
`--no-llm` for rule-only. The server itself idles at ~20 MB.

## Data (`eden.db`)
- `events` — every impression: activities, small talk, **speech with private thoughts
  and feelings**, bonds, love, rejection, weddings, births, accidents, deaths, grief,
  businesses, discoveries, God's acts.
- `llm_calls` — full system prompt, prompt, raw response, model, effort, tokens, cost, latency.
- `agents`, `relationships`, `businesses`, `world`.

```bash
sqlite3 eden.db "select text from events where kind='speech' order by id desc limit 20"
```
