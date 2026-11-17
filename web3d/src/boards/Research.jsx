import { useMemo } from 'react';
import { useApi } from '../api.js';
import { Bars, Card, H, KV, Kpis, Line, Meter, Who, Whos, money, n, pct, usd, useWorld, yr } from '../ui/bits.jsx';
import { Loading } from './Boards.jsx';

/** The lab, what Eden has discovered, and what its shops sell. */
export function Research() {
  const { status: s } = useWorld();
  const r = useApi('/research', 15000), shops = useApi('/shops', 20000), products = useApi('/products', 30000);
  const projects = r?.projects || [];
  const active = useMemo(() => projects.filter(p => p.status === 'active').sort((a, b) => b.progress - a.progress), [r]);
  const found = useMemo(() => projects.filter(p => p.discovery).sort((a, b) => n(b.finished_year) - n(a.finished_year)), [r]);
  if (!r) return <Loading />;
  const lab = r.lab || {};
  return (
    <div className="board">
      <Kpis items={[
        { label: 'projects', value: active.length, note: 'under way', color: '#7fe0ea' },
        { label: 'discoveries', value: s?.research?.discoveries ?? found.length, note: `${s?.research?.failed ?? 0} failed`, color: '#8fd3a8' },
        { label: 'lab staff', value: (lab.staff || []).length, note: `of ${lab.target ?? '—'} · ${usd(lab.pay_per_day)}/day`, color: '#c9a3ff' },
        { label: 'products', value: products?.products?.length ?? '…', note: 'Eden-made', color: '#ffd27a' },
        { label: 'shops', value: (shops?.stores || []).length, note: 'with tills', color: '#ff9f6b' },
      ]} />
      <div className="board-cols three">
        <Card title="🔬 Research under way" className="scroll">
          {active.length === 0 && <Line dim>Nobody is researching just now.</Line>}
          {active.slice(0, 60).map(p => (
            <div key={p.id} className="proj">
              <b>{p.title}</b> <span className="dim">{p.field}{p.thinking && ' · thinking…'}</span>
              <div><Meter v={p.progress} w={140} color="#7fe0ea" /> {pct(p.progress)} · <Who name={p.lead_name} id={p.lead} />{(p.collaborators || []).length > 0 && <span className="dim"> with {p.collaborators.map(c => c.name || c[1]).filter(Boolean).join(', ')}</span>}</div>
              <div className="dim">{p.question}</div>
            </div>
          ))}
          <H>What Eden knows</H>
          {(r.tech || []).map(t => <KV key={t.field} k={`${t.field} · level ${t.level}`}>{t.effect}</KV>)}
          <H note={(lab.staff || []).length}>Lab staff</H>
          {(lab.staff || []).map(x => <Line key={x.name}><Who name={x.name} /> <Meter v={x.science} w={60} color="#c9a3ff" /> <span className="dim">since {yr(x.since)}</span></Line>)}
          <Line dim>{lab.hired} hired over the years · {lab.from_outside} from outside · {lab.rotated} rotated out · {(lab.hobby_scientists || []).length} hobby scientists</Line>
        </Card>
        <Card title={`💡 Discoveries · ${found.length}`} className="scroll">
          {found.length === 0 && <Line dim>Nothing discovered yet.</Line>}
          {found.slice(0, 80).map(p => (
            <div key={p.id} className="proj">
              <b className="gold">{typeof p.discovery === 'string' ? p.discovery : p.discovery?.name || p.title}</b> <span className="dim">{p.field} · {yr(p.finished_year)}</span>
              <div className="dim"><Who name={p.lead_name} id={p.lead} /> — {p.summary || p.title}</div>
            </div>
          ))}
        </Card>
        <div className="board-side">
          <Card title="🛒 What the shops sell" className="scroll grow">
            {(shops?.stores || []).map(st => (
              <div key={st.id}>
                <H note={`${st.regulars} regulars · ${money(st.revenue)}`}>{st.name}</H>
                <Bars rows={(st.top_items || []).slice(0, 8).map(i => [i.item, n(i.qty), '#8fd3a8'])} />
              </div>
            ))}
            <H>Best sellers in town</H>
            <Bars rows={(shops?.items || []).slice(0, 15).map(i => [i.item, n(i.spent), '#ffd27a'])} fmt={money} />
            <H note={products?.products?.length}>Eden-made products</H>
            {(products?.products || []).slice(0, 40).map(p => <Line key={p.id} c="#7fe0ea">{p.name} <span className="dim">${n(p.price).toFixed(2)} · {p.units_sold} sold · {p.business} · by <Whos names={p.inventors} short /></span></Line>)}
          </Card>
        </div>
      </div>
    </div>
  );
}
