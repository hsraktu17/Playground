import { useMemo } from 'react';
import { useApi } from '../api.js';
import { useWorld } from '../ui/bits.jsx';
import Interior from '../interior/Interior.jsx';
import { VEHICLE_WORD, lineHex } from '../interior/vehicles.js';

const hash = (id, k) => { let h = (id * 2654435761 + k * 40503) >>> 0; h ^= h >>> 15; h = Math.imul(h, 2246822519) >>> 0; return (h % 10000) / 10000; };
const strId = s => [...String(s)].reduce((h, c) => (Math.imul(h, 31) + c.charCodeAt(0)) >>> 0, 7);
const ICON = { train: '🚆', hev: '🚈', metro: '🚇', tram: '🚋', bus: '🚌', ferry: '⛴' };
const MODE = { metro: 'takes the metro', tram: 'takes the tram', hev: 'takes the HÉV', bus: 'takes the bus', ferry: 'takes the Danube ferry' };
const CAP = { train: 110, hev: 80, metro: 100, tram: 55, bus: 45, ferry: 50 };
/** The vehicle kind a transit line runs. */
export const kindOfLine = l => (l.kind === 'suburban' || l.kind === 'hev' || l.kind === 'rail' ? 'hev' : l.kind);
const hex = n => '#' + n.toString(16).padStart(6, '0');

/** "Ride" buttons for a place that is a station, depot or pier: one per line that runs from it. */
export function BoardButtons({ role }) {
  const w = useWorld(), tr = w.transit || {};
  const open = (tr.lines || []).filter(l => l.stage === 'open');
  const b = [];
  if (role === 'metro') for (const l of open) b.push([kindOfLine(l), l.id, `${ICON[kindOfLine(l)]} ride the ${l.id}`, l]);
  if (role === 'railway') { if (tr.rail?.stage === 'open') b.push(['train', null, '🚆 board the train']); for (const l of open.filter(l => kindOfLine(l) === 'hev')) b.push(['hev', l.id, `🚈 ride the ${l.id} HÉV`, l]); }
  if (role === 'airport') for (const l of open.filter(l => (l.stations || []).includes('Eden Airport'))) b.push([kindOfLine(l), l.id, `${ICON[kindOfLine(l)]} ${l.id} into town`, l]);
  if (role === 'depot' && tr.bus?.buses) b.push(['bus', null, '🚌 ride a bus']);
  if (role === 'cruise') for (const l of open.filter(l => l.kind === 'ferry')) b.push(['ferry', l.id, `⛴ take the ${l.id} ferry`, l]);
  if (!b.length) return null;
  return (
    <div className="board-row">
      {b.map(([kind, line, text, l]) => <button key={kind + line} style={l ? { borderColor: hex(lineHex(l, 0x5a6a8a)) } : null} onClick={() => w.board(kind, line)}>{text}</button>)}
    </div>
  );
}

