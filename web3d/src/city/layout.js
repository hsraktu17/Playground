// The plan of the town. This is the terminal map's layout (src/tui/map.rs,
// `map_layout` and `Packer::pack`) ported to the browser, so both draw the same
// town: Buda quarters west of the Danube, Pest east of it, the square on the
// Pest bank with the Grand Ring round it, a road and a bridge between each row
// of quarters, side roads between neighbours, lanes between terraces.
//
// It is worked out on the terminal's grid of cells and then turned into world
// units: one column is SX wide, one row SZ deep.

export const SX = 32 / 22, SZ = 4.5;
const TW = 22, TH = 5, CW = 22, CH = 5, BAND = 4, VROAD = 6, PLAZA = 7, AIRPORT_W = 96;
const RINGC = 6, RINGR = 2, AVW = 10, PAL_H = 6, WORKS_ROWS = 3, MAP_W = 250;
// The university is a campus, not a house: a block this deep and up to this wide at the head of its quarter.
const UNI_H = 16, UNI_W = 4 * TW, UNI_MIN = 3 * TW;
const uniOf = list => list.find(p => p.role === 'university');
const big = p => p.role === 'tech_works' && +(/staff of (\d+)/.exec(p.badge || '')?.[1] || 0) >= 100;
export const ROAD_BAND = BAND * SZ;
const OUT_OF_TOWN = { airport: 'airport', power: 'east', water: 'upstream', sewer: 'downstream', waste: 'landfill', cemetery: 'graveyard', railway: 'railway', hut: 'mountain', cablecar: 'mountain', ski: 'mountain' };
/** The mountains west of Buda: each peak (offset from the town's west edge and middle), and the trail that climbs it. */
const PEAKS = [
  { name: 'Normafa', trail: 'Normafa Loop', dx: -260, dz: -60, h: 64, r: 95 },
  { name: 'János Hill', trail: 'János Hill Lookout', dx: -350, dz: 170, h: 92, r: 125 },
  { name: 'Hármashatár Hill', trail: 'Hármashatár Ridge', dx: -330, dz: -300, h: 84, r: 125 },
  { name: 'Pilis', trail: 'Pilis Summit Trail', dx: -560, dz: -40, h: 172, r: 220 },
  { name: 'Dobogókő', trail: 'Dobogókő Crossing', dx: -620, dz: 330, h: 150, r: 200 },
];

const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
const cdiv = (a, b) => Math.ceil(a / Math.max(1, b));
const sub = (a, b) => Math.max(0, a - b);
const isWorks = d => (d >= 7 && d <= 9) || (d >= 15 && d <= 18);
const airportH = p => 16 + 6 * clamp(p.airport?.runways || 1, 1, 6);

