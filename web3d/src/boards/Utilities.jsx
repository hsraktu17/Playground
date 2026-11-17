import { useState } from 'react';
import { useApi } from '../api.js';
import { Bars, H, KV, Line, Meter, Spark, Who, money, n, pct, useWorld, yr } from '../ui/bits.jsx';
import { Board, Loading } from './Boards.jsx';

export const WATER_KINDS = ['water_founded', 'water_hired', 'water_cut', 'water_restored', 'water_expanded', 'water_short', 'river_fouled', 'river_clean', 'sewer_expanded', 'sewer_short'];
export const UTILITY_KINDS = ['power_founded', 'power_hired', 'blackout', 'power_restored', 'power_expanded', 'power_short'];
export const WASTE_KINDS = ['waste_founded', 'waste_hired', 'waste_expanded', 'waste_short', 'rubbish_piling', 'rubbish_cleared', 'landfill_opened', 'landfill_full'];
export const FIRE_KINDS = ['fire_founded', 'fire_hired', 'fire', 'fire_major', 'fire_engine', 'fire_short'];
export const LAND_KINDS = ['land_market', 'land_bought', 'moved_out', 'property_cycle', 'property_steady', 'premises_cleared'];
export const AIR_KINDS = ['smog', 'air_clear', 'scrubbers_fitted', 'smog_warning'];
export const aqiColor = a => (a <= 50 ? '#8fd3a8' : a <= 100 ? '#e6c846' : a <= 150 ? '#ff963c' : a <= 200 ? '#ff7b7b' : '#c86ee6');

/** Public works: the departments that keep the town running. Electricity is the first. */
export function Utilities() {
  const [dept, setDept] = useState('power');
  const u = useApi('/utilities', 6000);
  if (!u) return <Loading />;
  return (
    <div className="dept-wrap">
      <div className="seg small dept">
        <button className={dept === 'power' ? 'on' : ''} onClick={() => setDept('power')}>⚡ Electricity</button>
        <button className={dept === 'water' ? 'on' : ''} onClick={() => setDept('water')}>💧 Water & sewers{u.sewer?.fouled ? ' ⚠' : ''}</button>
        <button className={dept === 'waste' ? 'on' : ''} onClick={() => setDept('waste')}>🚛 Waste{(u.waste?.missed || []).length ? ' ⚠' : ''}</button>
        <button className={dept === 'fire' ? 'on' : ''} onClick={() => setDept('fire')}>🚒 Fire{(u.fire?.burning || []).length ? ' 🔥' : ''}</button>
        <button className={dept === 'land' ? 'on' : ''} onClick={() => setDept('land')}>🏷 Land</button>
        <button className={dept === 'air' ? 'on' : ''} onClick={() => setDept('air')}>🌫 Air · AQI {Math.round(n(u.air?.aqi))}</button>
      </div>
      {dept === 'power' ? <Power u={u} /> : dept === 'water' ? <Water u={u} /> : dept === 'waste' ? <Waste u={u} /> : dept === 'fire' ? <Fire u={u} /> : dept === 'land' ? <Land /> : <Air u={u} />}
    </div>
  );
}

