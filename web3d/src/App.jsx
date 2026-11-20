import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import { Canvas } from '@react-three/fiber';
import * as THREE from 'three';
import { get, post, useApi } from './api.js';
import Scene from './scene/Scene.jsx';
import { stage, setRiver } from './city/engine.js';
import { TopBar, Nav, Tools, Inspector, PersonCard, FeedPanel, Help } from './ui/Panels.jsx';
import { World } from './ui/bits.jsx';
import { Timeline } from './ui/Timeline.jsx';
import { Love, Civic, Economy, Family, Calendar, Bank, Politics, Stocks, Transit } from './boards/Boards.jsx';
import { People, Person } from './boards/People.jsx';
import { Inside } from './boards/Inside.jsx';
import { Vehicle } from './boards/Vehicle.jsx';
import { Wealth } from './boards/Wealth.jsx';
import { Ventures } from './boards/Ventures.jsx';
import { Election } from './boards/Election.jsx';
import { Research } from './boards/Research.jsx';
import { Utilities } from './boards/Utilities.jsx';

// The same screens as the terminal, in the same order, with the same keys.
export const VIEWS = [
  ['city', 'City', '1'], ['people', 'People', '2'], ['love', 'Love', '3'], ['civic', 'Town Hall', '4'], ['economy', 'Economy', '5'], ['family', 'Family', '6'],
  ['calendar', 'Calendar', '7'], ['bank', 'Bank', '8'], ['politics', 'Politics', '9'], ['stocks', 'Stocks', '0'], ['transit', 'Transit', 't'],
  ['wealth', 'Wealth', '$'], ['ventures', 'Ventures', 'V'], ['election', 'Election', 'e'], ['research', 'Research', 'l'], ['utilities', 'Utilities', 'u'],
];
const BOARDS = { people: People, love: Love, civic: Civic, economy: Economy, family: Family, calendar: Calendar, bank: Bank, politics: Politics, stocks: Stocks, transit: Transit, wealth: Wealth, ventures: Ventures, election: Election, research: Research, utilities: Utilities };

// ?stress=600 pads the town out to that many places (and four people to each) to see how a big world runs.
// ?weather=rain or ?weather=snow shows the weather without waiting for it.
const WEATHER = new URLSearchParams(globalThis.location?.search || '').get('weather');
const STRESS = Number(new URLSearchParams(globalThis.location?.search || '').get('stress')) || 0;
const ROLES = ['home', 'home', 'home', 'company', 'company', 'shop', 'cafe', 'office', 'factory', 'tech_works', 'venture', 'store', 'pub', 'restaurant'];
function padded(list) {
  if (!STRESS || list.length >= STRESS) return list;
  const out = [...list], turn = Math.floor(Date.now() / 3000);
  for (let i = list.length; i < STRESS; i++) out.push({ id: 10000 + i, name: 'Stress Block ' + i, kind: 'workshop', role: ROLES[i % ROLES.length], here: [], residents: 3, graves: 0, business: null, badge: i % 10 === 9 ? 'staff of ' + ((i * 7) % 300) : '', trend: 0, money: 1000, mood: 0.6, site: null, airport: null });
  for (let k = 0; k < (STRESS - list.length) * 4; k++) {   // people who change place every few polls
    const at = list.length + ((k * 7919 + Math.floor((turn + k) / 4) * 104729) % (STRESS - list.length));
    out[at] = { ...out[at], here: [...out[at].here, { id: 100000 + k, name: 'Test Person ' + k, gender: 'female', tier: 'haiku', activity: 'strolling', status: 'alive', mood: 0.6, age: 30, busy: false, emotion: 'calm' }] };
  }
  return out;
}