/** Lays the quarters `ds` out along one bank from (x0, y0), `bw` wide, in rows stacked down the bank. */
function pack(pk, out, ds, x0, bw, y0, bank) {
  const { blocks, perRow, squareH } = pk;
  const D = b => blocks[b][0], N = b => blocks[b][1].length;
  const size = d => (isWorks(d) ? [CW, CH] : [TW, TH]);
  const airports = b => (D(b) !== 6 ? [] : blocks[b][1].filter(p => p.role === 'airport'));
  const gap = b => (D(b) === 4 ? AVW : VROAD);   // City Park sits at the end of the avenue
  const campus = b => D(b) === 2 && uniOf(blocks[b][1]);
  const minW = b => (D(b) === 0 ? perRow * TW + 2 + RINGC : campus(b) ? UNI_MIN + 2 : size(D(b))[0] + 2);
  const widthOf = (b, c) => (D(b) === 0 ? minW(b) : Math.max(minW(b), c * size(D(b))[0] + 2));
  const heightOf = (b, c) => {
    const d = D(b), n = N(b), ch = size(d)[1], ap = airports(b);
    if (d === 0) return squareH;
    if (ap.length) return 3 + ap.reduce((s, p) => s + airportH(p) + 1, 0) + (n - ap.length) * (ch + 1);
    if (d === 11 && blocks[b][1].some(p => p.role === 'palace')) return 3 + PAL_H + 1 + cdiv(n, c) * (ch + 1);
    if (campus(b)) return 3 + UNI_H + 1 + cdiv(n - 1, c) * (ch + 1);
    return 3 + cdiv(n, c) * (ch + 1);
  };

  const chunks = [];
  let cur = [], used = 0;
  for (const b of ds.filter(b => N(b) > 0)) {
    const need = minW(b) + (cur.length ? gap(b) : 0);
    if (cur.length && used + need > bw) { chunks.push(cur); cur = []; used = 0; }
    used += minW(b) + (cur.length ? gap(b) : 0);
    cur.push(b);
  }
  if (cur.length) chunks.push(cur);

  // Give columns, one at a time, to whichever quarter is tallest, so the quarters in a row come out about the same height.
  const layoutRow = row => {
    const gaps = row.slice(1).reduce((s, b) => s + gap(b), 0);
    const cols = row.map(b => (D(b) === 0 ? perRow : 1));
    const total = () => row.reduce((s, b, k) => s + widthOf(b, cols[k]), 0) + gaps;
    for (;;) {
      const u = total();
      let best = -1, bestH = -1;
      row.forEach((b, k) => {
        if (D(b) === 0 || airports(b).length || cols[k] >= N(b) || u + size(D(b))[0] > bw) return;
        const h = heightOf(b, cols[k]);
        if (h >= bestH) { bestH = h; best = k; }
      });
      if (best < 0) break;
      cols[best]++;
    }
    return { cols, total, height: Math.max(...row.map((b, k) => heightOf(b, cols[k]))) };
  };
  // Side by side, a wide neighbour (a campus) can squeeze a quarter of many houses into one long column, and the
  // whole row (both banks) is stretched to match, leaving bare ground. When stacking them is clearly shallower, stack.
  for (let i = 0; i < chunks.length; i++) {
    const row = chunks[i];
    if (row.length < 2 || row.some(b => D(b) === 0)) continue;
    const together = layoutRow(row).height, apart = row.reduce((s, b) => s + layoutRow([b]).height, 0);
    if (apart < together * 0.8) { chunks.splice(i, 1, ...row.map(b => [b])); i += row.length - 1; }
  }

  let y = y0, lastD = out.districts.length, lastV = out.vroads.length;
  for (const row of chunks) {
    lastD = out.districts.length; lastV = out.vroads.length;
    const { cols, total } = layoutRow(row);
    const spare = sub(bw, total());
    let x = x0, rowH = 0;
    row.forEach((b, k) => {
      const d = D(b), [cw, ch] = size(d), list = blocks[b][1], n = list.length;
      const dw = k === row.length - 1 ? sub(x0 + bw, x) : widthOf(b, cols[k]) + Math.floor(spare / row.length);
      const c = d === 0 ? Math.max(1, Math.floor(sub(dw, 2 + RINGC) / cw)) : cols[k];
      const ap = airports(b), di = out.districts.length;
      const tile = (p, tx, ty, w, h) => out.tiles.push({ p, x: tx, y: ty, w, h, di, bank });
      let dh;
      if (d === 0 && c >= perRow) {
        // The square, on the Pest riverbank: civic buildings face each other across it (the town hall
        // nearest the river), terraces of shops and cafés behind them, and the Grand Ring round the outside.
        const sides = Math.max(1, cdiv(cdiv(n, perRow), 2));
        const top = y + 2 + RINGR, innerTop = top + (sides - 1) * (TH + 1), plazaY = innerTop + TH, innerBot = plazaY + PLAZA;
        const slots = [];
        for (let s = 0; s < sides; s++) { slots.push(innerTop - s * (TH + 1)); slots.push(innerBot + s * (TH + 1)); }
        const areaW = sub(dw, 2 + RINGC), tx0 = x + 1 + Math.floor(sub(areaW, perRow * cw) / 2);
        list.forEach((p, i) => { const ty = slots[Math.floor(i / perRow)]; if (ty != null) tile(p, tx0 + (i % perRow) * cw, ty, cw, ch); });
        out.plaza = { x: x + 1, y: plazaY, w: areaW, h: PLAZA, bank };
        dh = squareH;
        out.ring = { x, y: y + 2, w: sub(dw, 1), h: sub(dh, 3), bank };
      } else if (ap.length) {
        // The airport fields: each airport is a whole complex, the full width of the quarter; anything else sits below.
        let yy = y + 2;
        const aw = Math.max(TW, Math.min(sub(dw, 2), AIRPORT_W)), ax = x + 1 + Math.floor(sub(dw, 2 + aw) / 2);
        for (const p of ap) { const h = airportH(p); tile(p, ax, yy, aw, h); yy += h + 1; }
        const rest = list.filter(p => p.role !== 'airport'), per = Math.max(1, Math.floor(sub(dw, 2) / cw));
        rest.forEach((p, i) => tile(p, x + 1 + (i % per) * cw, yy + Math.floor(i / per) * (ch + 1), cw, ch));
        dh = yy - y + 1 + cdiv(rest.length, per) * (ch + 1);
      } else {
        // Terraced: neighbours share walls; a lane between rows. Castle Hill keeps its crown for the palace.
        const uni = campus(b), rest = uni ? list.filter(p => p !== uni) : list, m = rest.length;
        const top = d === 11 && list.some(p => p.role === 'palace') ? y + 3 + PAL_H : uni ? y + 3 + UNI_H : y + 2, rws = cdiv(m, c), slack = sub(dw, 2 + Math.min(c, Math.max(m, 1)) * cw), x0t = x + 1 + Math.floor(slack / 2);
        if (uni) { const uw = Math.min(sub(dw, 2), UNI_W); tile(uni, x + 1 + Math.floor(sub(dw, 2 + uw) / 2), y + 2, uw, UNI_H); out.tiles[out.tiles.length - 1].big = true; }
        let flowRows = rws;
        if (d === 13) {
          // The Tech Park: a company that has grown past a hundred staff takes a double plot.
          let cc = 0, r = 0;
          for (const p of rest) {
            const u = Math.min(c, big(p) ? 2 : 1);
            if (cc + u > c) { cc = 0; r++; }
            tile(p, x0t + cc * cw, top + r * (ch + 1), u * cw, ch);
            cc += u;
          }
          flowRows = r + 1;
        } else rest.forEach((p, i) => {
          const cc = i % c, r = Math.floor(i / c), step = d === 3 && slack >= 4 && r % 2 === 1 ? 2 : 0;
          tile(p, x0t + cc * cw + step, top + r * (ch + 1), cw, ch);
        });
        if (d === 11 && list.some(p => p.role === 'palace')) out.castle = { x: x + 1, y: y + 2, w: sub(dw, 2), h: PAL_H, bank, di };
        dh = top - y + 1 + flowRows * (ch + 1);
      }
      out.districts.push({ d, x, y, w: dw, h: dh, bank });
      rowH = Math.max(rowH, dh);
      x += dw;
      if (k < row.length - 1) { const g = gap(row[k + 1]); out.vroads.push({ x, y0: y, y1: 0, w: g, avenue: g === AVW, bank }); x += g; }
    });
    for (const v of out.vroads.slice(lastV)) v.y1 = y + rowH;
    for (const q of out.districts.slice(lastD)) q.h = rowH;
    y += rowH;
  }
  return [y - y0, lastD, lastV];
}

