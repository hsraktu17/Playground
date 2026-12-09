import { useMemo, useState } from 'react';
import { useApi } from '../api.js';
import { Bars, Card, EventList, Face, H, KV, Line, Meter, Pretty, TIER, Who, money, n, pct, usd, useWorld, yr } from '../ui/bits.jsx';
import { Relationships, ShareLink } from '../ui/ReturnVisit.jsx';
import { SaveToCollection } from '../ui/Collections.jsx';
import { WatchButton } from '../ui/Discovery.jsx';
import { Loading } from './Boards.jsx';

const ACT = { sleeping: '😴', resting: '🛋', working: '💼', eating: '🍽', shopping: '🛒', socializing: '💬', researching: '🔬', walking: '🚶', praying: '🙏', studying: '📚', drinking: '🍺', exercising: '⚽' };
const actIcon = a => (a.status === 'dead' ? '✝' : a.status === 'asleep' ? '😴' : a.busy ? '💬' : ACT[a.activity] || '·');

const SORTS = {
  name: (a, b) => a.name.localeCompare(b.name),
  age: (a, b) => b.age - a.age,
  mood: (a, b) => b.mood - a.mood,
  money: (a, b) => n(b.money) + n(b.savings) - n(a.money) - n(a.savings),
  health: (a, b) => a.health - b.health,
  karma: (a, b) => b.karma - a.karma,
};

/** Everyone in Eden, as a wall of faces. */
export function People() {
  const w = useWorld();
  const [q, setQ] = useState(''), [sort, setSort] = useState('name'), [tier, setTier] = useState('all');
  const list = useMemo(() => {
    const needle = q.trim().toLowerCase();
    return w.agents
      .filter(a => (tier === 'all' || a.tier === tier) && (!needle || a.name.toLowerCase().includes(needle) || (a.title || '').toLowerCase().includes(needle) || (a.place || '').toLowerCase().includes(needle)))
      .sort(SORTS[sort]);
  }, [w.agents, q, sort, tier]);
  const s = w.status;
  return (
    <div className="board">
      <div className="toolbar">
        <input className="field" placeholder="find a person, a job, a place…" value={q} onChange={e => setQ(e.target.value)} autoFocus />
        <label>sort <select value={sort} onChange={e => setSort(e.target.value)}>{Object.keys(SORTS).map(k => <option key={k}>{k}</option>)}</select></label>
        <label>mind <select value={tier} onChange={e => setTier(e.target.value)}>{['all', 'haiku', 'sonnet', 'opus', 'fable'].map(k => <option key={k}>{k}</option>)}</select></label>
        <label className="check"><input type="checkbox" checked={w.showDead} onChange={e => w.setShowDead(e.target.checked)} /> show the dead</label>
        <span className="dim">{list.length} shown · {s?.population?.alive ?? 0} awake · {s?.population?.asleep ?? 0} asleep · {s?.population?.dead ?? 0} gone · room for {s?.population?.max ?? '—'}</span>
      </div>
      <div className="people">
        {list.slice(0, 300).map(a => (
          <div key={a.id} className={'person' + (a.status === 'dead' ? ' dead' : '')} style={{ '--c': TIER[a.tier] || '#888' }} onClick={() => w.openPerson(a.id)}>
            <Face a={a} />
            <div className="p-main">
              <b>{a.name}</b> <span className="dim">{a.gender === 'female' ? '♀' : '♂'} {Math.floor(a.age)}</span>
              <div className="dim one">{a.title || (a.age < 18 ? 'child' : 'no job')}</div>
              <div className="one">{actIcon(a)} <span className="dim">{a.status === 'dead' ? a.cause_of_death || 'gone' : `${a.activity} · ${a.place || ''}`}</span></div>
              <div className="p-bars"><Meter v={a.mood} w={54} /> <Meter v={a.health} w={54} color="#ff8f8f" /> <span className="dim">{money(n(a.money) + n(a.savings))}</span></div>
            </div>
            <span className="tier">{a.tier}</span>
          </div>
        ))}
      </div>
      {list.length > 300 && <div className="dim pad">… {list.length - 300} more — narrow the search to see them.</div>}
    </div>
  );
}

const ranked = o => Object.entries(o || {}).filter(([, v]) => typeof v === 'number' && v > 0).sort((a, b) => b[1] - a[1]);

