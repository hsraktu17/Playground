import { useApi } from '../api.js';
import { useWorld } from './bits.jsx';

const STORAGE_KEY = 'eden.watchlist.v1';

export function loadWatchlist() {
  try {
    const saved = JSON.parse(localStorage.getItem(STORAGE_KEY));
    return Array.isArray(saved) ? saved.filter(entry => Number.isSafeInteger(entry?.id) && typeof entry.name === 'string' && Number.isSafeInteger(entry.seen)) : [];
  } catch {
    return [];
  }
}

export function saveWatchlist(entries) {
  try { localStorage.setItem(STORAGE_KEY, JSON.stringify(entries)); } catch { /* Storage can be disabled. */ }
}

const routine = new Set(['activity', 'small_talk', 'purchase', 'speech']);
export const significantEvents = (events = []) => events.filter(event => !routine.has(event.kind)).sort((a, b) => b.id - a.id);
export const eventParticipants = event => [...new Set([event.actor, event.target].filter(id => id > 0))];
export const eventKind = kind => kind.replaceAll('_', ' ').replace(/^./, letter => letter.toUpperCase());

export function WatchButton({ id, name, events, className }) {
  const w = useWorld();
  const pinned = w.watchlist.some(entry => entry.id === id);
  return (
    <button className={className} aria-pressed={pinned} onClick={() => w.toggleWatch(id, name, significantEvents(events)[0]?.id ?? 0)}>
      {pinned ? 'Remove from Watchlist' : 'Add to Watchlist'}
    </button>
  );
}

function WatchEntry({ entry }) {
  const w = useWorld();
  const profile = useApi('/agents/' + entry.id, 12000);
  const agent = w.byId.get(entry.id) || profile?.agent;
  const events = significantEvents(profile?.events);
  const latest = events[0];
  const unread = events.filter(event => event.id > entry.seen);
  const onMap = w.places.some(place => place.here?.some(person => person.id === entry.id));
  const activity = agent?.status === 'dead' ? 'Deceased' : [
    agent?.status === 'asleep' ? 'Asleep' : agent?.activity,
    agent?.place || profile?.place,
  ].filter(Boolean).join(' at ');
  return (
    <article className="watch-entry">
      <header>
        <h2>{agent?.name || entry.name}</h2>
        {unread.length > 0 && <span className="unread">{unread.length} new</span>}
      </header>
      <p>{activity || (profile ? 'Current activity unavailable.' : 'Loading activity…')}</p>
      <h3>Latest significant event</h3>
      <p>{latest?.text || (profile ? 'No significant events recorded yet.' : 'Loading events…')}</p>
      <div className="discovery-actions">
        <button disabled={!onMap} onClick={() => w.openEventOnMap({ person: entry.id })}>Show on map</button>
        <button onClick={() => w.openPerson(entry.id)}>View life history</button>
        {latest && <button onClick={() => w.openStory(latest)}>Open event story</button>}
        {unread.length > 0 && <button onClick={() => w.markWatched(entry.id, latest.id)}>Mark as read</button>}
        <WatchButton id={entry.id} name={entry.name} />
      </div>
      {unread.length > 1 && <details>
        <summary>New events</summary>
        <ul>{unread.map(event => <li key={event.id}><button onClick={() => w.openStory(event)}>{event.text}</button></li>)}</ul>
      </details>}
    </article>
  );
}

export function Watchlist() {
  const w = useWorld();
  return (
    <section className="board watch-page" aria-labelledby="watch-title">
      <h1 id="watch-title">Watchlist</h1>
      {w.watchlist.length ? (
        <div className="watch-grid">{w.watchlist.map(entry => <WatchEntry key={entry.id} entry={entry} />)}</div>
      ) : (
        <div><p className="dim">Save people from the map or their life history to keep up with them here.</p>
          <button onClick={() => w.go('people')}>Browse people</button></div>
      )}
    </section>
  );
}

export function EventStory({ active, event, people, place, events, mapTarget, onOpen, onClose, share }) {
  const w = useWorld();
  const ids = eventParticipants(event);
  const first = useApi(ids[0] ? '/agents/' + ids[0] : null, 12000, 0, active);
  const second = useApi(ids[1] ? '/agents/' + ids[1] : null, 12000, 0, active);
  const samePlace = place ? events?.filter(item => item.place === place.id) || [] : [];
  const entries = [...samePlace, ...(first?.events || []), ...(second?.events || [])];
  const related = [...new Map(entries.map(item => [item.id, item])).values()]
    .filter(item => item.id !== event.id);
  const byRelevance = (a, b) => {
    const shared = item => ids.filter(id => eventParticipants(item).includes(id)).length;
    return shared(b) - shared(a) || Math.abs(a.id - event.id) - Math.abs(b.id - event.id);
  };
  const nearby = significantEvents(related).sort(byRelevance);
  const before = nearby.filter(item => item.id < event.id).slice(0, 3);
  const after = nearby.filter(item => item.id > event.id).slice(0, 3);
  const loaded = (!ids[0] || first) && (!ids[1] || second);
  return (
    <aside className="event-story" aria-label="Event story">
      <header><h2>Event story</h2><button onClick={onClose}>Close story</button></header>
      <p className="dim">{eventKind(event.kind)} · Year {event.world_year.toFixed(2)}</p>
      <p>{event.text}</p>
      {share}
      {ids.length > 0 && <>
        <h3>People involved</h3>
        <div className="discovery-actions">{ids.map((id, i) => (
          <button key={id} onClick={() => w.openPerson(id)}>{people.get(id)?.name || [first, second][i]?.agent?.name || 'Person ' + id}</button>
        ))}</div>
      </>}
      {place && <p>Place · {place.name}</p>}
      {mapTarget && <button onClick={() => w.openEventOnMap(mapTarget)}>Show on map</button>}
      <h3>Related events</h3>
      {!loaded && <p className="dim">Loading related events…</p>}
      {loaded && !before.length && !after.length && <p className="dim">No related events found.</p>}
      {[['Before', before], ['After', after]].filter(([, items]) => items.length).map(([label, items]) => (
        <div key={label}>
          <h4>{label}</h4>
          <ul>{items.map(item => <li key={item.id}><button onClick={() => onOpen(item)}>{item.text}</button></li>)}</ul>
        </div>
      ))}
    </aside>
  );
}
