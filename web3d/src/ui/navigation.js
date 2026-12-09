import { useCallback, useEffect, useRef, useState } from 'react';
import { edenLink, parseEdenLink } from './ReturnVisit.jsx';

const routeHash = route => {
  if (route.view === 'map') return '#/map';
  if (route.view === 'person' || route.view === 'place') return edenLink(route.view, route.id);
  const id = route.event?.id ?? route.eventId;
  return id != null ? edenLink('event', id) : '';
};

function readEntry() {
  const saved = history.state?.eden;
  if (saved?.hash === location.hash && saved.routes?.length) return saved;
  return { hash: location.hash, routes: [parseEdenLink(location.hash)], index: 0 };
}

export function useEdenNavigation() {
  const [entry, setEntry] = useState(readEntry);
  const current = useRef(entry);

  useEffect(() => {
    const restore = () => {
      current.current = readEntry();
      setEntry(current.current);
    };
    if (!history.state?.eden) history.replaceState({ ...history.state, eden: current.current }, '');
    window.addEventListener('popstate', restore);
    window.addEventListener('hashchange', restore);
    return () => {
      window.removeEventListener('popstate', restore);
      window.removeEventListener('hashchange', restore);
    };
  }, []);

  const commit = useCallback((routes, replace = false) => {
    const hash = routeHash(routes.at(-1));
    const next = { routes, hash, index: current.current.index + (replace ? 0 : 1) };
    const url = location.pathname + location.search + hash;
    history[replace ? 'replaceState' : 'pushState']({ ...history.state, eden: next }, '', url);
    current.current = next;
    setEntry(next);
  }, []);

  const go = useCallback(view => {
    const route = current.current.routes.at(-1);
    if (route.view !== view || route.event || route.eventId != null) commit([{ view }]);
  }, [commit]);
  const push = useCallback(route => commit([...current.current.routes, route]), [commit]);
  const setEventStory = useCallback(event => {
    commit([...current.current.routes.slice(0, -1), { view: 'events', event }], true);
  }, [commit]);
  const updatePlaceView = useCallback(patch => {
    const routes = current.current.routes;
    const route = routes.at(-1);
    if (route.view === 'place') commit([...routes.slice(0, -1), { ...route, ...patch }], true);
  }, [commit]);
  const back = useCallback(() => {
    if (current.current.index > 0) history.back();
    else if (current.current.routes.at(-1).view !== 'city') commit([{ view: 'city' }], true);
  }, [commit]);

  return { stack: entry.routes, go, push, back, setEventStory, updatePlaceView, canGoBack: entry.index > 0 };
}
