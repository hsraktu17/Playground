import { useEffect, useState } from 'react';

// The dev server forwards /api/* to the running Eden world.
export const get = path => fetch('/api' + path).then(r => { if (!r.ok) throw new Error(r.status); return r.json(); });

export const post = (path, body = {}) =>
  fetch('/api' + path, { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(body) }).then(r => r.json());

/** Ask the world for `path` now and again every `ms`. Returns null until the first answer. */
export function useApi(path, ms = 6000, tick = 0, enabled = true) {
  const [state, setState] = useState({ path: null, data: null });
  useEffect(() => {
    if (!path || !enabled) return;
    let gone = false;
    const load = () => get(path).then(data => { if (!gone) setState({ path, data }); }).catch(() => {});
    load();
    const t = setInterval(load, ms);
    return () => { gone = true; clearInterval(t); };
  }, [path, ms, tick, enabled]);
  return state.path === path ? state.data : null;
}
