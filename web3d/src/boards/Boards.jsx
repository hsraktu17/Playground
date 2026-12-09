import { Fragment, useMemo, useState } from 'react';
import { useApi } from '../api.js';
import * as K from '../kinds.js';
import { BizProducts } from './Products.jsx';
import { ACCENTS, Bars, Card, H, KV, KindFeed, Kpis, Line, Meter, Spark, Who, Whos, first, money, n, pct, signedPct, usd, useKindCounts, useWorld, yr } from '../ui/bits.jsx';

/** The shape every board shares: headline numbers, the detail, a chart and the stories. */
export function Board({ kpis, title, children, insightTitle, insight, kinds, feedTitle }) {
  return (
    <div className="board">
      {kpis && <Kpis items={kpis} />}
      <div className="board-cols">
        <Card title={title} className="scroll">{children}</Card>
        <div className="board-side">
          {insight && <Card title={insightTitle} className="insight">{insight}</Card>}
          {kinds && <KindFeed kinds={kinds} title={feedTitle} />}
        </div>
      </div>
    </div>
  );
}

const alive = agents => agents.filter(a => a.status !== 'dead');
const adultsOf = agents => alive(agents).filter(a => a.age >= 18);
const ICON = { home: '🏠', supermarket: '🛒', research_lab: '🔬', office: '🏢', workshop: '🔧', park: '🌳', cafe: '☕', hospital: '🏥', chapel: '⛪', cemetery: '🪦', pub: '🍺', sports: '⚽', restaurant: '🍝', bank: '🏦' };
export const kindIcon = k => ICON[k] || '📍';

// ───────────────────────── love
export function Love() {
  const { agents, status: s } = useWorld();
  const live = alive(agents);
  const couples = useMemo(() => {
    const seen = new Set(), out = [], byName = new Map(agents.map(a => [a.name, a]));
    for (const a of agents) {
      const mate = a.spouse || a.partner;
      if (!mate) continue;
      const key = [a.name, mate].sort().join('|');
      if (seen.has(key)) continue;
      seen.add(key);
      const m = byName.get(mate);
      const kids = (a.kids || []).filter(c => agents.find(x => x.id === c)?.parents?.includes(m?.id)).length;
      out.push({ a, mate, married: !!a.spouse, kids, preg: a.pregnant || m?.pregnant, affair: a.affair || m?.affair });
    }
    return out;
  }, [agents]);
  const singles = live.filter(a => !a.spouse && !a.partner && a.age >= 18).length;
  const counts = useKindCounts(K.LOVE, [['wedding', 'weddings'], ['engagement', 'engagements'], ['birth', 'births'], ['breakup', 'breakups'], ['divorce', 'divorces'], ['cheating_discovered', 'affairs found']]);
  return (
    <Board
      kpis={[
        { label: 'married', value: s?.couples?.married ?? 0, note: 'couples', color: ACCENTS[0] },
        { label: 'dating', value: s?.couples?.dating_or_engaged ?? 0, note: 'or engaged', color: ACCENTS[4] },
        { label: 'single adults', value: singles, note: `of ${adultsOf(agents).length}` },
        { label: 'expecting', value: s?.pregnant ?? 0, note: 'babies on the way', color: ACCENTS[3] },
        { label: 'under 1', value: live.filter(a => a.age < 1).length, note: 'newborns', color: ACCENTS[2] },
      ]}
      title="♥ Love & family life" insightTitle="📊 Love by the numbers (recent)" insight={<Bars rows={counts} />} kinds={K.LOVE} feedTitle="Love stories"
    >
      <H note={couples.length}>Couples</H>
      {couples.length === 0 && <Line dim>Nobody has found each other yet.</Line>}
      <div className="pairs">
        {couples.slice(0, 400).map(c => (
          <div key={c.a.id} className="pair">
            <span style={{ color: '#f09ad8' }}>{c.married ? '⚭' : '♥'}</span> <Who name={c.a.name} id={c.a.id} /> & <Who name={c.mate} />
            <span className="dim">{c.kids > 0 && `  👶×${c.kids}`}{c.preg && ' 🤰'}{c.affair && ' 🤫'}</span>
          </div>
        ))}
      </div>
      <Line dim>{singles} singles · {agents.filter(a => a.affair).length} secret affairs · {agents.filter(a => a.pregnant).length} expecting</Line>
      <Line dim><i>Consent always: both must say yes, sober.</i></Line>
    </Board>
  );
}

// ───────────────────────── town hall
export function CourtBlock({ ct }) {
  if (!ct) return null;
  const pending = ct.pending || [];
  return (
    <>
      <H note={ct.chief_justice ? <>Chief Justice <Who name={ct.chief_justice} /></> : 'no judge yet'}>⚖ Eden Court</H>
      {(ct.judges || []).length > 0 && <Line dim>judges: <Whos names={ct.judges} /></Line>}
      {pending.slice(0, 8).map(k => (
        <Line key={k.id} c="#f09ad8">📋 <Who name={k.plaintiff} /> v. <Who name={k.defendant} /> — {k.kind}{k.lawyer && <> (defended by <Who name={k.lawyer} />)</>}</Line>
      ))}
      {pending.length > 8 && <Line dim>… {pending.length - 8} more on the docket</Line>}
      {(ct.recent || []).filter(k => k.ruling).slice(0, 6).map(k => <Line key={k.id} dim>🔨 {k.ruling}</Line>)}
      {(ct.jailed || []).length > 0 && <Line c="#ff7b7b">🔒 in jail: <Whos names={ct.jailed.map(j => j.name)} /></Line>}
      {ct.police && (
        <Line dim>👮 {ct.police.on_duty} officers on duty · catch chance {pct(ct.police.catch_chance)} · {(ct.police.open_cases || []).length} open cases</Line>
      )}
    </>
  );
}

