import { useEffect, useMemo, useState } from 'react';
import { useApi } from '../api.js';
import { Meter, useWorld } from './bits.jsx';
import { eventKind, eventParticipants } from './Discovery.jsx';
import { HIGHLIGHTS } from './eventKinds.js';

const LAST_VISIT = 'eden.last-visit.v1';

export function useLastVisit() {
  const [openedAt] = useState(Date.now);
  const [lastVisit, setLastVisit] = useState(() => {
    try { return Number(localStorage.getItem(LAST_VISIT)) || 0; }
    catch { return 0; }
  });

  useEffect(() => {
    try { localStorage.setItem(LAST_VISIT, String(openedAt)); } catch {}
  }, [openedAt]);

  const caughtUp = () => {
    const now = Date.now();
    setLastVisit(now);
    try { localStorage.setItem(LAST_VISIT, String(now)); } catch {}
  };
  return [lastVisit, caughtUp];
}

export function CatchUp({ lastVisit, onCaughtUp, down }) {
  const w = useWorld();
  const data = useApi('/events?limit=1000&kinds=' + HIGHLIGHTS.join(','), 10000);
  const watched = new Set(w.watchlist.map(entry => entry.id));
  const hits = (data?.events || []).filter(event => !lastVisit || Date.parse(event.real_ts) > lastVisit).sort((a, b) => b.id - a.id);
  const watchedEvents = hits.filter(event => eventParticipants(event).some(id => watched.has(id)));
  const cityEvents = hits.filter(event => !eventParticipants(event).some(id => watched.has(id)));

  const jump = event => {
    const person = eventParticipants(event).find(id => w.places.some(place => place.here?.some(agent => agent.id === id)));
    const place = w.places.find(item => item.id === event.place);
    return person != null || place ? { person, place: place?.id } : null;
  };
  const renderEvents = (label, events) => (
    <section className="watch-entry" aria-label={label}>
      <h2>{label}</h2>
      {events.slice(0, 6).map(event => {
        const map = jump(event);
        return <div className="catch-event" key={event.id}>
          <button className="catch-story" onClick={() => w.openStory(event)}>{event.text}<small>{eventKind(event.kind)} · Year {event.world_year.toFixed(2)}</small></button>
          {map && <button onClick={() => w.openEventOnMap(map)}>Show on map</button>}
        </div>;
      })}
    </section>
  );

  return (
    <section className="board catch-page" aria-labelledby="catch-title">
      <header className="discovery-actions">
        <h1 id="catch-title">Catch up</h1>
        <button disabled={!hits.length} onClick={onCaughtUp}>Mark caught up</button>
      </header>
      <p className="dim">{lastVisit ? 'Major events since ' + new Date(lastVisit).toLocaleString() : 'Recent highlights for your first visit'}</p>
      <div className="catch-list">
        {watchedEvents.length > 0 && renderEvents('From your Watchlist', watchedEvents)}
        {cityEvents.length > 0 && renderEvents('Around Eden', cityEvents)}
        {!hits.length && <p role="status">{down ? 'Eden is disconnected.' : data ? 'You’re caught up.' : 'Loading recent events…'}</p>}
      </div>
    </section>
  );
}

export function parseEdenLink(hash) {
  if (hash === '#/map') return { view: 'map' };
  const match = /^#\/(person|place|event)\/(\d+)$/.exec(hash);
  if (!match) return { view: 'city' };
  const id = Number(match[2]);
  if (!Number.isSafeInteger(id)) return { view: 'city' };
  return match[1] === 'event' ? { view: 'events', eventId: id } : { view: match[1], id };
}

export function edenLink(view, id) {
  return '#/' + view + '/' + id;
}

export function ShareLink({ view, id }) {
  const [feedback, setFeedback] = useState('');
  const url = new URL(edenLink(view, id), window.location.href).href;
  const copy = async () => {
    try {
      await navigator.clipboard.writeText(url);
      setFeedback('Link copied');
    } catch {
      setFeedback('Copy this link');
    }
  };
  return (
    <span className="share-link">
      <button onClick={copy}>Copy link</button>
      {feedback && <span role="status">{feedback}</span>}
      {feedback === 'Copy this link' && <input aria-label="Share link" readOnly value={url} onFocus={e => e.currentTarget.select()} />}
    </span>
  );
}