function Water({ u }) {
  const w = useWorld();
  const p = u.water || {}, s = u.sewer || {};
  if (p.founded == null) return <div className="board"><div className="dim pad">Eden has no Water Board yet. Town Hall founds it a week after the electricity department.</div></div>;
  const load = n(p.load), cond = n(p.condition), m = p.money_30d || {}, dry = p.dark || [], foul = n(s.pollution);
  const costs = n(m.pumping) + n(m.treatment) + n(m.wages) + n(m.upkeep), net = n(m.bills) - costs, sload = s.can_treat > 0 ? n(s.load) / s.can_treat : 0;
  return (
    <Board
      kpis={[
        { label: 'water load', value: pct(load), note: `${n(p.demand).toFixed(0)} of ${n(p.supply).toFixed(0)} units${p.drought ? ' · river low' : ''}`, color: load > 1 ? '#ff7b7b' : load > 0.9 ? '#e6c846' : '#8fd3a8' },
        { label: 'taps', value: dry.length ? 'DRY' : 'running', note: dry.length ? dry.join(', ') : 'every quarter', color: dry.length ? '#ff7b7b' : '#8ab4ff' },
        { label: 'sewage works', value: pct(sload), note: s.overflow > 0 ? `${n(s.overflow).toFixed(0)} units into the river` : 'all of it treated', color: s.overflow > 0 ? '#ff7b7b' : '#8fd3a8' },
        { label: 'the Danube', value: foul > 0.35 ? 'foul' : foul > 0.12 ? 'murky' : 'clear', note: `${pct(foul)} polluted`, color: foul > 0.35 ? '#c79a4a' : foul > 0.12 ? '#e6c846' : '#8ab4ff' },
        { label: 'bills − costs, 30d', value: money(net), note: `${money(m.bills)} in`, color: net >= 0 ? '#8fd3a8' : '#ff7b7b' },
      ]}
      title="Utilities" insightTitle="💧 Who uses the water" kinds={WATER_KINDS} feedTitle="Waterworks · drains · the river"
      insight={<Bars rows={(p.quarters || []).filter(q => q.load > 0.5).sort((a, b) => b.load - a.load).map(q => [q.name.toLowerCase() + (q.dark ? ' — dry' : ''), q.load, q.dark ? '#ff7b7b' : '#5aa0ff'])} fmt={v => v.toFixed(0)} />}
    >
      <H note={`founded ${yr(p.founded)}`}>💧 Eden Water Board</H>
      <Line>The waterworks can pump <b>{n(p.supply).toFixed(0)}</b> units a day ({n(p.capacity).toFixed(0)} in perfect order); the town uses <b>{n(p.demand).toFixed(0)}</b>.</Line>
      <Line c={load > 1 ? '#ff7b7b' : undefined}>load <Meter v={Math.min(1, load)} w={160} /> {pct(load)}{p.drought && ' — a dry summer: the river is low'}</Line>
      <Line>condition <Meter v={cond} w={160} /> {pct(cond)}</Line>
      {dry.length > 0 && <Line c="#ff7b7b">⚠ No water today in {dry.join(', ')}.</Line>}
      {p.strained_days > 0 && <Line c="#e6c846">Under strain for {p.strained_days} days; after 30 Town Hall enlarges the works if it can pay {money(p.next_expansion_cost)}.</Line>}
      <H>♻ Eden Sewage Works</H>
      <Line>It can treat <b>{n(s.can_treat).toFixed(0)}</b> units a day; today the drains brought <b>{n(s.load).toFixed(0)}</b>{s.overflow > 0 && <span style={{ color: '#ff7b7b' }}> — {n(s.overflow).toFixed(0)} went into the river untreated</span>}.</Line>
      <Line>the Danube <Meter v={1 - foul} w={160} /> {foul > 0.35 ? 'runs brown: people are falling ill' : foul > 0.12 ? 'is murky' : 'runs clear'}</Line>
      <Line dim>{s.overflow_days ?? 0} days of overflow so far · rain fills the drains{s.strained_days > 0 && ` · Town Hall adds tanks (${money(s.next_expansion_cost)}) when it keeps happening`}</Line>
      <Line>
        {p.station != null && <a className="who-link" onClick={() => w.showOnMap(p.station)}>📍 waterworks</a>}{' · '}
        {s.station != null && <a className="who-link" onClick={() => w.showOnMap(s.station)}>📍 sewage works</a>}
      </Line>
      <H>Water wanted and pumped, day by day</H>
      <Spark vals={(p.history || []).map(h => h.demand)} w={420} h={40} color="#5aa0ff" />
      <Spark vals={(p.history || []).map(h => h.supply)} w={420} h={28} color="#8fd3a8" />
      <H note={`${(p.staff || []).length} of ${p.crew_wanted}`}>Crew</H>
      {(p.staff || []).map(x => <Line key={x.name}><Who name={x.name} /> <span className="dim">{x.role} · ${x.pay}/day</span></Line>)}
      <H>Money, last 30 days</H>
      <div className="kv-grid">
        <KV k="bills collected">{money(m.bills)}</KV><KV k="rate">${n(p.rate).toFixed(2)} a unit</KV>
        <KV k="pumping">{money(m.pumping)}</KV><KV k="treatment">{money(m.treatment)}</KV>
        <KV k="wages">{money(m.wages)}</KV><KV k="upkeep">{money(m.upkeep)}</KV>
        <KV k="new building">{money(m.building)}</KV>
      </div>
    </Board>
  );
}