export function Civic() {
  const w = useWorld();
  const c = useApi('/civic');
  const counts = useKindCounts(K.CIVIC, [['bar_fight', 'bar fights'], ['theft', 'thefts'], ['case_filed', 'cases filed'], ['verdict', 'verdicts'], ['jailed', 'jailed'], ['police_solved', 'solved']]);
  if (!c) return <Loading />;
  const year = n(w.status?.year), days = Math.max(0, (n(c.next_election) - year) * 365);
  const shops = c.shops || [];
  return (
    <Board
      kpis={[
        { label: 'mayor', value: c.mayor || '—', color: '#ffd778' },
        { label: 'approval', value: pct(c.approval), note: <Meter v={c.approval} />, color: c.approval > 0.5 ? '#8fd3a8' : '#ff7b7b' },
        { label: 'treasury', value: money(c.treasury), color: '#8fd3a8' },
        { label: 'court', value: (c.court?.pending || []).length, note: 'cases waiting', color: '#f09ad8' },
        { label: 'in jail', value: (c.court?.jailed || []).length, color: '#ff7b7b' },
        { label: 'shops for sale', value: shops.filter(x => x.for_sale).length, color: '#ff9f6b' },
      ]}
      title="Town Hall" insightTitle="📊 Crime & justice (recent)" insight={<Bars rows={counts} />} kinds={K.CIVIC} feedTitle="Civic life · elections · sales · kindness & grudges"
    >
      <H>🏛 Mayor: <b className="gold"><Who name={c.mayor} /></b></H>
      <KV k="policy">{c.policy_label || '—'}</KV>
      <KV k="approval"><Meter v={c.approval} /> {pct(c.approval)}</KV>
      <KV k="clerk"><Who name={c.clerk} /></KV>
      <KV k="treasury">{usd(c.treasury)}</KV>
      <KV k="next election">in {days.toFixed(0)} days <a className="who-link" onClick={() => w.go('election')}>see the race →</a></KV>
      {(c.candidates || []).length > 0 && <H>🗳 On the ballot</H>}
      {(c.candidates || []).map(k => <Line key={k.name} c="#ffd778"><Who name={k.name} /> — {k.slogan}</Line>)}
      {(c.past_mayors || []).length > 0 && <Line dim>past: <Whos names={c.past_mayors.map(p => p.name)} /></Line>}
      <CourtBlock ct={c.court} />
      <H>🏪 Shops & owners</H>
      {shops.map(sh => (
        <div className="shop" key={sh.id}>
          <a className="who-link" onClick={() => w.openPlace(sh.id)}>{kindIcon(sh.kind)} {sh.name}</a>
          <span className="dim"> {sh.owner ? <>owned by <Who name={sh.owner} /></> : 'town-run'}{sh.tenant && <> · 🔑 rented to <Who name={sh.tenant} /> {usd(sh.rent)}/day</>} · {(sh.staff || []).length} staff · takings {usd(sh.takings)}</span>
          {sh.for_sale && <b className="red"> 🏷 FOR SALE {usd(sh.price)}</b>}
          <button className="mini" onClick={() => w.act('/sell/' + sh.id, {}, 'Put up for sale.')}>sell</button>
        </div>
      ))}
    </Board>
  );
}

// ───────────────────────── economy
export function Economy() {
  const w = useWorld(), { agents, status: s } = w;
  const bank = useApi('/bank', 10000), civic = useApi('/civic', 10000), market = useApi('/market', 10000), growth = useApi('/growth', 15000);
  const biz = useApi('/businesses', 15000), products = useApi('/products', 30000);
  const e = market?.economy || {};
  const adults = adultsOf(agents).length, live = alive(agents);
  const jobless = live.filter(a => a.age >= 18 && a.age < 65 && !a.title).length;
  const wealth = live.reduce((t, a) => t + n(a.money) + n(a.savings), 0);
  const top = useMemo(() => [...(growth?.businesses || [])].sort((a, b) => b.last_12_months - a.last_12_months).slice(0, 14).map(b => [b.name, n(b.last_12_months), '#82dc8c']), [growth]);
  const ads = new Set((civic?.ads || []).map(a => a.business));
  const open = new Set(civic?.cuisines_open || []);
  const waiting = (civic?.cuisines_all || []).filter(c => !open.has(c));
  const sat = useMemo(() => live.filter(a => typeof a.satisfaction === 'number').sort((a, b) => a.satisfaction - b.satisfaction).slice(0, 8), [agents]);
  const openBiz = (biz?.businesses || []).filter(b => !b.closed);
  const made = useMemo(() => { const m = new Map(); for (const p of products?.products || []) { if (!m.has(p.business)) m.set(p.business, []); m.get(p.business).push(p); } return m; }, [products]);
  return (
    <Board
      kpis={[
        { label: 'GDP / year', value: money(e.gdp), note: `${money(e.per_person)} each`, color: '#8fd3a8' },
        { label: 'companies', value: s?.businesses_open ?? 0, note: 'open', color: '#7fe0ea' },
        { label: 'products', value: products?.products?.length ?? '…', note: 'Eden-made', color: '#c9a3ff' },
        { label: 'no job', value: jobless, note: `of ${adults} adults`, color: jobless * 5 > adults ? '#ff7b7b' : undefined },
        { label: "people's wealth", value: money(wealth), note: `avg ${money(wealth / Math.max(1, live.length))}`, color: '#ffd27a' },
      ]}
      title="Economy" insightTitle="📊 Top companies · sales last 12 months" insight={<Bars rows={top} fmt={money} />} kinds={K.ECON} feedTitle="Jobs · applications · ads · deals"
    >
      {bank && <Line c="#8fd3a8">🏦 Bank: {usd(bank.deposits)} saved · {usd(bank.lent)} lent · reserves {usd(bank.reserves)} <a className="who-link" onClick={() => w.go('bank')}>details →</a></Line>}
      <KV k="wages">{money(e.wages)}</KV>
      <KV k="profits, rents & royalties">{money(e.profits_rents_royalties)}</KV>
      <KV k="public services">{money(e.public_services)}</KV>
      <H>🍽 Restaurants (resident-owned)</H>
      {(civic?.shops || []).filter(x => x.kind === 'restaurant').map(sh => (
        <Line key={sh.id} c="#ff8c64">🍝 <a className="who-link" onClick={() => w.openPlace(sh.id)}>{sh.name}</a> ({sh.cuisine}) — <Who name={sh.owner} /> · cooks: <Whos names={sh.staff} short /> · takings {usd(sh.takings)}</Line>
      ))}
      {waiting.length > 0 && <Line dim>not yet opened: {waiting.join(', ')} (waiting for a cook with savings)</Line>}
      <H note={openBiz.length}>⚙ Businesses and what they make</H>
      {openBiz.length === 0 && <Line dim>nobody has founded a company yet</Line>}
      {openBiz.slice(0, 60).map(b => (
        <div key={b.id} className="biz">
        <Line>
          <a className="who-link" onClick={() => w.openPlace(b.place)}>{b.name}</a> <span className="dim">(<Whos names={b.owners} short />)</span> worth ~{usd(b.value)} · funds {usd(b.funds)}{ads.has(b.name) && ' 📣 advertising'}{b.for_sale != null && <b className="red"> 🏷 for sale {usd(b.for_sale)}</b>}
        </Line>
        <BizProducts products={made.get(b.name)} />
        </div>
      ))}
      {openBiz.length > 60 && <Line dim>… and {openBiz.length - 60} more</Line>}
      <H>💼 Job happiness (lowest first)</H>
      {sat.map(a => <Line key={a.id} dim><Meter v={a.satisfaction} /> <Who name={a.name} id={a.id} /> {a.title}</Line>)}
    </Board>
  );
}

