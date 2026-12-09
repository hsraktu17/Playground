import { useMemo, useState } from 'react';
import { useApi } from '../api.js';
import { VENTURE } from '../kinds.js';
import { Bars, Card, H, KV, KindFeed, Kpis, Line, Meter, Pretty, Spark, Who, Whos, money, n, pct, usd, useWorld, yr } from '../ui/bits.jsx';
import { Loading } from './Boards.jsx';
import { TechProducts, sellsLine } from './Products.jsx';

const WHY = { losing_money: 'losing money', owner_broke: 'owner out of money', overstaffed: 'overstaffed', slump: 'sales slump', thin_work: 'not enough work', new_management: 'new management', automation: 'new machines', performance: 'fired: poor performance', jailed: 'in jail' };
const DAYS90 = 90 / 365;
/** Layoffs at a venture in the last 90 days. */
const recentCuts = (v, year) => (v.layoffs || []).filter(x => year - x.at < DAYS90);

const STAGE = { open: '#8fd3a8', building: '#e6c846', planned: '#8ab4ff', merged: '#9aa3b5', abandoned: '#ff7b7b', stalled: '#ff963c' };

/** Everything about one venture: the build, the books, the people, the shares. */
export function VentureDetail({ v }) {
  const w = useWorld();
  const [tab, setTab] = useState('products');
  if (!v) return <Line dim>Nothing to show yet.</Line>;
  const year = w.status?.year ?? 0;
  const ops = v.ops || {}, months = ops.months || [], esop = v.esop || {}, tech = v.tech;
  const tabs = [['products', 'Products'], ['books', 'Books'], ['people', 'People'], ['shares', 'Shares'], ...(tech ? [['tech', 'Tech']] : []), ['all', 'Everything']];
  const numKeys = months[0] ? Object.keys(months[0]).filter(k => typeof months[0][k] === 'number') : [];
  const incomeKey = ['income', 'revenue', 'takings', 'sales'].find(k => numKeys.includes(k)) || numKeys[0];
  return (
    <div>
      <h2 className="v-name">{v.name} <small style={{ color: STAGE[v.stage] }}>{v.stage}</small> <small>{v.kind}{v.category && ` · ${v.category}`}</small></h2>
      {v.what && <Line dim><i>{v.what}</i></Line>}
      <Line>owner <Who name={v.owner} />{v.partner && <> · partner <Who name={v.partner} /> ({pct(v.partner_share)})</>}{v.town_owned && ' · town-owned'}{v.place != null && <> · <a className="who-link" onClick={() => w.openPlace(v.place)}>go inside →</a></>}</Line>
      {v.stage !== 'open' && v.built_pct < 1 && <Line c="#e6c846">🚧 built <Meter v={v.built_pct} w={160} /> {pct(v.built_pct)} · builders: <Whos names={v.builders} /></Line>}
      <div className="seg small">{tabs.map(([k, t]) => <button key={k} className={tab === k ? 'on' : ''} onClick={() => setTab(k)}>{t}</button>)}</div>
      {tab === 'products' && (tech ? (
        <>
          <Line dim>{(tech.products || []).filter(p => p.status === 'on_sale').length} on sale · {(tech.products || []).filter(p => p.status !== 'on_sale').length} being built · {money(tech.last_month_revenue)} taken last month</Line>
          <TechProducts tech={tech} />
        </>
      ) : (
        <>
          <H>What it sells</H>
          <Line>{v.what || ops.sort || v.category || v.kind}</Line>
          <div className="kv-grid">
            <KV k="price">{ops.price != null ? usd(ops.price) : null}</KV>
            <KV k="visitors today">{ops.visitors_today}</KV>
            <KV k="earned, last 30 days">{usd(v.income_30d)}</KV>
            <KV k="earned in all">{usd(v.income_total)}</KV>
            {v.residents > 0 && <KV k="residents">{v.residents}</KV>}
            {v.passengers > 0 && <KV k="passengers">{v.passengers}</KV>}
          </div>
          {(ops.regulars || []).length > 0 && <><H>Regulars</H><Pretty value={ops.regulars} /></>}
          {(ops.tenants || []).length > 0 && <><H>Tenants</H><Pretty value={ops.tenants} /></>}
        </>
      ))}
      {tab === 'books' && (
        <>
          <div className="kv-grid">
            <KV k="cost to build">{usd(v.cost)}</KV>
            <KV k="earned, last 30 days">{usd(v.income_30d)}</KV>
            <KV k="earned in all">{usd(v.income_total)}</KV>
            <KV k="started · opened">{yr(v.started)}{v.opened != null && ` · ${yr(v.opened)}`}</KV>
            <KV k="plots of land">{v.plots}</KV>
            <KV k="price">{ops.price != null ? usd(ops.price) : null}</KV>
            <KV k="visitors today">{ops.visitors_today}</KV>
            <KV k="best day">{ops.best_day ? `${usd(ops.best_day)} (${yr(ops.best_day_at)})` : null}</KV>
            <KV k="town's share">{v.town_share ? `${pct(v.town_share)} · paid ${usd(v.town_paid)}` : null}</KV>
            <KV k="royalties, 30 days">{v.royalty_30d > 0 ? usd(v.royalty_30d) : null}</KV>
            {v.runways != null && <KV k="runways · terminals">{v.runways} · {v.terminals}</KV>}
            {v.residents > 0 && <KV k="residents">{v.residents}</KV>}
            {v.passengers > 0 && <KV k="passengers">{v.passengers}</KV>}
          </div>
          {incomeKey && months.length > 1 && <><H>Twelve months of {incomeKey}</H><Spark vals={months.map(m => m[incomeKey])} w={420} h={60} color="#8fd3a8" /></>}
          {months.length > 0 && <><H>Month by month</H><Pretty value={[...months].reverse()} max={12} /></>}
          {(ops.diary || []).length > 0 && <><H>Diary</H>{ops.diary.map((x, i) => <Line key={i} dim>{Object.values(x).filter(y => typeof y !== 'number').join(' ')} </Line>)}</>}
          {(ops.rivals || []).length > 0 && <><H>Rivals</H><Pretty value={ops.rivals} /></>}
          {(ops.tenants || []).length > 0 && <><H>Tenants</H><Pretty value={ops.tenants} /></>}
          {v.investor_bonds && <><H>Bonds</H><Pretty value={v.investor_bonds} max={8} /></>}
          {(v.merged_from || []).length > 0 && <><H>Merged in</H><Pretty value={v.merged_from} /></>}
        </>
      )}
      {tab === 'people' && (
        <>
          <Line>{(v.staff || []).length} staff · wants {ops.staff_wanted} · hires {v.hire_policy} · {v.outside_hires} from outside · team skill {n(v.team_skill).toFixed(1)}</Line>
          {tech?.execs && <><H>Leadership</H>{Object.entries(tech.execs).map(([k, x]) => <KV key={k} k={k}><Who name={x} /></KV>)}</>}
          {year < n(v.freeze_until) && <Line c="#7fc8ff">❄ Hiring freeze after layoffs — no new hires for {Math.ceil((v.freeze_until - year) * 365)} more days.</Line>}
          <H note={(v.layoffs || []).length}>Layoffs</H>
          {(v.layoffs || []).length === 0 && <Line dim>nobody has been let go</Line>}
          {(v.layoffs || []).map((x, i) => <Line key={i} c={x.reason === 'performance' ? '#ff9f6b' : x.reason === 'jailed' ? '#9aa3b5' : '#ff7b7b'}>✂ <Who name={x.name} /> <span className="dim">— {WHY[x.reason] || x.reason} · {yr(x.at)}</span></Line>)}
          <H note={(v.perks || []).length}>Perks ({usd(v.perk_cost_per_staff_day)} per head a day)</H>
          <Line dim>{(v.perks || []).map(p => p.name).join(' · ') || 'none chosen'}</Line>
          <H note={(ops.roster || []).length}>Roster</H>
          <Pretty value={ops.roster || []} max={80} />
          {(ops.regulars || []).length > 0 && <><H>Regulars</H><Pretty value={ops.regulars} /></>}
        </>
      )}
      {tab === 'shares' && (
        <>
          <H>Going public</H>
          <Pretty value={v.ipo || {}} />
          {v.stock && <><H>On the exchange</H><Pretty value={v.stock} /></>}
          <H>Staff share scheme</H>
          <Pretty value={esop} max={40} />
        </>
      )}
      {tab === 'tech' && tech && (
        <>
          <div className="kv-grid">
            <KV k="flagship">{tech.model} ({tech.device})</KV>
            <KV k="generation">{tech.generation}</KV>
            <KV k="price">{usd(tech.price)}</KV>
            <KV k="owners">{n(tech.owners).toLocaleString()}</KV>
            <KV k="sold in Eden · exported">{n(tech.sold_in_eden).toLocaleString()} · {n(tech.exported).toLocaleString()}</KV>
            <KV k="revenue · last month">{money(tech.revenue)} · {money(tech.last_month_revenue)}</KV>
            <KV k="quality · reputation">{n(tech.quality).toFixed(1)} · {pct(tech.reputation)}</KV>
            <KV k="ad spend">{money(tech.ad_spend)}</KV>
            <KV k="complaints · fixed · waiting">{tech.complaints} · {tech.support_fixed} · {n(tech.support_waiting).toFixed(0)}</KV>
            <KV k="headcount (target)">{tech.headcount} ({tech.target})</KV>
            <KV k="next model"><Meter v={tech.next_model_progress} /> {pct(tech.next_model_progress)}</KV>
          </div>
          <H>Teams</H>
          <Bars rows={['engineers', 'product_team', 'sales', 'support', 'business'].map(k => [k.replace('_', ' '), (tech[k] || []).length, '#8ab4ff'])} />
          <H note={(tech.pipeline || []).length}>In the pipeline</H>
          <Pretty value={tech.pipeline || []} max={20} />
          <H>Shipped</H>
          <Pretty value={tech.shipped || []} />
        </>
      )}
      {tab === 'all' && <Pretty value={v} max={30} />}
    </div>
  );
}