function Power({ u }) {
  const w = useWorld();
  const p = u.power || {};
  if (p.founded == null) return <div className="board"><div className="dim pad">Eden has no public works yet. Town Hall founds the electricity department at the start of the next day.</div></div>;
  const load = n(p.load), cond = n(p.condition), m = p.money_30d || {}, dark = p.dark || [];
  const costs = n(m.fuel) + n(m.wages) + n(m.upkeep), net = n(m.bills) - costs;
  return (
    <Board
      kpis={[
        { label: 'load', value: pct(load), note: `${n(p.demand).toFixed(0)} of ${n(p.supply).toFixed(0)} units`, color: load > 1 ? '#ff7b7b' : load > 0.9 ? '#e6c846' : '#8fd3a8' },
        { label: 'grid condition', value: pct(cond), note: p.austerity ? 'upkeep cut: town is short' : 'upkeep paid in full', color: cond > 0.7 ? '#8fd3a8' : cond > 0.45 ? '#e6c846' : '#ff7b7b' },
        { label: 'lights', value: dark.length ? 'BLACKOUT' : 'on', note: dark.length ? dark.join(', ') : 'every quarter', color: dark.length ? '#ff7b7b' : '#f0c832' },
        { label: 'days with an outage', value: p.outage_days ?? 0, note: `since ${yr(p.founded)}`, color: '#8ab4ff' },
        { label: 'bills − costs, 30d', value: money(net), note: `${money(m.bills)} in`, color: net >= 0 ? '#8fd3a8' : '#ff7b7b' },
      ]}
      title="Utilities" insightTitle="⚡ Who uses the power" kinds={UTILITY_KINDS} feedTitle="Power station · blackouts"
      insight={<Bars rows={(p.quarters || []).filter(q => q.load > 0.5).sort((a, b) => b.load - a.load).map(q => [q.name.toLowerCase() + (q.dark ? ' — dark' : ''), q.load, q.dark ? '#ff7b7b' : '#f0c832'])} fmt={v => v.toFixed(0)} />}
    >
      <H note={`founded ${yr(p.founded)}`}>⚡ Eden Electricity Department</H>
      <Line>The station can supply <b>{n(p.supply).toFixed(0)}</b> units a day ({n(p.capacity).toFixed(0)} when in perfect order); the town uses <b>{n(p.demand).toFixed(0)}</b>.</Line>
      <Line c={load > 1 ? '#ff7b7b' : undefined}>load <Meter v={Math.min(1, load)} w={160} /> {pct(load)}{load > 0.9 && ' — running flat out'}</Line>
      <Line>condition <Meter v={cond} w={160} /> {pct(cond)}</Line>
      {dark.length > 0 && <Line c="#ff7b7b">⚠ No electricity today in {dark.join(', ')}.</Line>}
      {p.strained_days > 0 && <Line c="#e6c846">Under strain for {p.strained_days} days; after 30 Town Hall builds a new turbine hall if it can pay {money(p.next_expansion_cost)}.</Line>}
      {p.station != null && <Line><a className="who-link" onClick={() => w.showOnMap(p.station)}>📍 show the power station on the map</a></Line>}
      <H>Demand and supply, day by day</H>
      <Spark vals={(p.history || []).map(h => h.demand)} w={420} h={46} color="#f0c832" />
      <Spark vals={(p.history || []).map(h => h.supply)} w={420} h={30} color="#8fd3a8" />
      <Line dim>yellow: what the town wanted · green: what the station could give</Line>
      <H note={`${(p.staff || []).length} of ${p.crew_wanted}`}>Crew</H>
      {(p.staff || []).length === 0 && <Line c="#e6c846">Nobody works here yet: the grid wears out faster with no hands.</Line>}
      {(p.staff || []).map(s => <Line key={s.name}><Who name={s.name} /> <span className="dim">{s.role} · ${s.pay}/day</span></Line>)}
      <H>Money, last 30 days</H>
      <div className="kv-grid">
        <KV k="bills collected">{money(m.bills)}</KV><KV k="rate">${n(p.rate).toFixed(2)} a unit</KV>
        <KV k="fuel">{money(m.fuel)}</KV><KV k="wages">{money(m.wages)}</KV>
        <KV k="upkeep">{money(m.upkeep)}</KV><KV k="new building">{money(m.building)}</KV>
      </div>
    </Board>
  );
}

