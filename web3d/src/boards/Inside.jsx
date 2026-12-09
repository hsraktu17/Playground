import { useState } from 'react';
import { useApi } from '../api.js';
import { Bars, Card, EventList, Face, H, KV, Line, Meter, Pretty, Spark, TIER, Who, Whos, money, n, pct, usd, useWorld, yr } from '../ui/bits.jsx';
import { CourtBlock, Loading, PoliticsBlock, StocksBlock, TransitBlock, kindIcon } from './Boards.jsx';
import { ElectionBlock } from './Election.jsx';
import { VentureDetail } from './Ventures.jsx';
import { BizProducts } from './Products.jsx';
import { eventKind } from '../ui/Discovery.jsx';
import { SaveToCollection } from '../ui/Collections.jsx';
import { ShareLink } from '../ui/ReturnVisit.jsx';
import Interior from '../interior/Interior.jsx';
import { BoardButtons } from './Vehicle.jsx';

const flows = o => Object.entries(o || {}).sort((a, b) => b[1] - a[1]);

function Business({ b }) {
  const listing = b.listing;
  const all = useApi('/products', 30000);
  const made = (all?.products || []).filter(p => p.business === b.name);
  return (
    <>
      {b.pitch && <Line dim><i>{b.pitch}</i></Line>}
      <div className="kv-grid">
        <KV k="in the bank">{usd(b.funds)}</KV>
        <KV k="founded">{yr(b.founded)}</KV>
        <KV k="income, 12 months">{usd(b.income_12)}</KV>
        <KV k="costs, 12 months">{usd(b.costs_12)}</KV>
        <KV k="profit, 12 months"><span className={b.profit_12 >= 0 ? 'green' : 'red'}>{usd(b.profit_12)}</span></KV>
        <KV k="profit last month · this month">{usd(b.profit_last_month)} · {usd(b.profit_this_month)}</KV>
        <KV k="dividends, 12 months">{usd(b.dividends_12)}</KV>
        <KV k="upgrades">{b.upgrades && `brand ${b.upgrades.brand} · capacity ${b.upgrades.capacity} · export ${b.upgrades.export} · invested ${money(b.upgrades.invested)}`}</KV>
      </div>
      {(b.problems || []).map((p, i) => <Line key={i} c="#ff963c">⚠ {p}</Line>)}
      <H>Sales, month by month</H>
      <Spark vals={b.monthly_revenue} w={420} h={56} color="#8fd3a8" />
      <H>Where the money went · 12 months</H>
      <div className="flows">{flows(b.last_12).map(([k, v]) => <KV key={k} k={k}><span className={v >= 0 ? 'green' : 'red'}>{usd(v)}</span></KV>)}</div>
      <H note={(b.people || []).length}>People</H>
      <Pretty value={b.people || []} />
      <H note={(b.products || []).length}>Products</H>
      {made.length ? <BizProducts products={made} /> : <Pretty value={b.products || []} />}
      {listing && (
        <>
          <H>Shares</H>
          <Line>${n(listing.price).toFixed(2)} a share · market cap {money(listing.market_cap)} · listed {yr(listing.ipo_year)} at ${n(listing.ipo_price).toFixed(2)} · fair ${n(listing.fair).toFixed(2)} · raised {money(listing.raised)} · {listing.holders_count} holders</Line>
          <Spark vals={listing.history} w={420} h={48} />
          <Pretty value={listing.holders || []} />
        </>
      )}
      {(b.shareholders_paid || []).length > 0 && <><H>Paid to shareholders</H><Pretty value={b.shareholders_paid} /></>}
    </>
  );
}