// ───────────────────────── family
export function Family() {
  const w = useWorld(), { agents, status: s } = w;
  const fam = useApi('/families', 20000);
  const [q, setQ] = useState('');
  const id = w.focus ?? agents[0]?.id;
  const d = useApi(id != null ? '/agents/' + id : null, 15000);
  const live = alive(agents);
  const bands = [[0, 6, '0–5'], [6, 18, '6–17'], [18, 30, '18–29'], [30, 45, '30–44'], [45, 55, '45–54'], [55, 200, '55+']];
  const count = (lo, hi, g) => live.filter(a => a.age >= lo && a.age < hi && a.gender === g).length;
  const mx = Math.max(1, ...bands.map(([lo, hi]) => live.filter(a => a.age >= lo && a.age < hi).length));
  const hits = q.trim() ? agents.filter(a => a.name.toLowerCase().includes(q.trim().toLowerCase())).slice(0, 8) : [];
  const families = fam?.families || [];
  return (
    <Board
      kpis={[
        { label: 'population', value: (s?.population?.alive ?? 0) + (s?.population?.asleep ?? 0), note: `${s?.population?.dead ?? 0} died`, color: '#7fe0ea' },
        { label: 'children', value: live.filter(a => a.age < 18).length, note: 'under 18', color: ACCENTS[2] },
        { label: 'elders', value: live.filter(a => a.age >= 55).length, note: '55 and over' },
        { label: 'generations', value: Math.max(0, ...agents.map(a => a.generation || 0)) + 1, note: 'so far', color: ACCENTS[4] },
        { label: 'family lines', value: families.length, color: ACCENTS[0] },
      ]}
      title={`🌳 ${d?.agent?.name || '—'}'s family tree`} insightTitle="📊 Population pyramid"
      insight={
        <div className="pyramid">
          <div className="py-row dim"><span>men ♂</span><b>age</b><span>♀ women</span></div>
          {[...bands].reverse().map(([lo, hi, lab]) => {
            const m = count(lo, hi, 'male'), f = count(lo, hi, 'female');
            return (
              <div className="py-row" key={lab}>
                <span className="l">{m} <i style={{ width: (m / mx) * 100 + '%', background: '#78aaff' }} /></span><b>{lab}</b>
                <span className="r"><i style={{ width: (f / mx) * 100 + '%', background: '#ff8cbe' }} /> {f}</span>
              </div>
            );
          })}
        </div>
      }
    >
      <input className="field" placeholder="whose tree? type a name…" value={q} onChange={e => setQ(e.target.value)} />
      {hits.map(a => <Line key={a.id}><a className="who-link" onClick={() => { w.setFocus(a.id); setQ(''); }}>{a.name}</a></Line>)}
      <pre className="tree">{(d?.family || []).map((t, i) => <div key={i} className={t.includes('✝') ? 'dim' : /^(Grandparents|Parents|Siblings)/.test(t) ? 'cyan' : ''}>{t}</div>)}</pre>
      {d && !(d.family || []).length && <Line dim>No family recorded for this person yet.</Line>}
      <H note={families.length}>Every family line in Eden</H>
      {families.length === 0 && <Line dim>No children born in Eden yet — every family tree starts with the first baby.</Line>}
      <pre className="tree">{families.slice(0, 80).map((f, i) => <div key={i} className="fam">{f.map((t, j) => <div key={j} className={t.includes('✝') ? 'dim' : 'green'}>{t}</div>)}</div>)}</pre>
    </Board>
  );
}

// ───────────────────────── calendar
export function Calendar() {
  const { agents, status: s } = useWorld();
  const c = useApi('/civic', 15000);
  const live = alive(agents), year = n(s?.year);
  const days = ['Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday', 'Sunday'];
  const inDays = y => Math.max(0, (n(y) - year) * 365);
  const up = useMemo(() => live.map(a => [(1 - (a.age % 1)) * 365, a]).sort((x, y) => x[0] - y[0]).slice(0, 12), [agents]);
  return (
    <Board
      kpis={[
        { label: 'today', value: s?.weekday || '', note: yr(year), color: '#ffd778' },
        { label: 'weather', value: s?.rainy ? 'wet' : 'dry', note: s?.season, color: '#8ab4ff' },
        { label: 'next festival', value: s?.next_festival?.name || '—', note: `in ${inDays(s?.next_festival?.year).toFixed(0)} days`, color: ACCENTS[0] },
        { label: 'election', value: `${inDays(c?.next_election).toFixed(0)} days`, color: '#ffd778' },
        { label: 'birthdays', value: live.filter(a => (1 - (a.age % 1)) * 365 < 7).length, note: 'this week', color: ACCENTS[3] },
      ]}
      title="Calendar" insightTitle="🎂 Birthdays coming up"
      insight={up.map(([d, a]) => <Line key={a.id}><span style={{ color: ACCENTS[3] }}>🎂 in {d.toFixed(0)}d</span> <b><Who name={a.name} id={a.id} /></b> <span className="dim">turns {Math.floor(a.age) + 1}</span></Line>)}
      kinds={K.CAL} feedTitle="Weekends · festivals · sports · ups & downs"
    >
      <div className="week">{days.map((d, i) => <span key={d} className={d === s?.weekday ? 'today' : i >= 5 ? 'green' : 'dim'}>{d.slice(0, 3)}</span>)}</div>
      <Line dim>weekdays: work 9–5 · weekends: day-outs, matches, lie-ins</Line>
      <H>🎉 Coming up</H>
      {(c?.festivals || []).map((f, i) => <KV key={i} k={<span style={{ color: '#ffaac8' }}>{f.name}</span>}>in {inDays(f.year).toFixed(0)} days</KV>)}
      <KV k={<span className="gold">🗳 Mayoral election</span>}>in {inDays(c?.next_election).toFixed(0)} days</KV>
      <H>🌀 Going through something</H>
      {live.filter(a => a.crisis).map(a => <Line key={a.id} c="#c8aae6"><Who name={a.name} id={a.id} /> — mid-life crisis</Line>)}
      {live.filter(a => a.pregnant).map(a => <Line key={a.id} c="#f09ad8"><Who name={a.name} id={a.id} /> — expecting a baby</Line>)}
      {!live.some(a => a.crisis || a.pregnant) && <Line dim>everyone is steady just now</Line>}
    </Board>
  );
}