function Waste({ u }) {
  const w = useWorld();
  const p = u.waste || {};
  if (p.founded == null) return <div className="board"><div className="dim pad">Eden has no Waste Department yet. Town Hall founds it a week after the Water Board.</div></div>;
  const load = n(p.load), m = p.money_30d || {}, missed = p.missed || [], fill = n(p.landfill);
  const costs = n(m.hauling) + n(m.tipping) + n(m.wages) + n(m.upkeep), net = n(m.charges) - costs;
  const worst = [...(p.quarters || [])].sort((a, b) => b.days - a.days)[0];
  return (
    <Board
      kpis={[
        { label: 'round load', value: pct(load), note: `${n(p.demand).toFixed(0)} of ${n(p.supply).toFixed(0)} units a day`, color: load > 1 ? '#ff7b7b' : load > 0.9 ? '#e6c846' : '#8fd3a8' },
        { label: 'streets', value: missed.length ? 'MISSED' : 'clear', note: missed.length ? missed.join(', ') : 'every quarter collected', color: missed.length ? '#ff7b7b' : '#8fd3a8' },
        { label: 'worst pile', value: worst && worst.days > 0.5 ? `${worst.days.toFixed(1)} days` : 'none', note: worst && worst.days > 0.5 ? worst.name.toLowerCase() : 'nothing left lying', color: worst?.days > 7 ? '#ff7b7b' : worst?.days > 3 ? '#e6c846' : '#8fd3a8' },
        { label: 'landfill', value: pct(fill), note: `pit ${p.pits ?? 1} · ${n(p.collected_total).toFixed(0)} units tipped`, color: fill > 0.9 ? '#ff7b7b' : fill > 0.7 ? '#e6c846' : '#8fd3a8' },
        { label: 'charges − costs, 30d', value: money(net), note: `${money(m.charges)} in`, color: net >= 0 ? '#8fd3a8' : '#ff7b7b' },
      ]}
      title="Utilities" insightTitle="🗑 Rubbish by quarter (days lying)" kinds={WASTE_KINDS} feedTitle="Bin rounds · the landfill"
      insight={<Bars rows={(p.quarters || []).sort((a, b) => b.daily - a.daily).map(q => [q.name.toLowerCase() + (q.days > 0.5 ? ` — ${q.days.toFixed(1)} days` : ''), q.daily, q.days > 7 ? '#ff7b7b' : q.days > 3 ? '#e6c846' : '#8fd3a8'])} fmt={v => v.toFixed(0)} />}
    >
      <H note={`founded ${yr(p.founded)}`}>🚛 Eden Waste Department</H>
      <Line>The lorries can collect <b>{n(p.supply).toFixed(0)}</b> units a day; the town puts out <b>{n(p.demand).toFixed(0)}</b>. Today they took <b>{n(p.collected).toFixed(0)}</b>.</Line>
      <Line c={load > 1 ? '#ff7b7b' : undefined}>load <Meter v={Math.min(1, load)} w={160} /> {pct(load)}</Line>
      <Line>lorries <Meter v={n(p.condition)} w={160} /> {pct(p.condition)}</Line>
      <Line c={fill > 0.9 ? '#ff7b7b' : undefined}>landfill <Meter v={1 - Math.min(1, fill)} w={160} /> {pct(fill)} full · a new pit costs {money(p.pit_cost)}</Line>
      {missed.length > 0 && <Line c="#ff7b7b">⚠ No collection today in {missed.join(', ')}: rubbish is left in the street, and after a week the rats come.</Line>}
      {p.strained_days > 0 && <Line c="#e6c846">Under strain for {p.strained_days} days; after 30 Town Hall buys more lorries if it can pay {money(p.next_expansion_cost)}.</Line>}
      {p.station != null && <Line><a className="who-link" onClick={() => w.showOnMap(p.station)}>📍 show the waste depot on the map</a></Line>}
      <H>Rubbish put out and collectable, day by day</H>
      <Spark vals={(p.history || []).map(h => h.demand)} w={420} h={40} color="#c79a4a" />
      <Spark vals={(p.history || []).map(h => h.supply)} w={420} h={28} color="#8fd3a8" />
      <H note={`${(p.staff || []).length} of ${p.crew_wanted}`}>Crew</H>
      {(p.staff || []).map(x => <Line key={x.name}><Who name={x.name} /> <span className="dim">{x.role} · ${x.pay}/day</span></Line>)}
      <H>Money, last 30 days</H>
      <div className="kv-grid">
        <KV k="charges collected">{money(m.charges)}</KV><KV k="rate">${n(p.rate).toFixed(2)} a unit</KV>
        <KV k="hauling">{money(m.hauling)}</KV><KV k="tipping">{money(m.tipping)}</KV>
        <KV k="wages">{money(m.wages)}</KV><KV k="upkeep">{money(m.upkeep)}</KV>
        <KV k="lorries & pits">{money(m.building)}</KV>
      </div>
    </Board>
  );
}