const DREAM = { open: '#8fd3a8', building: '#e6c846', 'thinking it over': '#c9a3ff', declined: '#ff9f6b', dropped: '#9aa3b5', abandoned: '#ff7b7b', merged: '#9aa3b5' };

/** The unusual businesses residents daydream up with their own minds, and what became of each. */
function Dreams({ d, onPick }) {
  const list = d?.list || [];
  return (
    <Card title={`💭 Daydreams · ${list.length}`} className="scroll dreams" right={d && <span className="dim">next in {Math.ceil(n(d.next_in_days))} days</span>}>
      {list.length === 0 && <Line dim>Nobody has dreamed anything unusual yet. About once a month a well-off, open-minded resident pictures a business Eden has never seen.</Line>}
      {list.map((x, i) => (
        <div key={i} className={'dream' + (x.venture != null ? ' pick' : '')} onClick={() => x.venture != null && onPick(x.venture)}>
          <div><b>{x.name}</b> <small style={{ color: DREAM[x.status] || '#9aa3b5' }}>{x.status}</small> <small className="dim">{yr(x.year)}</small></div>
          <div className="dim"><Who name={x.who} /> · {x.what}</div>
          {x.why && <div className="why">“{x.why}”</div>}
          {x.note && <div className="dim small">{x.note}</div>}
        </div>
      ))}
    </Card>
  );
}