/**
 * The town plan in world units.
 * cfg: { RW (half the river), QUAY, ELEV (height of each Buda quarter), DISTRICT (names), BRIDGES (names), districtOf }.
 */
export function planTown(places, cfg) {
  const { RW, QUAY, ELEV, DISTRICT, BRIDGES, districtOf } = cfg;
  const w = MAP_W, rw = clamp(Math.floor(w / 16), 6, 16);
  const groups = Array.from({ length: 19 }, () => []);
  let homes = 0;
  const outside = [];   // the public works stand out of town, each where its job puts it
  let palace = null; const chapels = [];
  for (const p of places) {
    const role = p.role === 'construction' ? p.site?.site_for || '' : p.role;   // a site stands where the building will
    if (OUT_OF_TOWN[role]) { outside.push(p); continue; }
    if (role === 'palace') { palace = p; continue; }   // the palace stands alone on the high hill behind Buda
    if (role === 'chapel') { chapels.push(p); continue; } // and the chapel beside it
    // The server says which quarter each place stands in (src/quarters.rs: the terminal map gets the same answer);
    // the rules below are only for a server too old to say.
    let d = p.quarter;
    if (d == null) {
      d = districtOf(role);
      if (role === 'park' && /Lake/.test(p.name)) d = 4;      // the park with the lake is City Park
      if (role === 'tech_works' || role === 'tech_lab') d = 13; // tech companies have their own park, out past the works
      if (d === 3) d = [3, 1, 10][homes++ % 3];               // homes take turns: villas, tenements, the hills
    }
    groups[d]?.push(p);
  }
  const rank0 = p => (p.role === 'town_hall' ? 0 : ['exchange', 'bank', 'metro', 'court'].includes(p.role) ? 1 : 2);
  groups[0].sort((a, b) => rank0(a) - rank0(b));
  if (!palace && chapels.length) { for (const c of chapels) groups[c.quarter ?? 11]?.push(c); chapels.length = 0; }   // no palace on the hill: the chapel stays in town
  groups[11].sort((a, b) => (a.role !== 'palace') - (b.role !== 'palace'));

  // Pest is sized to hold the square (with as many terraces as it takes to fit); Buda gets the rest. With the
  // East Side taking the works past the highway, Pest needs a little under half the width.
  const n0 = groups[0].length, pestMax = sub(w, rw + TW + 4);
  const sqW = s => Math.max(1, cdiv(n0, 2 * s)) * TW + 2 + RINGC;
  let sides = n0 > 6 ? 2 : 1;
  while (sqW(sides) > pestMax && sides < 8) sides++;
  const perRow = Math.max(1, cdiv(n0, 2 * sides));
  const pestW = Math.min(Math.max(sqW(sides), Math.floor(w * 48 / 100)), pestMax), budaW = sub(w, rw + pestW);
  const squareH = 4 + 2 * sides * (TH + 1) - 2 + PLAZA + 2 * RINGR;

  // Companies stand in the works quarter of their trade (the server says which): Óbuda (wheels and metal)
  // across from the Pest works (medicine), then Csepel (light and power) across from the market halls and Printers' Row.
  const blocks = groups.map((l, d) => [d, l]);

  // North to south. Each row: Buda quarters, an island, Pest quarters.
  // A fourth column: the East Side, past the M0 highway, where the business park, the Pest works and the printers
  // spread out toward the railway and the airport.
  let rows = [[[10, 2], 12, [5, 1], []], [[3, 11], null, [0], [18]], [[7], null, [13, 4], [8]], [[16], null, [15], [17]]];
  rows.push([[9], null, [6], []]);

  const pk = { blocks, perRow, squareH }, N = b => blocks[b][1].length;
  const minW = b => (blocks[b][0] === 0 ? perRow * TW + 2 + RINGC : blocks[b][0] === 2 && uniOf(blocks[b][1]) ? UNI_MIN + 2 : TW + 2);
  // Margaret Island: the river widens round it. If there is no room, its parks go to City Park instead.
  const chan = 3, islW = TW + 2, rwi = islW + 2 * chan;
  let islandBx = null;
  if (N(12) > 0) {
    const widest = list => Math.max(10, ...list.filter(b => N(b) > 0).map(minW));
    const bx = Math.min(budaW, sub(w, rwi + widest(rows[0][2])));
    if (bx >= widest(rows[0][0])) islandBx = bx;
  }
  if (islandBx == null) { blocks[4][1].push(...blocks[12][1]); blocks[12][1] = []; }

  const out = { tiles: [], districts: [], roads: [], vroads: [], plaza: null, ring: null, castle: null };
  rows = rows.filter(([b, i, p, e]) => [...b, ...(i != null ? [i] : []), ...p, ...e].some(k => N(k) > 0));
  const quay = RW + QUAY;
  // The East Side starts just past the highway (which runs HWY east of the Pest edge).
  const HWY = 105, EW = 120, ex0 = quay + sub(w, budaW + rw) * SX + HWY + 22;
  let y = 0;
  let eastUsed = 0;
  rows.forEach(([bd, isl, pd, ed], ri) => {
    const island = isl != null && N(isl) > 0 && islandBx != null;
    const bx = island ? islandBx : budaW, px0 = bx + (island ? rwi : rw);
    const stretch = [];
    const side = (ds, x0, bw, bank) => {
      const [h, ld, lv] = pack(pk, out, ds, x0, bw, y, bank);
      stretch.push([h, ld, out.districts.length, lv, out.vroads.length]);
      return h;
    };
    // Each bank is measured from its own quay, so the river keeps one width in the world.
    const hb = side(bd, 0, bx, { side: 'buda', X: c => -quay - (bx - c) * SX });
    const hi = island ? side([12], bx + chan, islW, { side: 'isle', X: c => (c - (bx + chan + islW / 2)) * SX }) : 0;
    const hp = side(pd, px0, sub(w, px0), { side: 'pest', X: c => quay + (c - px0) * SX });
    // The East Side spreads wider rather than deeper, so its row is no taller than the town beside it
    // (a deep business park would stretch the Pest quarters next to it into empty ground).
    let he = 0;
    if (ed.some(k => N(k) > 0)) {
      const want = Math.max(hb, hi, hp, 6), trial = bw => pack(pk, { tiles: [], districts: [], roads: [], vroads: [] }, ed, 0, bw, y, { side: 'east', X: c => ex0 + c * SX })[0];
      let ew = EW;
      for (const k of [1, 1.25, 1.5, 1.75, 2, 2.5, 3]) { ew = Math.round(EW * k); if (trial(ew) <= want) break; }
      he = side(ed, 0, ew, { side: 'east', X: c => ex0 + c * SX });
      eastUsed = Math.max(eastUsed, ew);
    }
    const rowH = Math.max(hb, hi, hp, he, 6);
    // Quarters at the bottom of a shorter bank reach down to the road.
    for (const [h, d0, d1, v0, v1] of stretch) {
      if (h === 0 || h === rowH) continue;
      for (const q of out.districts.slice(d0, d1)) q.h = y + rowH - q.y;
      for (const v of out.vroads.slice(v0, v1)) v.y1 = y + rowH;
    }
    y += rowH;
    if (ri + 1 < rows.length) { out.roads.push({ y, h: BAND, n: ri }); y += BAND; }
  });

  // ───── out of cells, into the world
  const P = { lots: [], districts: [], avenues: [], roads: [], plaza: null, isle: null, castle: null };
  const Z = r => r * SZ;
  const xw = -quay - budaW * SX, xe = quay + sub(w, budaW + rw) * SX;
  const dists = out.districts.map(q => {
    const x0 = q.bank.X(q.x), x1 = q.bank.X(q.x + q.w);
    if (q.d === 12) return (P.isle = { d: 12, name: DISTRICT[12], side: 'isle', x0: -19, x1: 19, z0: Z(q.y) + 6, z1: Z(q.y + q.h) - 6, elev: 0.8 });
    return { d: q.d, name: DISTRICT[q.d], side: q.bank.side, x0, x1, z0: Z(q.y), z1: Z(q.y + q.h), elev: q.bank.side === 'buda' ? ELEV[q.d] ?? 2 : 0 };
  });
  P.districts = dists;
  for (const t of out.tiles) {
    const dist = dists[t.di];
    let x = t.bank.X(t.x + t.w / 2), z = Z(t.y + t.h / 2), lw = t.w * SX, ld = t.h * SZ;
    // The palace stands on the crown of Castle Hill, not in the terrace below it.
    if (t.p.role === 'palace' && out.castle && out.castle.di === t.di) {
      const c = out.castle; lw = Math.min(c.w, 2 * TW) * SX; ld = c.h * SZ; x = c.bank.X(c.x + c.w / 2); z = Z(c.y + c.h / 2);
    }
    P.lots.push({ p: t.p, x, z, w: lw, d: ld, y: dist.elev, dist });
  }
  if (out.plaza) { const s = out.plaza; P.plaza = { x: s.bank.X(s.x + s.w / 2), z: Z(s.y + s.h / 2), w: s.w * SX, d: s.h * SZ }; }

  const road = (ax, az, bx, bz, width, kind) => P.roads.push({ ax, az, bx, bz, w: width, kind });
  // The cross-town roads, each with its bridge.
  // East of the town the avenues carry on over the highway and through the East Side.
  const eastX1 = eastUsed ? ex0 + eastUsed * SX : 0;
  P.east = eastUsed ? { x0: ex0, x1: eastX1 } : null;
  for (const r of out.roads) {
    const z = Z(r.y + r.h / 2);
    P.avenues.push({ z, name: BRIDGES[r.n] || 'Bridge' });
    road(xw - 30, z, -quay, z, r.h * SZ - 4, 'main');
    road(quay, z, eastUsed ? eastX1 + 10 : xe + 30, z, r.h * SZ - 4, 'main');
  }
  // Side roads between neighbouring quarters; the widest is the tree-lined avenue out to City Park.
  for (const v of out.vroads) { const x = v.bank.X(v.x + v.w / 2); road(x, Z(v.y0), x, Z(v.y1), v.w * SX - 1.5, v.avenue ? 'avenue' : 'side'); }
  // The Grand Ring round the square: north arm, east arm, south arm, both ends meeting the quay.
  if (out.ring) {
    const g = out.ring, x1 = g.bank.X(g.x + g.w - RINGC / 2), zn = Z(g.y + RINGR / 2), zs = Z(g.y + g.h - RINGR / 2), wide = RINGR * SZ - 1;
    road(quay, zn, x1 + wide / 2, zn, wide, 'ring'); road(x1, zn, x1, zs, wide, 'ring'); road(quay, zs, x1 + wide / 2, zs, wide, 'ring');
  }
  // Lanes: one behind every terrace, the width of its quarter.
  out.districts.forEach((q, di) => {
    if ([4, 6, 12].includes(q.d)) return;
    const mine = out.tiles.filter(t => t.di === di && !t.big && !(t.p.role === 'palace' && out.castle?.di === di));
    for (const yb of [...new Set(mine.map(t => t.y + t.h))]) {
      if (out.plaza && q.d === 0 && yb >= out.plaza.y && yb < out.plaza.y + out.plaza.h) continue;   // that row faces the square itself
      const xs = mine.filter(t => t.y + t.h === yb), a = Math.min(...xs.map(t => t.x)), b = Math.max(...xs.map(t => t.x + t.w));
      road(q.bank.X(Math.max(q.x, a - 1)), Z(yb + 0.5), q.bank.X(Math.min(q.x + q.w, b + 1)), Z(yb + 0.5), SZ - 1, 'lane');
    }
  });

  P.z1 = Z(y); P.xw = xw; P.xe = xe;
  // Out of town: the waterworks upstream on the Buda bank, the sewage works downstream on the Pest bank,
  // the power station in the fields beyond the eastern edge, each at the end of its own road.
  const lastZ = P.avenues.length ? P.avenues[P.avenues.length - 1].z : P.z1 / 2, outDist = { d: 14, name: 'PUBLIC WORKS', side: 'out', elev: 0 };
  // The M0 highway runs north–south past the eastern edge of town, with slip roads onto the first and last avenues.
  // The mountains: peaks rising west of Buda, a trailhead at the end of the middle avenue, and a marked trail
  // winding up to each summit (a few switchbacks, so it reads as a path on the hillside).
  {
    const midA = P.avenues.length ? P.avenues[Math.floor(P.avenues.length / 2)].z : P.z1 / 2, cz = P.z1 / 2;
    const head = { x: xw - 165, z: midA };
    const peaks = PEAKS.map(k => ({ ...k, x: xw + k.dx, z: cz + k.dz }));
    const trails = peaks.map((k, i) => {
      const pts = [[head.x, head.z]], n = 3 + Math.round(Math.hypot(k.x - head.x, k.z - head.z) / 140);
      for (let s = 1; s < n; s++) { const u = s / n, side = (s % 2 ? 1 : -1) * (8 + 5 * ((i + s) % 3)); const dx = k.x - head.x, dz = k.z - head.z, L = Math.hypot(dx, dz) || 1; pts.push([head.x + dx * u - dz / L * side, head.z + dz * u + dx / L * side]); }
      pts.push([k.x, k.z]);
      return { name: k.trail, peak: k.name, pts };
    });
    P.mountains = { head, peaks, trails };
    road(xw - 30, midA, head.x, midA, 6, 'side');
  }
  const hx = xe + HWY, firstZ = P.avenues.length ? P.avenues[0].z : P.z1 / 2;
  P.highway = { x: hx, z0: -220, z1: P.z1 + 220, w: 16 };
  road(hx, -220, hx, P.z1 + 220, 16, 'highway');
  road(xe + 30, firstZ, hx, firstZ, 9, 'main');
  // The railway runs north–south just east of the East Side (or out past the highway when there is none).
  const TX = Math.max(hx + 138, eastX1 + 40);
  // The airport: out on the flat fields east of the railway, well clear of the houses, reached by carrying the
  // station road on over the level crossing. Each airport is a whole complex; a second one lies beside the first.
  {
    const aps = outside.filter(p => (p.role === 'construction' ? p.site?.site_for : p.role) === 'airport');
    if (aps.length) {
      const mid = P.avenues.length ? P.avenues[Math.floor(P.avenues.length / 2)].z : P.z1 / 2, tx = TX, x0 = tx + 200, w = AIRPORT_W * SX;
      let z = mid + 40;
      for (const p of aps) { const d = airportH(p) * SZ; P.lots.push({ p, x: x0 + w / 2, z: z + d / 2, w, d, y: 0, dist: { d: 6, name: 'AIRPORT FIELDS', side: 'out', elev: 0 }, out: true }); z += d + 24; }
      road(hx, mid, x0 - 8, mid, 9, 'main');
      road(x0 - 8, mid, x0 - 8, z - 24, 9, 'main');
      P.airfield = { x0, x1: x0 + w, z0: mid, z1: z };
    }
  }
  for (const p of outside) {
    const kind = OUT_OF_TOWN[p.role === 'construction' ? p.site?.site_for : p.role];
    if (kind === 'airport') continue;
    // The cemetery: out past the last houses on the Buda side, quiet among the trees, at the end of its own lane.
    if (kind === 'graveyard') { const lz = P.avenues.length ? P.avenues[P.avenues.length - 1].z : P.z1 / 2, x = xw - 80, z = lz + 40; P.lots.push({ p, x, z, w: 46, d: 36, y: 0, dist: { d: 10, name: 'BUDA HILLS', side: 'buda', elev: 0 }, out: true }); road(xw - 30, lz, x, lz, 7, 'side'); road(x, lz, x, z - 18, 6, 'side'); continue; }
    // The railway: a double track running north–south past the M0, Eden Keleti station beside it, and the
    // station road from the highway crossing the tracks at a level crossing.
    if (kind === 'railway') {
      const mid = P.avenues.length ? P.avenues[Math.floor(P.avenues.length / 2)].z : P.z1 / 2, tx = TX;
      P.rail = { x: tx, z0: -260, z1: P.z1 + 260, crossZ: mid, platZ: mid + 40 };
      P.lots.push({ p, x: tx + 26, z: mid + 40, w: 26, d: 56, y: 0, dist: outDist, out: true });
      road(hx, mid, tx + 12, mid, 9, 'main'); road(tx + 12, mid, tx + 12, mid + 13, 7, 'side');
      continue;
    }
    // In the mountains: the trail hut at the trailhead, the cable car's valley station below Pilis, the ski lodge under Normafa.
    if (kind === 'mountain') {
      const M = P.mountains, Pk = n => M.peaks.find(k => k.name === n);
      const at = p.role === 'hut' ? { x: M.head.x - 22, z: M.head.z + 26 } : p.role === 'cablecar' ? { x: Pk('Pilis').x + 175, z: Pk('Pilis').z + 10 } : { x: Pk('Normafa').x + 20, z: Pk('Normafa').z - 90 };
      P.lots.push({ p, x: at.x, z: at.z, w: 30, d: 24, y: 0, dist: { d: 10, name: 'BUDA HILLS', side: 'buda', elev: 0 }, out: true });
      if (p.role === 'cablecar') M.cable = { x: at.x, z: at.z, to: Pk('Pilis') };
      if (p.role === 'ski') M.ski = { x: at.x, z: at.z, from: Pk('Normafa') };
      continue;
    }
    if (kind === 'landfill') { const x = hx + 58, z = P.z1 + 70; P.lots.push({ p, x, z, w: 64, d: 46, y: 0, dist: outDist, out: true }); road(hx, z, x - 30, z, 8, 'side'); continue; }
    if (kind === 'upstream') { const x = -(quay + 46); P.lots.push({ p, x, z: -92, w: 46, d: 32, y: 0, dist: outDist, out: true }); road(x, -74, x, 0, 7, 'side'); }
    else if (kind === 'downstream') { const x = quay + 46; P.lots.push({ p, x, z: P.z1 + 96, w: 46, d: 32, y: 0, dist: outDist, out: true }); road(x, P.z1, x, P.z1 + 78, 7, 'side'); }
    else { const x = eastUsed ? TX + 80 : xe + 150; P.lots.push({ p, x, z: lastZ + 30, w: 60, d: 38, y: 0, dist: outDist, out: true }); road(xe + 30, lastZ, x + 34, lastZ, 9, 'main'); }
  }
  P.gellert = { x: -(quay + 58), z: P.z1 + 100, h: 42, r: 92 };   // the rock south of the castle
  // The Royal Palace crowns the high hill behind Buda, looking down over the town and the river, with its own road up.
  if (palace) {
    const castle = P.districts.find(q => q.d === 11) || P.districts.find(q => q.side === 'buda'), cz = castle ? (castle.z0 + castle.z1) / 2 : P.z1 / 3;
    const x = xw - 95, az = P.avenues.length ? P.avenues.reduce((m, a) => (Math.abs(a.z - cz) < Math.abs(m.z - cz) ? a : m)).z : cz;
    P.lots.push({ p: palace, x, z: cz, w: 64, d: 40, y: 0, dist: castle || { d: 11, name: 'CASTLE HILL', side: 'buda', elev: 0 }, out: true, crown: true });
    road(xw - 30, az, x + 20, az, 8, 'avenue');
    if (Math.abs(az - cz) > 24) road(x + 20, az, x + 20, cz + (az > cz ? 22 : -22), 7, 'avenue');
    // The chapel stands just below the palace on the same hilltop, a short walk down its own lane.
    chapels.forEach((c, i) => {
      const s = az > cz ? -1 : 1, z = cz + s * (46 + i * 32);
      P.lots.push({ p: c, x: x - 6, z, w: 30, d: 26, y: 0, dist: castle || { d: 11, name: 'CASTLE HILL', side: 'buda', elev: 0 }, out: true });
      road(x + 20, cz + s * 20, x + 20, z, 6, 'side');
    });
  }
  return P;
}
