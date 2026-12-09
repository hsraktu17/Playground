import { useMemo, useState } from 'react';
import { useApi } from '../api.js';
import { overviewPlan, ROLE_COL } from '../city/engine.js';
import { BANK, CIVIC, ECON, LOVE, POL, STOCK, VENTURE } from '../kinds.js';
import { eventKind } from './Discovery.jsx';
import { useWorld } from './bits.jsx';

const TOPICS = ['All topics', 'Relationships', 'Business', 'Civic life', 'Other'];
const relationshipKinds = new Set([...LOVE, 'birthday', 'affair_ended']);
const civicKinds = new Set([...POL, ...CIVIC.filter(kind => !ECON.includes(kind) && !STOCK.includes(kind))]);
const businessKinds = new Set([...ECON, ...BANK, ...STOCK, ...VENTURE]);
const topic = event => relationshipKinds.has(event.kind) ? 1 : civicKinds.has(event.kind) ? 3 : businessKinds.has(event.kind) ? 2 : 4;
const quarterName = name => name ? name.toLocaleLowerCase().replace(/(^|\s)\p{L}/gu, letter => letter.toLocaleUpperCase()) : '';
const color = place => '#' + (ROLE_COL[place.role] ?? 0x7a91a3).toString(16).padStart(6, '0');

function useDistrictPlan(places, names) {
  // Place polls refresh occupants frequently, so the map depends on the fields that determine geometry.
  const signature = JSON.stringify(places.map(({ id, name, kind, role, quarter, site_for, airport, site }) =>
    ({ id, name, kind, role, quarter, site_for, airport, site })));
  return useMemo(() => {
    const plan = overviewPlan(JSON.parse(signature));
    const districts = new Map(plan.districts.map(district => [district.d, district]));
    for (const lot of plan.lots) {
      const id = lot.p.quarter ?? lot.dist.d;
      if (districts.has(id)) continue;
      districts.set(id, { d: id, name: names[id] || lot.dist.name, x0: lot.x - lot.w / 2, x1: lot.x + lot.w / 2,
        z0: lot.z - lot.d / 2, z1: lot.z + lot.d / 2 });
    }
    return { ...plan, districts: [...districts.values()] };
  }, [signature, names]);
}

function EventList({ events, places, empty }) {
  const w = useWorld();
  return events.length ? <ol className="map-event-list">
    {events.map(event => <li key={event.id}>
      <button onClick={() => w.openStory(event)}>{event.text}
        <small>{[places.get(event.place)?.name, eventKind(event.kind), 'Year ' + event.world_year.toFixed(2)].filter(Boolean).join(' · ')}</small>
      </button>
    </li>)}
  </ol> : <p className="dim">{empty}</p>;
}

