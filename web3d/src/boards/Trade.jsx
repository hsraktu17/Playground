import { useState } from 'react';
import { useApi } from '../api.js';
import * as K from '../kinds.js';
import { Bars, Card, H, KindFeed, Kpis, Line, Spark, money, n, usd, yr } from '../ui/bits.jsx';
import { Loading } from './Boards.jsx';

const OUT = '#8fd3a8', IN = '#7fb8ff';

/** The Port of Eden's books: every export and import, by item, firm, partner port and day. */
export function Trade() {
  const t = useApi('/trade', 8000);
  const [show, setShow] = useState('all');
  if (!t) return <Loading />;
  const p = t.port || {};
  const days = t.days || [];
  const last30 = days.slice(-30);
  const sum = (rows, k) => rows.reduce((a, d) => a + n(d[k]), 0);
  const ex30 = sum(last30, 'exports'), im30 = sum(last30, 'imports'), bal = ex30 - im30;
  const ships = (t.shipments || []).filter(s => show === 'all' || s.dir === show);
  if (p.stage !== 'open' && !(t.exports || []).length) {
    return (
      <div className="board">
        <Kpis items={[
          { label: 'port', value: p.stage === 'building' ? `${Math.round(n(p.built_pct) * 100)}% built` : 'not yet', note: p.stage === 'building' ? `since ${yr(p.started)}` : `needs ${p.starts_at_population} people and the railway`, color: IN },
          { label: 'cost', value: money(p.cost), note: 'paid by Town Hall' },
        ]} />
        <Card title="⚓ Trade">
          <Line dim>No ships yet. Once the Port of Eden opens, every load that goes out or comes in is listed here: what it was, who made it, where it went, and what it was worth.</Line>
          {p.stage === 'building' && <Line>The harbour is {Math.round(n(p.built_pct) * 100)}% built.</Line>}
        </Card>
      </div>
    );
  }
  return (
    <div className="board">
      <Kpis items={[
        { label: 'exports · 30 days', value: money(ex30), note: `${usd(p.exports_total)} all time`, color: OUT },
        { label: 'imports · 30 days', value: money(im30), note: `${usd(p.imports_total)} all time`, color: IN },
        { label: 'trade balance', value: (bal >= 0 ? '+' : '') + money(bal), note: bal >= 0 ? 'surplus' : 'deficit', color: bal >= 0 ? OUT : '#ff8a7a' },
        { label: 'ships today', value: p.storm_today ? '⛈ storm' : n(p.ships_today), note: `${n(p.ships_total).toLocaleString()} so far${p.cruise_today ? ' · cruise ship in' : ''}`, color: '#ffd27a' },
        { label: 'port taxes', value: money(p.dues_total), note: `${usd(p.dues_today)} today · to Town Hall`, color: '#c9a3ff' },
      ]} />
      <div className="board-cols three">
        <Card title={`📦 Exports · ${(t.exports || []).length} products`} className="scroll">
          <Line dim>Eden-made goods sold abroad, biggest first.</Line>
          {(t.exports || []).map(l => (
            <div key={l.item} className="proj">
              <b style={{ color: OUT }}>{l.item}</b> <span className="dim">{l.firm}</span>
              <div>{usd(l.value)} <span className="dim">· {n(l.units).toLocaleString()} units in {l.loads} loads · last {yr(l.last)}</span></div>
              <div className="dim">to {(l.partners || []).map(([k, v]) => `${k} (${v})`).join(', ')}</div>
            </div>
          ))}
          {!(t.exports || []).length && <Line dim>Nothing shipped out yet.</Line>}
        </Card>
        <Card title={`🚢 Imports · ${(t.imports || []).length} cargoes`} className="scroll">
          <Line dim>What the ships bring in, biggest first.</Line>
          {(t.imports || []).map(l => (
            <div key={l.item} className="proj">
              <b style={{ color: IN }}>{l.item}</b> <span className="dim">{l.firm}</span>
              <div>{usd(l.value)} <span className="dim">· {n(l.units).toLocaleString()} in {l.loads} loads · last {yr(l.last)}</span></div>
              <div className="dim">from {(l.partners || []).map(([k, v]) => `${k} (${v})`).join(', ')}</div>
            </div>
          ))}
          {!(t.imports || []).length && <Line dim>Nothing landed yet.</Line>}
          {n(p.food_prices) !== 0 && <Line c={IN}>Imported food keeps supermarket prices {Math.round(-n(p.food_prices) * 100)}% lower.</Line>}
        </Card>
        <div className="board-side">
          <Card title="📈 Day by day">
            <H note="exports">Out</H><Spark vals={days.map(d => d.exports)} color={OUT} w={260} h={34} />
            <H note="imports">In</H><Spark vals={days.map(d => d.imports)} color={IN} w={260} h={34} />
            <H note="ships">Ships</H><Spark vals={days.map(d => d.ships)} color="#ffd27a" w={260} h={24} />
            <H note={`${p.berthed || 0} ships at the quay overnight · ${p.at_anchor || 0} at anchor`}>Port taxes & fees</H>
            {(p.taxes || []).map(x => <Line key={x.kind}>{x.kind} <span className="dim">· {usd(x.today)} today · {usd(x.total)} all time</span></Line>)}
            {p.rates && <Line dim>Rates: {usd(p.rates.harbour_dues)} per ship that calls · {usd(p.rates.berth_fee)} a night at the quay · {usd(p.rates.anchorage_fee)} a night at anchor · {Math.round(p.rates.export_customs * 100)}% on exports · {Math.round(p.rates.import_duty * 100)}% on imports</Line>}
            <H>Biggest exporters</H>
            <Bars rows={(t.exporters || []).map(([k, v]) => [k, v, OUT])} fmt={money} />
            <H>Imports by kind</H>
            <Bars rows={(t.import_kinds || []).sort((a, b) => b[1] - a[1]).map(([k, v]) => [k, v, IN])} fmt={money} />
            <H>Trading partners (recent loads)</H>
            <Bars rows={(t.partners || []).map(r => [r.port, r.exports + r.imports, '#c9a3ff']).sort((a, b) => b[1] - a[1]).slice(0, 12)} fmt={money} />
          </Card>
          <Card title={`🌾 Farms · ${(t.farms?.list || []).length}`} className="scroll">
            {!(t.farms?.list || []).length && <Line dim>No farms yet — any resident with {'$'}{Math.round(t.farms?.smallholding_from ?? 3000).toLocaleString()} saved can buy a smallholding north of town; Eden's first homestead starts in the town's first days.</Line>}
            {t.farms?.drought && <Line c="#ff8a7a">A dry summer is cutting this year's harvests.</Line>}
            {(t.farms?.list || []).map(f => (
              <div key={f.id} className="proj">
                <b>{f.name}</b> <span className="dim">{f.crop} · {f.acres} acres · {f.owner} · {f.hands} hands</span>
                <div className="dim">{f.stage}{f.stage === 'growing' ? ` (${Math.round(f.growth * 100)}%)` : ''} · {Math.round(f.harvested).toLocaleString()} {f.unit} harvested · {Math.round(f.stock).toLocaleString()} in store · {Math.round(f.exported).toLocaleString()} exported · {usd(f.revenue)} earned</div>
              </div>
            ))}
            {n(t.farms?.food_prices) !== 0 && <Line c={OUT}>Home-grown food keeps shop prices {Math.round(-n(t.farms.food_prices) * 100)}% lower.</Line>}
          </Card>
          <Card title="🧾 Latest shipments" className="scroll grow">
            <div className="seg dept">
              {[['all', 'All'], ['out', 'Out'], ['in', 'In']].map(([k, label]) => <button key={k} className={show === k ? 'on' : ''} onClick={() => setShow(k)}>{label}</button>)}
            </div>
            {ships.slice(0, 80).map((s, i) => (
              <Line key={i} c={s.dir === 'out' ? OUT : IN}>
                {s.dir === 'out' ? '↗' : '↘'} {s.units.toLocaleString()} {s.unit} of {s.item} <span className="dim">· {usd(s.value)} · {s.dir === 'out' ? `${s.firm} → ${s.partner}` : `${s.partner} →`} · {s.ship} · {yr(s.year)}</span>
              </Line>
            ))}
          </Card>
          <KindFeed kinds={K.TRANSIT.filter(k => k.startsWith('port') || k === 'ship_arrived' || k === 'cruise_ship')} title="Port news" />
        </div>
      </div>
    </div>
  );
}