// ───────────────────────── bank
export function Bank() {
  const { agents } = useWorld();
  const b = useApi('/bank', 8000);
  if (!b) return <Loading />;
  const profit = n(b.interest_earned) + n(b.invest_income) - n(b.interest_paid) - n(b.written_off);
  const loans = b.loans || [], savers = b.savers || [], locked = b.children_locked || [], bad = b.defaulters || [];
  const top = Math.max(1, n(savers[0]?.balance)), ltop = Math.max(1, n(locked[0]?.balance));
  const buckets = [[0, 1e3, 'under $1k'], [1e3, 1e4, '$1k–10k'], [1e4, 5e4, '$10k–50k'], [5e4, 2e5, '$50k–200k'], [2e5, 1e15, '$200k+']];
  const pbs = b.private_banks || [], open = pbs.filter(p => p.failed == null);
  const allDep = n(b.deposits) + open.reduce((t, p) => t + n(p.deposits), 0);
  const banks = [{ name: 'Eden Savings Bank', owner: 'Town Hall', deposits: n(b.deposits), lent: n(b.lent), savers: savers.length, rate: b.savings_rate, town: true }, ...pbs.map(p => ({ ...p, deposits: n(p.deposits), lent: n(p.lent) }))];
  const rich = buckets.map(([lo, hi, lab], i) => [lab, adultsOf(agents).filter(a => { const v = n(a.money) + n(a.savings); return v >= lo && v < hi; }).length, ACCENTS[i]]);
  return (
    <Board
      kpis={[
        { label: 'banks', value: 1 + open.length, note: pbs.length > open.length ? `${pbs.length - open.length} failed` : `${open.length} private`, color: '#c9a7ff' },
        { label: 'deposits', value: money(allDep), note: 'all banks', color: '#8fd3a8' },
        { label: 'on loan', value: money(n(b.lent) + open.reduce((t, p) => t + n(p.lent), 0)), note: 'all banks', color: '#ffd27a' },
        { label: 'reserves', value: money(b.reserves), color: '#7fe0ea' },
        { label: 'capital', value: money(b.equity), color: b.equity >= 0 ? '#8fd3a8' : '#ff7b7b' },
        { label: 'defaults', value: bad.length, note: 'bad credit', color: '#ff7b7b' },
      ]}
      title="Bank" insightTitle="📊 How rich are Edenites? (adults)" insight={<Bars rows={rich} />} kinds={K.BANK} feedTitle="Accounts · loans · repayments · defaults"
    >
      <H note={`${banks.length} banks`}>🏦 Eden's banks</H>
      {banks.map((k, i) => (
        <Line key={k.name} c={k.failed != null ? '#ff7b7b' : undefined}>
          <b style={{ color: k.failed != null ? '#ff7b7b' : ACCENTS[i % ACCENTS.length] }}>{k.name}</b> <span className="dim">{k.town ? 'Town Hall' : <Who name={k.owner} />}</span>{' '}
          <Meter v={k.deposits / Math.max(1, allDep)} color={ACCENTS[i % ACCENTS.length]} /> {pct(k.deposits / Math.max(1, allDep))} of deposits · {money(k.deposits)} · {k.savers} savers
          {k.failed != null && ` · failed ${yr(k.failed)}`}
        </Line>
      ))}
      {pbs.map(p => {
        const top = p.top_savers || [], tmax = Math.max(1, n(top[0]?.balance));
        const margin = n(p.loan_income) - n(p.interest_paid) - n(p.bad_loans);
        return (
          <Fragment key={p.name}>
            <H note={p.failed != null ? `failed ${yr(p.failed)}` : 'private'}>🏛 {p.name}</H>
            <Line dim>owned by <Who name={p.owner} /> · pays savers {pct(p.rate, 1)} a year</Line>
            <KV k="deposits">{usd(p.deposits)}</KV>
            <KV k="on loan">{usd(p.lent)} <Meter v={n(p.lent) / Math.max(1, n(p.deposits))} color="#ffd27a" /> {pct(n(p.lent) / Math.max(1, n(p.deposits)))} of deposits</KV>
            <KV k="cash reserve">{usd(p.reserve)}</KV>
            <KV k="earned">loan interest {usd(p.loan_income)} − paid to savers {usd(p.interest_paid)} − bad loans {usd(p.bad_loans)} = <span className={margin >= 0 ? 'green' : 'red'}>{usd(margin)}</span></KV>
            <KV k="savers">{p.savers} now · {p.savers_ever} ever</KV>
            {top.length === 0 ? <Line dim>no savers yet — just opened</Line> : top.map((sv, i) => <Line key={i} c="#c9a7ff"><Who name={sv.name} /> <Meter v={n(sv.balance) / tmax} color="#c9a7ff" /> {usd(sv.balance)}</Line>)}
          </Fragment>
        );
      })}
      <H note="chartered by Town Hall">🏦 Eden Savings Bank</H>
      <Line dim>savings earn {pct(b.savings_rate, 1)} a year (first $20k) · loans from {pct(b.base_loan_rate)}</Line>
      <Line dim>staff: {(b.staff || []).length ? <Whos names={b.staff} /> : 'hiring'}</Line>
      <H>Balance sheet</H>
      <KV k="deposits">{usd(b.deposits)}</KV>
      <KV k="on loan">{usd(b.lent)}</KV>
      <KV k="reserves">{usd(b.reserves)}</KV>
      <KV k="capital"><span className={b.equity >= 0 ? 'green' : 'red'}>{usd(b.equity)}</span></KV>
      <Line dim>interest earned {usd(b.interest_earned)} + investments {usd(b.invest_income)} − paid to savers {usd(b.interest_paid)} − written off {usd(b.written_off)} = {usd(profit)}</Line>
      <Line dim>loans repaid {b.loans_repaid} · rejected {b.loans_rejected} · defaults {bad.length}</Line>
      <H note={loans.length}>💳 Open loans</H>
      {loans.length === 0 && <Line dim>nobody owes the bank anything right now</Line>}
      {loans.slice(0, 120).map((l, i) => {
        const paid = 1 - n(l.balance) / Math.max(1, n(l.principal) * (1 + n(l.rate)));
        return (
          <Line key={i} c={l.missed > 10 ? '#ff7b7b' : l.missed > 0 ? '#e6c846' : undefined}>
            <Who name={l.borrower} /> <Meter v={paid} /> owes {usd(l.balance)} of {usd(l.principal)} at {pct(l.rate)} · {usd(l.daily)}/day · <span className="dim">{l.purpose}</span>{l.missed > 0 && ` ⚠ ${l.missed} days behind`}
          </Line>
        );
      })}
      <H note={`${savers.length} accounts`}>💰 Savers</H>
      {savers.slice(0, 150).map((sv, i) => <Line key={i} c="#8fd3a8"><Who name={sv.name} /> <Meter v={sv.balance / top} color="#8fd3a8" /> {usd(sv.balance)}</Line>)}
      {savers.length > 150 && <Line dim>… and {savers.length - 150} more</Line>}
      {locked.length > 0 && <H note={locked.length}>🔒 Locked for children (released at 18)</H>}
      {locked.slice(0, 80).map((c, i) => <Line key={i} c="#7fe0ea"><Who name={c.name} /> <Meter v={c.balance / ltop} color="#7fe0ea" /> {usd(c.balance)} <span className="dim">age {n(c.age).toFixed(0)} · unlocks in {n(c.unlocks_in_years).toFixed(1)} years</span></Line>)}
      {bad.length > 0 && <><H note={bad.length}>⛔ Bad credit</H><Line c="#ff7b7b"><Whos names={bad.map(x => x.name)} max={80} /></Line></>}
    </Board>
  );
}