export function CityMap({ active }) {
  const w = useWorld();
  const [selectedTopic, setTopic] = useState(0);
  const [day, setDay] = useState(0);
  const [showEvents, setShowEvents] = useState(true);
  const [scale, setScale] = useState(1);
  const result = useApi(showEvents ? '/map/events?day=' + day : null, 8000, 0, active);
  const plan = useDistrictPlan(w.places, w.quarters);
  const places = useMemo(() => new Map(w.places.map(place => [place.id, place])), [w.places]);
  const events = (result?.events || []).filter(event => places.has(event.place) && (!selectedTopic || selectedTopic === topic(event)));
  const pins = new Map();
  for (const event of events) {
    const pin = pins.get(event.place);
    if (pin) pin.count += 1;
    else pins.set(event.place, { event, count: 1 });
  }

  const minX = Math.min(-100, ...plan.lots.map(lot => lot.x - lot.w / 2)) - 22;
  const maxX = Math.max(100, ...plan.lots.map(lot => lot.x + lot.w / 2)) + 22;
  const minZ = Math.min(0, ...plan.lots.map(lot => lot.z - lot.d / 2)) - 22;
  const maxZ = Math.max(100, ...plan.lots.map(lot => lot.z + lot.d / 2), plan.z1 ?? 0) + 22;
  const width = maxX - minX, height = maxZ - minZ;
  const pct = number => number * 100 + '%';
  const at = (x, z) => ({ left: pct((x - minX) / width), top: pct((z - minZ) / height) });
  const rect = (x, z, w, h) => ({ ...at(x, z), width: pct(w / width), height: pct(h / height) });

  return <section className="board atlas" aria-labelledby="atlas-title">
    <header className="atlas-header">
      <h1 id="atlas-title">City map</h1>
      <div className="discovery-actions">
        <button onClick={() => setScale(s => Math.max(1, s - 0.25))} disabled={scale === 1}>Zoom out</button>
        <button onClick={() => setScale(s => Math.min(2.5, s + 0.25))} disabled={scale === 2.5}>Zoom in</button>
        <button onClick={() => w.go('neighborhoods')}>Compare neighborhoods</button>
        <label><input type="checkbox" checked={showEvents} onChange={e => setShowEvents(e.target.checked)} /> Show events</label>
      </div>
    </header>
    {!w.places.length && <p role="status">Loading city map…</p>}
    <div className="atlas-body">
      <div className="atlas-scroll" tabIndex={0} aria-label="Scrollable map of Eden">
        <div className="atlas-land" style={{ width: pct(scale), minWidth: scale * 540, aspectRatio: width / height }}>
          <div className="atlas-river" style={rect(-plan.riverHalfWidth, minZ, plan.riverHalfWidth * 2, height)} title="Danube" />
          <span className="atlas-north" title="North">↑ N</span>
          {plan.avenues.map(avenue => <div className="atlas-bridge" key={avenue.name} title={avenue.name} style={rect(-plan.riverHalfWidth - 5, avenue.z - 3, (plan.riverHalfWidth + 5) * 2, 6)} />)}
          {plan.districts.map(district => <div key={district.d} className="atlas-quarter" style={rect(district.x0, district.z0, district.x1 - district.x0, district.z1 - district.z0)} />)}
          {plan.roads.map((road, index) => {
            if (road.kind !== 'avenue' && road.kind !== 'main') return null;
            const dx = road.bx - road.ax, dz = road.bz - road.az;
            return <div className="atlas-road" key={index} style={{
              ...rect(road.ax, road.az, Math.hypot(dx, dz), road.w * 0.46),
              transform: 'translateY(-50%) rotate(' + Math.atan2(dz, dx) + 'rad)',
            }} />;
          })}
          {plan.lots.map(lot => <button className="atlas-lot" key={lot.p.id} aria-label={lot.p.name}
            title={lot.p.name} style={{ ...rect(lot.x - lot.w * 0.37, lot.z - lot.d * 0.37, lot.w * 0.74, lot.d * 0.74), '--lot': color(lot.p) }}
            onClick={() => w.openPlace(lot.p.id)} />)}
          {plan.districts.map(district => <button className="atlas-district" key={district.d}
            style={at((district.x0 + district.x1) / 2, district.z0)}
            onClick={() => w.openDistrict(district.d)}>{quarterName(district.name)}</button>)}
          {showEvents && plan.lots.map(lot => {
            const pin = pins.get(lot.p.id);
            if (!pin) return null;
            return <button className="atlas-pin" data-topic={topic(pin.event)} key={lot.p.id}
              style={at(lot.x, lot.z)} title={pin.event.text}
              aria-label={pin.event.text + (pin.count > 1 ? ` (${pin.count} events here)` : '')}
              onClick={() => w.openStory(pin.event)}>{pin.count}</button>;
          })}
        </div>
      </div>
      {showEvents && <aside className="atlas-events" aria-label="Events on the map">
        <h2>Events on the map</h2>
        <label>Topic <select value={selectedTopic} onChange={e => setTopic(Number(e.target.value))}>
          {TOPICS.map((name, i) => <option key={name} value={i}>{name}</option>)}
        </select></label>
        <label className="atlas-date">Time window
          <input type="range" min="0" max="30" value={day} onChange={e => setDay(Number(e.target.value))} />
          <span>{day ? `Three-day window ending ${day} days ago` : 'Last three simulation days'}</span>
        </label>
        {day !== 0 && <button onClick={() => setDay(0)}>Back to today</button>}
        <EventList events={events} places={places} empty={result?.ok === false ? 'Map events are unavailable.' : result ? 'No matching events in this window.' : 'Loading map events…'} />
      </aside>}
    </div>
  </section>;
}