function School({ s }) {
  const w = useWorld();
  const life = s.life || {};
  return (
    <>
      <div className="kv-grid">
        <KV k="pupils">{s.pupils}</KV><KV k="average mark">{n(s.average).toFixed(0)}</KV><KV k="term">{s.term}</KV>
        <KV k="teachers (needed)">{(s.teachers || []).length} ({s.needed})</KV><KV k="class size aimed for">{s.class_target}</KV><KV k="engagement">{pct(life.engagement)}</KV>
      </div>
      <div className="row gap">
        <button onClick={() => w.act('/school/hire', {}, 'A teacher was hired.')}>hire a teacher</button>
        <button onClick={() => w.act('/school/hire_best', {}, 'The best candidate was hired.')}>hire the best</button>
        <button onClick={() => w.act('/school/recruit', {}, 'Recruiting top teachers.')}>recruit top teachers</button>
        <button className="danger" onClick={() => w.act('/school/release_weak', {}, 'Weak teachers were let go.')}>release weak teachers</button>
      </div>
      <H note={(s.candidates || []).length}>Candidates</H><Pretty value={s.candidates || []} />
      <H note={(s.teachers || []).length}>Teachers</H><Pretty value={s.teachers || []} max={40} />
      <H>Houses</H><Pretty value={life.houses || []} />
      <H>Coming up</H><Pretty value={life.upcoming || []} />
      <H>Clubs</H><Pretty value={life.clubs || {}} />
      <H note={(s.report_cards || []).length}>Report cards</H><Pretty value={s.report_cards || []} max={60} />
      <H>Contests & cups</H><Pretty value={life.contests || []} /><Pretty value={life.cups || []} />
      <H note={(s.nursery || []).length}>Nursery</H><Pretty value={s.nursery || []} max={30} />
    </>
  );
}

function PlaceTimeline({ place, activity, setActivity }) {
  const w = useWorld();
  const data = useApi('/place/' + place.id + '/timeline' + (activity ? '?activity=true' : ''), 10000);
  const staff = place.staff || [];

  return <section className="place-timeline" aria-labelledby="place-timeline-title">
    <h2 id="place-timeline-title">At this place</h2>
    <div className="discovery-actions">
      <button aria-pressed={!activity} onClick={() => setActivity(false)}>Timeline</button>
      <button aria-pressed={activity} onClick={() => setActivity(true)}>Recent arrivals</button>
    </div>
    {staff.length > 0 && <section>
      <h3>Current staff</h3>
      <div className="discovery-actions">{staff.map(person => (
        <button key={person.id} onClick={() => w.openPerson(person.id)}>{person.name}</button>
      ))}</div>
    </section>}
    {!data ? <p role="status">Loading place history…</p>
      : data.ok === false ? <p role="status">Place history is unavailable.</p>
      : !data.events.length ? <p className="dim">{activity ? 'No arrivals recorded here yet.' : 'No milestones recorded here yet.'}</p>
      : <ol>{data.events.map(event => (
        <li key={event.id}>
          <button onClick={() => w.openStory(event)}>{event.text}
            <small>Year {event.world_year.toFixed(2)} · {activity ? 'Arrival' : eventKind(event.kind)}</small>
          </button>
        </li>
      ))}</ol>}
  </section>;
}

