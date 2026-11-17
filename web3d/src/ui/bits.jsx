import { createContext, useContext, useMemo } from 'react';
import { useApi } from '../api.js';

// ───────────────────────── words and numbers
export const n = v => (typeof v === 'number' && isFinite(v) ? v : 0);
export const money = v => {
  v = n(v);
  const a = Math.abs(v), s = v < 0 ? '−' : '';
  return s + '$' + (a >= 1e9 ? (a / 1e9).toFixed(2) + 'B' : a >= 1e6 ? (a / 1e6).toFixed(1) + 'M' : a >= 1e4 ? (a / 1e3).toFixed(0) + 'k' : a >= 1e3 ? (a / 1e3).toFixed(1) + 'k' : a.toFixed(0));
};
export const usd = v => (n(v) < 0 ? '−' : '') + '$' + Math.abs(n(v)).toLocaleString('en-US', { maximumFractionDigits: 0 });
export const pct = (v, d = 0) => (n(v) * 100).toFixed(d) + '%';
export const signedPct = v => (v == null ? '—' : (v >= 0 ? '+' : '') + (v * 100).toFixed(1) + '%');
export const yr = v => 'y' + n(v).toFixed(2);
export const first = name => String(name || '').split(' ')[0];
export const hash = (a, b = 0) => { let x = Math.imul(a ^ 0x9e3779b9, 0x85ebca6b) ^ Math.imul(b + 0x7f4a7c15, 0xc2b2ae35); x ^= x >>> 15; x = Math.imul(x, 0x2c1b3c6d); x ^= x >>> 12; return (x >>> 0) / 4294967296; };

export const ACCENTS = ['#f2a7c3', '#8fd3a8', '#8ab4ff', '#ffd27a', '#c9a3ff', '#ff9f6b'];
export const TIER = { fable: '#ffd75a', opus: '#c9a3ff', sonnet: '#8ab4ff', haiku: '#8fd3a8' };

const EV = [
  ['#f09ad8', 'kiss first_night baby_plans pregnancy cared_for craving love wedding engagement birth gift playful case_filed verdict settled lawyer_hired judge_appointed court_opened released'],
  ['#ffd778', 'election_called candidate campaign election_result recall mayor_gone campaign_donation campaign_ad bought_mayor'],
  ['#78dcc8', 'for_sale acquisition business_for_sale business_sold lease_signed lease_renewed hired restaurant_opened advert job_offer job_change'],
  ['#e67878', 'job_rejected miscarriage diagnosis revenge'],
  ['#96d2ff', 'match day_out talent_show gig taught dined'],
  ['#8cdc8c', 'helped comfort sympathy let_go good_deed donation business_founded discovery progress'],
  ['#c8aae6', 'midlife_start midlife midlife_over mood_swing period period_late negative_test morning_sickness maternity_leave drunk drunk_flirt illness'],
  ['#ffffff', 'speech'],
  ['#ff7b7b', 'death accident heartbreak grief divorce breakup rejection alimony_missed evicted rent_missed support_missed jailed murder attempted_murder'],
  ['#ff963c', 'protest petition no_confidence veto protest_scuffle budget_warning budget_cut budget_report'],
  ['#78b4ff', 'law_passed law_repealed council_elected veto_overridden acting_mayor parties_formed party_founded police_founded police_hired police_solved cry cheating_discovered'],
  ['#969fc8', 'party_joined party_failed party_dissolved party_switch motion_failed petition_failed no_confidence_failed police_cut police_dismissed cold_case'],
  ['#7fe0ea', 'product_created product_launched contract research_started lab_note collaboration'],
  ['#ffe680', 'promotion mind_growth ascension mastery windfall creation omen divine_whisper prayer blessing genesis'],
  ['#ffaac8', 'birthday anniversary party festival party_kiss pet'],
  ['#e67850', 'bad_deed theft theft_caught karma bar_fight party_fight anniversary_forgotten research_failed'],
  ['#c85aa0', 'affair affair_ended forgiven one_night_stand'],
  ['#aa966e', 'purchase tease'],
  ['#9aa3b5', 'small_talk bond declined waited'],
];
const EV_MAP = new Map(EV.flatMap(([c, ks]) => ks.split(' ').map(k => [k, c])));
export const evColor = k => EV_MAP.get(k) || '#7c8598';

