import { useMemo, useState } from 'react';
import { ROLE_TAG, ROLE_COL, hash, folk, doing } from '../city/engine.js';
import { useApi } from '../api.js';
import { EventList, money, useWorld } from './bits.jsx';
import { BoardButtons } from '../boards/Vehicle.jsx';

/** A row of buttons of which one is on. */
function Seg({ value, onChange, options }) {
  return (
    <div className="seg">
      {options.map(([v, text]) => (
        <button key={v} className={v === value ? 'on' : ''} onClick={() => onChange(v)}>{text}</button>
      ))}
    </div>
  );
}

export function TopBar({ status: s, hour, count, onHelp }) {
  const w = useWorld();
  const [menu, setMenu] = useState(false);
  if (!s) return <div id="top" className="panel"><b className="logo">EDEN</b><span className="stat">waking up…</span></div>;
  const day = hour > 6.5 && hour < 20;
  const sky = (s.rainy ? (s.season === 'winter' ? '❄ snow' : '🌧 rain') : day ? '☀ clear' : '🌙 night') + ' · ' + (s.season || '');
  const pad = n => String(Math.floor(n)).padStart(2, '0');
  const spawn = (body, msg) => { w.act('/spawn', body, msg); setMenu(false); };
  const llm = s.llm || {};
  return (
    <div id="top" className="panel">
      <b className="logo">EDEN</b>
      <span className="stat">year <strong>{(s.year || 0).toFixed(2)}</strong> · {s.weekday} <strong>{pad(hour)}:{pad((hour % 1) * 60)}</strong></span>
      <span className="stat">{sky}</span>
      {s.air?.aqi > 0 && <span className="stat" title="Air quality index over Eden" style={{ cursor: 'pointer' }} onClick={() => w.go('utilities')}>🌫 AQI <strong style={{ color: s.air.aqi <= 50 ? '#8fd3a8' : s.air.aqi <= 100 ? '#e6c846' : s.air.aqi <= 150 ? '#ff963c' : '#ff7b7b' }}>{Math.round(s.air.aqi)}</strong></span>}
      {s.river && <span className="stat" title="How clean the Danube runs below the town" style={{ cursor: 'pointer' }} onClick={() => w.go('utilities')}>{s.river.ice?.frozen ? <>🧊 Danube <strong style={{ color: '#cfe6f5' }}>frozen</strong>{s.river.ice.skaters > 0 && <> · ⛸ {s.river.ice.skaters} skating</>}</> : <>🌊 Danube <strong style={{ color: s.river.state === 'foul' ? '#c79a4a' : s.river.state === 'murky' ? '#e6c846' : '#8ab4ff' }}>{s.river.state}</strong>{s.river.pollution > 0.01 && <> · {Math.round(s.river.pollution * 100)}%</>}</>}</span>}
      <span className="stat">souls <strong>{s.population ? (s.population.alive || 0) + (s.population.asleep || 0) : '–'}</strong>{s.population?.dead > 0 && <> · ✝ {s.population.dead}</>}</span>
      <span className="stat">mayor <strong>{s.mayor || 'none'}</strong></span>
      <span className="stat">treasury <strong>{money(s.treasury || 0)}</strong></span>
      <span className="stat">places <strong>{count}</strong></span>
      <span className="stat" title={`${llm.tokens_used ?? 0} of ${llm.token_budget ?? 0} tokens · ${llm.calls_last_hour ?? 0} calls this hour (cap ${llm.per_hour_cap ?? '—'})`}>
        mind <strong>{s.brain}</strong>{llm.db && <> · ${(llm.db.cost_usd || 0).toFixed(2)}</>}
      </span>
      <span className="grow" />
      <div className="god-menu">
        <button onClick={() => setMenu(m => !m)}>✨ create</button>
        {menu && (
          <div className="menu panel">
            <a onClick={() => spawn({}, '✨ A new soul is born (fate chose its mind).')}>a new soul</a>
            <a onClick={() => spawn({ gender: 'male' }, '✨ A man is created.')}>a man</a>
            <a onClick={() => spawn({ gender: 'female' }, '✨ A woman is created.')}>a woman</a>
            <a onClick={() => spawn({ tier: 'opus', capability: 'high' }, '🌟 You forged a rare Opus mind.')}>a rare Opus mind</a>
          </div>
        )}
      </div>
      <button onClick={() => w.act(s.paused ? '/resume' : '/pause', {}, s.paused ? '☀ Time flows again.' : '🌙 Eden sleeps. No tokens are used.')}>{s.paused ? '▶ wake Eden' : '⏸ pause'}</button>
      <button onClick={onHelp} title="keys">?</button>
      <span className="stat">{s.paused ? <strong style={{ color: '#7aa2ff' }}>ASLEEP</strong> : <strong style={{ color: '#5ad08a' }}>LIVING</strong>}</span>
    </div>
  );
}