/** Stand inside a building, unseen: who is here, what is said, how the place is doing. */
export function Inside({ id, view, activity, updatePlaceView }) {
  const w = useWorld();
  const d = useApi('/place/' + id, 5000);
  const [tab, setTab] = useState(null);
  const setView = placeView => updatePlaceView({ placeView });
  if (!d || !d.ok) return d && !d.ok ? <div className="board"><div className="dim pad">That place is not there any more.</div></div> : <Loading />;
  const x = d.extra || {}, here = d.here || [];
  const sections = [];
  if (x.business) sections.push(['Books', <Business b={x.business} />]);
  if (x.venture) sections.push(['Venture', <VentureDetail v={x.venture} />]);
  if (x.school) sections.push(['School', <School s={x.school} />]);
  if (x.court) sections.push(['Court', <><CourtBlock ct={x.court} /><H>Convictions</H><Pretty value={[...(x.court.convictions || [])].sort((a, b) => b.count - a.count)} max={30} /><H>Docket</H><Pretty value={x.court.recent || []} max={30} /></>]);
  if (x.election) sections.push(['Election', <ElectionBlock e={x.election} />]);
  if (x.politics) sections.push(['Politics', <PoliticsBlock c={{ mayor: x.election?.mayor }} p={x.politics} />]);
  if (x.market) sections.push(['Exchange', <StocksBlock m={x.market} />]);
  if (x.transit) sections.push(['Transit', <TransitBlock t={x.transit} />]);
  const rest = Object.fromEntries(Object.entries(x).filter(([k]) => !['business', 'venture', 'school', 'court', 'election', 'politics', 'market', 'transit'].includes(k)));
  if (Object.keys(rest).length) sections.push(['Records', <Pretty value={rest} max={80} />]);
  const cur = sections.find(s => s[0] === tab) || sections[0];
  const hh = Math.floor(n(d.hour)), mm = Math.floor((n(d.hour) % 1) * 60);
  return (
    <div className="board">
      <div className="place-head">
        <h1>{kindIcon(d.kind)} {d.name} <small>{d.kind} · {String(hh).padStart(2, '0')}:{String(mm).padStart(2, '0')} · {yr(d.year)}</small></h1>
        <ShareLink view="place" id={id} />
        <SaveToCollection kind="place" id={id} title={d.name} />
        <span className="dim">👻 you are here, unseen</span>
        <div className="seg small inline"><button className={view === '3d' ? 'on' : ''} onClick={() => setView('3d')}>🏢 walk inside</button><button className={view === 'records' ? 'on' : ''} onClick={() => setView('records')}>📋 records</button><button className={view === 'history' ? 'on' : ''} onClick={() => setView('history')}>At this place</button></div>
        <button onClick={() => w.showOnMap(id)}>show on the map</button>
        {x.owner !== undefined && <button onClick={() => w.act('/sell/' + id, {}, 'Put up for sale.')}>🏷 put up for sale</button>}
      </div>
      <BoardButtons role={d.role} />
      {view === '3d' ? <Interior d={d} role={d.role} /> : view === 'history' ? <PlaceTimeline place={d} activity={activity} setActivity={activity => updatePlaceView({ activity })} /> : <div className="board-cols three">
        <div className="board-side">
          <Card title={`🪑 Here now · ${here.length}`} className="scroll">
            {here.length === 0 && <Line dim>Nobody — the lights are off.</Line>}
            <div className="room">
              {here.slice(0, 120).map(a => (
                <div key={a.id} className="seat" title={`${a.name} — ${a.doing || a.activity}`} style={{ '--c': TIER[a.tier] || '#888' }} onClick={() => w.openPerson(a.id)}>
                  <Face a={a} size={38} />
                  <span>{a.name.split(' ')[0]}</span>
                </div>
              ))}
            </div>
            {here.slice(0, 60).map(a => <Line key={a.id}><Who name={a.name} id={a.id} /> <span className="dim">{a.works_here && '💼 '}{a.doing || a.activity} · {a.emotion}</span> <Meter v={a.mood} w={40} /></Line>)}
            {here.length > 60 && <Line dim>… and {here.length - 60} more</Line>}
            {(d.staff || []).length > 0 && <><H note={d.staff.length}>Staff</H><Line><Whos names={d.staff.map(s => (typeof s === 'string' ? s : s.name))} /></Line></>}
          </Card>
        </div>
        <Card className="scroll" title={sections.length > 1 ? <div className="seg small inline">{sections.map(([t]) => <button key={t} className={cur[0] === t ? 'on' : ''} onClick={() => setTab(t)}>{t}</button>)}</div> : cur ? cur[0] : 'This place'}>
          {cur ? cur[1] : <Line dim>A quiet place: no books or records are kept here.</Line>}
        </Card>
        <div className="board-side"><Card title="👂 Overheard here" className="grow"><EventList events={[...(d.events || [])].sort((a, b) => b.id - a.id)} empty="Nothing has happened here lately." /></Card></div>
      </div>}
    </div>
  );
}
export { Bars };