// ───────────────────────── the world everyone shares
export const World = createContext({ agents: [], byName: new Map(), places: [], status: null, openPerson() {}, openPlace() {}, go() {}, act() {} });
export const useWorld = () => useContext(World);

/** A person's name you can click to open their page. */
export function Who({ name, id, short }) {
  const w = useWorld();
  const pid = id ?? w.byName.get(name);
  const text = short ? first(name) : name;
  if (pid == null) return <span>{text || '—'}</span>;
  return <a className="who-link" onClick={e => { e.stopPropagation(); w.openPerson(pid); }}>{text}</a>;
}
export const Whos = ({ names, short, max = 40 }) => {
  const list = (names || []).filter(Boolean);
  return <>{list.slice(0, max).map((x, i) => <span key={i}>{i > 0 && ', '}<Who name={x} short={short} /></span>)}{list.length > max && ` … and ${list.length - max} more`}</>;
};

// ───────────────────────── small parts
export const Meter = ({ v, color, w = 90 }) => (
  <span className="meter" style={{ width: w }}><i style={{ width: Math.max(0, Math.min(1, n(v))) * 100 + '%', background: color }} /></span>
);

export const Kpis = ({ items }) => (
  <div className="kpis">
    {items.map(k => (
      <div className="kpi" key={k.label} style={{ '--c': k.color || '#e9edf5' }}>
        <label>{k.label}</label>
        <b>{k.value}</b>
        <small>{k.note}</small>
      </div>
    ))}
  </div>
);

export function Bars({ rows, fmt = v => Math.round(v) }) {
  const top = Math.max(1e-9, ...rows.map(r => r[1]));
  if (!rows.length) return <div className="dim">nothing to chart yet</div>;
  return (
    <div className="bars">
      {rows.map(([label, v, color], i) => (
        <div key={i} className="bar-row">
          <span className="bl" title={label}>{label}</span>
          <span className="bt"><i style={{ width: (v / top) * 100 + '%', background: color || ACCENTS[i % 6] }} /></span>
          <span className="bv">{fmt(v)}</span>
        </div>
      ))}
    </div>
  );
}

export function Spark({ vals, color = '#7fe0ea', w = 120, h = 24 }) {
  const v = (vals || []).filter(x => typeof x === 'number');
  if (v.length < 2) return <span className="dim">—</span>;
  const lo = Math.min(...v), hi = Math.max(...v), span = hi - lo || 1;
  const pts = v.map((x, i) => `${(i / (v.length - 1)) * w},${h - 2 - ((x - lo) / span) * (h - 4)}`).join(' ');
  return <svg className="spark" width={w} height={h}><polyline points={pts} fill="none" stroke={color} strokeWidth="1.6" strokeLinejoin="round" /></svg>;
}

export const H = ({ children, note }) => <h3 className="sec">{children}{note && <small>{note}</small>}</h3>;
export const Line = ({ children, c, dim, indent }) => <div className={'ln' + (dim ? ' dim' : '')} style={{ color: c, paddingLeft: indent ? 14 : 0 }}>{children}</div>;
export const KV = ({ k, children }) => (children == null || children === '' ? null : <div className="kv"><span>{k}</span><span>{children}</span></div>);
export const Card = ({ title, children, className = '', right }) => (
  <section className={'card ' + className}>
    {title && <header>{title}{right && <span className="right">{right}</span>}</header>}
    <div className="card-body">{children}</div>
  </section>
);

