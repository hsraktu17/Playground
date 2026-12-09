import { useEffect, useRef, useState } from 'react';
import { get } from '../api.js';
import { useWorld } from './bits.jsx';
import { eventKind } from './Discovery.jsx';

function SearchGroup({ title, rows, render }) {
  return <section className="search-group" aria-label={title}>
    <h2>{title}</h2>
    {rows.length ? <ul>{rows.map(row => <li key={row.id}>{render(row)}</li>)}</ul> : <p className="dim">No matches</p>}
  </section>;
}

export function CitySearch({ active }) {
  const w = useWorld();
  const [query, setQuery] = useState('');
  const [response, setResponse] = useState(null);
  const input = useRef(null);
  const needle = query.trim();
  const valid = Array.from(needle).length >= 2;
  const data = response?.query === needle ? response.data : null;

  useEffect(() => {
    if (active && !input.current.value) input.current.focus();
  }, [active]);

  useEffect(() => {
    if (!valid) return;
    let cancelled = false;
    const timer = setTimeout(() => {
      const finish = data => { if (!cancelled) setResponse({ query: needle, data }); };
      get('/search?q=' + encodeURIComponent(needle)).then(finish).catch(() => finish({ ok: false }));
    }, 250);
    return () => { cancelled = true; clearTimeout(timer); };
  }, [needle, valid]);

  return <section className="board city-search" aria-labelledby="city-search-title">
    <h1 id="city-search-title">Search Eden</h1>
    <input ref={input} className="field" type="search" aria-label="Search Eden" placeholder="People, places, or events"
      maxLength={120} value={query} onChange={e => setQuery(e.target.value)} />
    {!valid ? <p className="dim">Enter at least two characters.</p>
      : !data ? <p role="status">Searching Eden…</p>
      : data.ok === false ? <p role="status">Search is unavailable. Edit your query to try again.</p>
      : <div className="city-search-results">
        <SearchGroup title="People" rows={data.people} render={person => (
          <button onClick={() => w.openPerson(person.id)}>{person.name}
            <small>{[person.title, person.workplace, person.status === 'dead' ? 'Deceased' : ''].filter(Boolean).join(' · ')}</small>
          </button>
        )} />
        <SearchGroup title="Places" rows={data.places} render={place => (
          <button onClick={() => w.openPlace(place.id)}>{place.name}<small>{eventKind(place.role)}</small></button>
        )} />
        <SearchGroup title="Events" rows={data.events} render={event => (
          <button onClick={() => w.openStory(event)}>{event.text}<small>{eventKind(event.kind)} · Year {event.world_year.toFixed(2)}</small></button>
        )} />
      </div>}
  </section>;
}