/** The screens, as tabs — and a trail back out of a building or a person. */
export function Nav({ views, route, go, back, depth, byId }) {
  const w = useWorld();
  const deep = route.view === 'person' || route.view === 'place';
  const crumb = route.view === 'person' ? w.byId.get(route.id)?.name || 'someone' : route.view === 'place' ? byId.get(route.id)?.name || 'a place' : null;
  return (
    <nav id="nav" className="panel">
      {deep && <button className="back" onClick={back}>← back{depth > 2 ? ` (${depth - 1})` : ''}</button>}
      {views.map(([k, t, key]) => (
        <button key={k} className={route.view === k ? 'on' : ''} onClick={() => go(k)}><kbd>{key}</kbd>{t}</button>
      ))}
      {crumb && <span className="crumb">› {route.view === 'place' ? 'inside ' : ''}{crumb}</span>}
    </nav>
  );
}

const LEGEND = {
  crowds: [['#5082e6', 'quiet'], ['#5ac86e', 'some'], ['#e6c846', 'busy'], ['#f05a46', 'packed']],
  mood: [['#5082e6', 'happy'], ['#5ac86e', 'content'], ['#e6c846', 'so-so'], ['#f05a46', 'unhappy']],
  money: [['#5082e6', 'rich'], ['#5ac86e', 'well off'], ['#e6c846', 'ok'], ['#f05a46', 'thin']],
};

export function Tools({ mode, setMode, light, setLight, overlay, setOverlay, places, onSelect, story, setStory, past, setPast }) {
  const [q, setQ] = useState('');
  const needle = q.trim().toLowerCase();
  const hits = needle ? places.filter(p => p.name.toLowerCase().includes(needle) || (ROLE_TAG[p.role] || p.role).toLowerCase().includes(needle)).slice(0, 30) : [];
  return (
    <div id="tools" className="panel">
      <label className="cap">View</label>
      <Seg value={mode} onChange={setMode} options={[['3d', '3D city'], ['2d', '2D map']]} />
      <label className="cap">Light</label>
      <Seg value={light} onChange={setLight} options={[['auto', 'Auto'], ['day', 'Day'], ['night', 'Night']]} />
      <label className="cap">Colour by</label>
      <Seg value={overlay} onChange={setOverlay} options={[['normal', 'City'], ['crowds', 'Crowd'], ['mood', 'Mood'], ['money', 'Money'], ['power', 'Power'], ['water', 'Water'], ['rubbish', 'Rubbish'], ['land', 'Land $']]} />
      <div id="legend">{(LEGEND[overlay] || []).map(([c, t]) => <span key={t}><i style={{ background: c }} />{t}</span>)}</div>
      <label className="cap">Story camera</label>
      <Seg value={story ? 'on' : 'off'} onChange={v => setStory(v === 'on')} options={[['off', 'Off'], ['on', 'Go to the news']]} />
      <button className="wide ghost" style={{ marginTop: 10 }} onClick={() => setPast(!past)}>{past ? '☀ back to today' : '⏪ watch the town grow'}</button>
      <label className="cap">Find a place</label>
      <input id="search" placeholder="name or kind…" autoComplete="off" value={q} onChange={e => setQ(e.target.value)} />
      {needle && (
        <div id="results" style={{ display: 'block' }}>
          {hits.length ? hits.map(p => (
            <div key={p.id} onClick={() => { onSelect(p.id); setQ(''); }}>{p.name} <small>{ROLE_TAG[p.role] || p.role}</small></div>
          )) : <div><small>nothing by that name</small></div>}
        </div>
      )}
    </div>
  );
}