/** Eden in the browser: the city in three.js, and every board the terminal has. */
export default function App() {
  const [status, setStatus] = useState(null);
  const [places, setPlaces] = useState([]);
  const [transit, setTransit] = useState(null);
  const [down, setDown] = useState(false);
  const [mode, setMode] = useState('3d');
  const [light, setLight] = useState('auto');
  const [overlay, setOverlay] = useState('normal');
  const [selected, setSelected] = useState(null);
  const [who, setWho] = useState(null);
  const [follow, setFollow] = useState(true);
  const [story, setStory] = useState(false);
  const [news, setNews] = useState(null);
  const [past, setPast] = useState(false);
  const [paved, setPaved] = useState(false);
  const pastRef = useRef(false);
  pastRef.current = past;
  const [tip, setTip] = useState(null);
  const [stack, setStack] = useState([{ view: 'city' }]);
  const [showDead, setShowDead] = useState(false);
  const [focus, setFocus] = useState(null);
  const [flash, setFlash] = useState(null);
  const [help, setHelp] = useState(false);
  const [tick, setTick] = useState(0);
  const labels = useRef(null);
  const route = stack[stack.length - 1];

  // The world keeps living: ask it how things stand every few seconds.
  useEffect(() => {
    let gone = false;
    const load = async first => {
      try {
        const [st, pl] = await Promise.all([get('/status'), get('/places')]);
        const tr = await get('/transit').catch(() => (first ? {} : null));
        if (gone) return;
        setStatus(st);
        setPlaces(padded(pl.places || pl));
        setRiver(pl.river);
        if (tr) setTransit(tr);
        setDown(false);
      } catch {
        if (!gone) setDown(true);
      }
    };
    load(true);
    const timer = setInterval(() => load(false), 3000);
    return () => { gone = true; clearInterval(timer); };
  }, [tick]);

  // What has just happened: every couple of seconds, take the new events and stage them in the city.
  useEffect(() => {
    let gone = false, last = 0, hide;
    const run = async () => {
      try {
        const ev = (await get('/events?limit=300' + (last ? '&since=' + last : ''))).events || [];
        if (!ev.length || gone) return;
        const first = !last;
        last = ev[ev.length - 1].id;
        if (first) return;               // what happened before you arrived is history, not news
        if (pastRef.current) return;     // looking at the past: today's news can wait
        const big = stage(ev);
        if (big.length) { setNews(big[big.length - 1]); clearTimeout(hide); hide = setTimeout(() => setNews(null), 10000); }
      } catch { /* Eden is away; the other poll says so */ }
    };
    run();
    const timer = setInterval(run, 2000);
    return () => { gone = true; clearInterval(timer); clearTimeout(hide); };
  }, []);

  const people = useApi(showDead ? '/agents?all=true' : '/agents', 8000, tick);
  const agents = people?.agents || [];

  const go = useCallback(view => setStack([{ view }]), []);
  const push = useCallback(r => setStack(s => [...s.slice(-12), r]), []);
  const rideIt = useCallback(b => push({ view: 'vehicle', kind: b.kind, line: b.line }), [push]);
  const back = useCallback(() => setStack(s => (s.length > 1 ? s.slice(0, -1) : [{ view: 'city' }])), []);
  const say = useCallback(text => { setFlash(text); setTimeout(() => setFlash(f => (f === text ? null : f)), 3500); }, []);
  const act = useCallback((path, body, ok) => {
    post(path, body).then(r => { say(r.ok === false ? '✗ ' + (r.error || 'Eden said no.') : typeof r.result === 'string' ? r.result : ok); setTick(t => t + 1); }).catch(() => say('✗ Eden is not answering.'));
  }, [say]);

  const world = useMemo(() => ({
    agents, places, status, showDead, setShowDead, focus, setFocus, go, act,
    byName: new Map(agents.map(a => [a.name, a.id])),
    byId: new Map(agents.map(a => [a.id, a])),
    openPerson: id => { setFocus(id); push({ view: 'person', id }); },
    openPlace: id => push({ view: 'place', id }),
    transit,
    board: (kind, line) => push({ view: 'vehicle', kind, line }),
    showOnMap: id => { setStack([{ view: 'city' }]); setWho(null); setSelected(id); },
    findPerson: id => { setStack([{ view: 'city' }]); setSelected(null); setWho(id); setFollow(true); },
  }), [agents, places, status, showDead, focus, go, act, push, transit]);

  // The terminal's keys work here too.
  useEffect(() => {
    const key = e => {
      if (e.metaKey || e.ctrlKey || e.altKey) return;
      if (/^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName)) { if (e.key === 'Escape') e.target.blur(); return; }
      const v = VIEWS.find(x => x[2] === e.key);
      if (v) return go(v[0]);
      if (e.key === 'Escape' || e.key === 'Backspace') return help ? setHelp(false) : back();
      if (e.key === '?') return setHelp(h => !h);
      if (e.key === 'c') return go('people');
      if (e.key === 'p') return act(status?.paused ? '/resume' : '/pause', {}, status?.paused ? '☀ Time flows again.' : '🌙 Eden sleeps. No tokens are used.');
      if (e.key === 'd') return setShowDead(x => !x);
      if (e.key === 'g' && route.view === 'city') return setMode(m => (m === '3d' ? '2d' : '3d'));
    };
    window.addEventListener('keydown', key);
    return () => window.removeEventListener('keydown', key);
  }, [go, back, act, status, help, route.view]);

  const hour = ((status?.year || 0) * 365 * 24) % 24;
  const night = light === 'night' || (light === 'auto' && !(hour > 6.5 && hour < 20));
  const dusk = light === 'auto' && ((hour > 18.5 && hour < 20) || (hour > 6.5 && hour < 7.5));
  const rain = !!WEATHER || (light === 'auto' && !!status?.rainy);
  const season = WEATHER === 'snow' ? 'winter' : status?.season, sunHour = light === 'auto' ? Math.round(hour * 2) / 2 : null;
  const smog = Math.round((Number(status?.air?.aqi) || 0) / 10) * 10;
  const sky = useMemo(() => (past ? { night: false, dusk: false, rain: false, season, hour: null, smog: 0 } : { night, dusk, rain, season, hour: sunHour, smog }), [night, dusk, rain, past, season, sunHour, smog]);   // the past is always seen by daylight
  const byId = useMemo(() => new Map(places.map(p => [p.id, p])), [places]);
  const pickPlace = useCallback(id => { setWho(null); setSelected(id); }, []);
  const pickPerson = useCallback(id => { setSelected(null); setWho(id); setFollow(true); }, []);
  const ready = transit && places.length > 0;
  const shownTransit = useMemo(() => (past && transit ? { ...transit, roads: { ...transit.roads, built: paved }, bus: null } : transit), [past, paved, transit]);
  const city = route.view === 'city';
  const Page = BOARDS[route.view];

  return (
    <World.Provider value={world}>
      <div className="stage" style={{ visibility: city ? 'visible' : 'hidden' }}>
        <Canvas shadows={{ type: THREE.PCFSoftShadowMap }} dpr={[1, 2]} gl={{ antialias: true }} frameloop={city ? 'always' : 'never'}>
          {ready && (
            <Scene places={places} transit={shownTransit} mode={mode} sky={sky} overlay={overlay} selected={selected} onSelect={pickPlace} onHover={setTip} labelsEl={labels} who={who} follow={follow} onPerson={pickPerson} onBoard={rideIt} story={story} />
          )}
        </Canvas>
      </div>
      <div id="labels" ref={labels} style={{ display: city ? 'block' : 'none' }} />
      <TopBar status={status} hour={hour} count={places.length} onHelp={() => setHelp(true)} />
      <Nav views={VIEWS} route={route} go={go} back={back} depth={stack.length} byId={byId} />
      {city ? (
        <>
          <Tools mode={mode} setMode={setMode} light={light} setLight={setLight} overlay={overlay} setOverlay={setOverlay} story={story} setStory={setStory} past={past} setPast={v => { setWho(null); setSelected(null); setPast(v); }} places={places} onSelect={pickPlace} />
          <Inspector place={byId.get(selected)} onClose={() => setSelected(null)} />
          {who != null && <PersonCard id={who} follow={follow} setFollow={setFollow} onClose={() => setWho(null)} />}
          {past ? <Timeline places={places} now={status?.year || 0} onPaved={setPaved} onClose={() => setPast(false)} /> : <FeedPanel />}
          {news && <div id="news" className="panel" onClick={() => news.place != null && pickPlace(news.place)}><b>{news.icon}</b> {news.text}</div>}
          {tip && <div id="tip" style={{ display: 'block', left: tip.x + 14, top: tip.y + 14 }}>{tip.text}</div>}
          <div id="hint" className="panel">
            {mode === '3d' ? 'drag to turn · right-drag or two fingers to pan · wheel to zoom · click a building or a person' : 'north is up · drag to pan · wheel to zoom · click a building or a person'} · ? for keys
          </div>
        </>
      ) : (
        <main className="page">
          {route.view === 'person' ? <Person id={route.id} key={route.id} /> : route.view === 'place' ? <Inside id={route.id} key={route.id} /> : route.view === 'vehicle' ? <Vehicle kind={route.kind} line={route.line} key={route.kind + route.line} /> : Page ? <Page /> : null}
        </main>
      )}
      {flash && <div id="flash" className="panel">{flash}</div>}
      {help && <Help views={VIEWS} onClose={() => setHelp(false)} />}
      {down && !ready && (
        <div id="err" className="panel" style={{ display: 'block' }}>
          <b>Eden is not answering.</b><br />Start the world with <code>playground serve</code>, then restart <code>npm run dev</code>.
        </div>
      )}
    </World.Provider>
  );
}
