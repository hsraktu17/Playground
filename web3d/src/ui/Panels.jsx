import { useMemo, useRef, useState } from 'react';
import { ROLE_TAG, ROLE_COL, hash, folk, doing } from '../city/engine.js';
import { useApi } from '../api.js';
import { money, useWorld } from './bits.jsx';
import { EventStory, WatchButton, eventKind, eventParticipants } from './Discovery.jsx';
import { BoardButtons } from '../boards/Vehicle.jsx';
import { SaveToCollection } from './Collections.jsx';
import { ShareLink } from './ReturnVisit.jsx';
import { HIGHLIGHTS, LIFE_EVENTS } from './eventKinds.js';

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

export function TopBar({ status: s, hour, count, down, onHelp }) {
  const w = useWorld();
  const [menu, setMenu] = useState(false);
  if (!s) return <div id="top" className="panel"><b className="logo">EDEN</b><span role="status">{down ? "Disconnected" : "Connecting…"}</span></div>;
  const day = hour > 6.5 && hour < 20;
  const sky = (s.rainy ? (s.season === 'winter' ? '❄ snow' : '🌧 rain') : day ? '☀ clear' : '🌙 night') + ' · ' + (s.season || '');
  const pad = n => String(Math.floor(n)).padStart(2, '0');
  const spawn = (body, msg) => { w.act('/spawn', body, msg); setMenu(false); };
  const llm = s.llm || {};
  return (
    <div id="top" className="panel">
      <b className="logo">EDEN</b>
      <span className="sim-state" role="status" data-running={!down && !s.paused}>{down ? 'Disconnected' : s.paused ? 'Paused' : 'Running'}</span>
      <div className="town-stats">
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
      </div>
      <div className="god-menu">
        <button aria-expanded={menu} onClick={() => setMenu(m => !m)}>Create</button>
        {menu && (
          <div className="menu panel">
            <button onClick={() => spawn({}, '✨ A new soul is born (fate chose its mind).')}>a new soul</button>
            <button onClick={() => spawn({ gender: 'male' }, '✨ A man is created.')}>a man</button>
            <button onClick={() => spawn({ gender: 'female' }, '✨ A woman is created.')}>a woman</button>
            <button onClick={() => spawn({ tier: 'opus', capability: 'high' }, '🌟 You forged a rare Opus mind.')}>a rare Opus mind</button>
          </div>
        )}
      </div>
      <button disabled={down} onClick={() => w.act(s.paused ? '/resume' : '/pause', {}, s.paused ? '☀ Time flows again.' : '🌙 Eden sleeps. No tokens are used.')}>{s.paused ? 'Resume simulation' : 'Pause simulation'}</button>
      <button onClick={onHelp}>Help</button>
    </div>
  );
}

/** The screens, as tabs — and a trail back out of a building or a person. */
export function Nav({ views, route, go, back, canGoBack, byId }) {
  const w = useWorld();
  const crumb = route.view === 'person' ? w.byId.get(route.id)?.name || 'Person' : route.view === 'place' ? byId.get(route.id)?.name || 'Place' : null;
  const primary = views.slice(0, 8);
  const systems = views.slice(8);
  const system = systems.find(([id]) => id === route.view);
  return (
    <nav id="nav" className="panel" aria-label="Eden views">
      {canGoBack && <button className="back" onClick={back}>← Back</button>}
      {primary.map(([id, title]) => (
        <button key={id} aria-current={route.view === id ? 'page' : undefined} className={route.view === id ? 'on' : ''} onClick={() => go(id)}>{title}</button>
      ))}
      <select aria-label="City systems" value={system?.[0] || ''} onChange={e => go(e.target.value)}>
        <option value="" disabled>City systems</option>
        {systems.map(([id, title]) => <option key={id} value={id}>{title}</option>)}
      </select>
      {crumb && <span className="crumb">› {route.view === 'place' ? 'inside ' : ''}{crumb}</span>}
    </nav>
  );
}