const Row = ({ k, v }) => (v === '' || v == null ? null : <div className="row"><span>{k}</span><span>{v}</span></div>);

export function Inspector({ place: p, onClose }) {
  const w = useWorld();
  if (!p) return null;
  const col = '#' + (ROLE_COL[p.role] ?? 0x4a5670).toString(16).padStart(6, '0');
  const here = p.here || [];
  return (
    <div id="info" className="panel" style={{ display: 'block' }}>
      <span className="x" onClick={onClose}>✕</span>
      <div className="head" style={{ background: `linear-gradient(135deg, ${col}cc, ${col}55)` }}>
        <div className="tag">{ROLE_TAG[p.role] || p.kind || p.role}</div>
        <h2>{p.name}</h2>
      </div>
      <div className="body">
        <button className="wide" onClick={() => w.openPlace(p.id)}>go inside →</button>
        <BoardButtons role={p.role} />
        {p.business?.pitch && <div className="pitch">{p.business.pitch}</div>}
        <Row k="Now" v={(p.badge || '') + (p.trend > 0 ? ' ▲' : p.trend < 0 ? ' ▼' : '')} />
        <Row k="In the bank" v={p.business ? money(p.business.funds) : p.money != null ? money(p.money) : ''} />
        {p.water === false && <div className="row"><span>💧 Water</span><span style={{ color: '#ff7b7b' }}>dry taps today</span></div>}
        {p.land_price > 0 && <div className="row"><span>🏷 Land here</span><span>${Math.round(p.land_price).toLocaleString()} a plot</span></div>}
        {p.fire && <div className="row"><span>🔥 Fire</span><span style={{ color: '#ff7b3c' }}>{p.fire.contained ? 'smouldering — the brigade put it out' : 'burning'}</span></div>}
        {p.rubbish > 3 && <div className="row"><span>🗑 Rubbish</span><span style={{ color: p.rubbish > 7 ? '#ff7b7b' : '#e6c846' }}>{p.rubbish.toFixed(0)} days uncollected</span></div>}
        {p.power === false && <div className="row"><span>⚡ Electricity</span><span style={{ color: '#ff7b7b' }}>blackout today</span></div>}
        <Row k="Residents" v={p.role === 'home' ? p.residents : ''} />
        <Row k="Graves" v={p.role === 'cemetery' ? p.graves : ''} />
        {p.airport && <Row k="Runways · terminals" v={`${p.airport.runways} · ${p.airport.terminals}`} />}
        {p.site && <Row k="Built" v={Math.round((p.site.built_pct || 0) * 100) + '%'} />}
        {p.mood != null && (
          <>
            <Row k="Mood inside" v={Math.round(p.mood * 100) + '%'} />
            <div className="bar"><i style={{ width: Math.round(p.mood * 100) + '%' }} /></div>
          </>
        )}
        <h3>Inside now · {here.length}</h3>
        {here.length === 0 && <div className="row"><span>nobody — the lights are off</span></div>}
        {here.slice(0, 40).map(a => (
          <div className="who click" key={a.id} onClick={() => w.openPerson(a.id)}>
            <i className="dot" style={{ background: `hsl(${Math.round(hash(a.id, 4) * 360)} 55% 55%)` }} />
            {a.name}
            <span>{a.busy ? 'talking' : a.status === 'asleep' ? 'asleep' : a.activity} · {a.emotion || ''}</span>
            <a className="eye" title="follow in the city" onClick={e => { e.stopPropagation(); w.findPerson(a.id); }}>👁</a>
          </div>
        ))}
        {here.length > 40 && <div className="row"><span>… and {here.length - 40} more</span></div>}
      </div>
    </div>
  );
}