function Fire({ u }) {
  const w = useWorld();
  const f = u.fire || {};
  const burning = f.burning || [], recent = f.recent || [], m = f.money_30d || {};
  const saveRate = f.fires ? f.saved / f.fires : 1;
  return (
    <Board
      kpis={[
        { label: 'burning now', value: burning.length || 'none', note: burning.map(b => b.name).join(', ') || 'all quiet', color: burning.length ? '#ff7b3c' : '#8fd3a8' },
        { label: 'fires so far', value: f.fires ?? 0, note: `${f.saved ?? 0} put out · ${f.lost ?? 0} burned out`, color: '#8ab4ff' },
        { label: 'saved', value: pct(saveRate), note: f.founded == null ? 'no brigade yet' : `crew ${(f.staff || []).length} of ${f.crew_wanted}`, color: saveRate > 0.8 ? '#8fd3a8' : saveRate > 0.5 ? '#e6c846' : '#ff7b7b' },
        { label: 'engine', value: f.founded == null ? '—' : pct(f.engine), note: `${f.engines ?? 0} bought`, color: n(f.engine) > 0.6 ? '#8fd3a8' : n(f.engine) > 0.4 ? '#e6c846' : '#ff7b7b' },
        { label: 'damage', value: money(f.damage), note: `${f.injured ?? 0} hurt`, color: '#ff963c' },
      ]}
      title="Utilities" insightTitle="🔥 What started them" kinds={FIRE_KINDS} feedTitle="Fire brigade · fires"
      insight={<Bars rows={Object.entries(recent.reduce((o, r) => ((o[r.why] = (o[r.why] || 0) + 1), o), {})).sort((a, b) => b[1] - a[1]).map(([k, v]) => [k, v, '#ff963c'])} fmt={v => v.toFixed(0)} />}
    >
      <H note={f.founded != null ? `founded ${yr(f.founded)}` : 'not yet'}>🚒 Eden Fire Brigade</H>
      {f.founded == null && <Line c="#e6c846">There is no fire brigade yet: a fire burns until it burns out, and often spreads. Town Hall founds one a week after the Waste Department.</Line>}
      {f.founded != null && <Line>Kitchens, workshops, candles in a blackout and rubbish piled against a wall all start fires; dry summers make them likelier. The brigade saves most if it has its crew, a working engine and water in the hydrants.</Line>}
      {f.founded != null && <Line>engine <Meter v={n(f.engine)} w={160} /> {pct(f.engine)} — a new one costs $5,000 when it wears out</Line>}
      {f.station != null && <Line><a className="who-link" onClick={() => w.showOnMap(f.station)}>📍 show the fire station on the map</a></Line>}
      {burning.map(b => <Line key={b.place} c="#ff7b3c">🔥 {b.name} is {b.contained ? 'smouldering' : 'burning'} — <a className="who-link" onClick={() => w.showOnMap(b.place)}>show</a></Line>)}
      <H note={recent.length}>Recent fires</H>
      {recent.length === 0 && <Line dim>No fires yet.</Line>}
      {recent.map((r, i) => <Line key={i}><span style={{ color: r.contained ? '#e6c846' : '#ff7b7b' }}>{r.contained ? '🧯' : '🔥'}</span> <a className="who-link" onClick={() => w.showOnMap(r.place)}>{r.name}</a> <span className="dim">{yr(r.year)} · {r.why} · {money(r.damage)}{r.injured ? ` · ${r.injured} hurt` : ''}</span></Line>)}
      <H note={`${(f.staff || []).length} of ${f.crew_wanted ?? 4}`}>Crew</H>
      {(f.staff || []).map(x => <Line key={x.name}><Who name={x.name} /> <span className="dim">{x.role} · ${x.pay}/day</span></Line>)}
      <H>Money, last 30 days</H>
      <div className="kv-grid">
        <KV k="wages">{money(m.wages)}</KV><KV k="upkeep">{money(m.upkeep)}</KV>
        <KV k="engines">{money(m.engines)}</KV><KV k="town repairs">{money(m.repairs)}</KV>
        <KV k="station">{money(m.building)}</KV>
      </div>
    </Board>
  );
}