const LEGEND = {
  crowds: [['#5082e6', 'quiet'], ['#5ac86e', 'some'], ['#e6c846', 'busy'], ['#f05a46', 'packed']],
  mood: [['#5082e6', 'happy'], ['#5ac86e', 'content'], ['#e6c846', 'so-so'], ['#f05a46', 'unhappy']],
  money: [['#5082e6', 'rich'], ['#5ac86e', 'well off'], ['#e6c846', 'ok'], ['#f05a46', 'thin']],
};

export function Tools({ mode, setMode, walk, setWalk, light, setLight, overlay, setOverlay, places, onSelect, story, setStory, past, setPast }) {
  const [q, setQ] = useState('');
  const [expanded, setExpanded] = useState(false);
  const needle = q.trim().toLowerCase();
  const hits = needle ? places.filter(p => p.name.toLowerCase().includes(needle) || (ROLE_TAG[p.role] || p.role).toLowerCase().includes(needle)).slice(0, 30) : [];
  return (
    <div id="tools" className="panel">
      <label htmlFor="search" className="cap">Find a place</label>
      <input id="search" placeholder="Name or type" autoComplete="off" value={q} onChange={e => setQ(e.target.value)} />
      {needle && (
        <div id="results" style={{ display: 'block' }}>
          {hits.length ? hits.map(p => (
            <button key={p.id} onClick={() => { onSelect(p.id); setQ(''); }}>{p.name} <small>{ROLE_TAG[p.role] || p.role}</small></button>
          )) : <div><small>No matching places</small></div>}
        </div>
      )}
      <button aria-expanded={expanded} aria-controls="map-options" onClick={() => setExpanded(v => !v)}>Map controls</button>
      <div id="map-options" hidden={!expanded}>
        <label className="cap">View</label>
        <Seg value={mode} onChange={setMode} options={[['3d', '3D city'], ['2d', '2D map']]} />
        <button className={'wide' + (walk ? '' : ' ghost')} style={{ marginTop: 6 }} onClick={() => setWalk(!walk)}>{walk ? '🛑 stop walking' : '🚶 walk the streets'}</button>
        <label className="cap">Light</label>
        <Seg value={light} onChange={setLight} options={[['auto', 'Auto'], ['day', 'Day'], ['night', 'Night']]} />
        <label className="cap">Colour by</label>
        <Seg value={overlay} onChange={setOverlay} options={[['normal', 'City'], ['crowds', 'Crowd'], ['mood', 'Mood'], ['money', 'Money'], ['power', 'Power'], ['water', 'Water'], ['rubbish', 'Rubbish'], ['land', 'Land $']]} />
        <div id="legend">{(LEGEND[overlay] || []).map(([c, t]) => <span key={t}><i style={{ background: c }} />{t}</span>)}</div>
        <label className="cap">Story camera</label>
        <Seg value={story ? 'on' : 'off'} onChange={v => setStory(v === 'on')} options={[['off', 'Off'], ['on', 'Go to the news']]} />
        <button className="wide ghost" style={{ marginTop: 10 }} onClick={() => setPast(!past)}>{past ? '☀ back to today' : '⏪ watch the town grow'}</button>
      </div>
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
      <button className="x" onClick={onClose} aria-label="Close details">✕</button>
      <div className="head" style={{ background: `linear-gradient(135deg, ${col}cc, ${col}55)` }}>
        <div className="tag">{ROLE_TAG[p.role] || p.kind || p.role}</div>
        <h2>{p.name}</h2>
      </div>
      <div className="body">
        <button className="wide" onClick={() => w.openPlace(p.id)}>go inside →</button>
        <SaveToCollection key={p.id} kind="place" id={p.id} title={p.name} />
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
  const profile = useApi('/agents/' + id, 10000);
  const a = w.byId.get(id), me = folk.get(id), now = me?.a;
  const name = a?.name || now?.name;
  if (!name) return null;
  const mood = a?.mood ?? now?.mood;
  const latest = profile?.events?.reduce((newest, event) => !newest || event.id > newest.id ? event : newest, null);
  const location = me?.lot?.p.name || a?.place || profile?.place;
  const activity = (me?.gone ? '' : doing(me)) || [a?.status === 'asleep' ? 'asleep' : a?.activity, location].filter(Boolean).join(' at ');
  return (
    <div id="info" className="panel" style={{ display: 'block' }}>
      <button className="x" onClick={onClose} aria-label="Close details">✕</button>
      <div className="head" style={{ background: `linear-gradient(135deg, hsl(${Math.round(hash(id, 4) * 360)} 45% 38%), hsl(${Math.round(hash(id, 4) * 360)} 45% 22%))` }}>
        <div className="tag">{a?.title || (now?.age < 18 ? 'Child' : 'Citizen')}</div>
        <h2>{name}</h2>
      </div>
      <div className="body">
        {activity && <><h3>Right now</h3><p className="person-story">{activity}</p></>}
        <h3>Latest event</h3>
        <p className="person-story">{latest?.text || (profile ? 'No events recorded yet.' : 'Loading events…')}</p>
        <button className="wide" aria-pressed={follow} onClick={() => setFollow(!follow)}>{follow ? 'Stop following' : 'Follow'}</button>
        <button className="wide ghost" onClick={() => w.openPerson(id)}>View life history</button>
        <SaveToCollection key={id} kind="person" id={id} title={name} />
        <WatchButton id={id} name={name} events={profile?.events} className="wide ghost" />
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

const FEEDS = [['all', 'Highlights'], ['life', 'Life'], ['talk', 'Talk'], ['raw', 'Live feed']];


/** Recent city activity and the filterable Events view. */
export function FeedPanel({ full = false, active = true, down, story, setStory, linkStatus }) {
  const w = useWorld();
  const [feed, setFeed] = useState('all');
  const [search, setSearch] = useState('');
  const [kind, setKind] = useState('');
  const [snapshot, setSnapshot] = useState(null);
  const listRef = useRef(null);
  const eventPath = feed === 'talk' ? '/conversations?limit=300'
    : feed === 'raw' ? '/events?limit=300'
    : '/events?limit=300&kinds=' + (feed === 'life' ? LIFE_EVENTS : HIGHLIGHTS).join(',');
  const data = useApi(eventPath, 5000, 0, active);
  const allPeople = useApi(full ? '/agents?all=true' : null, 15000, 0, active);
  const people = useMemo(() => new Map((allPeople?.agents || w.agents).map(person => [person.id, person])), [allPeople, w.agents]);
  const locations = useMemo(() => new Map(w.places.flatMap(p => (p.here || []).map(person => [person.id, person]))), [w.places]);
  const places = useMemo(() => new Map(w.places.map(p => [p.id, p])), [w.places]);
  const source = snapshot || data?.events;
  const events = useMemo(() => source?.slice().sort((a, b) => b.id - a.id), [source]);
  const kinds = useMemo(() => [...new Set(events?.map(event => event.kind))].sort(), [events]);

  const destination = event => {
    const person = eventParticipants(event).find(id => locations.has(id));
    const place = places.get(event.place);
    return { person, place, name: person != null ? locations.get(person).name : place?.name };
  };
  const needle = search.trim().toLowerCase();
  const visible = full ? events?.filter(event => {
    if (kind && event.kind !== kind) return false;
    if (!needle) return true;
    const names = eventParticipants(event).map(id => (people.get(id) || locations.get(id))?.name);
    return [event.text, places.get(event.place)?.name, ...names].some(value => value?.toLowerCase().includes(needle));
  }) : events?.filter(event => destination(event).name).slice(0, 3);

  const jumpToLatest = () => {
    if (listRef.current) listRef.current.scrollTop = 0;
    setSnapshot(null);
  };
  const changeFeed = next => {
    if (next === feed) return;
    jumpToLatest();
    setKind('');
    setFeed(next);
  };
  const openStory = event => {
    setStory(event);
    if (data?.events) setSnapshot(current => current || data.events);
  };
  const storyDestination = story && destination(story);

  return (
    <section id={full ? 'events-page' : 'feed'} className={full ? 'board' : 'panel'} aria-label={full ? 'Events' : 'Recent events'}>
      <header>
        <h2>{full ? 'Events' : 'Recent events'}</h2>
        {full ? <Seg value={feed} onChange={changeFeed} options={FEEDS} /> : <button onClick={() => w.go('events')}>View all</button>}
      </header>
      {linkStatus && <p role="status">{linkStatus}</p>}
      {full && <div className="event-filters">
        <label>Search events <input className="field" type="search" placeholder="Person, place, or event text" value={search} onChange={e => setSearch(e.target.value)} /></label>
        <label>Event type <select value={kind} onChange={e => setKind(e.target.value)}>
          <option value="">All types</option>
          {kinds.map(value => <option key={value} value={value}>{eventKind(value)}</option>)}
        </select></label>
        <button onClick={jumpToLatest}>Jump to latest</button>
        {snapshot && <span className="dim" role="status">Updates held while you read</span>}
      </div>}
      <div className={full ? 'event-content' : 'recent-content'}>
        <div className="feed-body" ref={listRef} onScroll={full ? e => {
          if (e.currentTarget.scrollTop > 12 && !snapshot && data?.events) setSnapshot(data.events);
        } : undefined}>
          {!visible?.length && <p className="dim">{down ? 'Eden is disconnected.' : !source || (!full && !w.places.length) ? 'Loading events…' : full ? 'No matching events.' : 'No recent events to show on the map.'}</p>}
          {visible?.map(event => {
            const { person, place, name } = destination(event);
            return (
              <div className="event-row" key={event.id}>
                <button aria-current={story?.id === event.id ? 'true' : undefined} onClick={() => full ? openStory(event) : w.openEventOnMap({ person, place: place?.id })}>
                  <span>{event.text}</span>
                  <small>{full ? eventKind(event.kind) + ' · Year ' + event.world_year.toFixed(2) : 'Show ' + name + ' on map'}</small>
                </button>
                {!full && <button className="story-link" aria-label={'Open story: ' + event.text} onClick={() => w.openStory(event)}>Story</button>}
              </div>
            );
          })}
        </div>
        {full && story && <EventStory active={active} event={story} people={people} place={storyDestination.place} events={events}
          mapTarget={storyDestination.name ? { person: storyDestination.person, place: storyDestination.place?.id } : null}
          onOpen={openStory} onClose={() => setStory(null)} share={<div className="discovery-actions" key={story.id}><ShareLink view="event" id={story.id} /><SaveToCollection kind="event" id={story.id} title={story.text} /></div>} />}
      </div>
    </section>
  );
}

export function Help({ views, onClose }) {
  return (
    <div className="veil" onClick={onClose}>
      <div className="panel help" onClick={e => e.stopPropagation()}>
        <h2>Help</h2>
        <div className="keys">
          {views.map(([k, t, key]) => <div key={k}><kbd>{key}</kbd> {t}</div>)}
          <div><kbd>Esc</kbd> back out of a building or a person</div>
          <div><kbd>g</kbd> 3D city ⇄ 2D map</div>
          <div><kbd>f</kbd> walk on foot (WASD / arrows, shift to run)</div>
          <div><kbd>p</kbd> pause or resume the simulation</div>
          <div><kbd>d</kbd> show or hide the dead</div>
          <div><kbd>?</kbd> this list</div>
        </div>
        <p className="dim">Drag to turn the 3D map, right-drag or use two fingers to pan, and scroll to zoom. In 2D, drag to pan.</p>
        <p className="dim">Click any name to open that person; click a building, then “go inside”. On a person's page you can whisper to them, bless them or strike them down. “Create” makes new souls.</p>
        <button onClick={onClose}>close</button>
      </div>
    </div>
  );
}