const FILTERS = ['All', 'Family', 'Friends', 'Coworkers', 'Rivals'];
const familyBonds = new Set(['family', 'married', 'engaged']);
const friendBonds = new Set(['friend', 'bestfriend', 'dating']);

export function Relationships({ person, records, events }) {
  const w = useWorld();
  const [filter, setFilter] = useState('All');
  const [selected, setSelected] = useState(null);
  const people = useApi('/agents?all=true', 20000);
  const counterpart = useApi(selected != null ? '/agents/' + selected : null, 10000);
  const links = useMemo(() => {
    const result = new Map();
    const add = (id, category, name) => {
      if (id == null || id === person.id) return;
      const row = result.get(id) || { id, name, categories: new Set() };
      row.name ||= name;
      if (category) row.categories.add(category);
      result.set(id, row);
    };
    for (const row of records || []) {
      const bond = String(row.bond).toLowerCase().replaceAll('_', '');
      const category = familyBonds.has(bond) ? 'Family' : friendBonds.has(bond) ? 'Friends' : bond === 'rival' ? 'Rivals' : null;
      add(row.with, category, row.name);
      if (result.has(row.with)) result.get(row.with).relationship = row;
    }
    for (const id of [...(person.parents || []), ...(person.children || []), person.spouse]) add(id, 'Family');
    for (const agent of people?.agents || []) {
      if (person.workplace != null && agent.workplace === person.workplace && agent.status !== 'dead') add(agent.id, 'Coworkers', agent.name);
      if (result.has(agent.id)) result.get(agent.id).name ||= agent.name;
    }
    return [...result.values()].sort((a, b) => (a.name || '').localeCompare(b.name || ''));
  }, [person, records, people]);
  const current = links.find(link => link.id === selected);
  const relationship = current?.relationship;
  const shared = [...new Map([...(events || []), ...(counterpart?.events || [])].map(event => [event.id, event])).values()]
    .filter(event => {
      const ids = eventParticipants(event);
      return ids.includes(person.id) && ids.includes(selected);
    }).sort((a, b) => b.id - a.id).slice(0, 10);
  const shown = filter === 'All' ? links : links.filter(link => link.categories.has(filter));

  return (
    <section className="relationships" aria-label="Relationship browser">
      <div className="discovery-actions">
        {FILTERS.map(label => <button key={label} aria-pressed={filter === label} onClick={() => { setFilter(label); setSelected(null); }}>{label}</button>)}
      </div>
      <div className="relationship-list">
        {shown.length ? shown.map(link => (
          <button key={link.id} aria-pressed={selected === link.id} onClick={() => setSelected(link.id)}>
            {link.name || 'Person ' + link.id}
            {link.categories.size > 0 && <small>{[...link.categories].join(' · ')}</small>}
          </button>
        )) : <p className="dim">No people in this group yet.</p>}
      </div>
      {current && <div className="relationship-detail">
        <h3>{current.name || counterpart?.agent?.name || 'Person ' + current.id}</h3>
        {relationship && <>
          <p className="dim">{eventKind(relationship.bond)} · {relationship.interactions} conversations</p>
          <div className="p-bars"><span>Affinity</span><Meter v={(relationship.affinity + 1) / 2} w={50} />
            <span>Romance</span><Meter v={relationship.romance} w={50} color="#f09ad8" />
            <span>Trust</span><Meter v={relationship.trust} w={50} color="#8ab4ff" /></div>
        </>}
        <button onClick={() => w.openPerson(current.id)}>Open profile</button>
        <h4>Shared events</h4>
        {shared.length ? shared.map(event => <div key={event.id}><button onClick={() => w.openStory(event)}>{event.text}</button></div>)
          : <p className="dim">{counterpart ? 'No shared events in their recent histories.' : 'Loading shared events…'}</p>}
      </div>}
    </section>
  );
}