/** A list of events, newest first. */
export function EventList({ events, empty = 'Quiet so far.' }) {
  const w = useWorld();
  if (!events) return <div className="dim">listening…</div>;
  if (!events.length) return <div className="dim">{empty}</div>;
  return (
    <div className="feed">
      {events.map(e => (
        <div key={e.id} className="ev" onClick={() => e.actor && w.byId.has(e.actor) && w.openPerson(e.actor)}>
          <time>{'y' + n(e.world_year).toFixed(1)}</time>
          <span style={{ color: evColor(e.kind) }}>{e.text}</span>
        </div>
      ))}
    </div>
  );
}

/** The stories of one board: every recent event of the given kinds. */
export function KindFeed({ kinds, title }) {
  const d = useApi('/events?kinds=' + kinds.join(',') + '&limit=300', 8000);
  const events = useMemo(() => (d ? [...d.events].sort((a, b) => b.id - a.id) : null), [d]);
  return <Card title={title} className="grow"><EventList events={events} /></Card>;
}

/** Count how often each kind turned up in a board's recent stories. */
export function useKindCounts(kinds, pairs) {
  const d = useApi('/events?kinds=' + kinds.join(',') + '&limit=300', 8000);
  return pairs.map(([k, label], i) => [label, d ? d.events.filter(e => e.kind === k).length : 0, ACCENTS[i % 6]]);
}

/** A face made from a person's id: enough to tell people apart at a glance. */
export function Face({ a, size = 44 }) {
  const id = a.id || 0, h = k => hash(id, k);
  const skin = ['#f3d2b0', '#e6b98f', '#c98f62', '#a66d46', '#7c4a2c'][Math.floor(h(1) * 5)];
  const hair = ['#2a1d14', '#4a2f1b', '#7a4a22', '#c9a35a', '#8a8f98', '#b34a2a'][Math.floor(h(2) * 6)];
  const age = n(a.age ?? a.age_years), old = age > 58, kid = age < 14;
  const long = a.gender === 'female';
  const dead = a.status === 'dead';
  return (
    <svg className="face" width={size} height={size} viewBox="0 0 44 44" style={{ opacity: dead ? 0.45 : 1 }}>
      <rect width="44" height="44" rx="10" fill={`hsl(${Math.round(h(4) * 360)} 35% 26%)`} />
      {long && <path d="M9 22 Q9 6 22 6 Q35 6 35 22 L35 36 L9 36 Z" fill={old ? '#c9ccd2' : hair} />}
      <ellipse cx="22" cy={kid ? 24 : 22} rx={kid ? 9 : 10} ry={kid ? 10 : 12} fill={skin} />
      <path d={long ? 'M12 19 Q22 4 32 19 Q22 12 12 19' : 'M12 18 Q22 3 32 18 Q22 11 12 18'} fill={old ? '#c9ccd2' : hair} />
      <circle cx="18" cy="22" r="1.5" fill="#1a1a1a" /><circle cx="26" cy="22" r="1.5" fill="#1a1a1a" />
      <path d={n(a.mood) > 0.5 ? 'M17 28 Q22 32 27 28' : n(a.mood) > 0.3 ? 'M17 29 L27 29' : 'M17 30 Q22 26 27 30'} stroke="#5a2c1c" strokeWidth="1.4" fill="none" strokeLinecap="round" />
      {dead && <path d="M4 4 L40 40" stroke="#fff" strokeWidth="1.5" opacity=".5" />}
    </svg>
  );
}

