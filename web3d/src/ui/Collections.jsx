import { createContext, useContext, useEffect, useState } from 'react';
import { get } from '../api.js';
import { useWorld } from './bits.jsx';

const KEY = 'eden.collections.v1';
const CollectionsContext = createContext(null);
const kinds = { event: 'Events', person: 'People', place: 'Places' };

function loadCollections() {
  try {
    const saved = JSON.parse(localStorage.getItem(KEY));
    return Array.isArray(saved) ? saved.filter(item => typeof item?.id === 'string' && typeof item.title === 'string' && Array.isArray(item.items)) : [];
  } catch { return []; }
}

const sameItem = (a, b) => a.kind === b.kind && a.id === b.id;

export function CollectionProvider({ children }) {
  const [collections, setCollections] = useState(loadCollections);
  useEffect(() => {
    try { localStorage.setItem(KEY, JSON.stringify(collections)); } catch {}
  }, [collections]);
  const create = (title, item) => {
    const id = globalThis.crypto.randomUUID?.() ?? Array.from(globalThis.crypto.getRandomValues(new Uint32Array(4))).join('-');
    const collection = { id, title: title.trim(), items: item ? [item] : [] };
    setCollections(entries => [...entries, collection]);
    return collection.id;
  };
  const add = (id, item) => setCollections(entries => entries.map(entry =>
    entry.id === id && !entry.items.some(saved => sameItem(saved, item)) ? { ...entry, items: [...entry.items, item] } : entry));
  const remove = (id, item) => setCollections(entries => entries.map(entry =>
    entry.id === id ? { ...entry, items: entry.items.filter(saved => !sameItem(saved, item)) } : entry));
  const rename = (id, title) => setCollections(entries => entries.map(entry =>
    entry.id === id ? { ...entry, title: title.trim() } : entry));
  const removeCollection = id => setCollections(entries => entries.filter(entry => entry.id !== id));
  return <CollectionsContext.Provider value={{ collections, create, add, remove, rename, removeCollection }}>{children}</CollectionsContext.Provider>;
}

export function SaveToCollection({ kind, id, title }) {
  const { collections, create, add } = useContext(CollectionsContext);
  const [open, setOpen] = useState(false);
  const [target, setTarget] = useState('');
  const [newTitle, setNewTitle] = useState('');
  const [feedback, setFeedback] = useState('');
  const selection = collections.find(entry => entry.id === target);
  const item = { kind, id, title };
  const exists = selection?.items.some(saved => sameItem(saved, item));
  const submit = e => {
    e.preventDefault();
    if (selection) {
      add(selection.id, item);
      setFeedback('Saved to ' + selection.title);
    } else if (newTitle.trim()) {
      setTarget(create(newTitle, item));
      setFeedback('Saved to ' + newTitle.trim());
      setNewTitle('');
    } else return;
    setOpen(false);
  };
  return <div className="save-collection">
    <button aria-expanded={open} onClick={() => { setOpen(v => !v); setFeedback(''); }}>Save to collection</button>
    {feedback && <span role="status">{feedback}</span>}
    {open && <form className="collection-picker" onSubmit={submit}>
      {!!collections.length && <label>Collection <select value={selection?.id || ''} onChange={e => setTarget(e.target.value)}>
        <option value="">New collection</option>
        {collections.map(entry => <option key={entry.id} value={entry.id}>{entry.title}</option>)}
      </select></label>}
      {!selection && <label>Collection title <input className="field" value={newTitle} onChange={e => setNewTitle(e.target.value)} maxLength={80} required /></label>}
      <button disabled={exists || (!selection && !newTitle.trim())}>{exists ? 'Already saved' : 'Save'}</button>
    </form>}
  </div>;
}

function CollectionDetail({ entry, onRemoved }) {
  const w = useWorld();
  const { rename, remove, removeCollection } = useContext(CollectionsContext);
  const [title, setTitle] = useState(entry.title);
  const [confirm, setConfirm] = useState(false);
  const [error, setError] = useState('');
  const [pending, setPending] = useState(null);
  const open = item => {
    if (item.kind === 'person') return w.openPerson(item.id);
    if (item.kind === 'place') return w.openPlace(item.id);
    setPending(item.id);
    setError('');
    get('/events/' + item.id).then(data => {
      if (!data.event) throw new Error('Unavailable event');
      w.openStory(data.event);
    }).catch(() => setError('That event is unavailable.')).finally(() => setPending(null));
  };

  return <section className="collection-detail" aria-label={entry.title}>
    <h2>{entry.title}</h2>
    <form className="discovery-actions" onSubmit={e => { e.preventDefault(); if (title.trim()) rename(entry.id, title); }}>
      <label>Collection title <input className="field" value={title} onChange={e => setTitle(e.target.value)} maxLength={80} required /></label>
      <button disabled={!title.trim() || title.trim() === entry.title}>Rename</button>
    </form>
    {!entry.items.length && <p className="dim">Save an event, person, or place to add it to this collection.</p>}
    {error && <p role="status">{error}</p>}
    {Object.entries(kinds).map(([kind, label]) => {
      const items = entry.items.filter(item => item.kind === kind);
      return items.length > 0 && <section key={kind} className="collection-items">
        <h3>{label}</h3>
        <ul>{items.map(item => <li key={item.id}>
          <button disabled={item.kind === 'event' && pending != null} onClick={() => open(item)}>{item.title}</button>
          <button aria-label={'Remove ' + item.title} onClick={() => remove(entry.id, item)}>Remove</button>
        </li>)}</ul>
      </section>;
    })}
    <div className="discovery-actions">
      {confirm ? <>
        <button className="danger" onClick={() => { removeCollection(entry.id); onRemoved(); }}>Confirm delete collection</button>
        <button onClick={() => setConfirm(false)}>Cancel</button>
      </> : <button className="danger" onClick={() => setConfirm(true)}>Delete collection</button>}
    </div>
  </section>;
}

export function Collections() {
  const { collections, create } = useContext(CollectionsContext);
  const [selected, setSelected] = useState('');
  const [title, setTitle] = useState('');
  const entry = collections.find(item => item.id === selected) || collections[0];
  return <section className="board collections-page" aria-labelledby="collections-title">
    <h1 id="collections-title">Story collections</h1>
    <form className="discovery-actions" onSubmit={e => { e.preventDefault(); if (title.trim()) { setSelected(create(title)); setTitle(''); } }}>
      <label>New collection title <input className="field" value={title} onChange={e => setTitle(e.target.value)} maxLength={80} required /></label>
      <button disabled={!title.trim()}>Create collection</button>
    </form>
    <div className="collections-content">
      {collections.length ? <>
        <div className="collections-index" aria-label="Saved collections">
          {collections.map(item => <button key={item.id} aria-pressed={entry?.id === item.id} onClick={() => setSelected(item.id)}>
            {item.title}<small>{item.items.length} {item.items.length === 1 ? 'item' : 'items'}</small>
          </button>)}
        </div>
        {entry && <CollectionDetail key={entry.id} entry={entry} onRemoved={() => setSelected('')} />}
      </> : <p className="dim">Create a collection here or save something from an event, profile, or place.</p>}
    </div>
  </section>;
}