// ───────────────────────── politics
export function PoliticsBlock({ c, p }) {
  const b = p.budget || {};
  const lvl = Math.min(3, b.alert || 0), tag = ['ok', '⚠ shrinking', '🚨 CRISIS', '💀 nearly broke'][lvl];
  return (
    <>
      <H>🏛 Mayor: <b className="gold"><Who name={c?.mayor} /></b>{p.acting_mayor && ' (acting)'}</H>
      <KV k="approval"><Meter v={p.approval} /> {pct(p.approval)} · {p.unhappy || 0} adults fed up with the mayor</KV>
      <KV k="💰 treasury"><span className={lvl >= 2 ? 'red' : lvl === 1 ? 'gold' : 'green'}>{usd(b.treasury)} ({n(b.trend_30d) >= 0 ? '+' : ''}{usd(b.trend_30d)}/30d{b.runway_days != null && ` · ~${n(b.runway_days).toFixed(0)} days left`}) · budget: {tag}</span></KV>
      {b.debt > 0 && <KV k="town debt">{usd(b.debt)}</KV>}
      <Line dim>30d out: {(b.spending || []).map(x => `${x[0]} ${usd(x[1])}`).join(' · ') || '—'}</Line>
      <Line dim>30d in: {(b.income || []).map(x => `${x[0]} ${usd(x[1])}`).join(' · ') || '—'}</Line>
      <H>🎗 Parties</H>
      {(p.parties || []).map(pt => (
        <div key={pt.name} className="party">
          <b style={{ color: '#78b4ff' }}>{pt.name}</b> {pt.members}👤 {pt.seats}🪑 <Who name={pt.leader} />
          <div className="dim">{pt.platform} — {pt.slogan}</div>
          {pt.founder && <div className="dim">founded by <Who name={pt.founder} /> in year {n(pt.founded).toFixed(1)}{pt.split_from && `, split from the ${pt.split_from}`} — {pt.why}</div>}
        </div>
      ))}
      {(p.former_parties || []).length > 0 && <Line dim>wound up: {p.former_parties.map(x => x.name).join(', ')}</Line>}
      <Line dim>independents: {p.independents || 0}</Line>
      <H>🪑 Eden Council ({p.seats ?? (p.council || []).length} seats, meets Mondays)</H>
      {(p.council || []).length === 0 && <Line dim>no council yet</Line>}
      {(p.council || []).map(m => <Line key={m.name}>{m.speaker ? '★ ' : ''}<Who name={m.name} /> — <span className="dim">{m.party || 'independent'}</span></Line>)}
      <H>📜 Laws in force</H>
      {(p.laws || []).length === 0 && <Line dim>none yet</Line>}
      {(p.laws || []).map(l => <Line key={l.law} c="#8fd3a8">{l.law} — {l.effect}</Line>)}
      <H>🗳 Recent votes</H>
      {(p.motions || []).slice(0, 8).map((m, i) => <Line key={i} dim>{String(m.what || '').split(':')[0]} {m.title} — {m.vetoed ? 'vetoed' : m.passed ? 'passed' : 'failed'} {m.yes}–{m.no} (<Who name={m.proposer} />)</Line>)}
      <H>✊ Protests</H>
      {(p.protests || []).length === 0 && <Line dim>none yet</Line>}
      {(p.protests || []).slice(0, 6).map((x, i) => <Line key={i} c="#ff963c"><Who name={x.organiser} /> led {x.turnout} {x.cause}{x.rowdy && ' (rowdy)'}</Line>)}
    </>
  );
}