// ───────────────────────── anything at all, laid out readably
const MONEY_KEY = /(money|funds|price|cost|income|revenue|profit|worth|value|balance|paid|raised|rent|fee|wage|salary|cash|savings|debt|deposits|reserves|lent|takings|cap|royalt|earned|spent|claim|chest|budget|treasury|arrears|daily|principal)/i;
const PCT_KEY = /(pct|share|rate|chance|approval|mood|health|engagement|progress|satisfaction|condition|congestion|deterrence|skill|quality|reputation|strength|science|poll)/i;
const label = k => String(k).replace(/_/g, ' ');
function cell(k, v) {
  if (v == null) return '—';
  if (typeof v === 'boolean') return v ? 'yes' : 'no';
  if (typeof v === 'number') {
    if (/year|since|opened|started|from|until|to$|filed|hearing|listed|taken|at$/i.test(k) && v < 400 && v % 1 !== 0) return yr(v);
    if (MONEY_KEY.test(k) && !/pct|share$/i.test(k)) return money(v);
    if (PCT_KEY.test(k) && Math.abs(v) <= 1.5) return pct(v);
    return Number.isInteger(v) ? v.toLocaleString() : Math.abs(v) < 1 ? v.toFixed(2) : v.toFixed(1);
  }
  if (typeof v === 'string') return v;
  if (Array.isArray(v)) return v.every(x => typeof x !== 'object') ? v.join(', ') : `${v.length} items`;
  return Object.entries(v).slice(0, 4).map(([a, b]) => `${label(a)} ${cell(a, b)}`).join(' · ');
}
const isName = (k, v, w) => typeof v === 'string' && w.byName.has(v);

export function Pretty({ value, depth = 0, max = 60 }) {
  const w = useWorld();
  if (value == null || typeof value !== 'object') return <span>{cell('', value)}</span>;
  if (Array.isArray(value)) {
    if (!value.length) return <span className="dim">none</span>;
    if (value.every(x => x && typeof x === 'object' && !Array.isArray(x))) {
      const cols = [...new Set(value.slice(0, 20).flatMap(o => Object.keys(o)))].filter(c => c !== 'id').slice(0, 9);
      return (
        <div className="tbl-wrap">
          <table className="tbl">
            <thead><tr>{cols.map(c => <th key={c}>{label(c)}</th>)}</tr></thead>
            <tbody>
              {value.slice(0, max).map((o, i) => (
                <tr key={i}>{cols.map(c => <td key={c}>{isName(c, o[c], w) ? <Who name={o[c]} /> : c === 'name' && o.id != null && w.byId.has(o.id) ? <Who name={o[c]} id={o.id} /> : cell(c, o[c])}</td>)}</tr>
              ))}
            </tbody>
          </table>
          {value.length > max && <div className="dim">… and {value.length - max} more</div>}
        </div>
      );
    }
    if (value.every(x => Array.isArray(x) && x.length === 2)) return <div>{value.slice(0, max).map((x, i) => <KV key={i} k={isName('', x[0], w) ? <Who name={x[0]} /> : String(x[0])}>{cell(typeof x[1] === 'number' && x[1] > 50 ? 'value' : '', x[1])}</KV>)}</div>;
    return <span>{value.slice(0, max).map((x, i) => <span key={i}>{i > 0 && ', '}{isName('', x, w) ? <Who name={x} /> : cell('', x)}</span>)}{value.length > max && ` … and ${value.length - max} more`}</span>;
  }
  const entries = Object.entries(value);
  const flat = entries.filter(([, v]) => v == null || typeof v !== 'object' || (Array.isArray(v) && v.length <= 8 && v.every(x => typeof x !== 'object')));
  const deep = entries.filter(e => !flat.includes(e));
  return (
    <div className="pretty">
      {flat.map(([k, v]) => <KV key={k} k={label(k)}>{isName(k, v, w) ? <Who name={v} /> : Array.isArray(v) ? <Pretty value={v} /> : cell(k, v)}</KV>)}
      {deep.map(([k, v]) => (
        <div key={k}>
          <H note={Array.isArray(v) ? v.length : null}>{label(k)}</H>
          {depth > 3 ? <span className="dim">{cell(k, v)}</span> : <Pretty value={v} depth={depth + 1} max={max} />}
        </div>
      ))}
    </div>
  );
}
