import { useApi } from '../api.js';
import { CAMPAIGN } from '../kinds.js';
import { Card, H, KV, KindFeed, Kpis, Line, Meter, Pretty, Who, Whos, money, n, pct, usd, yr } from '../ui/bits.jsx';
import { Loading } from './Boards.jsx';

const COLS = ['#ffe680', '#7fe0ea', '#f09ad8', '#8fd3a8'];

function Money({ m }) {
  if (!m) return null;
  return (
    <div className="dim" style={{ paddingLeft: 26 }}>
      💰 raised {usd(m.raised)} from {m.donor_count} donors · spent {usd(m.spent)} · chest {usd(m.chest)}
      {m.top_share > 0.3 && <span className="red"> · {pct(m.top_share)} from one donor</span>}{m.scandal && <b className="red"> · SCANDAL</b>}
      {(m.donors || []).length > 0 && <div>biggest backers: {m.donors.slice(0, 4).map((d, i) => <span key={i}>{i > 0 && ', '}{d.name || d.donor || d[0]} {money(d.amount ?? d.gave ?? d[1])}</span>)}</div>}
    </div>
  );
}

export function ElectionBlock({ e }) {
  const cands = [...(e.candidates || [])].sort((a, b) => n(b.poll) - n(a.poll));
  return (
    <>
      <Line><b className="chip gold-bg">🏛 Mayor {e.mayor ? <Who name={e.mayor} id={e.mayor_id} /> : '— none'}</b> since {yr(e.mayor_since)} · {e.policy || 'no policy'} · approval <Meter v={e.approval} /> {pct(e.approval)}</Line>
      {!e.campaign_open
        ? <Line dim>Next election in {n(e.days_left).toFixed(0)} days ({yr(e.next_election)}). The campaign opens 30 days before polling day.</Line>
        : <Line c="#ffe680"><b>🗳 CAMPAIGN UNDER WAY — polling day in {n(e.days_left).toFixed(0)} days</b> <span className="dim">· {e.voters} voters · {pct(e.undecided)} undecided</span></Line>}
      {cands.map((c, i) => (
        <div className="cand" key={c.name}>
          <div><b style={{ color: COLS[i % 4] }}>{i === 0 ? '👑 ' : ''}<Who name={c.name} /></b> <span className="pollbar"><i style={{ width: n(c.poll) * 100 + '%', background: COLS[i % 4] }} /></span> {pct(c.poll)}{c.incumbent && <span className="dim"> (sitting mayor)</span>}</div>
          <div className="dim" style={{ paddingLeft: 26 }}>{c.party || 'independent'} · promises {c.policy} · age {n(c.age).toFixed(0)}</div>
          <div style={{ paddingLeft: 26, color: '#dcd2ff' }}><i>{c.slogan}</i></div>
          {(c.backers || []).length > 0 && <div className="dim" style={{ paddingLeft: 26 }}>backed by <Whos names={c.backers} short max={8} />…</div>}
          <Money m={c.money} />
        </div>
      ))}
      {!e.campaign_open && (e.last_money || []).length > 0 && <H>💰 Money in the last campaign</H>}
      {!e.campaign_open && (e.last_money || []).map(c => <div key={c.name}><b>{c.won ? '👑 ' : ''}<Who name={c.name} /></b><Money m={c} /></div>)}
      {(e.past_mayors || []).length > 0 && <><H>Past mayors</H><Line dim>{e.past_mayors.map((m, i) => <span key={i}>{i > 0 && ' · '}<Who name={m.name} /> (y{n(m.from).toFixed(1)}–{n(m.to).toFixed(1)})</span>)}</Line></>}
    </>
  );
}

export function Election() {
  const e = useApi('/election', 6000);
  if (!e) return <Loading />;
  return (
    <div className="board">
      <Kpis items={[
        { label: 'mayor', value: e.mayor || '—', note: `since ${yr(e.mayor_since)}`, color: '#ffd778' },
        { label: 'approval', value: pct(e.approval), note: <Meter v={e.approval} />, color: e.approval > 0.5 ? '#8fd3a8' : e.approval > 0.3 ? '#e6c846' : '#ff7b7b' },
        { label: 'polling day', value: `${n(e.days_left).toFixed(0)} days`, note: e.campaign_open ? 'campaign under way' : 'campaign not open', color: '#ffe680' },
        { label: 'voters', value: e.voters, note: `${pct(e.undecided)} undecided`, color: '#7fe0ea' },
        { label: 'on the ballot', value: (e.candidates || []).length, color: '#f09ad8' },
      ]} />
      <div className="board-cols">
        <Card title="🗳 Mayoral race" className="scroll"><ElectionBlock e={e} /></Card>
        <div className="board-side"><KindFeed kinds={CAMPAIGN} title="The campaign trail" /></div>
      </div>
    </div>
  );
}
export { Pretty, KV };