export function Politics() {
  const c = useApi('/civic', 8000);
  if (!c) return <Loading />;
  const p = c.politics || {}, tr = n(p.budget?.trend_30d), parties = p.parties || [];
  return (
    <Board
      kpis={[
        { label: 'approval', value: pct(p.approval), note: <Meter v={p.approval} />, color: '#ffd778' },
        { label: 'treasury 30d', value: (tr >= 0 ? '+' : '') + money(tr), note: money(p.budget?.treasury), color: tr >= 0 ? '#8fd3a8' : '#ff7b7b' },
        { label: 'parties', value: parties.length, note: `${p.independents || 0} independents`, color: '#8ab4ff' },
        { label: 'laws', value: (p.laws || []).length, note: 'in force', color: '#8fd3a8' },
        { label: 'protests', value: (p.protests || []).length, note: `${p.unhappy || 0} fed up`, color: '#ff963c' },
      ]}
      title="Politics" insightTitle="📊 Party strength"
      insight={<><Line dim>Members</Line><Bars rows={parties.map((x, i) => [x.name, x.members, ACCENTS[i % 6]])} /><Line dim>Council seats</Line><Bars rows={parties.map((x, i) => [x.name, x.seats, ACCENTS[i % 6]])} /></>}
      kinds={K.POL} feedTitle="Parties · Council · protests · elections"
    >
      <PoliticsBlock c={c} p={p} />
    </Board>
  );
}

// ───────────────────────── stocks
export function StocksBlock({ m }) {
  const w = useWorld();
  const [sort, setSort] = useState('market_cap');
  const e = m.economy || {};
  const ch = m.index != null && m.index_30d_ago ? m.index / m.index_30d_ago - 1 : null;
  const ls = useMemo(() => [...(m.listings || [])].sort((a, b) => n(b[sort]) - n(a[sort])), [m, sort]);
  const col = v => (v > 0 ? '#8fd3a8' : v < 0 ? '#ff7b7b' : '#9aa3b5');
  const th = (k, t) => <th className={'sortable' + (sort === k ? ' on' : '')} onClick={() => setSort(k)}>{t}</th>;
  return (
    <>
      <H note={m.open ? null : '(not open yet)'}>📈 Eden Stock Exchange</H>
      {m.index != null
        ? <Line>Eden Index <b>{n(m.index).toFixed(1)}</b> <span style={{ color: col(ch) }}>{ch != null && signedPct(ch) + ' 30d'}</span> <Spark vals={m.index_history} w={180} /></Line>
        : <Line dim>no companies listed yet — a company needs a year in business and $15k a year in sales</Line>}
      <Line dim>GDP {money(e.gdp)}/yr · {usd(e.per_person)} per person · market cap {money(e.stock_market_cap)} · exchange cash {usd(m.exchange_cash)}</Line>
      {ls.length > 0 && (
        <div className="tbl-wrap">
          <table className="tbl">
            <thead><tr><th>Company</th>{th('price', 'Price')}{th('change_1d', '1d')}{th('change_30d', '30d')}{th('market_cap', 'Mkt cap')}{th('raised_for_company', 'Raised')}<th>30-day</th><th>Top holders</th></tr></thead>
            <tbody>
              {ls.slice(0, 150).map((l, i) => (
                <tr key={i} title={`listed ${yr(l.listed)} at $${n(l.ipo_price).toFixed(2)} · fair $${n(l.fair_value).toFixed(2)} · ${l.unsold_ipo_shares} unsold`}>
                  <td>{l.venture && '◆ '}{l.company}</td>
                  <td className="num">${n(l.price).toFixed(2)}</td>
                  <td className="num" style={{ color: col(l.change_1d) }}>{signedPct(l.change_1d)}</td>
                  <td className="num" style={{ color: col(l.change_30d) }}>{signedPct(l.change_30d)}</td>
                  <td className="num">{money(l.market_cap)}</td>
                  <td className="num">{money(l.raised_for_company)}</td>
                  <td><Spark vals={l.history} color={col(l.change_30d)} w={90} h={18} /></td>
                  <td className="dim">{(l.top_holders || []).slice(0, 3).map((h, i) => <span key={i}>{i > 0 && ', '}<Who name={h[0]} short /> {h[1]}</span>)}</td>
                </tr>
              ))}
            </tbody>
          </table>
          {ls.length > 150 && <Line dim>… and {ls.length - 150} more listings</Line>}
        </div>
      )}
      <SalesBlock m={m} />
      <H>💼 Biggest investors</H>
      {(m.top_investors || []).length === 0 && <Line dim>nobody holds shares yet</Line>}
      {(m.top_investors || []).slice(0, 10).map((x, i) => <KV key={i} k={<Who name={x[0]} />}>{usd(x[1])}</KV>)}
      {w.status && null}
    </>
  );
}

const SALE_WHY = { bills: 'to pay bills', profit: 'taking profit', panic: 'in a panic' };