function Air({ u }) {
  const a = u.air || {}, aqi = n(a.aqi), src = Object.entries(a.sources || {}).sort((x, y) => y[1] - x[1]);
  const total = src.reduce((s, [, v]) => s + v, 0) || 1;
  return (
    <Board
      kpis={[
        { label: 'AQI today', value: Math.round(aqi), note: a.band, color: aqiColor(aqi) },
        { label: 'worst so far', value: Math.round(n(a.worst)), note: 'since records began', color: aqiColor(n(a.worst)) },
        { label: 'smog days running', value: a.bad_days ?? 0, note: 'AQI over 100', color: a.bad_days ? '#ff963c' : '#8fd3a8' },
        { label: a.highway, value: Math.round(n(a.highway_traffic)).toLocaleString(), note: 'vehicles a day', color: '#9aa3b5' },
        { label: 'scrubbers', value: a.scrubbers ?? 0, note: `on the power station · ${money(a.scrubber_cost)} each`, color: '#8ab4ff' },
      ]}
      title="Utilities" insightTitle="🏭 Where the smoke comes from" kinds={AIR_KINDS} feedTitle="Air quality"
      insight={<Bars rows={src.map(([k, v]) => [`${k} · ${Math.round((v / total) * 100)}%`, v, '#9aa3b5'])} fmt={v => v.toFixed(0)} />}
    >
      <H>🌫 Air quality over Eden</H>
      <Line>AQI <b style={{ color: aqiColor(aqi) }}>{Math.round(aqi)}</b> — {a.band}. 0–50 good · 51–100 moderate · 101–150 unhealthy for the old and young · 151–200 unhealthy · 201+ very unhealthy.</Line>
      <Line>The power station's chimneys, the works, {a.highway} past the east of town, traffic, winter chimneys and any fire all add to it. Rain washes the air; wind blows it away; still summer days hold it.</Line>
      <Line dim>Worst by the highway: {(a.roadside || []).map(q => q.toLowerCase()).join(', ')}. After a month of smog Town Hall fits scrubbers to the power station.</Line>
      <H>AQI, day by day</H>
      <Spark vals={(a.history || []).map(h => h.aqi)} w={420} h={56} color={aqiColor(aqi)} />
    </Board>
  );
}

