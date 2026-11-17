import { useMemo, useState } from 'react';
import { useApi } from '../api.js';
import { Bars, Card, H, KV, Kpis, Line, Who, money, n, usd, useWorld } from '../ui/bits.jsx';
import { Loading } from './Boards.jsx';

const sum = o => Object.values(o || {}).reduce((t, v) => t + n(v), 0);
const ranked = o => Object.entries(o || {}).filter(([, v]) => n(v) !== 0).sort((a, b) => b[1] - a[1]);
const signed = v => (v >= 0 ? '+' : '') + money(v);
const COLS = [['worth', 'Worth'], ['change', 'Change'], ['cash', 'Cash'], ['savings', 'Savings'], ['shares', 'Shares'], ['businesses', 'Companies'], ['ventures', 'Ventures'], ['debt', 'Debt']];

/** Who has what, and where each person's money comes from and goes. */
export function Wealth() {
  const w = useWorld();
  const d = useApi('/wealth', 10000);
  const [sort, setSort] = useState('worth'), [sel, setSel] = useState(null), [q, setQ] = useState('');
  const people = useMemo(() => {
    const needle = q.trim().toLowerCase();
    return (d?.people || []).map(p => ({ ...p, change: p.worth_then == null ? 0 : p.worth - p.worth_then })).filter(p => !needle || p.name.toLowerCase().includes(needle)).sort((a, b) => n(b[sort]) - n(a[sort]));
  }, [d, sort, q]);
  if (!d) return <Loading />;
  const all = d.people || [], total = all.reduce((t, p) => t + n(p.worth), 0), ws = all.map(p => n(p.worth)).sort((a, b) => a - b);
  const top10 = ws.slice(-10).reduce((t, v) => t + v, 0), days = n(d.span_days);
  const p = people.find(x => x.id === sel) || people[0];
  return (
    <div className="board">
      <Kpis items={[
        { label: 'town wealth', value: money(total), note: `${all.length} people`, color: '#ffd27a' },
        { label: 'median person', value: money(ws[Math.floor(ws.length / 2)] || 0), note: `top 10 own ${total > 0 ? ((top10 / total) * 100).toFixed(0) : 0}%`, color: '#7fe0ea' },
        { label: 'earned', value: money(all.reduce((t, x) => t + sum(x.income_30), 0)), note: `last ${days.toFixed(0)} days`, color: '#8fd3a8' },
        { label: 'spent', value: money(all.reduce((t, x) => t + sum(x.spending_30), 0)), note: `last ${days.toFixed(0)} days`, color: '#ff963c' },
        { label: 'in debt', value: all.filter(x => x.worth < 0).length, note: 'worth below $0', color: '#ff7b7b' },
      ]} />
      <div className="board-cols">
        <Card title="💰 Wealth · click a column to sort, a row for the story" className="scroll" right={<input className="field small" placeholder="find…" value={q} onChange={e => setQ(e.target.value)} />}>
          <div className="tbl-wrap">
            <table className="tbl">
              <thead><tr><th>#</th><th>Person</th><th>Works at</th>{COLS.map(([k, t]) => <th key={k} className={'sortable' + (sort === k ? ' on' : '')} onClick={() => setSort(k)}>{t}</th>)}</tr></thead>
              <tbody>
                {people.slice(0, 250).map((x, i) => (
                  <tr key={x.id} className={'click' + (p?.id === x.id ? ' on' : '')} onClick={() => setSel(x.id)}>
                    <td className="dim">{i + 1}</td>
                    <td><Who name={x.name} id={x.id} /> <span className="dim">{Math.floor(x.age)}</span></td>
                    <td className="dim one">{x.job || '—'}</td>
                    <td className="num"><b>{money(x.worth)}</b></td>
                    <td className="num" style={{ color: x.change > 0 ? '#8fd3a8' : x.change < 0 ? '#ff7b7b' : undefined }}>{x.worth_then == null ? '—' : signed(x.change)}</td>
                    <td className="num">{money(x.cash)}</td><td className="num">{money(x.savings)}</td><td className="num">{money(x.shares)}</td><td className="num">{money(x.businesses)}</td><td className="num">{money(x.ventures)}</td>
                    <td className="num" style={{ color: x.debt > 0 ? '#ff7b7b' : undefined }}>{money(x.debt)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
            {people.length > 250 && <Line dim>… and {people.length - 250} more</Line>}
          </div>
        </Card>
        <div className="board-side">
          <Card title="Money story" className="scroll grow">
            {!p ? <Line dim>Loading… (the first figures appear after one Eden day)</Line> : (
              <>
                <h2 className="v-name"><a className="who-link" onClick={() => w.openPerson(p.id)}>{p.name}</a> <small>{money(p.worth)}</small></h2>
                <Line dim>{p.job || 'no job'} · age {Math.floor(p.age)}{p.worth_then != null && <> · was {money(p.worth_then)} {days.toFixed(0)} days ago ({signed(p.worth - p.worth_then)})</>}</Line>
                <H>What they have</H>
                <Bars rows={[['cash', p.cash, '#8fd3a8'], ['savings', p.savings, '#7fe0ea'], ['shares', p.shares, '#c9a3ff'], ['companies', p.businesses, '#ffd27a'], ['ventures', p.ventures, '#ff9f6b'], ['debt', p.debt, '#ff7b7b']].filter(r => n(r[1]) > 0)} fmt={money} />
                <H note={usd(sum(p.income_30))}>Coming in · last {days.toFixed(0)} days</H>
                <Bars rows={ranked(p.income_30).map(([k, v]) => [k, v, '#8fd3a8'])} fmt={money} />
                <H note={usd(sum(p.spending_30))}>Going out · last {days.toFixed(0)} days</H>
                <Bars rows={ranked(p.spending_30).map(([k, v]) => [k, v, '#ff9f6b'])} fmt={money} />
                <H note={usd(sum(p.income_life))}>Earned in a lifetime</H>
                <Bars rows={ranked(p.income_life).slice(0, 10).map(([k, v]) => [k, v, '#8fd3a8'])} fmt={money} />
                <H note={usd(sum(p.spending_life))}>Spent in a lifetime</H>
                <Bars rows={ranked(p.spending_life).slice(0, 10).map(([k, v]) => [k, v, '#ff9f6b'])} fmt={money} />
              </>
            )}
          </Card>
        </div>
      </div>
    </div>
  );
}
export { KV };