function SalesBlock({ m }) {
  const s = m.sales_30d || {}, rs = m.recent_sales || [];
  const col = v => (v > 0 ? '#8fd3a8' : v < 0 ? '#ff7b7b' : '#9aa3b5');
  if (!s.days && !rs.length) return null;
  return (
    <>
      <H note={`last ${n(s.days)} days`}>🔻 Who's selling</H>
      <Line>{n(s.sellers)} sales · {n(s.shares)} shares · {usd(s.value)} <span style={{ color: col(s.gain) }}>({n(s.gain) >= 0 ? 'gained' : 'lost'} {usd(Math.abs(n(s.gain)))})</span> <Spark vals={s.daily_value} color="#ff9b7b" w={120} h={18} /></Line>
      <Line dim>why: {n(s.bills)} to pay bills · {n(s.profit)} taking profit · {n(s.panic)} in a panic</Line>
      {n(s.stuck) > 0 && <Line c="#e6c846">{n(s.stuck)} tries to sell ({usd(s.stuck_value)}) couldn't sell to the exchange (no cash) — those holders leave sell orders for other investors</Line>}
      {(m.waiting_sales || []).length > 0 && <Line dim>⏳ {m.waiting_sales.length} sell orders waiting for a buyer · {usd(m.waiting_sales.reduce((t, x) => t + n(x.value), 0))} — {m.waiting_sales.slice(0, 4).map(x => `${x.seller.split(' ')[0]} (${x.qty} ${x.company})`).join(', ')}</Line>}
      {rs.slice(0, 10).map((x, i) => (
        <Line key={i} dim={x.value < 200}>y{n(x.year).toFixed(2)} <Who name={x.seller} short /> sold {x.qty} {x.company} @ ${n(x.price).toFixed(2)} {SALE_WHY[x.why] || x.why}{x.buyer !== 'the exchange' && <> → {x.buyer}</>} <span style={{ color: col(x.gain) }}>{n(x.gain) >= 0 ? '+' : '−'}{usd(Math.abs(n(x.gain)))}</span></Line>
      ))}
    </>
  );
}

export function Stocks() {
  const m = useApi('/market', 8000);
  if (!m) return <Loading />;
  const ls = m.listings || [], idx = n(m.index), ch = m.index_30d_ago ? idx / m.index_30d_ago - 1 : 0;
  const comp = m.competition || {};
  const movers = [...ls].map(l => [l.company, Math.abs(n(l.change_30d)) * 100, n(l.change_30d) >= 0 ? '#8fd3a8' : '#ff7b7b']).sort((a, b) => b[1] - a[1]).slice(0, 8);
  return (
    <Board
      kpis={[
        { label: 'Eden Index', value: m.index != null ? idx.toFixed(1) : '—', note: signedPct(ch) + ' 30d', color: ch >= 0 ? '#8fd3a8' : '#ff7b7b' },
        { label: 'listed', value: ls.length, note: 'companies', color: '#7fe0ea' },
        { label: 'market cap', value: money(ls.reduce((t, l) => t + n(l.market_cap), 0)), color: '#ffd27a' },
        { label: 'top investor', value: m.top_investors?.[0]?.[0] || '—', note: money(m.top_investors?.[0]?.[1]), color: '#c9a3ff' },
        { label: 'exchange cash', value: money(m.exchange_cash) },
      ]}
      title="Stocks" insightTitle="📊 Competition & movers"
      insight={
        <>
          <Line dim>Companies per market (red: crowded — the leader buys out the weakest)</Line>
          <Bars rows={(comp.markets || []).map(x => [`${x.market} · ${x.leader}`, x.companies, x.saturated ? '#ff7b7b' : '#8fd3a8'])} />
          {(comp.takeovers || []).length > 0 && <Line dim>Recent takeovers</Line>}
          {(comp.takeovers || []).slice(0, 4).map((t, i) => <Line key={i} c="#e6c846">y{n(t.year).toFixed(1)} {t.buyer} ← {t.target} ({usd(t.price)})</Line>)}
          <Line dim>Biggest movers · 30 days</Line>
          <Bars rows={movers} fmt={v => v.toFixed(1) + '%'} />
        </>
      }
      kinds={K.STOCK} feedTitle="IPOs · trades · surges & crashes"
    >
      <StocksBlock m={m} />
    </Board>
  );
}

// ───────────────────────── transit
const LINE_COL = { yellow: '#fad228', red: '#e63c3c', blue: '#4682f0', green: '#3cbe64' };
export function TransitBlock({ t }) {
  const r = t.roads || {}, b = t.bus || {}, m = t.metro || {}, om = t.old_mill || {}, pop = t.population || 0;
  const commutes = Object.entries(t.commutes || {}), total = Math.max(1, commutes.reduce((s, [, v]) => s + v, 0));
  return (
    <>
      <H note={`population ${pop}`}>🚦 Getting around Eden</H>
      <H>🛣 Roads</H>
      {r.built ? (
        <>
          <Line c={r.condition < 0.4 ? '#ff7b7b' : r.condition < 0.6 ? '#e6c846' : '#8fd3a8'}>{n(r.km).toFixed(0)} km · {r.lanes} lanes · condition <Meter v={r.condition} /> {pct(r.condition)}</Line>
          <Line c={r.congestion > 1 ? '#ff7b7b' : undefined}>traffic <Meter v={r.congestion} /> {pct(r.congestion)}{r.congestion > 1 && ' 🚗 JAMMED'}</Line>
        </>
      ) : <Line dim>dirt tracks — Town Hall paves roads once Eden has {r.built_at_population} people</Line>}
      {t.signals && (t.signals.lights > 0 || t.signals.crossings > 0) ? (
        <>
          <Line c={t.signals.dark ? '#ff7b7b' : undefined}>🚦 {t.signals.lights}/{t.signals.junctions} junctions with lights{t.signals.faulty ? ` (${t.signals.faulty} broken)` : ''} · 🦓 {t.signals.crossings} zebra crossings{t.signals.dark && ' · LIGHTS OUT (blackout)'}</Line>
          <Line dim>{t.signals.crashes_30d} junction crashes in the last 30 days · {t.signals.crashes} in all</Line>
        </>
      ) : r.built && <Line dim>no traffic lights yet — Town Hall signals the busiest junctions from 50 people</Line>}
      <H>🚂 Railway · Eden Keleti</H>
      {t.rail?.stage === 'open' ? (
        <>
          <Line c="#8fd3a8">{t.rail.trains_today} trains today{t.rail.delayed_today ? ` · ${t.rail.delayed_today} late (${t.rail.delay_reason})` : ' · all on time'} · {t.rail.visitors_today} visitors off the trains</Line>
          <Line dim>{t.rail.trippers_today} day-trippers · freight saved the works {usd(t.rail.freight_today)} today ({usd(t.rail.freight_total)} in all) · {n(t.rail.passengers_total).toLocaleString()} passengers since {yr(t.rail.opened)}</Line>
          <Line dim>level crossing: {t.rail.barriers ? 'barriers and bells' : `open, no barriers (${t.rail.near_misses} near misses)`} · staff: <Whos names={t.rail.staff} /></Line>
        </>
      ) : t.rail?.stage === 'building' ? <Line c="#e6c846">🚧 laying track <Meter v={t.rail.built_pct} /> {pct(t.rail.built_pct)}</Line>
        : <Line dim>not yet — Town Hall builds the railway at {t.rail?.starts_at_population ?? 130} people with {usd((t.rail?.cost ?? 90000) * 0.4 + 30000)} in the treasury</Line>}
      <H>🚌 Eden Bus Service</H>
      {b.running ? (
        <>
          <Line>{b.buses} buses (target {t.bus_target}) · {b.riders_today} riders today / {n(b.seats).toFixed(0)} seats · ${n(b.fare).toFixed(2)} a ride</Line>
          <Line dim>drivers: <Whos names={b.drivers} /></Line>
        </>
      ) : <Line dim>not yet — buses start running when Eden reaches {b.starts_at_population} people ({Math.max(0, n(b.starts_at_population) - pop)} to go)</Line>}
      <H>🚇 Eden Metro</H>
      {m.stage === 'open' ? <Line c="#8fd3a8">open since {yr(m.opened)} · {m.riders_today} riders today · {usd(m.fare)} a ride</Line>
        : m.stage === 'under construction' ? <Line c="#e6c846">🚧 under construction <Meter v={m.built_pct} /> {pct(m.built_pct)}</Line>
        : <Line dim>not yet — needs {m.starts_at_population} people, busy roads or buses, and ${(n(m.cost) / 2000 + 10).toFixed(0)}k in the treasury to start</Line>}
      {(t.lines || []).length > 0 && <H>🚉 Lines</H>}
      {(t.lines || []).map(l => {
        const col = LINE_COL[l.color] || '#fff';
        return (
          <div key={l.id} className="tline">
            <b className="badge" style={{ background: col }}>{l.id}</b> <span style={{ color: col }}>{l.name}</span>{' '}
            {l.stage === 'open' ? `${l.riders_today} riders / ${l.capacity} a day` : l.stage === 'building' ? <>🚧 <Meter v={l.built_pct} /> {pct(l.built_pct)}</> : `planned — from ${l.needs_population} people`}
            <div className="dim">{(l.stations || []).join(' · ')}</div>
          </div>
        );
      })}
      {t.mountains && (
        <>
          <H note={`${t.mountains.hikes_total || 0} hikes in all`}>⛰ Mountains · hiking</H>
          {(t.mountains.trails || []).map(tr => <KV key={tr.name} k={`${'▲'.repeat(tr.difficulty)} ${tr.name}`}>{tr.hikers_today} today <span className="dim">· {tr.km} km · {tr.sight}</span></KV>)}
          <Line dim>{t.mountains.injuries} injuries · {t.mountains.rescues} mountain rescues · trail hut: {t.mountains.hut_open ? `open since ${yr(t.mountains.hut_open)}` : 'not yet (built after a few rescues)'}</Line>
          <H note={`${t.mountains.tourists_today || 0} tourists today`}>🎡 Tourist destinations</H>
          {(t.mountains.destinations || []).length === 0 && <Line dim>none yet — the mayor may dream one up once Eden has 120 people and money to spare</Line>}
          {(t.mountains.destinations || []).map(d => (
            <Line key={d.key} c={d.stage === 'open' ? '#8fd3a8' : d.stage === 'rejected' ? '#ff7b7b' : '#e6c846'}>
              {d.name} — {d.stage === 'open' ? <>{d.visitors_today} visitors · {d.locals_today} locals today · {n(d.visitors_total).toLocaleString()} in all · reputation <Meter v={d.reputation} /></>
                : d.stage === 'building' ? <>🚧 <Meter v={d.built_pct} /> {pct(d.built_pct)}</> : <>turned down by the Council {d.votes?.[1]}–{d.votes?.[0]}</>}
              <span className="dim"> · Mayor {d.by}'s idea</span>
            </Line>
          ))}
          {(t.mountains.ideas_left || []).length > 0 && <Line dim>still to dream of: {t.mountains.ideas_left.map(x => x.name).join(' · ')}</Line>}
        </>
      )}
      <H>🧭 How people get to work</H>
      {commutes.map(([k, v]) => <KV key={k} k={k}>{v} <Meter v={v / total} color="#8ab4ff" /></KV>)}
      <H>🪚 Old Mill Workshop</H>
      <Line>town crew {(om.crew || []).length}/{om.crew_target}: {(om.crew || []).length ? <Whos names={om.crew} /> : 'hiring'}</Line>
      <Line dim>{om.repairs_total} bikes repaired · public works {pct(om.public_works_discount)} cheaper</Line>
      {om.annex_tenant?.company ? <Line c="#8fd3a8">factory floor leased to {om.annex_tenant.company} ({usd(om.annex_tenant.rent_per_day)}/day)</Line> : <Line dim>factory floor: free to lease for a company that has outgrown its own</Line>}
      <Line dim>fares, last 30 days: {usd(t.fares_last_30_days)}</Line>
    </>
  );
}

export function Transit() {
  const t = useApi('/transit', 8000);
  if (!t) return <Loading />;
  const q = n(t.roads?.condition), cg = n(t.roads?.congestion);
  return (
    <Board
      kpis={[
        { label: 'roads', value: pct(q), note: `${n(t.roads?.km).toFixed(0)} km`, color: q > 0.6 ? '#8fd3a8' : '#ff7b7b' },
        { label: 'traffic', value: pct(cg), note: cg > 1 ? 'jammed' : 'flowing', color: cg > 1 ? '#ff7b7b' : '#8fd3a8' },
        { label: 'buses', value: t.bus?.buses ?? 0, note: `${t.bus?.riders_today ?? 0} riders today`, color: '#f0c832' },
        { label: 'metro', value: t.metro?.stage || 'not yet', note: `${t.metro?.riders_today ?? 0} riders`, color: '#8ab4ff' },
        { label: 'fares 30d', value: money(t.fares_last_30_days), color: '#8fd3a8' },
      ]}
      title="Transit" insightTitle="📊 How Eden gets to work" insight={<Bars rows={Object.entries(t.commutes || {}).map(([k, v], i) => [k, v, ACCENTS[i % 6]])} />} kinds={K.TRANSIT} feedTitle="Roads · rail · hills · tourism"
    >
      <TransitBlock t={t} />
    </Board>
  );
}

export const Loading = () => <div className="board"><div className="dim pad">Asking Eden…</div></div>;
export { first };