export function Ventures() {
  const d = useApi('/ventures', 8000);
  const year = useWorld().status?.year ?? 0;
  const [sel, setSel] = useState(null), [showAll, setShowAll] = useState(false);
  const list = useMemo(() => [...(d?.ventures || [])].filter(v => showAll || v.stage !== 'merged').sort((a, b) => n(b.income_30d) - n(a.income_30d)), [d, showAll]);
  if (!d) return <Loading />;
  const vs = d.ventures || [], open = vs.filter(v => v.stage === 'open'), land = d.land || {}, cars = d.cars || {};
  const cur = list.find(v => v.id === sel) || list[0];
  return (
    <div className="board">
      <Kpis items={[
        { label: 'ventures', value: open.length, note: `open · ${vs.filter(v => v.stage === 'building').length} building`, color: '#8fd3a8' },
        { label: 'jobs', value: open.reduce((t, v) => t + (v.staff || []).length, 0), note: 'staff at open ventures', color: '#7fe0ea' },
        { label: 'earned', value: money(vs.reduce((t, v) => t + n(v.income_30d), 0)), note: 'last 30 days', color: '#ffd27a' },
        { label: 'laid off', value: open.reduce((t, v) => t + recentCuts(v, year).filter(x => x.reason !== 'jailed').length, 0), note: `last 90 days · ${open.filter(v => year < n(v.freeze_until)).length} hiring freezes`, color: '#ff7b7b' },
        { label: 'ideas', value: (d.ideas || []).length, note: 'waiting on a decision', color: '#c9a3ff' },
        { label: 'land', value: `${n(land.free)} free`, note: `${money(land.price_per_plot)}/plot` },
      ]} />
      <div className="board-cols three">
        <div className="board-side">
          <Card title="🏗️ Ventures" className="scroll" right={<label className="check"><input type="checkbox" checked={showAll} onChange={e => setShowAll(e.target.checked)} /> merged too</label>}>
            {list.length === 0 && <Line dim>Nobody has started a venture yet.</Line>}
            {list.map(v => (
              <div key={v.id} className={'pick' + (cur?.id === v.id ? ' on' : '')} onClick={() => setSel(v.id)}>
                <b>{v.name}</b> <small style={{ color: STAGE[v.stage] }}>{v.stage}</small>
                <div className="dim">{v.kind}{v.category && ` · ${v.category}`} · {v.owner} · {(v.staff || []).length} staff · {money(v.income_30d)}/30d</div>
                {(recentCuts(v, year).length > 0 || year < n(v.freeze_until)) && <div className="cuts">{recentCuts(v, year).length > 0 && <span>✂ {recentCuts(v, year).length} let go</span>}{year < n(v.freeze_until) && <span className="freeze">❄ hiring freeze</span>}</div>}
                <div className="sells">{sellsLine(v)}</div>
                {v.stage === 'building' && <Meter v={v.built_pct} w={150} />}
              </div>
            ))}
          </Card>
          <Card title="💡 Ideas & investors" className="scroll">
            <H note={(d.ideas || []).length}>Ideas on the table</H>
            {(d.ideas || []).length === 0 && <Line dim>none waiting</Line>}
            <Pretty value={d.ideas || []} />
            <H>Land</H>
            <Line>{land.free} of {land.plots} plots free · {land.sold} sold · {money(land.price_per_plot)} a plot · town earned {money(land.town_income)}</Line>
            {(land.waiting || []).length > 0 && <Line dim>waiting for land: {land.waiting.map(x => (typeof x === 'string' ? x : x.name || x.who)).join(', ')}</Line>}
            <H note={(d.investors || []).length}>Investors from outside</H>
            {(d.investors || []).slice(0, 30).map((x, i) => <Line key={i} dim={!x.alive}><Who name={x.name} /> brought {money(x.brought)} · now {money(x.worth_now)} · {x.plan} · {yr(x.arrived)}</Line>)}
            <H>Recent decisions</H>
            {(d.decisions || []).slice(0, 12).map((x, i) => <Line key={i} c={x.yes ? '#8fd3a8' : '#ff9f6b'}>{x.yes ? '✓' : '✗'} <Who name={x.who} /> — {x.idea} <span className="dim">{x.why}</span></Line>)}
            {(cars.makers || []).length > 0 && <><H>Car makers</H><Pretty value={cars.makers} /><Line dim>{cars.cars_owned} cars owned · {cars.vans} vans · {cars.sold_30d} sold in 30 days</Line></>}
            {(d.private_banks || []).length > 0 && <><H>Private banks</H>{d.private_banks.map(p => <Line key={p.name}><b>{p.name}</b> <span className="dim">(<Who name={p.owner} />) deposits {money(p.deposits)} · lent {money(p.lent)} · {p.savers} savers</span></Line>)}</>}
          </Card>
        </div>
        <Card title="Venture" className="scroll"><VentureDetail v={cur} key={cur?.id} /></Card>
        <div className="board-side">
          <Dreams d={d.dreams} onPick={setSel} />
          <KindFeed kinds={VENTURE} title="Ventures feed" />
        </div>
      </div>
    </div>
  );
}