/** Somebody picked out in the street: who they are, what they are doing, and a camera that stays with them. */
export function PersonCard({ id, follow, setFollow, onClose }) {
  const w = useWorld();
  useApi('/status', 2000);   // re-draw as they move on
  const a = w.byId.get(id), me = folk.get(id), now = me?.a;
  const name = a?.name || now?.name;
  if (!name) return null;
  const mood = a?.mood ?? now?.mood;
  return (
    <div id="info" className="panel" style={{ display: 'block' }}>
      <span className="x" onClick={onClose}>✕</span>
      <div className="head" style={{ background: `linear-gradient(135deg, hsl(${Math.round(hash(id, 4) * 360)} 45% 38%), hsl(${Math.round(hash(id, 4) * 360)} 45% 22%))` }}>
        <div className="tag">{a?.title || (now?.age < 18 ? 'Child' : 'Citizen')}</div>
        <h2>{name}</h2>
      </div>
      <div className="body">
        <button className="wide" onClick={() => w.openPerson(id)}>their whole life →</button>
        <button className="wide ghost" onClick={() => setFollow(!follow)}>{follow ? '◼ stop following' : '▶ follow them'}</button>
        <Row k="Now" v={doing(me)} />
        <Row k="Feeling" v={a?.emotion || now?.emotion} />
        <Row k="Age" v={Math.floor(a?.age ?? now?.age ?? 0)} />
        <Row k="Partner" v={a?.spouse || a?.partner || ''} />
        <Row k="Works at" v={a?.business || ''} />
        <Row k="Money" v={a ? money(a.money + (a.savings || 0)) : ''} />
        {mood != null && (<><Row k="Mood" v={Math.round(mood * 100) + '%'} /><div className="bar"><i style={{ width: Math.round(mood * 100) + '%' }} /></div></>)}
        {me?.lot && <div className="who click" style={{ marginTop: 10 }} onClick={() => w.showOnMap(me.lot.p.id)}>📍 {me.lot.p.name}<span>{ROLE_TAG[me.lot.p.role] || ''}</span></div>}
      </div>
    </div>
  );
}

const FEEDS = [['all', 'Highlights'], ['life', 'Life'], ['talk', 'Talk'], ['raw', 'Everything']];

/** What the town is doing right now: the terminal's "Impressions" feed. */
export function FeedPanel() {
  const [feed, setFeed] = useState('all'), [open, setOpen] = useState(true);
  const ev = useApi(open && feed !== 'talk' ? '/events?limit=200' : null, 4000);
  const talk = useApi(open && feed === 'talk' ? '/conversations?limit=200' : null, 5000);
  const list = useMemo(() => {
    const src = feed === 'talk' ? talk?.events : ev?.events;
    if (!src) return null;
    const skip = feed === 'all' ? ['activity', 'small_talk'] : feed === 'life' ? ['speech', 'small_talk', 'activity'] : [];
    return src.filter(e => !skip.includes(e.kind)).sort((a, b) => b.id - a.id).slice(0, 120);
  }, [ev, talk, feed]);
  return (
    <div id="feed" className={'panel' + (open ? '' : ' shut')}>
      <header>
        <b onClick={() => setOpen(o => !o)}>{open ? '▾' : '▸'} Impressions</b>
        {open && <div className="seg small inline">{FEEDS.map(([k, t]) => <button key={k} className={feed === k ? 'on' : ''} onClick={() => setFeed(k)}>{t}</button>)}</div>}
      </header>
      {open && <div className="feed-body"><EventList events={list} /></div>}
    </div>
  );
}

export function Help({ views, onClose }) {
  return (
    <div className="veil" onClick={onClose}>
      <div className="panel help" onClick={e => e.stopPropagation()}>
        <h2>Keys</h2>
        <div className="keys">
          {views.map(([k, t, key]) => <div key={k}><kbd>{key}</kbd> {t}</div>)}
          <div><kbd>Esc</kbd> back out of a building or a person</div>
          <div><kbd>g</kbd> 3D city ⇄ 2D map</div>
          <div><kbd>p</kbd> pause / wake Eden</div>
          <div><kbd>d</kbd> show or hide the dead</div>
          <div><kbd>?</kbd> this list</div>
        </div>
        <p className="dim">Click any name to open that person; click a building, then “go inside”. On a person's page you can whisper to them, bless them or strike them down. “✨ create” makes new souls.</p>
        <button onClick={onClose}>close</button>
      </div>
    </div>
  );
}