/** One person: who they are, what they feel, own and remember — and the god's hand. */
export function Person({ id }) {
  const w = useWorld();
  const d = useApi('/agents/' + id, 5000);
  const [msg, setMsg] = useState(''), [sure, setSure] = useState(false);
  if (d?.ok === false) return <p role="status">This person is unavailable.</p>;
  if (!d || !d.agent) return <Loading />;
  const a = d.agent, dead = a.status === 'dead';
  const mate = a.spouse ?? a.partner, mateName = mate != null ? w.byId.get(mate)?.name : null;
  const talents = Array.isArray(d.talents) ? d.talents : ranked(a.talents);
  const whisper = () => { if (msg.trim()) { w.act('/whisper', { agent_id: a.id, message: msg.trim() }, '🗣 Your voice echoes in their mind…'); setMsg(''); } };
  return (
    <div className="board">
      <div className="person-head" style={{ '--c': TIER[a.tier] || '#888' }}>
        <Face a={a} size={84} />
        <div className="grow">
          <h1>{a.name} <small>{a.gender === 'female' ? '♀' : '♂'} {n(a.age_years).toFixed(1)} · generation {a.generation} · <span style={{ color: TIER[a.tier] }}>{a.tier}</span> mind ({a.capability})</small></h1>
          <div>{d.title || (a.age_years < 18 ? 'child' : 'no job')} {d.job && <span className="dim">at {d.job}</span>}{d.daily_pay > 0 && <span className="dim"> · {usd(d.daily_pay)}/day</span>}</div>
          <div className="dim">{dead ? `✝ ${a.cause_of_death || 'gone'}` : <>{a.status === 'asleep' ? '😴 asleep' : a.activity} at <a className="who-link" onClick={() => a.location != null && w.openPlace(a.location)}>{d.place}</a> · feeling {a.emotion}{d.commute && ` · ${d.commute}`}</>}{!dead && <> · <a className="who-link" onClick={() => w.findPerson(a.id)}>👁 follow in the city</a></>}</div>
          <div className="discovery-actions"><WatchButton id={a.id} name={a.name} events={d.events} /><ShareLink view="person" id={a.id} /><SaveToCollection kind="person" id={a.id} title={a.name} /></div>
          {mateName && <div>{a.spouse != null ? '⚭ married to ' : '♥ with '}<Who name={mateName} id={mate} />{d.pregnancy_weeks != null && ` · 🤰 ${n(d.pregnancy_weeks).toFixed(0)} weeks`}</div>}
        </div>
        {!dead && (
          <div className="god">
            <div className="row"><input className="field" placeholder="whisper into their mind…" value={msg} onChange={e => setMsg(e.target.value)} onKeyDown={e => e.key === 'Enter' && whisper()} /><button onClick={whisper}>🗣 whisper</button></div>
            <div className="row">
              <button onClick={() => w.act('/bless/' + a.id, {}, '🙏 Blessed.')}>🙏 bless</button>
              {sure ? <><button className="danger" onClick={() => { w.act('/smite/' + a.id, {}, '⚡ Struck down.'); setSure(false); }}>⚡ yes, strike them down</button><button onClick={() => setSure(false)}>no</button></> : <button className="danger" onClick={() => setSure(true)}>⚡ smite</button>}
            </div>
          </div>
        )}
      </div>
      <div className="cols3">
        <div className="col">
          <Card title="Body & mind">
            <KV k="mood"><Meter v={a.mood} /> {pct(a.mood)}</KV>
            <KV k="health"><Meter v={a.health} color="#ff8f8f" /> {pct(a.health)}</KV>
            <KV k="energy"><Meter v={a.energy} color="#ffd27a" /> {pct(a.energy)}</KV>
            <KV k="hunger"><Meter v={a.hunger} color="#ff9f6b" /> {pct(a.hunger)}</KV>
            <KV k="social"><Meter v={a.social} color="#8ab4ff" /> {pct(a.social)}</KV>
            <KV k="job happiness">{d.satisfaction != null && <><Meter v={d.satisfaction} /> {pct(d.satisfaction)}</>}</KV>
            <KV k="karma">{n(a.karma).toFixed(2)}</KV>
            <KV k="expected lifespan">{n(a.lifespan_years).toFixed(0)} years</KV>
            <KV k="heartbreaks">{a.heartbreaks}</KV>
            <KV k="promotions">{a.promotions}</KV>
            <KV k="temperament">{(d.temperament || []).join(', ')}</KV>
            {a.pet && <KV k="pet">{typeof a.pet === 'string' ? a.pet : a.pet.name || 'yes'}</KV>}
            <H>Character</H>
            <Bars rows={Object.entries(a.traits || {}).map(([k, v]) => [k, v, '#c9a3ff'])} fmt={v => pct(v)} />
            <H>Talents</H>
            <Bars rows={talents.slice(0, 8).map(t => [t[0], typeof t[1] === 'number' ? t[1] : 0.5, '#8fd3a8'])} fmt={v => pct(v)} />
          </Card>
          <Card title="Story">
            <Line dim><i>{a.backstory}</i></Line>
            {(d.dreams || []).length > 0 && <H>Dreams</H>}
            {(d.dreams || []).map((x, i) => <Line key={i} c={x.achieved ? '#8fd3a8' : undefined}>{x.achieved ? '✓' : '○'} {x.dream}</Line>)}
            <H>Memories</H>
            {(a.memories || []).slice(-12).reverse().map((m, i) => <Line key={i} dim>· {m}</Line>)}
          </Card>
        </div>
        <div className="col">
          <Card title="Money">
            <KV k="cash">{usd(a.money)}</KV>
            <KV k="savings">{usd(d.savings)}{(d.accounts || []).length > 1 ? <span className="dim"> in {d.accounts.length} banks</span> : null}</KV>
            {(d.accounts || []).map(x => <KV key={x.bank} k={<span className="dim">&nbsp;&nbsp;🏦 {x.bank}</span>}>{usd(x.balance)}</KV>)}
            {d.locked > 0 && <KV k="locked until 18">{usd(d.locked)}</KV>}
            <KV k="debt">{d.debt > 0 ? <span className="red">{usd(d.debt)}</span> : '$0'}</KV>
            {d.business_income > 0 && <KV k="business income">{usd(d.business_income)}</KV>}
            {(d.owns || []).length > 0 && <KV k="owns">{d.owns.map(o => (typeof o === 'string' ? o : o.name)).join(', ')}</KV>}
            {(d.loans || []).length > 0 && <><H>Loans</H><Pretty value={d.loans} /></>}
            {(d.stocks || []).length > 0 && <><H note={d.stocks.length}>Shares</H><Pretty value={[...d.stocks].sort((x, y) => y.value - x.value)} max={10} /></>}
            <H>Earned in life</H>
            <Bars rows={ranked(a.income).slice(0, 8).map(([k, v]) => [k, v, '#8fd3a8'])} fmt={money} />
            <H>Spent in life</H>
            <Bars rows={ranked(a.spending).slice(0, 8).map(([k, v]) => [k, v, '#ff9f6b'])} fmt={money} />
            {Object.keys(a.inventory || {}).length > 0 && <><H note={Object.keys(a.inventory).length}>Belongings</H><Line dim>{Object.entries(a.inventory).slice(0, 30).map(([k, v]) => (v > 1 ? `${k} ×${v}` : k)).join(' · ')}</Line></>}
          </Card>
          <Card title="Standing in town">
            <KV k="party">{d.politics?.party || 'independent'}{d.politics?.councillor && ' · councillor'}{d.politics?.speaker && ' · speaker'}</KV>
            <KV k="thinks of the mayor">{d.politics?.opinion_of_mayor != null && <><Meter v={d.politics.opinion_of_mayor} /> {pct(d.politics.opinion_of_mayor)}</>}</KV>
            <KV k="convictions">{d.court?.convictions || 0}{d.court?.is_judge && ' · judge'}{d.court?.is_chief_justice && ' · chief justice'}</KV>
            {d.court?.jailed_until && <KV k="in jail until">{yr(d.court.jailed_until)}</KV>}
            {(d.court?.pending || []).length > 0 && <Pretty value={d.court.pending} />}
            <KV k="schooling">{[d.education?.degree, d.education?.diploma, d.education?.studying && `studying ${d.education.studying}`].filter(Boolean).join(' · ') || '—'}</KV>
            {(d.custody || []).length > 0 && <><H>Custody</H><Pretty value={d.custody} /></>}
            {(d.alimony || []).length > 0 && <><H>Alimony</H><Pretty value={d.alimony} /></>}
            {d.project && <><H>Research now</H><Line><b>{d.project.title}</b> <Meter v={d.project.progress} /> {pct(d.project.progress)}</Line><Line dim>{d.project.question}</Line></>}
            {(d.past_projects || []).length > 0 && <><H note={d.past_projects.length}>Past research</H>{d.past_projects.slice(-6).reverse().map(p => <Line key={p.id} dim>{p.status === 'failed' ? '✗' : '✓'} {p.title}{p.discovery && <b className="gold"> — {typeof p.discovery === 'string' ? p.discovery : p.discovery.name}</b>}</Line>)}</>}
          </Card>
        </div>
        <div className="col">
          <Card title={`People in their life · ${(d.relationships || []).length}`}>
            <Relationships person={a} records={d.relationships} events={d.events} />
            {(d.jealousy || []).filter(j => j.strength > 0.25).length > 0 && <H>Envies</H>}
            {(d.jealousy || []).filter(j => j.strength > 0.25).sort((x, y) => y.strength - x.strength).slice(0, 6).map(j => <Line key={j.of} c="#c8aae6"><Who name={j.of} /> <Meter v={j.strength} w={50} color="#c8aae6" /> <span className="dim">{j.why}</span></Line>)}
            {(d.grudges || []).length > 0 && <><H>Grudges</H><Pretty value={d.grudges} /></>}
          </Card>
          <Card title="Family"><pre className="tree">{(d.family || []).map((t, i) => <div key={i} className={t.includes('✝') ? 'dim' : ''}>{t}</div>)}</pre>{!(d.family || []).length && <Line dim>No family recorded.</Line>}</Card>
          <Card title="Lately" className="grow"><EventList events={[...(d.events || [])].sort((x, y) => y.id - x.id)} /></Card>
        </div>
      </div>
    </div>
  );
}