export function Neighborhoods({ selected }) {
  const w = useWorld();
  const plan = useDistrictPlan(w.places, w.quarters);
  const traffic = useApi('/map/traffic', 10000);
  const counts = useMemo(() => new Map(traffic?.arrivals || []), [traffic]);
  const quarters = useMemo(() => {
    const byId = new Map(w.places.map(place => [place.id, place]));
    const rows = new Map();
    for (const place of w.places) {
      if (place.quarter == null) continue;
      if (!rows.has(place.quarter)) rows.set(place.quarter, { id: place.quarter, places: [], residents: [], workers: [], arrivals: 0 });
      const row = rows.get(place.quarter);
      row.places.push(place);
      row.arrivals += counts.get(place.id) || 0;
    }
    for (const person of w.agents) {
      if (person.status === 'dead') continue;
      rows.get(byId.get(person.home)?.quarter)?.residents.push(person);
      rows.get(byId.get(person.workplace)?.quarter)?.workers.push(person);
    }
    return [...rows.values()].sort((a, b) => a.id - b.id);
  }, [w.agents, w.places, counts]);
  const current = quarters.find(row => row.id === selected) || quarters[0];
  const events = useApi(current ? '/map/events?quarter=' + current.id : null, 10000);
  const places = new Map(w.places.map(place => [place.id, place]));
  const districtById = new Map(plan.districts.map(d => [d.d, d]));
  const name = id => quarterName(w.quarters[id] || districtById.get(id)?.name) || 'Neighborhood ' + id;
  const center = districtById.get(current?.id);
  const distance = row => {
    const d = districtById.get(row.id);
    return d && center ? Math.hypot(d.x0 + d.x1 - center.x0 - center.x1, d.z0 + d.z1 - center.z0 - center.z1) : Infinity;
  };
  const neighbors = quarters.filter(row => row.id !== current?.id && Number.isFinite(distance(row))).sort((a, b) => distance(a) - distance(b)).slice(0, 3);
  const peopleList = people => people.length ? <ul className="district-people">{people.map(person =>
    <li key={person.id}><button onClick={() => w.openPerson(person.id)}>{person.name}</button></li>
  )}</ul> : <p className="dim">None recorded</p>;

  return <section className="board district-page" aria-labelledby="district-title">
    <div className="atlas-header">
      <h1 id="district-title">Neighborhoods</h1>
      <button onClick={() => w.go('map')}>City map</button>
    </div>
    {current ? <div className="district-content">
      <label>Neighborhood <select value={current.id} onChange={e => w.openDistrict(Number(e.target.value))}>
        {quarters.map(row => <option key={row.id} value={row.id}>{name(row.id)}</option>)}
      </select></label>
      <h2>{name(current.id)}</h2>
      <section className="district-comparison">
        <h3>Nearby neighborhoods</h3>
        <table><thead><tr><th scope="col">Neighborhood</th><th scope="col">Residents</th><th scope="col">Workers</th><th scope="col">Arrivals · last day</th></tr></thead>
          <tbody>{[current, ...neighbors].map(row => <tr key={row.id}>
            <th scope="row">{row.id === current.id ? name(row.id) : <button onClick={() => w.openDistrict(row.id)}>{name(row.id)}</button>}</th>
            <td>{row.residents.length}</td><td>{row.workers.length}</td><td>{traffic?.ok ? row.arrivals : '—'}</td>
          </tr>)}</tbody></table>
      </section>
      <div className="district-groups">
        <section><h3>Lives here</h3>{peopleList(current.residents)}</section>
        <section><h3>Works here</h3>{peopleList(current.workers)}</section>
        <section><h3>Places</h3><ul className="district-people">{current.places.map(place =>
          <li key={place.id}><button onClick={() => w.openPlace(place.id)}>{place.name}</button></li>)}</ul></section>
      </div>
      <section><h3>Events in the last seven simulation days</h3>
        <EventList events={events?.events || []} places={places} empty={events?.ok === false ? 'Neighborhood events are unavailable.' : events ? 'No events recorded in this period.' : 'Loading neighborhood events…'} />
      </section>
    </div> : <p role="status">Loading neighborhoods…</p>}
  </section>;
}
