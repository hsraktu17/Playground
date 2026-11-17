import { Line, Meter, Who, Whos, money, n, pct, usd, yr } from '../ui/bits.jsx';

const Stat = ({ k, children }) => <span className="pstat"><small>{k}</small>{children}</span>;

/** What a company makes, one card per product: price, sales, takings, who buys it. */
export function BizProducts({ products }) {
  if (!products?.length) return <Line dim>no products yet</Line>;
  return (
    <div className="pcards">
      {products.map(p => (
        <div className="pcard" key={p.id ?? p.name}>
          <b>{p.name}</b> <span className="dim">{p.field}{p.open === false && ' · withdrawn'}{p.copy_of != null && ' · a rival copy'}</span>
          <div className="pstats">
            <Stat k="price">${n(p.price).toFixed(2)}</Stat>
            <Stat k="costs">${n(p.unit_cost).toFixed(2)}</Stat>
            <Stat k="sold">{n(p.units_sold).toLocaleString()}</Stat>
            <Stat k="takings">{money(p.revenue)}</Stat>
            <Stat k="royalties">{money(p.royalties)}</Stat>
          </div>
          <div className="dim">
            {p.maker && <>made by <Who name={p.maker} /></>}
            {(p.inventors || []).length > 0 && <> · from the work of <Whos names={p.inventors} short /></>}
            {p.contract && <> · supplies {p.contract}{p.contract_income > 0 && ` (${money(p.contract_income)})`}</>}
          </div>
        </div>
      ))}
    </div>
  );
}

const STATUS = { on_sale: ['on sale', '#8fd3a8'], development: ['in development', '#e6c846'], retired: ['retired', '#9aa3b5'] };

/** A tech company's line-up: every phone, app and service, on sale or still being built. */
export function TechProducts({ tech }) {
  const list = tech?.products || [];
  if (!list.length) return <Line dim>nothing built yet</Line>;
  const building = new Map((tech.pipeline || []).map(x => [x.product, x]));
  return (
    <div className="pcards">
      {list.map(p => {
        const [label, col] = STATUS[p.status] || [String(p.status || '').replace(/_/g, ' '), '#9aa3b5'], job = building.get(p.model);
        return (
          <div className="pcard" key={p.id}>
            <b>{p.model}</b> <span className="dim">{p.device} · {p.sort} · generation {p.generation}</span> <span className="chip" style={{ background: col, color: '#111' }}>{label}</span>
            <div className="pstats">
              <Stat k="price">{usd(p.price)}</Stat>
              <Stat k="owners">{n(p.owners).toLocaleString()}</Stat>
              {p.subscribers > 0 && <Stat k="subscribers">{n(p.subscribers).toLocaleString()}</Stat>}
              <Stat k="sold in Eden">{n(p.sold_in_eden).toLocaleString()}</Stat>
              <Stat k="exported">{n(p.exported).toLocaleString()}</Stat>
              <Stat k="takings">{money(p.revenue)}</Stat>
              <Stat k="this month">{money(p.month_revenue)}</Stat>
              <Stat k="quality">{n(p.quality).toFixed(1)}</Stat>
            </div>
            {job && <div>{job.stage}: spec <Meter v={job.spec_pct} w={70} /> {pct(job.spec_pct)} · build <Meter v={job.build_pct} w={70} /> {pct(job.build_pct)} <span className="dim">— {job.why}</span></div>}
            <div className="dim">
              {p.launched != null && p.status === 'on_sale' && <>launched {yr(p.launched)} · </>}
              squad: {(p.squad || []).length ? <Whos names={p.squad} short /> : 'nobody yet'} · {p.open_work} jobs open{p.support_waiting > 0.5 && ` · ${n(p.support_waiting).toFixed(0)} waiting on support`}
              {(p.features || []).length > 0 && <> · {p.features.map(f => (typeof f === 'string' ? f : f.name || f.title)).join(', ')}</>}
            </div>
          </div>
        );
      })}
    </div>
  );
}

/** One line for a list: what this venture sells. */
export function sellsLine(v) {
  const ps = v.tech?.products || [];
  if (ps.length) return `${ps.length} product${ps.length > 1 ? 's' : ''}: ${ps.slice(0, 3).map(p => p.model).join(', ')}${ps.length > 3 ? '…' : ''}`;
  return v.what || v.ops?.sort || v.category || '';
}