/** Ride a train, metro, tram, bus or ferry: its cars, its crew, and the residents who take it. */
export function Vehicle({ kind, line }) {
  const w = useWorld(), tr = w.transit || {};
  const lines = (tr.lines || []).filter(l => l.stage === 'open' && kindOfLine(l) === kind);
  const L = lines.find(l => l.id === line) || lines[0] || null;
  const hubRole = kind === 'train' || kind === 'hev' ? 'railway' : kind === 'bus' ? 'depot' : 'metro';
  const hub = (w.places || []).find(p => p.role === hubRole) || (w.places || []).find(p => p.role === 'metro');
  const hd = useApi(hub ? '/place/' + hub.id : null, 8000);
  const hour = hd?.hour ?? 12, year = w.status?.year ?? 0;
  const trip = Math.floor(year * 365 * 24);   // a new run every hour of Eden time
  const d = useMemo(() => {
    const byName = w.byName, byId = w.byId;
    // The crew: the town's own drivers and station staff.
    const names = kind === 'train' ? tr.rail?.staff || [] : kind === 'bus' ? tr.bus?.drivers || [] : (hd?.staff || []).map(s => s.name);
    const pool = names.map(n => byId.get(byName.get(n))).filter(Boolean);
    const lineKey = strId((L?.id || kind) + kind);
    const crew = [];
    if (pool.length) {
      const k = Math.floor(hash(lineKey, trip % 97) * pool.length);
      crew.push({ ...pool[k], crew: 'driver' });
      if (['train', 'hev', 'ferry'].includes(kind) && pool.length > 1) crew.push({ ...pool[(k + 1) % pool.length], crew: 'conductor' });
      if (kind === 'train' && pool.length > 2) crew.push({ ...pool[(k + 2) % pool.length], crew: 'steward' });
    }
    const crewIds = new Set(crew.map(c => c.id));
    // The riders: residents who commute this way (split between the lines of the same kind), a share of them aboard this run.
    const rush = (hour > 6.8 && hour < 9.5) || (hour > 16 && hour < 19), late = hour < 5 || hour > 23;
    const share = late ? 0.04 : rush ? 0.6 : 0.22;
    const nLines = Math.max(1, lines.length), mine = L ? lines.indexOf(L) : 0;
    const riders = (w.agents || []).filter(a => !crewIds.has(a.id) && a.status !== 'dead' && (a.age ?? 30) >= 6 && (
      kind === 'train' ? a.activity !== 'working' && hash(a.id, 501) < 0.05 : a.commute === MODE[kind] && Math.floor(hash(a.id, 77) * nLines) === mine))
      .filter(a => hash(a.id, trip) < share).slice(0, CAP[kind]);
    const where = L ? ` on the ${L.id}` : '';
    const here = [
      ...crew.map(a => ({ ...a, works_here: true, activity: 'working', busy: false, title: a.crew === 'driver' ? (kind === 'ferry' ? 'Skipper' : 'Driver') : a.crew === 'steward' ? 'Buffet steward' : 'Conductor', doing: a.crew === 'driver' ? `driving the ${VEHICLE_WORD[kind]}${where}` : `checking tickets${where}` })),
      ...riders.map(a => ({ ...a, works_here: false, activity: a.activity === 'working' ? 'riding' : a.activity, standing: hash(a.id, trip + 1) < (rush ? 0.35 : 0.08), doing: `riding the ${VEHICLE_WORD[kind]}${where}${a.activity === 'working' ? ' to work' : ''}` })),
    ];
    return { id: 900000 + (lineKey % 90000), hour, here, staff: crew.map(c => ({ id: c.id, name: c.name, rank: 0, here: true })), line: L };
  }, [w.agents, w.byName, w.byId, tr, hd, kind, L, lines.length, trip, hour]);
  const stops = L?.stations || (kind === 'train' ? ['Eden Keleti', 'Kőbánya', 'Vác', 'Szob', 'Esztergom'] : kind === 'bus' ? ['Founders\' Square', 'Margaret Bridge', 'Market Halls', 'Bus Depot', 'Chain Bridge'] : []);
  const col = L ? hex(lineHex(L, 0x5a6a8a)) : kind === 'bus' ? '#1e63b5' : '#2e7d52';
  const hh = Math.floor(hour), mm = Math.floor((hour % 1) * 60);
  return (
    <div className="board vehicle-page">
      <div className="place-head vp-head">
        <h1>{ICON[kind]} {L ? <span className="vp-badge" style={{ background: col }}>{L.id}</span> : null} {L ? L.name : kind === 'train' ? 'Mainline train from Eden Keleti' : 'City bus'} <small>{VEHICLE_WORD[kind]} · {String(hh).padStart(2, '0')}:{String(mm).padStart(2, '0')}</small></h1>
        <span className="dim">👻 you are aboard, unseen</span>
        {lines.length > 1 && <div className="seg small inline">{lines.map(l => <button key={l.id} className={l.id === L?.id ? 'on' : ''} onClick={() => w.board(kind, l.id)}>{l.id}</button>)}</div>}
        {hub && <button onClick={() => w.openPlace(hub.id)}>{kind === 'bus' ? 'the depot' : 'the station'} →</button>}
      </div>
      {stops.length > 0 && <div className="vp-stops">{stops.map((s, i) => <span key={s} style={{ borderLeft: `3px solid ${col}` }}>{i + 1}. {s}</span>)}</div>}
      <div className="dim" style={{ fontSize: 12, marginBottom: 6 }}>
        Crew are the town's real {kind === 'bus' ? 'bus drivers' : kind === 'train' ? 'railway staff' : 'station staff'}. Passengers are residents who {kind === 'train' ? 'are out and about today' : `commute this way (${MODE[kind]})`}; who is aboard is a sample that changes every hour, with more of them at rush hour.
      </div>
      <Interior d={d} role={kind === 'metro' ? 'subway' : kind} stops={stops} key={kind + (L?.id || '')} />
    </div>
  );
}