function Land() {
  const d = useApi('/land_prices', 8000);
  if (!d) return <Loading />;
  const qs = [...(d.quarters || [])].sort((a, b) => b.price - a.price), top = qs[0]?.price || 1;
  const up = qs.filter(q => q.change_30d > 0.01).length, down = qs.filter(q => q.change_30d < -0.01).length;
  const best = [...qs].sort((a, b) => b.change_30d - a.change_30d)[0], worst = [...qs].sort((a, b) => a.change_30d - b.change_30d)[0];
  const ph = { boom: ['BOOM', '#8fd3a8'], slump: ['SLUMP', '#ff7b7b'], steady: ['steady', '#8ab4ff'] }[d.phase] || ['steady', '#8ab4ff'];
  const pc = v => `${v >= 0 ? '+' : ''}${(v * 100).toFixed(1)}%`;
  return (
    <Board
      kpis={[
        { label: 'property market', value: ph[0], note: `cycle ${pc(n(d.cycle))}`, color: ph[1] },
        { label: 'dearest', value: money(qs[0]?.price), note: qs[0]?.name.toLowerCase(), color: '#e6c846' },
        { label: 'cheapest', value: money(qs[qs.length - 1]?.price), note: qs[qs.length - 1]?.name.toLowerCase(), color: '#8ab4ff' },
        { label: 'this month', value: `${up} up · ${down} down`, note: best ? `best ${best.name.toLowerCase()} ${pc(best.change_30d)} · worst ${worst.name.toLowerCase()} ${pc(worst.change_30d)}` : '', color: up >= down ? '#8fd3a8' : '#ff7b7b' },
        { label: 'plots sold', value: d.plots_sold ?? 0, note: `${money(d.sales)} to Town Hall`, color: '#8ab4ff' },
      ]}
      title="Utilities" insightTitle="🏷 Price of a plot, by quarter" kinds={LAND_KINDS} feedTitle="Land · moves · the property market"
      insight={<Bars rows={qs.map(q => [`${q.name.toLowerCase()} ${pc(q.change_30d)}`, q.price, q.change_30d >= 0 ? '#8fd3a8' : '#ff7b7b'])} fmt={v => money(v)} />}
    >
      <H>🏷 Eden's land market</H>
      <Line>Every quarter has its own price per plot: dearer where it is central, lively and already busy, cheaper by the highway or where rubbish lies uncollected. A quarter fuller than the rest gets dear fast, so new companies spread out across town.</Line>
      <Line>Prices move: a town-wide cycle of booms and slumps, each quarter's own swings, and a fire knocks a quarter's prices for a while. Firms that sell to other firms may sell up and move out to the Business Park by the highway.</Line>
      <H>Every quarter</H>
      {qs.map(q => <Line key={q.quarter}><b style={{ display: 'inline-block', minWidth: 170 }}>{q.name.toLowerCase()}</b> <Meter v={q.price / top} w={120} /> {money(q.price)} <span style={{ color: q.change_30d >= 0 ? '#8fd3a8' : '#ff7b7b' }}>{pc(q.change_30d)}</span> <span className="dim">· {q.buildings} buildings · {q.people} people</span></Line>)}
      <H>Prices month by month (the dearest quarter)</H>
      <Spark vals={(d.history || []).map(h => h.prices[qs[0]?.quarter] || 0)} w={420} h={46} color="#e6c846" />
    </Board>
  );
}
