import { useEffect, useMemo, useRef, useState } from 'react';
import { get } from '../api.js';
import { setEra, stage } from '../city/engine.js';

// The events that say a place came to be, and the moments worth marking on the line.
const FOUND = ['business_founded', 'place_opened', 'venture_opened', 'bank_opened', 'court_opened', 'tech_lab_opened', 'university_opened', 'restaurant_opened', 'exchange_opened', 'metro_opened', 'land_opened', 'power_founded', 'water_founded', 'waste_founded', 'fire_founded'];
const BIG = ['wedding', 'birth', 'death', 'engagement', 'election_result', 'road_built', 'line_opened', 'bus_launched', 'ipo', 'business_closed', 'festival', 'blackout', 'power_expanded', 'water_cut', 'river_fouled', 'water_expanded', 'sewer_expanded', ...FOUND];
const SPEEDS = [[60, 'slow'], [30, 'normal'], [12, 'fast']];   // seconds to play the whole history

/** The town's history as a line you can drag: buildings rise as their year comes round, and the big moments flash by. */
export function Timeline({ places, now, onPaved, onClose }) {
  const [events, setEvents] = useState(null);
  const [year, setYear] = useState(0);
  const [playing, setPlaying] = useState(true);
  const [secs, setSecs] = useState(30);
  const at = useRef(0);

  useEffect(() => {
    let gone = false;
    get('/events?limit=1000&kinds=' + [...BIG, 'creation'].join(',')).then(r => { if (!gone) setEvents(r.events || []); }).catch(() => { if (!gone) setEvents([]); });
    return () => { gone = true; };
  }, []);

  // When each place first stood. The first town was there at the start; later places say so in an event,
  // a building site knows when ground was broken, and anything else came between its neighbours.
  const key = places.map(p => p.id + ':' + (p.site?.started ?? '')).join(',');   // the town, not who is where in it
  const hist = useMemo(() => {
    if (!events) return null;
    const founded = new Map(), first = events.length ? events[0].world_year : 0;
    for (const e of events) if (FOUND.includes(e.kind) && e.place != null && !founded.has(e.place)) founded.set(e.place, e.world_year);
    for (const p of places) if (p.site?.started != null) founded.set(p.id, p.site.started);
    let last = 0;
    for (const p of [...places].sort((a, b) => a.id - b.id)) { if (founded.has(p.id)) last = Math.max(last, founded.get(p.id)); else founded.set(p.id, last); }
    return {
      founded,
      marks: events.filter(e => e.kind !== 'creation' && e.world_year > 0.02),
      souls: events.filter(e => e.kind === 'creation' || e.kind === 'death').map(e => [e.world_year, e.kind === 'death' ? -1 : 1]),
      paved: events.find(e => e.kind === 'road_built')?.world_year ?? (first > 0.5 ? 0 : Infinity),
    };
  }, [events, key]); // eslint-disable-line react-hooks/exhaustive-deps

  // Show the town as it stood in `y`; when playing forward, stage whatever happened on the way there.
  const show = (y, from) => {
    if (!hist) return;
    at.current = y;
    setEra(y, hist.founded);
    onPaved(y >= hist.paved);
    if (from != null && y > from) { const passed = hist.marks.filter(e => e.world_year > from && e.world_year <= y); if (passed.length) stage(passed.slice(-3)); }
    setYear(y);
  };
  useEffect(() => { if (hist) show(at.current); }, [hist]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => () => { setEra(null); }, []);

  useEffect(() => {
    if (!playing || !hist) return;
    let raf, last = performance.now(), shown = 0;
    const step = t => {
      const dt = Math.min((t - last) / 1000, 1.5); last = t;   // by the clock, so a slow screen plays the same history
      const y = Math.min(now, at.current + (now / secs) * dt);
      if (t - shown > 60 || y >= now) { shown = t; show(y, at.current); } else at.current = y;
      if (y >= now) setPlaying(false); else raf = requestAnimationFrame(step);
    };
    raf = requestAnimationFrame(step);
    return () => cancelAnimationFrame(raf);
  }, [playing, hist, now, secs]); // eslint-disable-line react-hooks/exhaustive-deps

  if (!hist) return <div id="era" className="panel"><span className="dim">reading the town's history…</span></div>;
  const built = places.filter(p => hist.founded.get(p.id) <= year).length;
  const souls = hist.souls.reduce((n, [y, d]) => (y <= year ? n + d : n), 0);
  const latest = [...hist.marks].reverse().find(e => e.world_year <= year);
  return (
    <div id="era" className="panel">
      <div className="era-row">
        <button onClick={() => { if (!playing && year >= now) show(0); setPlaying(p => !p); }}>{playing ? '❚❚' : '▶'}</button>
        <b>year {year.toFixed(2)}</b>
        <span className="dim">{built} places · {souls} souls · {year >= hist.paved ? 'paved roads' : 'dirt roads'}</span>
        <span className="grow" />
        <div className="seg small">{SPEEDS.map(([s, name]) => <button key={s} className={secs === s ? 'on' : ''} onClick={() => setSecs(s)}>{name}</button>)}</div>
        <button onClick={onClose}>back to today</button>
      </div>
      <div className="era-line">
        {hist.marks.map(e => <i key={e.id} className={FOUND.includes(e.kind) ? 'found' : ''} style={{ left: (e.world_year / now) * 100 + '%' }} title={`year ${e.world_year.toFixed(2)} · ${e.text}`} />)}
        <input type="range" min={0} max={now} step={now / 2000} value={year} onChange={e => { setPlaying(false); show(+e.target.value); }} />
      </div>
      <div className="era-note dim">{latest ? `year ${latest.world_year.toFixed(2)} · ${latest.text}` : 'The first town: what Eden was given at the start.'}</div>
    </div>
  );
}
