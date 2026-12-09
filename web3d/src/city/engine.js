// The city itself: the plan of the town and every mesh in it, built with
// plain three.js. React mounts the group this module returns and drives it
// through the functions exported at the bottom.
import * as THREE from 'three';
import { planTown, ROAD_BAND } from './layout.js';
import { mergeGeometries } from 'three/examples/jsm/utils/BufferGeometryUtils.js';

// ───────────────────────── helpers
const hash = (a, b = 0) => { let x = Math.imul(a ^ 0x9e3779b9, 0x85ebca6b) ^ Math.imul(b + 0x7f4a7c15, 0xc2b2ae35); x ^= x >>> 15; x = Math.imul(x, 0x2c1b3c6d); x ^= x >>> 12; return (x >>> 0) / 4294967296; };
const lerp = (a, b, t) => a + (b - a) * t;
const clamp = (v, a, b) => Math.max(a, Math.min(b, v));
const smooth = t => { t = clamp(t, 0, 1); return t * t * (3 - 2 * t); };
const noise = (x, z) => { const ix = Math.floor(x), iz = Math.floor(z), fx = smooth(x - ix), fz = smooth(z - iz); const g = (a, b) => hash(a * 73 + 11, b * 91 + 7); return lerp(lerp(g(ix, iz), g(ix + 1, iz), fx), lerp(g(ix, iz + 1), g(ix + 1, iz + 1), fx), fz); };
const money = v => { const a = Math.abs(v), s = v < 0 ? '-' : ''; return s + '$' + (a >= 1e6 ? (a / 1e6).toFixed(1) + 'M' : a >= 1e3 ? (a / 1e3).toFixed(1) + 'k' : a.toFixed(0)); };
const esc = s => String(s ?? '').replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));

// ───────────────────────── the look of Budapest
const PLASTER = [0xe2c48a, 0xd8b478, 0xecdebe, 0xceac7a, 0xe4d0a0, 0xc6a474, 0xeacf8c, 0xd6c29c];
const TERRACOTTA = 0x9c4e38, SLATE = 0x5c606c, LIME = 0xe8e2d2, COPPER = 0x63a488, RED_ROOF = 0x84383a, IRON = 0x565a64;
const ROLE_TAG = { town_hall: 'Parliament · Town Hall', palace: 'Royal Palace', cruise: 'River cruise', court: 'Court', police: 'Police', jail: 'Jail', rehab: 'Rehab', exchange: 'Exchange', bank: 'Bank', hospital: 'Hospital', chapel: 'Church', shop: 'Grocer', cafe: 'Café', pub: 'Pub', restaurant: 'Restaurant', school: 'School', university: 'University', lab: 'Lab', tech_lab: 'Tech lab', home: 'Homes', park: 'Park', sports: 'Sports ground', cemetery: 'Cemetery', depot: 'Bus depot', power: 'Power station', water: 'Waterworks', sewer: 'Sewage works', waste: 'Waste depot', fire: 'Fire station', railway: 'Railway station', hut: 'Trail hut', cablecar: 'Cable car', ski: 'Ski slopes', baths: 'Thermal baths', museum: 'Museum', market: 'Promenade market', metro: 'Metro', airport: 'Airport', construction: 'Building site', tech_works: 'Tech company', hotel: 'Hotel', attraction: 'Attraction', factory: 'Factory', carworks: 'Car works', showroom: 'Car showroom', store: 'Store', transit: 'Transit', venture: 'Venture', estate: 'Private estate', mill: 'Workshop', company: 'Company', office: 'Office' };
const ROLE_COL = { town_hall: 0x84383a, palace: 0x63a488, court: 0x5f508c, police: 0x3c64b4, jail: 0x505058, rehab: 0x3c7850, exchange: 0xd2af3c, bank: 0x286442, hospital: 0xcd3737, chapel: 0xd07436, school: 0xa53e2a, university: 0x5c2020, lab: 0x3c84a2, tech_lab: 0x3c84a2, depot: 0xe8c040, power: 0xf0c832, water: 0x3c8cd2, sewer: 0x6a7a52, waste: 0x4f7a3a, fire: 0xd23a2a, railway: 0x8a5a3c, hut: 0x8a5a32, cablecar: 0xd23a2a, ski: 0x5a8ad2, baths: 0xe8c45a, museum: 0xd8d2c2, market: 0x2e8a57, metro: 0x3c64d2, airport: 0x3c78be, tech_works: 0x00c8aa, hotel: 0x96283c, attraction: 0xe65a8c, factory: 0x503c32, carworks: 0xa83c34, showroom: 0x3c78c8, store: 0xaa3c6e, venture: 0x6e50aa, estate: 0x783228, park: 0x348040, sports: 0x3c9646, cemetery: 0x526252, cruise: 0x286ebe };
const LANDMARK = new Set(['town_hall', 'palace', 'chapel', 'bank', 'exchange', 'court', 'university', 'hospital', 'airport', 'hotel', 'metro', 'attraction', 'park', 'sports', 'cruise', 'tech_works', 'power', 'water', 'sewer', 'railway', 'baths', 'museum', 'cablecar', 'ski', 'market', 'carworks', 'showroom']);
const DISTRICT = ["FOUNDERS' SQUARE", 'PEST TENEMENTS', 'UNIVERSITY QUARTER', 'BUDA VILLAS', 'CITY PARK', 'CIVIC QUARTER', 'AIRPORT FIELDS', 'ÓBUDA WORKS', 'PEST WORKS', 'CANAL YARDS', 'BUDA HILLS', 'CASTLE HILL', 'MARGARET ISLAND', 'TECH PARK', 'PUBLIC WORKS', 'MARKET HALLS', 'CSEPEL WORKS', "PRINTERS' ROW", 'BUSINESS PARK'];
const BRIDGES = ['Margaret Bridge', 'Chain Bridge', 'Elisabeth Bridge', 'Liberty Bridge', 'Petőfi Bridge', 'Rákóczi Bridge', 'Árpád Bridge', 'Megyeri Bridge', 'Rail Bridge', 'Csepel Bridge', 'Harbour Bridge', 'Southern Bridge'];
const districtOf = r => ({ town_hall: 0, court: 0, exchange: 0, bank: 0, metro: 0, shop: 0, cafe: 0, pub: 0, restaurant: 0, store: 0, palace: 11, chapel: 11, hotel: 11, school: 2, university: 2, lab: 2, tech_lab: 2, tech_works: 2, home: 3, park: 12, sports: 12, cruise: 12, cemetery: 10, estate: 10, attraction: 4, police: 5, jail: 5, rehab: 5, hospital: 5, office: 5, venture: 5, fire: 5, depot: 9, mill: 9, power: 9, water: 9, sewer: 9, airport: 6, railway: 6, hut: 10, cablecar: 10, ski: 10, baths: 4, museum: 11, market: 0, factory: 8, carworks: 8, showroom: 0, transit: 8 }[r] ?? 7);

export function overviewPlan(places) {
  return { ...planTown(places, { RW, QUAY, ELEV, DISTRICT, BRIDGES, districtOf }), riverHalfWidth: RW };
}


// How big a tech company has grown, from its head count: 0–3 a garage, then a step every few hires.
export const staffOf = p => +(/staff of (\d+)/.exec(p.badge || '')?.[1] || 0);
const techStage = p => { const n = staffOf(p); return n ? Math.floor(Math.sqrt(n) * 1.5) : 5; };

// ───────────────────────── the plan of the town (the terminal map's own layout: see layout.js)
const RW = 46, QUAY = 12, AVE = ROAD_BAND, LOT_D = 27;
const ELEV = { 11: 15, 10: 20, 3: 10, 2: 5, 7: 2.5, 9: 1, 16: 1.5 };

// Textures: a wall of windows (multiplied by the plaster colour) and which of them are lit at night.
function windowTextures() {
  const mk = () => { const c = document.createElement('canvas'); c.width = c.height = 256; return c; };
  const a = mk(), b = mk(), ca = a.getContext('2d'), cb = b.getContext('2d');
  ca.fillStyle = '#fff'; ca.fillRect(0, 0, 256, 256); cb.fillStyle = '#000'; cb.fillRect(0, 0, 256, 256);
  for (let r = 0; r < 8; r++) for (let c = 0; c < 8; c++) {
    const x = c * 32 + 10, y = r * 32 + 8;
    ca.fillStyle = '#d9d2c4'; ca.fillRect(x - 2, y - 2, 16, 22);
    ca.fillStyle = hash(r, c) > 0.5 ? '#56606e' : '#65707c'; ca.fillRect(x, y, 12, 18);
    ca.fillStyle = 'rgba(0,0,0,.08)'; ca.fillRect(0, r * 32 + 30, 256, 2);
    if (hash(r * 7 + 3, c * 5 + 1) < 0.55) { cb.fillStyle = hash(c, r) > 0.3 ? '#fff' : '#9a9a9a'; cb.fillRect(x, y, 12, 18); }
  }
  return [a, b].map(c => { const t = new THREE.CanvasTexture(c); t.wrapS = t.wrapT = THREE.RepeatWrapping; t.anisotropy = 8; return t; });
}
const [WIN, WIN_LIT] = windowTextures(); WIN.colorSpace = THREE.SRGBColorSpace;
const flatMats = new Map();
const flat = (color, extra) => { const k = color + JSON.stringify(extra || ''); if (!flatMats.has(k)) flatMats.set(k, new THREE.MeshStandardMaterial({ color, roughness: 0.9, ...extra })); return flatMats.get(k); };

// A box whose side faces carry windows at a true scale: one bay per 3 units, one storey per 3.4.
function windowBox(w, h, d) {
  const g = new THREE.BoxGeometry(w, h, d), uv = g.attributes.uv, dims = [[d, h], [d, h], null, null, [w, h], [w, h]];
  for (let f = 0; f < 6; f++) for (let i = 0; i < 4; i++) {
    const k = f * 4 + i;
    if (!dims[f]) uv.setXY(k, 0.001, 0.999);
    else uv.setXY(k, uv.getX(k) * Math.max(1, Math.round(dims[f][0] / 3)) / 8, uv.getY(k) * Math.max(1, Math.round(dims[f][1] / 3.4)) / 8);
  }
  return g;
}
function prism(w, d, rise) {   // a pitched roof, ridge along x
  const x = w / 2, z = d / 2, v = [[-x, 0, z], [x, 0, z], [x, rise, 0], [-x, rise, 0], [x, 0, -z], [-x, 0, -z]];
  const f = [0, 1, 2, 0, 2, 3, 4, 5, 3, 4, 3, 2, 0, 3, 5, 1, 4, 2];
  const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(f.flatMap(i => v[i]), 3)); g.computeVertexNormals(); return g;
}
const hip = (w, d, rise) => { const g = new THREE.ConeGeometry(Math.SQRT1_2, rise, 4, 1); g.rotateY(Math.PI / 4); g.scale(w, 1, d); g.translate(0, rise / 2, 0); return g; };


// ───────────────────────── the land around Eden
// Only what the town has really built is drawn; around it is open land and the rock of Gellért Hill.
function oldTown(box, add) {
  const G = P.gellert;
  const part = (geo, color, x, y, z, extra) => { const m = add(new THREE.Mesh(geo, flat(color, extra))); m.position.set(x, y, z); return m; };
  // Gellért Hill: the Citadella on the crown and the Liberty Statue holding her palm leaf to the sky.
  {
    const y = ground(G.x, G.z) - 1;
    // Lowest ground under a footprint, so walls run down the slope instead of hanging in the air.
    const low = (cx, cz, w, d) => Math.min(...[-1, 0, 1].flatMap(i => [-1, 0, 1].map(j => ground(cx + i * w / 2, cz + j * d / 2)))) - 0.5;
    const cy = low(G.x - 16, G.z + 4, 40, 15);
    box(40, y + 4.5 - cy, 15, 0xcbc4b2, G.x - 16, cy, G.z + 4); box(42, 0.8, 17, 0xb8b09c, G.x - 16, y + 4.5, G.z + 4);
    const sy = low(G.x + 12, G.z, 8, 8);
    box(4.5, 15 + y - sy, 4.5, 0xe6e0d0, G.x + 12, sy, G.z); box(8, 2 + y - sy, 8, 0xd6cfbc, G.x + 12, sy, G.z);
    part(new THREE.CylinderGeometry(0.7, 1.3, 8, 10), COPPER, G.x + 12, y + 19, G.z); part(new THREE.SphereGeometry(0.9, 10, 8), COPPER, G.x + 12, y + 23.6, G.z);
    const leaf = part(new THREE.BoxGeometry(4.4, 0.5, 1), COPPER, G.x + 12, y + 26.4, G.z); leaf.rotation.z = 0.12;
    for (const sx of [-1, 1]) part(new THREE.CylinderGeometry(0.25, 0.25, 3, 6), COPPER, G.x + 12 + sx * 0.9, y + 24.8, G.z);
    labelsStatic.push({ text: 'Gellért Hill · Liberty Statue', cls: 'land', x: G.x + 12, y: y + 31, z: G.z, r: 560 });
  }
}


// The sea itself (one wide sheet just under the river's level, so the land draws the coastline), the beaches with
// their parasols, huts and lifeguard towers, a lighthouse at the mouth of the Danube, and sailing boats offshore.
function seaAndShore(X0, X1, add, box) {
  const z0 = P.z1 + 60, z1 = P.coast + 6000;
  const tex = ripples().clone(); tex.needsUpdate = true; tex.repeat.set(90, 70);
  const sea = new THREE.Mesh(new THREE.PlaneGeometry(X1 - X0 + 8000, z1 - z0), new THREE.MeshStandardMaterial({ color: 0x2b68a2, roughness: 0.28, metalness: 0.33, transparent: true, opacity: 0.94, bumpMap: tex, bumpScale: 0.5 }));
  sea.rotation.x = -Math.PI / 2; sea.position.set((X0 + X1) / 2, -1.65, (z0 + z1) / 2); sea.receiveShadow = true; city.add(sea);
  movers.push(t => tex.offset.set(t * 0.004, t * 0.009));
  // Surf: a pale band where the waves break along the waterline.
  {
    const pos = [], idx = [];
    for (const [a, b] of [[X0, -(RW + 215)], [RW + 215, X1]]) {
      const k0 = pos.length / 3;
      for (let x = a, k = 0; x <= b; x += 6, k++) {
        const z = coastZ(x); pos.push(x, -1.55, z - 2.5, x, -1.55, z + 5);
        if (x + 6 <= b) { const q = k0 + k * 2; idx.push(q, q + 2, q + 1, q + 1, q + 2, q + 3); }
      }
    }
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setIndex(idx);
    const foam = new THREE.Mesh(g, new THREE.MeshBasicMaterial({ color: 0xeaf4f7, transparent: true, opacity: 0.55, side: THREE.DoubleSide }));
    city.add(foam); movers.push(t => { foam.material.opacity = 0.35 + 0.25 * (0.5 + 0.5 * Math.sin(t * 0.9)); });
  }
  labelsStatic.push({ text: 'The Eden Sea', cls: 'river', x: 0, y: 2, z: P.coast + 420, r: 2600 });
  labelsStatic.push({ text: 'Danube Delta', cls: 'land', x: 0, y: 4, z: P.coast - 170, r: 1200 });
  // The beaches.
  const COLS = [0xd8433a, 0xf2c14e, 0x2f7fc1, 0xf5f5f0, 0x3fa66b, 0xe8743b];
  const shade = [], huts = [];
  for (const b of P.beaches) {
    // Where the sand really meets the water: the estuary and the bluffs bend the waterline away from the
    // nominal coast, so walk inland from the sea until the ground is dry.
    const shoreAt = new Map(), zAt = x => {
      const k = Math.round(x); if (shoreAt.has(k)) return shoreAt.get(k);
      let z = coastZ(k) + 20; while (z > coastZ(k) - 600 && ground(k, z) < -1.2) z -= 3;
      shoreAt.set(k, z); return z;
    };
    const dry = (x, z) => x > X0 + 8 && x < X1 - 8 && ground(x, z) > -0.6;   // on the land, never past its edge
    for (let x = b.x - b.half + 20; x < b.x + b.half - 20; x += 9) {
      for (const [row, back] of [[0, 22], [1, 36], [2, 52]]) {
        if (hash(Math.round(x), row + 7) < 0.3) continue;
        const xx = x + (row % 2) * 4.5, z = zAt(xx) - back;
        if (dry(xx, z)) shade.push([xx, ground(xx, z), z, COLS[Math.floor(hash(Math.round(xx), row) * COLS.length)]]);
      }
    }
    // Beach huts in a row at the back of the sand.
    for (let x = b.x - b.half + 30; x < b.x + b.half - 30; x += 14) { const z = zAt(x) - Math.min(130, b.half * 0.6) - 4; if (dry(x, z)) huts.push([x, ground(x, z), z, COLS[Math.floor(hash(Math.round(x), 41) * COLS.length)]]); }
    // A lifeguard tower in the middle, a jetty into the water at one end.
    { const z = zAt(b.x) - 30, y = ground(b.x, z); for (const sx of [-1.4, 1.4]) for (const sz of [-1.4, 1.4]) box(0.35, 4.5, 0.35, 0xf5f5f0, b.x + sx, y, z + sz); box(4, 2.6, 4, 0xd8433a, b.x, y + 4.5, z); box(4.6, 0.3, 4.6, 0xf5f5f0, b.x, y + 7.1, z); }
    { const jx = b.x + b.half * 0.55, z = zAt(jx); box(3.2, 0.5, 46, 0x8a6a46, jx, -0.6, z + 14); for (let k = 0; k < 6; k++) box(0.5, 3.4, 0.5, 0x6a5038, jx + (k % 2 ? 1.4 : -1.4), -3.6, z - 4 + k * 8); }
    labelsStatic.push({ text: `🏖 ${b.name}`, cls: 'land', x: b.x, y: 10, z: zAt(b.x) - 40, r: 1400 });
  }
  const put = (geo, mat, list, yOff, tint) => {
    const m = new THREE.InstancedMesh(geo, mat, list.length), m4 = new THREE.Matrix4(), col = new THREE.Color();
    list.forEach((p, i) => { m4.makeTranslation(p[0], p[1] + yOff, p[2]); m.setMatrixAt(i, m4); if (tint) m.setColorAt(i, col.setHex(p[3])); });
    m.castShadow = true; m.receiveShadow = true; city.add(m); return m;
  };
  if (shade.length) {
    put(new THREE.CylinderGeometry(0.12, 0.12, 3.2, 5), flat(0xeeeeee), shade, 1.6);
    put(new THREE.ConeGeometry(2.3, 1.1, 8), new THREE.MeshStandardMaterial({ roughness: 0.8 }), shade, 3.5, true);
    put(new THREE.BoxGeometry(1.4, 0.12, 3.2), new THREE.MeshStandardMaterial({ roughness: 0.9 }), shade.map(p => [p[0] + 1.6, p[1], p[2] + 1.2, p[3]]), 0.1, true);   // towels
  }
  if (huts.length) {
    put(new THREE.BoxGeometry(5, 4, 4.5), new THREE.MeshStandardMaterial({ roughness: 0.85 }), huts, 2, true);
    put(prism(5.6, 5, 1.8), flat(0xf5f5f0), huts, 4);
  }
  // The Port of Eden: quay wall, two piers, gantry cranes, container stacks, warehouses, ships alongside and more
  // coming in from the open sea.
  // What the town has actually built: nothing until Town Hall approves it, then the quay and piers, the cranes
  // once it is three-quarters done, and the boxes and the ships only when it opens.
  const PS = transit?.port || {}, pst = PS.stage || 'not yet', pct = PS.built_pct || 0, portOpen = pst === 'open';
  if (P.port && pst !== 'not yet') {
    const Q = P.port, zq = Q.zq, w = Q.x1 - Q.x0;
    box(w, 3.2, 3, 0x6f6c66, Q.x, -2.4, zq - 1);                                          // the quay wall
    const piers = [Q.x - 80, Q.x + 80];
    for (const px of piers) { box(24, 3, 130, 0x8a877e, px, -2.2, zq + 64); box(24.4, 0.3, 130.4, 0x6a6862, px, 0.8, zq + 64); }
    // Gantry cranes along each pier, booms out over the water.
    const crane = (x, z, colour) => {
      for (const sx of [-4, 4]) for (const sz of [-3, 3]) box(0.9, 17, 0.9, colour, x + sx, 0.9, z + sz);
      box(10, 1.6, 8, colour, x, 17.9, z);
      box(2.2, 1.4, 44, colour, x, 18.6, z + 14);
      box(3, 2.2, 3, 0x333333, x, 16.4, z + 22);
      box(0.15, 10, 0.15, 0x222222, x, 6.4, z + 22);
    };
    if (portOpen || pct >= 0.75) piers.forEach((px, i) => { crane(px - 15, zq + 30, i ? 0x2f6fb5 : 0xe07b2a); crane(px - 15, zq + 80, 0xe07b2a); crane(px + 15, zq + 55, 0x2f6fb5); });
    // Containers stacked on the apron, a clear lane for the railway down the middle.
    const CC = [0xb8322a, 0x2f6fb5, 0x3a8a4a, 0xe0a030, 0x7a4a9a, 0xd0d0d0, 0xe07b2a, 0x1f4f6a];
    const cont = [];
    if (portOpen) for (let z = zq - 150; z < zq - 20; z += 9) for (let x = Q.x0 + 34; x < Q.x1 - 14; x += 14) {
      if (Math.abs(x - Q.x) < 12 || hash(Math.round(x), Math.round(z)) < 0.25) continue;
      const hgt = 1 + Math.floor(hash(Math.round(x), Math.round(z) + 3) * 3);
      for (let k = 0; k < hgt; k++) cont.push([x, 0.9 + k * 2.7, z, CC[Math.floor(hash(Math.round(x) + k, Math.round(z)) * CC.length)]]);
    }
    if (cont.length) put(new THREE.BoxGeometry(12, 2.6, 2.6), new THREE.MeshStandardMaterial({ roughness: 0.7 }), cont, 1.3, true);
    // Warehouses and the harbour office at the back.
    for (const sx of [-1, 1]) { box(68, 10, 24, 0xb9b2a2, Q.x + sx * 92, 0.8, zq - 172); const r = add(new THREE.Mesh(prism(70, 26, 4), flat(0x5f6b74))); r.position.set(Q.x + sx * 92, 10.8, zq - 172); }
    box(16, 14, 12, 0xe8e2d4, Q.x0 + 4, 0.8, zq - 120); box(5, 4, 5, 0x9fd4ec, Q.x0 + 4, 14.8, zq - 120);
    // Ships: a freighter alongside each pier, and three more coming and going.
    const ship = (len, hullC) => {
      const g = new THREE.Group(), part = (bw, bh, bd, c, x, y, z) => { const m = new THREE.Mesh(new THREE.BoxGeometry(bw, bh, bd), flat(c)); m.position.set(x, y, z); m.castShadow = true; g.add(m); };
      part(11, 4.5, len, hullC, 0, 0.4, 0); part(11.2, 1.2, len, 0x7a2222, 0, -1.6, 0);
      part(9, 7, 8, 0xf2f2ee, 0, 6, -len / 2 + 6); part(9.4, 0.6, 9, 0x333333, 0, 9.8, -len / 2 + 6); part(1.4, 4, 1.4, 0xb8322a, 0, 11.5, -len / 2 + 4);
      for (let z = -len / 2 + 14; z < len / 2 - 6; z += 3) for (let x = -3.4; x <= 3.4; x += 3.4) for (let k = 0; k < 1 + ((z * 7 + x * 3) & 1); k++) part(2.6, 2.5, 2.8, CC[Math.abs(Math.round(z * 3 + x * 5 + k)) % CC.length], x, 3.9 + k * 2.6, z);
      city.add(g); return g;
    };
    if (portOpen) piers.forEach((px, i) => { const g = ship(64, i ? 0x1f3f6a : 0x2a2a30); g.position.set(px + (i ? 19 : -19), -1.5, zq + 68); });
    for (let i = 0; i < (portOpen ? 3 : 0); i++) {
      const g = ship(56 + i * 8, [0x2a2a30, 0x1f5f3a, 0x5a2a2a][i]), lane = Q.x + (i - 1) * 230, T = 260 + i * 70, off = i * 97;
      movers.push(t => {
        const ph = ((t + off) % T) / T, far = zq + 1500, near = zq + 190;
        let z, dir;
        if (ph < 0.4) { z = lerp(far, near, smooth(ph / 0.4)); dir = Math.PI; } else if (ph < 0.6) { z = near; dir = Math.PI; } else { z = lerp(near, far, smooth((ph - 0.6) / 0.4)); dir = 0; }
        g.visible = i < Math.max(1, Math.min(3, transit?.port?.ships_today ?? 3)) && !transit?.port?.storm_today;   // as many at sea as the port saw today, none in a storm
        g.position.set(lane, -1.5 + 0.25 * Math.sin(t + i), z); g.rotation.y = dir;
      });
    }
    labelsStatic.push({ get text() { const p = transit?.port || {}; return p.stage === 'open' ? `⚓ Port of Eden · ${p.storm_today ? 'storm, ships in harbour' : `${p.ships_today || 0} ships today`}${p.exports_today ? ` · $${Math.round(p.exports_today).toLocaleString()} exported` : ''}` : `⚓ Port of Eden · ${Math.round((p.built_pct || 0) * 100)}% built`; }, cls: 'land', x: Q.x, y: 24, z: zq - 90, r: 1500 });
  }
  // The lighthouse on the eastern point of the river mouth.
  {
    const lx = RW + 250, lz = coastZ(lx) - 14, y = ground(lx, lz) - 0.5;
    box(12, 1.2, 12, 0x8e8a80, lx, y, lz);
    for (let k = 0; k < 6; k++) { const r0 = 3.3 - k * 0.32, r1 = r0 - 0.32; const m = add(new THREE.Mesh(new THREE.CylinderGeometry(r1, r0, 4.4, 14), flat(k % 2 ? 0xf5f5f0 : 0xc8322a))); m.position.set(lx, y + 1.2 + 2.2 + k * 4.4, lz); }
    const top = y + 1.2 + 26.4;
    box(5, 0.5, 5, 0x333333, lx, top, lz);
    const lamp = add(new THREE.Mesh(new THREE.CylinderGeometry(1.4, 1.4, 2.4, 10), new THREE.MeshBasicMaterial({ color: 0xfff1b0 })), false, false); lamp.position.set(lx, top + 1.7, lz);
    const cap = add(new THREE.Mesh(new THREE.ConeGeometry(2.2, 2, 10), flat(0xc8322a))); cap.position.set(lx, top + 3.9, lz);
    const beam = new THREE.Mesh(new THREE.ConeGeometry(9, 140, 16, 1, true), new THREE.MeshBasicMaterial({ color: 0xfff6c8, transparent: true, opacity: 0.12, depthWrite: false, side: THREE.DoubleSide }));
    beam.geometry.translate(0, -70, 0); beam.geometry.rotateZ(Math.PI / 2);
    const pivot = new THREE.Group(); pivot.position.set(lx, top + 1.7, lz); pivot.add(beam); city.add(pivot);
    movers.push(t => { pivot.rotation.y = t * 0.6; beam.visible = night; });
    labelsStatic.push({ text: 'Delta Lighthouse', cls: 'land', x: lx, y: top + 10, z: lz, r: 900 });
  }
  // Sailing boats tacking slowly along the coast.
  {
    const hull = new THREE.BoxGeometry(7, 1.4, 2.4), mast = new THREE.CylinderGeometry(0.12, 0.12, 9, 5), sail = new THREE.BufferGeometry();
    sail.setAttribute('position', new THREE.Float32BufferAttribute([0, 1, 0, 0, 9.5, 0, 4.5, 1.2, 0], 3)); sail.computeVertexNormals();
    for (let i = 0; i < 9; i++) {
      const g = new THREE.Group();
      const h = new THREE.Mesh(hull, flat([0xf5f5f0, 0x1f3f6a, 0xb8322a][i % 3])); h.position.y = -0.9; g.add(h);
      const m = new THREE.Mesh(mast, flat(0xdddddd)); m.position.y = 4.3; g.add(m);
      const sl = new THREE.Mesh(sail, new THREE.MeshStandardMaterial({ color: i % 4 === 0 ? 0xf2c14e : 0xfafafa, side: THREE.DoubleSide, roughness: 0.7 })); sl.position.x = 0.2; g.add(sl);
      g.traverse(o => { o.castShadow = true; }); city.add(g);
      const span = X1 - X0, base = X0 + hash(i, 61) * span, off = 80 + hash(i, 62) * 520, sp = (4 + hash(i, 63) * 5) * (i % 2 ? 1 : -1);
      movers.push(t => { let x = base + t * sp; x = X0 + (((x - X0) % span) + span) % span; const z = coastZ(x) + off; g.position.set(x, -1.2 + 0.3 * Math.sin(t * 1.3 + i), z); g.rotation.y = sp > 0 ? 0 : Math.PI; g.rotation.z = 0.06 * Math.sin(t * 0.9 + i); });
    }
  }
}

// ───────────────────────── buses
// Local origin: the middle of the bus on the road, nose toward +x.
const busGlass = new THREE.MeshStandardMaterial({ color: 0x1b2c40, roughness: 0.25, metalness: 0.4, emissive: 0xfff0c8, emissiveIntensity: 0 });
function makeBus() {
  const g = new THREE.Group(), BLUE = 0x1e63b5, L = 10.6, W = 2.5;
  const bx = (l, h, w, mat, y, x = 0, z = 0) => { const m = new THREE.Mesh(new THREE.BoxGeometry(l, h, w), typeof mat === 'number' ? flat(mat) : mat); m.position.set(x, y + h / 2, z); m.castShadow = true; g.add(m); return m; };
  bx(L, 0.5, W, 0x16498a, 0.42);                                    // the skirt
  bx(L, 1.0, W, BLUE, 0.92); bx(L, 1.05, W - 0.04, BLUE, 1.92);     // body below and round the windows
  bx(L - 0.3, 0.2, W - 0.2, 0xf4f6f8, 2.97);                        // a white roof
  bx(2.2, 0.32, 1.5, 0xdfe3e8, 3.17, -1.8); bx(1.4, 0.26, 1.3, 0xdfe3e8, 3.17, 2.4);   // air-conditioning on top
  bx(L - 1.5, 0.9, W + 0.04, busGlass, 1.98, -0.25);                // the side windows, one band each side
  for (let k = -3; k <= 3; k++) bx(0.1, 0.9, W + 0.06, BLUE, 1.98, -0.25 + k * 1.28);   // pillars between them
  bx(0.06, 1.35, W - 0.3, busGlass, 1.55, L / 2 + 0.01);            // windscreen
  bx(0.06, 0.8, W - 0.5, busGlass, 2.05, -L / 2 - 0.01);            // rear window
  bx(0.08, 0.3, W - 0.7, lamp(0xff9a1e), 2.62, L / 2 + 0.02);       // the destination board
  for (const x of [3.9, 0.3, -3.2]) bx(1.15, 1.95, 0.05, 0x10335f, 0.55, x, W / 2 + 0.01);   // three doors on the kerb side
  for (const x of [3.1, -3.3]) for (const z of [-1, 1]) {
    const wheel = new THREE.Mesh(new THREE.CylinderGeometry(0.5, 0.5, 0.34, 14), flat(0x1a1b1e)); wheel.rotation.x = Math.PI / 2; wheel.position.set(x, 0.5, z * (W / 2 - 0.14)); g.add(wheel);
    const hub = new THREE.Mesh(new THREE.CylinderGeometry(0.22, 0.22, 0.36, 10), flat(0xb9bec6)); hub.rotation.x = Math.PI / 2; hub.position.copy(wheel.position); g.add(hub);
    bx(1.3, 0.16, 0.08, 0x10335f, 1.02, x, z * (W / 2 + 0.01));     // the wheel arch
  }
  for (const z of [-1, 1]) {
    bx(0.08, 0.22, 0.42, lamp(0xfff4d0), 0.72, L / 2 + 0.02, z * 0.85);    // headlights
    bx(0.08, 0.22, 0.34, lamp(0xff2a22), 0.8, -L / 2 - 0.02, z * 0.9);     // tail lights
    bx(0.12, 0.34, 0.2, 0x10335f, 2.0, L / 2 - 0.2, z * (W / 2 + 0.22));   // mirrors
  }
  bx(0.1, 0.12, W - 0.2, 0x22262e, 0.42, L / 2 + 0.03); bx(0.1, 0.12, W - 0.2, 0x22262e, 0.42, -L / 2 - 0.03);   // bumpers
  return g;
}

// ───────────────────────── boats on the Danube
// Local origin: amidships on the waterline, bow toward -z.
const boatGlass = new THREE.MeshStandardMaterial({ color: 0x1f3550, roughness: 0.25, metalness: 0.4, emissive: 0xffd48a, emissiveIntensity: 0 });
const lamp = c => new THREE.MeshStandardMaterial({ color: c, emissive: c, emissiveIntensity: 1.6 });
function hullShape(w, L, h) {
  const s = new THREE.Shape(), a = w / 2;
  s.moveTo(-a * 0.78, -L / 2); s.lineTo(a * 0.78, -L / 2); s.quadraticCurveTo(a, -L / 2 + 1, a, -L / 2 + L * 0.12); s.lineTo(a, L * 0.16);
  s.quadraticCurveTo(a, L * 0.4, 0, L / 2); s.quadraticCurveTo(-a, L * 0.4, -a, L * 0.16); s.lineTo(-a, -L / 2 + L * 0.12); s.quadraticCurveTo(-a, -L / 2 + 1, -a * 0.78, -L / 2);
  const g = new THREE.ExtrudeGeometry(s, { depth: h, bevelEnabled: false, curveSegments: 10 }); g.rotateX(-Math.PI / 2); return g;
}
function makeBoat(kind) {
  const g = new THREE.Group();
  const put = (geo, mat, x, y, z) => { const m = new THREE.Mesh(geo, typeof mat === 'number' ? flat(mat) : mat); m.position.set(x, y, z); m.castShadow = true; g.add(m); return m; };
  const bx = (w, h, d, mat, y, z = 0, x = 0) => put(new THREE.BoxGeometry(w, h, d), mat, x, y + h / 2, z);
  const hull = (w, L, top, colour, stripe) => {
    put(hullShape(w, L, 1.1), 0x7a2b25, 0, -1.1, 0);                         // below the waterline
    put(hullShape(w, L, top), colour, 0, 0, 0);
    put(hullShape(w + 0.12, L + 0.06, 0.28), stripe, 0, top - 0.5, 0);      // the sheer stripe
    put(hullShape(w - 0.5, L - 0.8, 0.12), 0xb98d5e, 0, top, 0);            // a planked deck
  };
  // A cabin with a band of windows all round and a roof that overhangs.
  const cabin = (w, h, d, y, z, colour = 0xf6f6f2) => { bx(w, h, d, colour, y, z); bx(w + 0.06, h * 0.42, d - 0.8, boatGlass, y + h * 0.36, z); bx(w - 0.8, h * 0.42, d + 0.06, boatGlass, y + h * 0.36, z); bx(w + 0.5, 0.16, d + 0.5, 0xe9ebee, y + h, z); };
  const rail = (w, L, y, z = 0) => { for (const s of [-1, 1]) { bx(0.07, 0.07, L, 0xdfe3e8, y + 0.85, z, s * w / 2); for (let k = -L / 2; k <= L / 2 + 0.01; k += 1.6) bx(0.07, 0.85, 0.07, 0xdfe3e8, y, z + k, s * w / 2); } };
  const flag = (y, z) => { bx(0.08, 2.4, 0.08, 0xc8ccd4, y, z); const f = bx(0.04, 0.7, 1.1, 0xc8322d, y + 1.6, z + 0.6); bx(0.045, 0.24, 1.1, 0xf4f4f4, y + 1.83, z + 0.6); bx(0.045, 0.23, 1.1, 0x3d7a4a, y + 1.6, z + 0.6); return f; };
  const lights = (w, z, y) => { put(new THREE.SphereGeometry(0.16, 8, 6), lamp(0xff3b30), -w / 2, y, z); put(new THREE.SphereGeometry(0.16, 8, 6), lamp(0x34d058), w / 2, y, z); };
  const buoy = (x, y, z) => { const m = put(new THREE.TorusGeometry(0.32, 0.1, 6, 12), 0xf0641e, x, y, z); m.rotation.y = Math.PI / 2; };
  let L = 20, W = 5;
  if (kind === 'cruise') {            // a long white sightseeing ship: saloon, glass upper deck, sun deck under an awning
    L = 34; W = 6.4; hull(W, L, 1.5, 0xf7f7f4, 0x1f4f8a);
    cabin(W - 0.9, 2.3, L * 0.62, 1.6, 1.5); cabin(W - 1.7, 2.1, L * 0.42, 4.1, 2.5);
    cabin(3, 1.9, 3.2, 4.1, -L * 0.26, 0xf0f2f4);                                                      // the wheelhouse, forward
    rail(W - 1.9, L * 0.2, 6.35, 9); for (const s of [-1, 1]) for (const z of [6, 12]) bx(0.09, 1.4, 0.09, 0xdfe3e8, 6.35, z, s * (W / 2 - 1.1));
    bx(W - 1.6, 0.12, 7.4, 0x2a5fa8, 7.75, 9);                                                          // the awning
    for (let k = 0; k < 4; k++) bx(0.9, 0.5, 0.5, 0xd9a25a, 6.4, 6.6 + k * 1.5, k % 2 ? 1 : -1);       // deck benches
    rail(W - 0.5, L * 0.2, 1.6, -L * 0.36); rail(W - 0.5, 4, 1.6, L / 2 - 3.2);
    const fn = put(new THREE.CylinderGeometry(0.75, 0.9, 1.3, 14), 0x1f4f8a, 0, 6.85, -1.5); fn.scale.z = 1.4; put(new THREE.CylinderGeometry(0.78, 0.78, 0.3, 14), 0xf0c832, 0, 7.4, -1.5).scale.z = 1.4;
    buoy(W / 2 - 0.42, 2.6, -4); buoy(-W / 2 + 0.42, 2.6, -4); flag(1.6, L / 2 - 1.2); lights(W - 1, -L * 0.3, 5.2);
  } else if (kind === 'ferry') {      // the little blue-and-white river bus
    L = 19; W = 4.8; hull(W, L, 1.3, 0x1f5fae, 0xf4f4f4);
    cabin(W - 0.8, 2.2, L * 0.5, 1.4, 1.2); cabin(2.6, 1.7, 2.6, 3.76, -1.6, 0xf0f2f4);
    put(new THREE.CylinderGeometry(0.42, 0.5, 1.7, 12), 0xf0c832, 0, 4.6, 2.6); put(new THREE.CylinderGeometry(0.44, 0.44, 0.3, 12), 0x22262e, 0, 5.4, 2.6);
    rail(W - 0.5, L * 0.22, 1.4, -L * 0.34); rail(W - 0.5, 3, 1.4, L / 2 - 2.6); for (let k = 0; k < 3; k++) bx(W - 1.6, 0.4, 0.4, 0xd9a25a, 1.4, -L * 0.42 + k * 1.3);
    bx(0.08, 2.2, 0.08, 0xc8ccd4, 5.5, -1.6); buoy(W / 2 - 0.42, 2.4, 3); buoy(-W / 2 + 0.42, 2.4, 3); flag(1.4, L / 2 - 1); lights(W - 1.2, -1.6, 4.6);
  } else if (kind === 'barge') {      // a low black barge heaped with sand and gravel, its wheelhouse right aft
    L = 40; W = 6.6; hull(W, L, 0.9, 0x2b2f38, 0x8a2f28);
    bx(W - 1.2, 0.5, L * 0.66, 0x3a3f4a, 0.9, -3.5);
    for (let k = 0; k < 4; k++) { const heap = put(new THREE.ConeGeometry(2.5, 2 + hash(k, 5), 10), k % 2 ? 0xc9b38a : 0x9a9a98, 0, 2.3 + hash(k, 5) / 2, -14 + k * 6.2); heap.scale.z = 1.25; }
    cabin(W - 1.6, 2.3, 4.6, 1, L / 2 - 5, 0xe8e2d0); cabin(2.8, 1.6, 2.6, 3.46, L / 2 - 5.4, 0xe8e2d0);
    put(new THREE.CylinderGeometry(0.35, 0.4, 1.8, 10), 0x22262e, 1.2, 4.2, L / 2 - 3.6); rail(W - 0.5, 5, 1, L / 2 - 4.5); flag(1, L / 2 - 1.2); lights(W - 1.6, L / 2 - 5, 3.4);
  } else {                            // a quick open launch
    L = 9; W = 2.8; hull(W, L, 0.8, 0xf4f4f4, 0xc8322d);
    bx(W - 0.7, 0.7, 2, 0xf0f2f4, 0.8, -0.6); const ws = bx(W - 0.8, 0.9, 0.08, boatGlass, 1.4, -1.5); ws.rotation.x = -0.45;
    bx(W - 1, 0.4, 0.5, 0xd9a25a, 0.9, 1.4); bx(0.9, 0.9, 0.7, 0x22262e, 0.5, L / 2 - 0.5); lights(W - 0.6, -2, 1.2);
  }
  // The water it throws aside: a bow wave and a widening wake.
  const foam = new THREE.MeshBasicMaterial({ color: 0xffffff, transparent: true, opacity: 0.45, depthWrite: false });
  const tri = pts => { const geo = new THREE.BufferGeometry(); geo.setAttribute('position', new THREE.Float32BufferAttribute(pts, 3)); return geo; };
  const wake = new THREE.Mesh(tri([-W * 0.35, 0.06, L / 2 - 0.5, W * 0.35, 0.06, L / 2 - 0.5, W * 1.5, 0.06, L * 1.9, -W * 0.35, 0.06, L / 2 - 0.5, W * 1.5, 0.06, L * 1.9, -W * 1.5, 0.06, L * 1.9]), foam); g.add(wake);
  for (const s of [-1, 1]) g.add(new THREE.Mesh(tri(s > 0 ? [0, 0.07, -L / 2 - 0.3, W * 0.5, 0.07, -L * 0.2, W * 1.15, 0.07, L * 0.25] : [0, 0.07, -L / 2 - 0.3, -W * 1.15, 0.07, L * 0.25, -W * 0.5, 0.07, -L * 0.2]), foam));
  g.userData = { L, W, foam, wake };
  return g;
}

// ───────────────────────── the city
let city = null, P = null, places = [], transit = {}, night = false, land = null, crowns = null, season = 'summer';
const movers = [];
// The land itself, before anyone built on it: a hill town. Both banks climb away from the Danube,
// Buda steeply into real hills, Pest in long rolling slopes; the quays stay level with the water.
function hills(x, z) {
  if (Math.abs(x) < RW) {
    if (P.isle && z > P.isle.z0 && z < P.isle.z1) { const t = (z - P.isle.z0) / (P.isle.z1 - P.isle.z0), half = 20 * Math.sqrt(Math.max(0, 1 - Math.pow(2 * t - 1, 4))); if (Math.abs(x) < half) return 0.8; if (Math.abs(x) < half + 4) return lerp(0.8, -6, (Math.abs(x) - half) / 4); }
    return -6;
  }
  const quay = RW + QUAY, d = Math.abs(x) - quay;
  if (d <= 0) return seaside(x, z, Math.abs(x) < RW + 2 ? lerp(-6, 0, (Math.abs(x) - RW) / 2) : 0);
  const edge = smooth(Math.min(z + 160, P.z1 + 160 - z) / 120);
  let h = x < 0
    ? smooth(d / 200) * (8 + 46 * noise(x / 110, z / 110) + 5 * noise(x / 34, z / 34)) * (0.4 + 0.6 * edge) + 34 * smooth(d / 420)
    : smooth(d / 150) * (2 + 20 * noise(x / 120 + 7, z / 120 + 3) + 3 * noise(x / 36, z / 36)) + 20 * smooth(d / 460);
  const G = P.gellert; if (G) h = Math.max(h, G.h * smooth(1 - Math.hypot(x - G.x, z - G.z) / G.r));
  // The mountains beyond Buda: the land keeps climbing, and each named peak stands up out of it.
  const far = P.xw - 150 - x;
  if (far > 0 && P.mountains) {
    h += smooth(far / 320) * (22 + 34 * noise(x / 90 + 3, z / 90 + 9));
    for (const k of P.mountains.peaks) { const d = Math.hypot(x - k.x, z - k.z); if (d < k.r) h = Math.max(h, k.h * Math.pow(smooth(1 - d / k.r), 0.85) + 5 * noise(x / 18, z / 18)); }
  }
  return seaside(x, z, h);
}
// ───────────────────────── the farmland
// Each farm's fields are one ground-hugging mesh coloured by crop and by where the year has got to: bare brown in
// winter, furrowed while ploughing, green while growing, the crop's own colour when ripe, pale stubble after the
// harvest. Orchards are rows of apple trees (they blossom with the rest in spring), vineyards rows of vines, the
// dairy a pasture with cows. A farmhouse, a red barn and a silo stand in the yard; a tractor works the field
// while there's ploughing or harvesting to do.
const RIPE = { wheat: 0xd9b44a, barley: 0xcdb86e, maize: 0xa8a83c, sunflowers: 0xf0c020, potatoes: 0x5e8f3e, paprika: 0xc43a28, apples: 0x5f8f3e, grapes: 0x52722e, lavender: 0x8a6cc8, milk: 0x6aa84a };
const farmFields = [];
function farmland(trees, box) {
  farmFields.length = 0;
  const c = new THREE.Color(), a = new THREE.Color(), b = new THREE.Color();
  for (const f of P.farms || []) {
    const x0 = f.x0, x1 = f.x1, z0 = f.z0, z1 = f.z1, yardW = 46, yardD = 40;
    const yx = f.side > 0 ? x0 : x1 - yardW, yz = z1 - yardD;          // the yard: the corner nearest the lane and the river
    const inYard = (x, z) => x >= yx - 2 && x <= yx + yardW + 2 && z >= yz - 2;
    const ripe = RIPE[f.crop] ?? 0xd9b44a, g = f.growth || 0;
    const colourAt = (x, z) => {
      const stripe = Math.floor((x - x0) / 8) % 2, n = 0.04 * (hash(Math.round(x / 4), Math.round(z / 4)) - 0.5);
      if (inYard(x, z)) return c.setHex(0x9a9282);
      switch (f.stage) {
        case 'fallow': return c.setHex(stripe ? 0x6e5844 : 0x7a6450).offsetHSL(0, 0, n);
        case 'ploughing': return c.setHex(stripe ? 0x553f2c : 0x7a5f45).lerp(a.setHex(0x5a8f3a), g * 4).offsetHSL(0, 0, n);
        case 'growing': return c.setHex(0x4f8f36).lerp(a.setHex(ripe), smooth((g - 0.45) / 0.55)).offsetHSL(0, 0, stripe ? -0.03 + n : n);
        case 'ripe': return c.setHex(ripe).offsetHSL(0, 0, stripe ? -0.04 + n : n);
        case 'harvested': return c.setHex(stripe ? 0xbfa874 : 0xa89060).offsetHSL(0, 0, n);
        default: return c.setHex(0x5f9f45).offsetHSL(0, 0, n * 2);   // grazing
      }
    };
    const nx = Math.max(2, Math.round((x1 - x0) / 4)), nz = Math.max(2, Math.round((z1 - z0) / 4));
    const geo = new THREE.PlaneGeometry(x1 - x0, z1 - z0, nx, nz); geo.rotateX(-Math.PI / 2); geo.translate((x0 + x1) / 2, 0, (z0 + z1) / 2);
    const pos = geo.attributes.position, col = new Float32Array(pos.count * 3);
    for (let i = 0; i < pos.count; i++) {
      const x = pos.getX(i), z = pos.getZ(i);
      pos.setY(i, Math.max(ground(x, z), 0) + 0.3);
      colourAt(x, z); col[i * 3] = c.r; col[i * 3 + 1] = c.g; col[i * 3 + 2] = c.b;
    }
    geo.setAttribute('color', new THREE.Float32BufferAttribute(col, 3)); geo.computeVertexNormals();
    const mesh = new THREE.Mesh(geo, new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 0.95 })); mesh.receiveShadow = true; city.add(mesh);
    farmFields.push({ mesh, base: col.slice() });
    const gy = (x, z) => Math.max(ground(x, z), 0);
    // Hedgerows round the edge, a gap where the lane comes in.
    for (let x = x0; x <= x1; x += 11) for (const z of [z0 - 4]) trees.push([x, gy(x, z), z, 0.55 + hash(Math.round(x), 3) * 0.3]);
    for (let z = z0; z <= z1 - yardD; z += 11) for (const x of [x0 - 4, x1 + 4]) trees.push([x, gy(x, z), z, 0.55 + hash(Math.round(z), 4) * 0.3]);
    // What grows on it.
    if (f.crop === 'apples') {
      for (let z = z0 + 8; z < z1 - 6; z += 9) for (let x = x0 + 8; x < x1 - 6; x += 9) if (!inYard(x, z)) trees.push([x, gy(x, z), z, 0.42]);
    } else if (f.crop === 'grapes' && f.stage !== 'fallow') {
      const rows = []; for (let x = x0 + 5; x < x1 - 4; x += 5) for (let z = z0 + 6; z < z1 - 6; z += 12) if (!inYard(x, z)) rows.push([x, z]);
      const vm = new THREE.InstancedMesh(new THREE.BoxGeometry(1.2, 1.6, 11), flat(f.stage === 'harvested' ? 0x6a5a2a : 0x3f6a26), rows.length), m4 = new THREE.Matrix4();
      rows.forEach(([x, z], i) => vm.setMatrixAt(i, m4.makeTranslation(x, gy(x, z) + 1.1, z))); vm.castShadow = true; city.add(vm);
    } else if (f.crop === 'sunflowers' && (f.stage === 'ripe' || (f.stage === 'growing' && g > 0.6))) {
      const heads = []; for (let x = x0 + 3; x < x1 - 2; x += 4) for (let z = z0 + 3; z < z1 - 3; z += 4) if (!inYard(x, z) && hash(Math.round(x), Math.round(z)) < 0.55) heads.push([x, z]);
      const hm = new THREE.InstancedMesh(new THREE.CylinderGeometry(0.9, 0.9, 0.3, 8), flat(0xf2c418), heads.length), m4 = new THREE.Matrix4();
      heads.forEach(([x, z], i) => hm.setMatrixAt(i, m4.makeTranslation(x, gy(x, z) + 2, z))); city.add(hm);
    } else if (f.crop === 'milk') {
      const n = Math.round(f.acres / 4), cows = new THREE.InstancedMesh(new THREE.BoxGeometry(1.4, 1.4, 2.6), flat(0xf2f0ea), n), heads = new THREE.InstancedMesh(new THREE.BoxGeometry(0.9, 0.9, 0.9), flat(0x2a2624), n), m4 = new THREE.Matrix4(), q = new THREE.Quaternion(), up = new THREE.Vector3(0, 1, 0), v = new THREE.Vector3(), one = new THREE.Vector3(1, 1, 1);
      const herd = [...Array(n)].map((_, i) => ({ x: lerp(x0 + 10, x1 - 10, hash(i, 31)), z: lerp(z0 + 10, yz - 8, hash(i, 32)), r: hash(i, 33) * 6.28, sp: 0.05 + hash(i, 34) * 0.08 }));
      cows.castShadow = true; city.add(cows, heads);
      movers.push(t => herd.forEach((k, i) => {
        const r = k.r + 0.4 * Math.sin(t * k.sp + i), x = k.x + 3 * Math.sin(t * k.sp * 0.5 + i), z = k.z + 3 * Math.cos(t * k.sp * 0.4 + i), y = gy(x, z) + 1.3;
        q.setFromAxisAngle(up, r); cows.setMatrixAt(i, m4.compose(v.set(x, y, z), q, one)); heads.setMatrixAt(i, m4.compose(v.set(x + Math.sin(r) * 1.6, y + 0.3, z + Math.cos(r) * 1.6), q, one));
        cows.instanceMatrix.needsUpdate = heads.instanceMatrix.needsUpdate = true;
      }));
    }
    // The farmstead.
    const hy = gy(yx + 10, yz + 26);
    box(10, 6, 8, 0xece4d2, yx + 10, hy, yz + 26); const roof = new THREE.Mesh(prism(11, 9, 3.4), flat(0xb5523a)); roof.position.set(yx + 10, hy + 6, yz + 26); city.add(roof);
    box(14, 8, 18, 0x9a2f26, yx + 31, hy, yz + 18); const br = new THREE.Mesh(prism(15, 19, 4.5), flat(0x55585e)); br.position.set(yx + 31, hy + 8, yz + 18); city.add(br);
    const silo = new THREE.Mesh(new THREE.CylinderGeometry(3, 3, 15, 16), flat(0xb8bcc2)); silo.position.set(yx + 42, hy + 7.5, yz + 6); silo.castShadow = true; city.add(silo);
    const dome = new THREE.Mesh(new THREE.SphereGeometry(3, 16, 8, 0, Math.PI * 2, 0, Math.PI / 2), flat(0x8a9098)); dome.position.set(yx + 42, hy + 15, yz + 6); city.add(dome);
    // A tractor up and down the field while there's ploughing or harvesting to do.
    if (f.stage === 'ploughing' || f.stage === 'ripe') {
      const tg = new THREE.Group(); city.add(tg);
      const part = (w, h, d, col, x, y, z) => { const m = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), flat(col)); m.position.set(x, y, z); m.castShadow = true; tg.add(m); };
      part(2.2, 1.4, 3.4, f.stage === 'ripe' ? 0xc83a2a : 0x2f7d3a, 0, 1.4, 0); part(1.8, 1.6, 1.6, 0x2a2e34, 0, 2.6, -0.6);
      for (const sx of [-1.2, 1.2]) { part(0.5, 1.8, 1.8, 0x1a1a1e, sx, 0.9, -1); part(0.4, 1.1, 1.1, 0x1a1a1e, sx, 0.55, 1.2); }
      if (f.stage === 'ripe') part(6, 1, 1.4, 0xd8b030, 0, 1, 2.6);
      const lanes = Math.max(2, Math.floor((x1 - x0 - yardW) / 8)), L = z1 - yardD - z0 - 10, sp = 3.5, off = f.id * 37;
      movers.push(t => {
        const s0 = (t * sp + off) % (lanes * L), k = Math.floor(s0 / L), u = (s0 % L) / L, up = k % 2 === 0;
        const x = (f.side > 0 ? x1 - 6 - k * 8 : x0 + 6 + k * 8), z = up ? z1 - yardD - 5 - u * L : z0 + 5 + u * L;
        tg.position.set(x, gy(x, z), z); tg.rotation.y = up ? Math.PI : 0;
      });
    }
    const stageWord = { fallow: 'fallow', ploughing: 'ploughing', growing: 'growing', ripe: 'ripe, harvest due', harvested: 'harvested', grazing: 'grazing' }[f.stage] || f.stage;
    const icon = { apples: '🍎', grapes: '🍇', milk: '🐄', sunflowers: '🌻', lavender: '💜', paprika: '🌶', potatoes: '🥔', maize: '🌽' }[f.crop] || '🌾';
    labelsStatic.push({ text: `${icon} ${f.name} · ${f.crop} · ${stageWord}`, cls: 'land', x: (x0 + x1) / 2, y: 12, z: (z0 + z1) / 2, r: 900 });
  }
  if ((P.farms || []).length) {
    const co = P.farms[0];
    labelsStatic.push({ text: 'Eden farmland', cls: 'land', x: co.side * 400, y: 30, z: -640, r: 2600 });
  }
}

// ───────────────────────── the coast
// South of town Eden runs down to the sea along a long, wavy shore. The Danube opens into a wide estuary as it
// meets it, and four sandy beaches lie along the coast; elsewhere the land drops to the water in low bluffs.
const coastZ = x => {
  const z = P.coast + 150 * (noise(x / 520 + 3.1, 0.7) - 0.5) + 55 * (noise(x / 160 + 9.4, 5.3) - 0.5), q = P.port;
  return q ? lerp(z, q.zq, clamp((Math.min(x - q.x0, q.x1 - x) + 60) / 60, 0, 1)) : z;
};
const inPort = (x, z) => P.port && x > P.port.x0 - 20 && x < P.port.x1 + 20 && z > P.port.zq - 190 && z < P.port.zq + 2;
const beachAt = x => { let b = 0; for (const k of P.beaches || []) b = Math.max(b, clamp((k.half - Math.abs(x - k.x)) / 40, 0, 1)); return b; };
function seaside(x, z, h) {
  if (P.coast == null) return h;
  const s = z - coastZ(x);
  if (s < -320) return h;
  // The estuary: the river widens from its embankments to a broad mouth.
  const open = smooth((s + 320) / 320), half = RW + 190 * open * open;
  if (Math.abs(x) < half + 30) h = Math.min(h, lerp(-6, h, smooth((Math.abs(x) - half) / 30)));
  if (s >= 0) return Math.min(h, lerp(-1.9, -18, smooth(s / (inPort(x, z - 2) ? 12 : 110))));   // the sea floor shelves away (dredged deep at the quay)
  if (inPort(x, z)) return lerp(h, 0.8, smooth((z - (P.port.zq - 190)) / 40));             // the port's paved apron
  const b = beachAt(x), reach = lerp(45, 150, b);                   // a beach slopes gently a long way up from the water
  if (-s > reach) return h;
  const shore = -1.9 + lerp(5, 3.4, b) * (-s / reach);
  return Math.min(h, lerp(shore, h, smooth(-s / reach)));
}
// Every plot is a level terrace cut into the slope; the ground eases back to the hillside around it.
let pads = new Map();
const PAD = 48;
function terrace() {
  pads = new Map();
  const put = l => { for (let i = Math.floor((l.x - l.w / 2 - 12) / PAD); i <= Math.floor((l.x + l.w / 2 + 12) / PAD); i++) for (let j = Math.floor((l.z - l.d / 2 - 12) / PAD); j <= Math.floor((l.z + l.d / 2 + 12) / PAD); j++) { const k = i + ',' + j; if (!pads.has(k)) pads.set(k, []); pads.get(k).push(l); } };
  for (const l of P.lots) { if (l.dist.d !== 12) l.y = hills(l.x, l.z); put(l); }
  if (P.plaza) { P.plaza.y = hills(P.plaza.x, P.plaza.z); put(P.plaza); }
  for (const d of P.districts) if (d.d !== 12) d.elev = hills((d.x0 + d.x1) / 2, (d.z0 + d.z1) / 2);
  // A quarter stretched deeper than its buildings (to keep level with a busier quarter across the row) keeps
  // its spare ground as parkland: lawns and trees rather than bare paving.
  for (const d of P.districts) {
    d.green = null; if (d.d === 12) continue;
    const mine = P.lots.filter(l => l.dist === d || (l.dist?.d === d.d && l.x > d.x0 - 2 && l.x < d.x1 + 2 && l.z > d.z0 - 2 && l.z < d.z1 + 2));
    const built = mine.length ? Math.max(...mine.map(l => l.z + l.d / 2)) : d.z0;
    if (d.z1 - built > 28) d.green = { z0: built + 10, z1: d.z1 - 2 };
  }
}
function ground(x, z) {
  let h = hills(x, z);
  if (Math.abs(x) < RW) return h;
  for (const l of pads.get(Math.floor(x / PAD) + ',' + Math.floor(z / PAD)) || []) {
    const dx = Math.max(Math.abs(x - l.x) - l.w / 2 - 1.5, 0), dz = Math.max(Math.abs(z - l.z) - l.d / 2 - 1.5, 0);
    h = lerp(h, l.y, smooth(1 - Math.hypot(dx, dz) / 9));
  }
  return h;
}

function build() {
  if (city) city.traverse(o => { o.geometry?.dispose?.(); });
  movers.length = 0; labelsStatic.length = 0; flames.clear(); crowd = heads = null; crowdCap = 0; net = null; happenings.length = 0;
  city = new THREE.Group();
  P = planTown(places, { RW, QUAY, ELEV, DISTRICT, BRIDGES, districtOf }); P.boardables = [];
  {
    const quay = RW + QUAY, east = P.airfield ? P.airfield.x1 : P.east ? P.east.x1 + 300 : P.xe + 400;
    P.coast = P.z1 + 430;
    // The Port of Eden: a straight quay where the railway meets the sea, east of the river mouth.
    const px = Math.max(quay + 420, P.rail ? P.rail.x : P.east ? P.east.x1 + 40 : P.xe + 200), zq = P.coast - 30;
    P.port = { x: px, x0: px - 160, x1: px + 160, zq };
    // Neither the railway nor the M0 runs on into the water. The line ends at buffer stops in the freight
    // terminal between the port warehouses, well back from the quay; the motorway ends at a roundabout
    // inland of the shore, and a port road takes lorries from there to the gate at the back of the apron.
    if (P.rail) { const R = P.rail, inP = R.x > P.port.x0 && R.x < P.port.x1; R.z1 = Math.min(R.z1 + 400, inP ? zq - 178 : coastZ(R.x) - 150); R.end = true; }
    if (P.highway) {
      const H = P.highway, end = Math.min(H.z1, coastZ(H.x) - 170, zq - 230);
      for (const r of P.roads) if (r.kind === 'highway') { if (r.bz > r.az) r.bz = end; else r.az = end; }
      H.z1 = end; H.roundabout = { x: H.x, z: end + 14, r: 13 };
      const gx = P.port.x0 + 18, zr = end + 14;
      P.roads.push({ ax: H.x, az: zr, bx: gx, bz: zr, w: 9, kind: 'main' }, { ax: gx, az: zr, bx: gx, bz: zq - 196, w: 9, kind: 'main' });
    }
    // North of town the land runs on into open country: farmland on both banks, the railway and the M0
    // heading off north between the fields. Farms take plots nearest town first; each gets a lane to a
    // country road that runs north from the embankment on its bank.
    P.north = -1150;
    if (P.rail) P.rail.z0 = P.north + 30;
    if (P.highway) { P.highway.z0 = P.north + 30; for (const r of P.roads) if (r.kind === 'highway') { if (r.az < r.bz) r.az = P.north + 30; else r.bz = P.north + 30; } }
    {
      const SD = 170, gap = 34, edge = quay + 34, eastEnd = Math.max(P.xe + 300, P.airfield ? P.airfield.x1 + 200 : 0), westEnd = P.xw - 420;
      // The open strips between the country road, the M0, the railway and the edge of the map on each bank;
      // each strip is cut into plots of about 230 m (never under 130 m).
      const cuts = [P.highway?.x, P.rail?.x].filter(v => v != null).sort((a, b) => a - b);
      const strips = [];
      let from = edge + 22;
      for (const v of [...cuts, eastEnd + 20]) { if (v - 20 > from) strips.push([from, v - 20, 1]); from = Math.max(from, v + 20); }
      strips.push([westEnd, -edge - 22, -1]);
      const cols = [];
      for (const [a, b, side] of strips) {
        const n = Math.floor((b - a + gap) / (230 + gap)) || ((b - a) >= 130 ? 1 : 0);
        const w = (b - a - gap * (n - 1)) / Math.max(n, 1);
        for (let i = 0; i < n; i++) cols.push({ x: a + w / 2 + i * (w + gap), w, side });
      }
      const slots = [];
      for (let k = 0; ; k++) {
        const zc = -300 - k * (SD + gap) - SD / 2;
        if (zc - SD / 2 < P.north + 40) break;
        for (const c of cols) slots.push({ x: c.x, z: zc, side: c.side, w: c.w });
      }
      slots.sort((a, b) => (Math.abs(a.x) * 0.7 + Math.abs(a.z + 300)) - (Math.abs(b.x) * 0.7 + Math.abs(b.z + 300)) || a.x - b.x);
      P.farmSlots = slots.map(o => ({ ...o, d: SD }));
      P.farms = [];
      const sides = new Set();
      for (const f of transit?.farms?.list || []) {
        const o = P.farmSlots[f.slot % P.farmSlots.length]; if (!o) continue;
        const k = Math.sqrt(clamp(f.acres / 160, 0.35, 1)), w = o.w * k, d = o.d * Math.max(k, 0.6);
        const F = { ...f, x0: o.x - w / 2, x1: o.x + w / 2, z0: o.z - d / 2, z1: o.z + d / 2, side: o.side };
        P.farms.push(F); sides.add(o.side);
        // A farm lane from the country road along the farm's town-side edge.
        const zl = F.z1 + 7, near = o.side > 0 ? F.x0 : F.x1;
        P.roads.push({ ax: Math.min(o.side * edge, near), az: zl, bx: Math.max(o.side * edge, near), bz: zl, w: 5, kind: 'lane', farm: true });
      }
      // The country road: north from the edge of town to the farthest farm lane on that bank.
      for (const sd of sides) P.roads.push({ ax: sd * edge, az: Math.min(...P.farms.filter(f => f.side === sd).map(f => f.z1 + 7)) - 4, bx: sd * edge, bz: -150, w: 7, kind: 'side', farm: true });
    }
    P.beaches = [
      { name: 'Aranypart Beach', x: P.xw - 230, half: 170 },
      { name: 'Sirály Beach', x: quay + 270, half: 95 },
      { name: 'Napfény Beach', x: P.port.x1 + 180, half: 115 },
      { name: 'Kagyló Bay', x: Math.max(east + 260, P.port.x1 + 470), half: 190 },
    ];
  }
  terrace();
  const add = (m, cast = true, recv = true) => { m.castShadow = cast; m.receiveShadow = recv; city.add(m); return m; };
  const box = (w, h, d, color, x, y, z, parent, extra) => { const m = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), flat(color, extra)); m.position.set(x, y + h / 2, z); m.castShadow = m.receiveShadow = true; (parent || city).add(m); return m; };

  const GROUND = [0x7c7364, 0x776a5e, 0x5c6c68, 0x56704a, 0x3d7a44, 0x6f6d7c, 0x5a6a60, 0x6a5c56, 0x5c6470, 0x666056, 0x3c7c44, 0x86805e, 0x3f8a48, 0x5d8458, 0x5c6450, 0x6e5c48, 0x6a6450, 0x625a6e, 0x5e6a58];
  // Land: the Buda hills, the riverbed, the Pest plain, coloured by what grows there.
  const X0 = P.xw - (P.mountains ? 820 : 330), X1 = Math.max(P.xe + 300, (P.airfield?.x1 ?? 0) + 320, ...(P.beaches || []).map(k => k.x + k.half + 260), P.port ? P.port.x1 + 300 : 0), Z0 = P.north ?? -260, Z1 = P.coast + 330, step = 5;
  const nx = Math.ceil((X1 - X0) / step), nz = Math.ceil((Z1 - Z0) / step);
  const geo = new THREE.PlaneGeometry(X1 - X0, Z1 - Z0, nx, nz); geo.rotateX(-Math.PI / 2); geo.translate((X0 + X1) / 2, 0, (Z0 + Z1) / 2);
  const pos = geo.attributes.position, col = new Float32Array(pos.count * 3), c = new THREE.Color();
  for (let i = 0; i < pos.count; i++) {
    const x = pos.getX(i), z = pos.getZ(i), h = ground(x, z); pos.setY(i, h);
    const n = noise(x / 40, z / 40);
    if (h < -1) c.setHex(0x4a5648); else if (Math.abs(x) < RW) c.setHex(0x3f8a48).multiplyScalar(0.85 + 0.3 * n);
    else if (x < 0) c.setHex(h > 128 ? 0xeef0f2 : h > 100 ? 0x8a8a84 : h > 6 ? 0x2f6a38 : 0x3d7a42).multiplyScalar(0.8 + 0.4 * n);   // bare rock and snow on the high tops
    else c.setHex(0x587a44).multiplyScalar(0.85 + 0.25 * n);
    if (inPort(x, z) && h > -1.5) c.setHex(0x9e9d97).multiplyScalar(0.94 + 0.08 * n);
    else { const sh = z - coastZ(x), b = beachAt(x);   // sand on the beaches, shingle along the rest of the shore
      if (sh > -lerp(45, 150, b) - 10 && h > -2.4 && Math.abs(x) > RW) c.setHex(b > 0.15 ? 0xe4d3a0 : 0x9a9478).multiplyScalar(0.92 + 0.12 * n); }
    if (Math.abs(x) > RW + QUAY && z < P.z1 + 40) for (const d of P.districts) if (d.d !== 12 && x > d.x0 - 2 && x < d.x1 + 2 && z > d.z0 - 2 && z < d.z1 + 2) { if (d.green && z > d.green.z0 && z < d.green.z1) c.setHex(0x4a8a46).multiplyScalar(0.85 + 0.3 * n); else c.setHex(d.d === 11 ? 0xcfc8b6 : GROUND[d.d]).multiplyScalar(0.9 + 0.2 * n); break; }
    col.set([c.r, c.g, c.b], i * 3);
  }
  geo.setAttribute('color', new THREE.BufferAttribute(col, 3)); geo.computeVertexNormals();
  land = add(new THREE.Mesh(geo, new THREE.MeshStandardMaterial({ vertexColors: true, roughness: 1 })), false); land.userData.base = col.slice();
  // The Danube.
  const rz0 = Z0 - 2500, rz1 = P.z1 + 60;
  const water = new THREE.Mesh(new THREE.PlaneGeometry(RW * 2 + 6, rz1 - rz0), new THREE.MeshStandardMaterial({ color: 0x2f6aa8, roughness: 0.25, metalness: 0.35, transparent: true, opacity: 0.93 }));
  water.material.bumpMap = ripples(); water.material.bumpScale = 0.6; movers.push(t => { if (iceOn) return; const m = water.material.bumpMap; m.offset.set(t * 0.012, t * 0.035); });   // the river slides by (not when frozen)
  river = water; setRiver({ pollution: foul, state: riverWord });
  { const a = P.avenues, z = a.length > 1 ? (a[0].z + a[1].z) / 2 : P.z1 * 0.6;   // the river says how it is running
    labelsStatic.push({ get text() { return iceOn ? `The Danube · frozen${skaters ? ` · ${skaters} skating` : ''}` : riverWord ? `The Danube · ${riverWord}${foul > 0.01 ? ' ' + Math.round(foul * 100) + '%' : ''}` : 'The Danube'; }, get cls() { return iceOn ? 'river ice' : 'river ' + riverWord; }, x: 0, y: 1, z, r: 900 }); }
  // Skaters on the ice: little figures gliding in long loops between the bridges, as many as the town sent out today.
  {
    const N = 60, body = new THREE.InstancedMesh(new THREE.CapsuleGeometry(0.4, 0.95, 3, 8), new THREE.MeshStandardMaterial({ roughness: 0.8 }), N), tint = new THREE.Color();
    for (let i = 0; i < N; i++) body.setColorAt(i, tint.setHex([0xc83c3c, 0x3c64b4, 0xe8c040, 0x2e8a57, 0x8a3cb4, 0xf08a3c, 0xe8e8e8][i % 7]));
    body.count = 0; city.add(body);
    const m4 = new THREE.Matrix4(), q4 = new THREE.Quaternion(), s3 = new THREE.Vector3(1, 1, 1), v3 = new THREE.Vector3(), up = new THREE.Vector3(0, 1, 0);
    const z0 = 10, z1 = Math.max(60, P.z1 - 10);
    movers.push(t => {
      body.count = iceOn ? skaters : 0;
      for (let i = 0; i < body.count; i++) {
        const cz = z0 + hash(i, 31) * (z1 - z0), rx = RW * (0.25 + hash(i, 32) * 0.5), rz = 8 + hash(i, 33) * 26, sp = (0.25 + hash(i, 34) * 0.35) * (i % 2 ? 1 : -1), a = t * sp + hash(i, 35) * 6.28;
        const x = Math.cos(a) * rx * 0.9, z = cz + Math.sin(a) * rz;
        body.setMatrixAt(i, m4.compose(v3.set(x, -1.6 + 1.0, z), q4.setFromAxisAngle(up, a + (sp > 0 ? 0 : Math.PI)), s3));
      }
      body.instanceMatrix.needsUpdate = true;
    });
  }
  water.rotation.x = -Math.PI / 2; water.position.set(0, -1.6, (rz0 + rz1) / 2); water.receiveShadow = true; city.add(water);
  seaAndShore(X0, X1, add, box);
  // Stone embankments with a road on each bank.
  for (const s of [-1, 1]) { box(QUAY, 3, P.z1 + 60, 0x8e8a80, s * (RW + QUAY / 2), -2.9, P.z1 / 2); box(QUAY - 5, 0.1, P.z1 + 60, transit?.roads?.built ? 0x3b3c44 : 0x8a6d49, s * (RW + QUAY / 2 + 1), 0.1, P.z1 / 2); }

  // Quarters: streets, then each plot's pavement on top so the streets show between.
  // Each plot stands on a stone footing let into the slope.
  for (const l of P.lots) if (l.dist.d !== 12) box(l.w - 3, 16, l.d - 3, 0x8c8474, l.x, l.y - 16.02, l.z);

  // The road network. Until Town Hall paves it, every road is a dirt track.
  const paved = !!transit?.roads?.built;
  const ROADS = paved ? { highway: 0x2c2d33, main: 0x3a3b42, avenue: 0x3a3b42, ring: 0x404148, side: 0x45464c, lane: 0x55555a } : { highway: 0x2c2d33, main: 0x8a6d49, avenue: 0x8a6d49, ring: 0x8f7350, side: 0x94794f, lane: 0x9c8460 };
  const LIFT = { lane: 0.1, side: 0.13, ring: 0.16, avenue: 0.17, main: 0.19, highway: 0.21 };
  const ribbon = (r, color, lift, width) => {
    const len = Math.hypot(r.bx - r.ax, r.bz - r.az) || 1, n = Math.max(1, Math.ceil(len / 4)), ux = (r.bx - r.ax) / len, uz = (r.bz - r.az) / len, px = -uz * width / 2, pz = ux * width / 2;
    const pos = [], idx = [];
    for (let i = 0; i <= n; i++) {
      const x = r.ax + ux * len * i / n, z = r.az + uz * len * i / n, ht = (a, b) => Math.max(ground(a, b), 0) + lift + 0.25;
      pos.push(x + px, ht(x + px, z + pz), z + pz, x - px, ht(x - px, z - pz), z - pz);
      if (i < n) { const k = i * 2; idx.push(k, k + 2, k + 1, k + 1, k + 2, k + 3); }
    }
    const g = new THREE.BufferGeometry(); g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3)); g.setIndex(idx); g.computeVertexNormals();
    const m = new THREE.Mesh(g, flat(color)); m.receiveShadow = true; city.add(m); return m;
  };
  for (const r of P.roads) {
    ribbon(r, ROADS[r.kind], LIFT[r.kind], r.w);
    if (r.kind === 'highway') {   // the national road is always tarmac: a central reservation, lane lines and hard shoulders
      ribbon(r, 0x7f8a6a, LIFT.highway + 0.02, 1.4);
      for (const o of [-1, 1]) for (const f of [0.25, 0.46]) ribbon({ ...r, ax: r.ax + o * r.w * f, bx: r.bx + o * r.w * f }, f > 0.4 ? 0xe8e8e8 : 0xbfbfbf, LIFT.highway + 0.03, 0.25);
      continue;
    }
    if (paved && r.kind !== 'lane' && r.kind !== 'side') ribbon(r, 0xd8c078, LIFT[r.kind] + 0.03, 0.35);          // a centre line once there is tarmac
    if (!paved && r.kind !== 'lane') for (const o of [-1, 1]) ribbon({ ...r, ax: r.ax + (r.az === r.bz ? 0 : o * r.w * 0.22), bx: r.bx + (r.az === r.bz ? 0 : o * r.w * 0.22), az: r.az + (r.az === r.bz ? o * r.w * 0.22 : 0), bz: r.bz + (r.az === r.bz ? o * r.w * 0.22 : 0) }, 0x7a5f40, LIFT[r.kind] + 0.02, 0.9);   // wheel ruts
  }
  mountains(ribbon);
  // The grid: once there is a power station, pylons carry its lines to the nearest main road, and poles
  // with wires run along every main road and avenue and over every bridge.
  const station = P.lots.find(l => l.p.role === 'power');
  if (station) {
    const poles = [], wire = [], quay = RW + QUAY;
    const run = (ax, az, bx, bz, h, step) => {
      const len = Math.hypot(bx - ax, bz - az), n = Math.max(1, Math.round(len / step)); let prev = null;
      for (let i = 0; i <= n; i++) {
        const x = ax + (bx - ax) * i / n, z = az + (bz - az) * i / n, y = footY(x, z) - 0.3;
        poles.push([x, y, z, h, Math.atan2(bx - ax, bz - az)]);
        if (prev) for (const o of [-0.9, 0.9]) { const ox = o * (bz - az) / (len || 1), oz = -o * (bx - ax) / (len || 1), mx = (prev[0] + x) / 2, mz = (prev[2] + z) / 2, my = (prev[1] + y) / 2 + h - 0.5; wire.push(prev[0] + ox, prev[1] + h - 0.15, prev[2] + oz, mx + ox, my, mz + oz, mx + ox, my, mz + oz, x + ox, y + h - 0.15, z + oz); }
        prev = [x, y, z];
      }
    };
    for (const r of P.roads) if (r.kind === 'main' || r.kind === 'avenue') {
      const o = r.w / 2 + 1; if (r.az === r.bz) run(r.ax, r.az - o, r.bx, r.bz - o, 7.5, 30); else run(r.ax + o, r.az, r.bx + o, r.bz, 7.5, 30);
    }
    for (const a of P.avenues) run(-quay, a.z - (AVE - 5) / 2 + 0.6, quay, a.z - (AVE - 5) / 2 + 0.6, 6, 29);
    let near = null;
    for (const r of P.roads) if (r.kind === 'main') { const x = clamp(station.x, Math.min(r.ax, r.bx), Math.max(r.ax, r.bx)), d = Math.hypot(x - station.x, r.az - station.z); if (!near || d < near.d) near = { x, z: r.az - r.w / 2 - 1, d }; }
    if (near) run(station.x, station.z + station.d / 2 - 4, near.x, near.z, 17, 24);
    const pole = new THREE.InstancedMesh(new THREE.CylinderGeometry(0.16, 0.22, 1, 6), flat(0x4a4038), poles.length), arm = new THREE.InstancedMesh(new THREE.BoxGeometry(2.4, 0.18, 0.18), flat(0x4a4038), poles.length);
    const m4 = new THREE.Matrix4(), q4 = new THREE.Quaternion(), s3 = new THREE.Vector3(), v3 = new THREE.Vector3(), up = new THREE.Vector3(0, 1, 0);
    poles.forEach(([x, y, z, h, rot], i) => {
      pole.setMatrixAt(i, m4.compose(v3.set(x, y + h / 2, z), q4.identity(), s3.set(h > 10 ? 2.2 : 1, h, h > 10 ? 2.2 : 1)));
      arm.setMatrixAt(i, m4.compose(v3.set(x, y + h - 0.2, z), q4.setFromAxisAngle(up, rot), s3.set(h > 10 ? 1.8 : 1, 1, 1)));
    });
    pole.castShadow = true; city.add(pole, arm);
    const wg = new THREE.BufferGeometry(); wg.setAttribute('position', new THREE.Float32BufferAttribute(wire, 3));
    city.add(new THREE.LineSegments(wg, new THREE.LineBasicMaterial({ color: 0x1c1e24, transparent: true, opacity: 0.75 })));
  }
  // Traffic on the highway: lorries and cars in both directions, all day (it is through traffic, not Eden's own).
  // The coast road: a winding two-lane drive behind the dunes, from the embankments out along the shore to every
  // beach, with a lane curling down to a car park at each one. East of the river it passes the M0 roundabout.
  if (P.beaches) {
    const shore = x => { let z = coastZ(x) + 10; while (z > coastZ(x) - 600 && ground(x, z) < -0.5) z -= 4; return z; };
    const curve = pts => {   // a smooth road through the points, as short straight pieces on the ground
      for (let i = 0; i + 1 < pts.length; i++) ribbon({ ax: pts[i][0], az: pts[i][1], bx: pts[i + 1][0], bz: pts[i + 1][1] }, ROADS.side, LIFT.side + 0.02, 7.5);
      if (paved) for (let i = 0; i + 1 < pts.length; i += 2) ribbon({ ax: pts[i][0], az: pts[i][1], bx: pts[i + 1][0], bz: pts[i + 1][1] }, 0xd8c078, LIFT.side + 0.05, 0.3);
    };
    const dryUp = (x, z) => { let k = 0; while (ground(x, z) < 0.6 && k++ < 80) z -= 4; return z; };
    const wig = x => 26 * Math.sin(x / 85 + 1.3) + 14 * Math.sin(x / 37 + 0.4);
    const Hr = P.highway?.roundabout, Q = P.port, edge = RW + QUAY / 2;
    const zOf = x => {
      let z = shore(x) - 135 + wig(x);
      if (Q && x > Q.x0 - 90 && x < Q.x1 + 90) z = Math.min(z, Q.zq - 225);             // round the back of the port
      if (Hr) z = lerp(z, Hr.z, smooth(1 - Math.abs(x - Hr.x) / 70));                   // through the M0 roundabout
      return dryUp(x, z);
    };
    const east = Math.max(...P.beaches.map(k => k.x + k.half)), west = Math.min(...P.beaches.map(k => k.x - k.half));
    for (const [from, to] of [[edge, east + 20], [-edge, west - 20]]) {
      const pts = [], dir = Math.sign(to - from);
      pts.push([from, P.z1 + 20]);
      for (let x = from + dir * 40; dir > 0 ? x < to : x > to; x += dir * 8) {
        const t = smooth(Math.abs(x - from) / 260), z = lerp(P.z1 + 20 + wig(x) * 0.3, zOf(x), t);
        pts.push([x, dryUp(x, z)]);
      }
      // ease the corners: two passes of neighbour averaging
      for (let pass = 0; pass < 2; pass++) for (let i = 1; i + 1 < pts.length; i++) pts[i][1] = dryUp(pts[i][0], (pts[i - 1][1] + 2 * pts[i][1] + pts[i + 1][1]) / 4);
      curve(pts);
      const mid = pts[Math.floor(pts.length * 0.55)];
      labelsStatic.push({ text: 'Coast Road', cls: 'land', x: mid[0], y: 5, z: mid[1], r: 700 });
    }
    // A lane down to each beach and a little car park at the top of the sand.
    for (const b of P.beaches) {
      const zr = zOf(b.x), zb = shore(b.x) - Math.min(130, b.half * 0.6) - 22, pts = [];
      if (zb - zr < 12) continue;
      for (let k = 0; k <= 10; k++) { const u = k / 10, x = b.x - 30 + 30 * u + 14 * Math.sin(u * Math.PI * 1.5), z = lerp(zr, zb, u); pts.push([x, z]); }
      curve(pts);
      const cp = new THREE.Mesh(new THREE.BoxGeometry(34, 0.3, 16), flat(paved ? 0x45464c : 0x94794f)); cp.position.set(b.x, Math.max(ground(b.x, zb), 0) + 0.3, zb + 4); cp.receiveShadow = true; city.add(cp);
      for (let k = 0; k < 4; k++) box(4, 1.6, 2, [0xd8433a, 0x2f6fb5, 0xf0f2f4, 0x3a8a4a][(k + Math.round(b.x)) % 4], b.x - 12 + k * 8, Math.max(ground(b.x, zb), 0) + 0.45, zb + 4);
    }
  }
  if (P.highway?.roundabout) {   // where the M0 ends: a roundabout with a grassy island, short of the shore
    const o = P.highway.roundabout, y = Math.max(ground(o.x, o.z), 0);
    const disc = new THREE.Mesh(new THREE.CylinderGeometry(o.r + 6, o.r + 6, 0.5, 40), flat(0x2c2d33)); disc.position.set(o.x, y + 0.2, o.z); disc.receiveShadow = true; city.add(disc);
    const isle = new THREE.Mesh(new THREE.CylinderGeometry(o.r - 3, o.r - 2, 1.1, 32), flat(0x5f8a4a)); isle.position.set(o.x, y + 0.55, o.z); isle.receiveShadow = true; city.add(isle);
    box(0.4, 4, 0.4, 0x8a8a8a, o.x, y + 1, o.z); box(3.4, 1.6, 0.25, 0x2f6fb5, o.x, y + 4, o.z - 0.3);
    labelsStatic.push({ text: 'M0 ends · Port of Eden →', cls: 'land', x: o.x + 10, y: 8, z: o.z + 10, r: 500 });
  }
  if (P.highway) {
    // Each vehicle is three instanced meshes sharing one matrix: its paintwork (tinted per vehicle), the dark parts
    // (glass, tyres, grille) and the lamps (white headlamps, red tail lamps).
    const H = P.highway, N = 34, V = vehicleGeo();
    const kinds = [...Array(N)].map((_, i) => ({ dir: i % 2 ? 1 : -1, lane: i % 4 < 2 ? 0.14 : 0.35, speed: 18 + hash(i, 3) * 14, off: hash(i, 4), lorry: hash(i, 5) < 0.25 }));
    const fleet = t => { const n = kinds.filter(k => k.lorry === (t === 'lorry')).length, g = V[t];
      const paint = new THREE.InstancedMesh(g.paint, new THREE.MeshStandardMaterial({ roughness: 0.35, metalness: 0.45 }), n);
      const dark = new THREE.InstancedMesh(g.dark, new THREE.MeshStandardMaterial({ color: 0x1b1f26, roughness: 0.3, metalness: 0.3 }), n);
      const lamp = new THREE.InstancedMesh(g.lamp, new THREE.MeshBasicMaterial({ vertexColors: true }), n);
      paint.castShadow = dark.castShadow = true; city.add(paint, dark, lamp); return { paint, dark, lamp, k: 0 }; };
    const sets = { car: fleet('car'), lorry: fleet('lorry') };
    const tint = new THREE.Color(), m4 = new THREE.Matrix4(), q4 = new THREE.Quaternion(), s3 = new THREE.Vector3(1, 1, 1), v3 = new THREE.Vector3(), up = new THREE.Vector3(0, 1, 0);
    const CAR_COL = [0xb8242c, 0x2c58a8, 0xeeeeee, 0x22252b, 0x9aa0a8, 0xd2a03c, 0x2f6e4a, 0x6a2c5a];
    kinds.forEach((k, i) => { const S = sets[k.lorry ? 'lorry' : 'car']; k.set = S; k.slot = S.k++; S.paint.setColorAt(k.slot, tint.setHex(k.lorry ? [0xc83c3c, 0x2c58a8, 0xe8c040, 0x3a7a4a, 0xe8e8e8][i % 5] : CAR_COL[Math.floor(hash(i, 6) * CAR_COL.length)])); });
    const len = H.z1 - H.z0;
    movers.push(t => {
      kinds.forEach(k => {
        const u = ((t * k.speed / len + k.off) % 1 + 1) % 1, z = k.dir > 0 ? H.z0 + u * len : H.z1 - u * len, x = H.x + k.dir * H.w * k.lane;
        const ahead = footY(x, z + k.dir * 2), behind = footY(x, z - k.dir * 2), pitch = Math.atan2(ahead - behind, 4);
        q4.setFromAxisAngle(up, k.dir > 0 ? 0 : Math.PI).multiply(new THREE.Quaternion().setFromAxisAngle(new THREE.Vector3(1, 0, 0), -pitch));
        m4.compose(v3.set(x, footY(x, z) + 0.12, z), q4, s3);
        k.set.paint.setMatrixAt(k.slot, m4); k.set.dark.setMatrixAt(k.slot, m4); k.set.lamp.setMatrixAt(k.slot, m4);
      });
      for (const S of Object.values(sets)) for (const m of [S.paint, S.dark, S.lamp]) m.instanceMatrix.needsUpdate = true;
    });
    for (const z of [H.z0 + 70, H.z1 - 70]) labelsStatic.push({ text: 'M0 highway', cls: 'land', x: H.x + 16, y: 6, z, r: 700 });
    if (P.park) labelsStatic.push({ text: 'Business Park', cls: 'land', x: (P.park.x0 + P.park.x1) / 2, y: 14, z: P.park.z0 - 8, r: 700 });
  }
  railway();
  stations();
  signals();
  if (P.plaza) {
    const s = P.plaza, cx = s.x, cz = s.z, py = s.y;
    box(s.w - 3, 0.3, s.d - 3, 0xb9aa8c, cx, py + 0.05, cz); box(s.w - 3, 16, s.d - 3, 0x8c8474, cx, py - 16, cz);
    const basin = add(new THREE.Mesh(new THREE.CylinderGeometry(6, 6.6, 1, 32), flat(0xd6d6dc))); basin.position.set(cx, py + 0.8, cz);
    const pool = add(new THREE.Mesh(new THREE.CylinderGeometry(5.3, 5.3, 0.2, 32), flat(0x3f86d2, { roughness: 0.2, metalness: 0.3 })), false); pool.position.set(cx, py + 1.3, cz);
    const jet = add(new THREE.Mesh(new THREE.ConeGeometry(0.9, 6, 12), flat(0xd8ecff, { transparent: true, opacity: 0.8 })), false); jet.position.set(cx, py + 4, cz);
    movers.push(t => jet.scale.y = 0.8 + 0.25 * Math.sin(t * 3));
    labelsStatic.push({ text: "Founders' Square", cls: 'land', x: cx, y: P.plaza.y + 8, z: cz, r: 600 });
  }

  // Trees, all drawn in one go.
  const trees = [];
  const outLots = P.lots.filter(l => l.out);
  const inFarm = (x, z) => (P.farms || []).some(f => x > f.x0 - 10 && x < f.x1 + 10 && z > f.z0 - 10 && z < f.z1 + 16) || (P.roads.some(r => r.farm && Math.abs(r.ax - r.bx) < 1 && Math.abs(x - r.ax) < 8 && z > Math.min(r.az, r.bz) && z < Math.max(r.az, r.bz)));
  const tree = (x, z, s = 1) => { if (inFarm(x, z)) return; if (P.coast != null && (z > coastZ(x) - lerp(30, 160, beachAt(x)) - 6 || ground(x, z) < -0.8 || inPort(x, z))) return; if (!outLots.some(l => Math.abs(x - l.x) < l.w / 2 + 6 && Math.abs(z - l.z) < l.d / 2 + 6)) trees.push([x, ground(x, z), z, s]); };
  farmland(trees, box);
  // Parkland on the spare ground of stretched quarters: clumps of trees, kept off the streets.
  const offRoad = (x, z) => !P.roads.some(r => { const dx = r.bx - r.ax, dz = r.bz - r.az, L2 = dx * dx + dz * dz || 1, u = clamp(((x - r.ax) * dx + (z - r.az) * dz) / L2, 0, 1); return Math.hypot(x - r.ax - dx * u, z - r.az - dz * u) < r.w / 2 + 3; });
  for (const d of P.districts) if (d.green) {
    const g = d.green, n = Math.floor((d.x1 - d.x0) * (g.z1 - g.z0) / 90);
    for (let i = 0; i < n; i++) { const x = lerp(d.x0 + 4, d.x1 - 4, hash(i + d.d * 7919, 21)), z = lerp(g.z0 + 2, g.z1 - 2, hash(i + d.d * 7919, 22)); if (noise(x / 26, z / 26) > 0.42 && offRoad(x, z)) trees.push([x, ground(x, z), z, 0.7 + hash(i, 23) * 0.7]); }
  }
  for (let i = 0; i < 5200; i++) {
    const x = lerp(X0 + 20, -RW - QUAY - 6, hash(i, 1)), z = lerp(Z0 + 20, Z1 - 20, hash(i, 2));
    if (P.districts.some(d => x > d.x0 - 5 && x < d.x1 + 5 && z > d.z0 - 5 && z < d.z1 + 5)) continue;
    if (noise(x / 70, z / 70) > 0.3) tree(x, z, 0.8 + hash(i, 3) * 0.9);
  }
  for (let i = 0; i < 900; i++) { const x = lerp(P.xe + 10, X1 - 20, hash(i, 5)), z = lerp(Z0 + 20, Z1 - 20, hash(i, 6)); if (noise(x / 50, z / 50) > 0.55) tree(x, z, 0.8 + hash(i, 7) * 0.6); }
  if (P.isle) for (let i = 0; i < 260; i++) { const z = lerp(P.isle.z0 + 8, P.isle.z1 - 8, hash(i, 8)), x = (hash(i, 9) - 0.5) * 34; if (ground(x, z) > 0.5 && !P.lots.some(l => l.dist.d === 12 && Math.abs(l.x - x) < 13 && Math.abs(l.z - z) < l.d / 2 - 2 && !['park'].includes(l.p.role))) tree(x, z, 0.8 + hash(i, 10) * 0.7); }
  for (const r of P.roads) if (r.kind === 'avenue' || (r.kind === 'main' && r.ax > 0)) {
    const len = Math.hypot(r.bx - r.ax, r.bz - r.az), ux = (r.bx - r.ax) / len, uz = (r.bz - r.az) / len, off = r.w / 2 + 1.3;
    for (let t = 8; t < len - 4; t += 13) for (const o of [-1, 1]) tree(r.ax + ux * t - uz * off * o, r.az + uz * t + ux * off * o, 0.8);
  }

  // Buildings.
  P.lots.forEach(lot => {
    const turn = lot.p.role === 'town_hall' && lot.w > lot.d;
    if (turn) [lot.w, lot.d] = [lot.d, lot.w];
    const g = makeBuilding(lot, tree);
    if (turn) { [lot.w, lot.d] = [lot.d, lot.w]; g.rotation.y = Math.PI / 2; }
    g.position.set(lot.x, lot.y, lot.z); g.userData.pid = lot.p.id; lot.group = g; city.add(g);
    g.traverse(o => { if (o.isMesh) { o.castShadow = true; o.receiveShadow = true; } });
  });

  oldTown(box, add);

  // Castle Hill's white ramparts: the Fisherman's Bastion looks out over the river.
  const castle = P.districts.find(d => d.d === 11);
  if (castle) {
    const x = castle.x1 - 2;
    for (let z = castle.z0 + 4; z < castle.z1; z += 16) {
      const y = ground(x, z);
      box(2.4, 9, 16, 0xeeeae0, x, y - 4, z + 8);
      const t = add(new THREE.Mesh(new THREE.CylinderGeometry(2.6, 3, 13, 12), flat(0xf0ece2))); t.position.set(x, y + 2.5, z);
      const cap = add(new THREE.Mesh(new THREE.ConeGeometry(3.4, 6, 12), flat(0xc9c2b4))); cap.position.set(x, y + 12, z);
    }
    labelsStatic.push({ text: "Fisherman's Bastion", cls: 'land', x, y: castle.elev + 18, z: (castle.z0 + castle.z1) / 2, r: 420 });
  }

  // Bridges, each in its own dress.
  P.avenues.forEach((a, i) => bridge(a, i, box, add));

  // Yellow trams on the Pest embankment, buses on the avenues, boats on the river.
  for (let k = 0; k < 3; k++) {
    const t = new THREE.Group(); for (let j = 0; j < 3; j++) box(2.6, 3, 8.4, 0xf2c41c, 0, 0.5, j * 9, t); box(1.6, 0.5, 26, 0xf7f3e6, 0, 3.5, 9, t);
    t.position.x = RW + 4; city.add(t); t.userData.board = { kind: 'tram', line: (transit?.lines || []).find(l => l.kind === 'tram' && l.stage === 'open')?.id, what: 'Tram on the Pest embankment' }; if (t.userData.board.line) P.boardables.push(t);
    movers.push(time => { const L = P.z1 + 30, u = ((time * 14 + k * L * 2 / 3) % (2 * L)); t.position.z = u < L ? u : 2 * L - u; });
  }
  // Buses, once the town runs a service: blue ones, each working one cross-town road from end to end over its bridge,
  // keeping to the right, pulling in at every stop. (?buses=6 in the address previews them before the town has any.)
  const buses = Math.min(Number(new URLSearchParams(globalThis.location?.search || '').get('buses')) || transit?.bus?.buses || 0, 12);
  if (buses && P.avenues.length) {
    const xa = P.xw + 26, xb = P.xe - 22, run = xb - xa, STOP = 96, quay = RW + QUAY, onBridge = x => Math.abs(x) < quay + 12;
    const roadY = (x, z) => Math.max(bridgeLift(x) + (Math.abs(x) < quay ? 0.4 : 0), ground(x, z)) + 0.45;
    // Stops: a glass shelter and a sign on each side of the road.
    for (const a of P.avenues) for (let x = xa + STOP; x < xb - 10; x += STOP) {
      if (onBridge(x)) continue;
      for (const o of [-1, 1]) {
        const z = a.z + o * (AVE / 2 - 0.4), y = ground(x, z);
        box(4.2, 0.12, 1.5, 0x8a8f98, x, y + 2.5, z); box(4, 2.2, 0.08, busGlass, x, y + 0.3, z + o * 0.66).castShadow = false;
        for (const e of [-1, 1]) box(0.1, 2.5, 0.1, 0x5a6068, x + e * 1.95, y, z + o * 0.6);
        box(3.2, 0.12, 0.5, 0xd9a25a, x, y + 0.55, z + o * 0.3);                                    // a bench
        box(0.1, 3.2, 0.1, 0x5a6068, x + 2.9, y, z); box(0.08, 0.7, 0.7, 0x1e63b5, x + 2.9, y + 3.1, z);   // the stop sign
      }
    }
    for (let k = 0; k < buses; k++) {
      const a = P.avenues[k % P.avenues.length], bus = makeBus(); city.add(bus); bus.userData.board = { kind: 'bus', what: `Bus over ${a.name}` }; P.boardables.push(bus);
      movers.push(time => {
        // Out and back; the sine slows the bus to a halt at every stop and lets it pull away again.
        const t = (time * 9 + hash(k, 77) * run * 2) % (2 * run), east = t < run, d = east ? t : t - run;
        const along = clamp(d - (STOP / (2 * Math.PI)) * 0.92 * Math.sin((2 * Math.PI * (d - (east ? 0 : run % STOP))) / STOP), 0, run);
        const x = east ? xa + along : xb - along, z = a.z + (east ? 3.3 : -3.3), y = roadY(x, z);
        bus.position.set(x, y, z);
        bus.rotation.set(0, east ? 0 : Math.PI, Math.atan2(roadY(x + (east ? 2.5 : -2.5), z) - roadY(x - (east ? 2.5 : -2.5), z), 5));
      });
    }
  }
  // River traffic keeps to the right: downstream on the Buda side, round, and back up on the Pest side. The fairway
  // swings wide round Margaret Island and narrows to the navigation channel between the piers of each bridge.
  const marks = [[-130, 12]];
  if (P.isle) marks.push([P.isle.z0 + 12, 33], [P.isle.z1 - 20, 33]);
  P.avenues.forEach((a, i) => marks.push([a.z - 12, channelOf(i)], [a.z + 12, channelOf(i)]));
  marks.push([P.z1 + 130, 12]); marks.sort((m, n) => m[0] - n[0]);
  const fairway = z => { for (let i = 1; i < marks.length; i++) if (z <= marks[i][0]) return lerp(marks[i - 1][1], marks[i][1], smooth((z - marks[i - 1][0]) / (marks[i][0] - marks[i - 1][0] || 1))); return 12; };
  const zA = -130, zB = P.z1 + 130, straight = zB - zA, endR = 12, lap = 2 * straight + 2 * Math.PI * endR;
  const course = u => {
    u = ((u % lap) + lap) % lap;
    if (u < straight) return [-fairway(zA + u), zA + u];
    if ((u -= straight) < Math.PI * endR) { const a = u / endR; return [-endR * Math.cos(a), zB + endR * Math.sin(a)]; }
    if ((u -= Math.PI * endR) < straight) return [fairway(zB - u), zB - u];
    const a = (u - straight) / endR; return [endR * Math.cos(a), zA - endR * Math.sin(a)];
  };
  const fleet = ['cruise', 'ferry', 'barge', 'ferry', 'launch', 'cruise'];
  fleet.forEach((kind, k) => {
    const boat = makeBoat(kind); boat.scale.setScalar(0.85); city.add(boat);
    const fl = (transit?.lines || []).find(l => l.kind === 'ferry' && l.stage === 'open');
    if (kind === 'ferry' && fl) { boat.userData.board = { kind: 'ferry', line: fl.id, what: `${fl.id} Danube ferry` }; P.boardables.push(boat); }
    movers.push(time => {
      const u = time * 6 + k * lap / fleet.length, [x, z] = course(u), [x2, z2] = course(u + 1.5);   // all at one speed, so nobody runs anybody down
      boat.position.set(x, -1.6 + Math.sin(time * 1.3 + k) * 0.07, z);
      boat.rotation.set(Math.sin(time * 0.9 + k * 2) * 0.012, Math.atan2(-(x2 - x), -(z2 - z)), Math.sin(time * 1.1 + k) * 0.02);
      boat.userData.foam.opacity = 0.32 + 0.14 * Math.sin(time * 3 + k);
    });
  });

  // Plant the trees.
  const trunk = new THREE.InstancedMesh(new THREE.CylinderGeometry(0.35, 0.5, 2.4, 6), flat(0x5a4632), trees.length);
  const crown = new THREE.InstancedMesh(new THREE.IcosahedronGeometry(2.4, 0), new THREE.MeshStandardMaterial({ roughness: 1, flatShading: true }), trees.length);
  const m = new THREE.Matrix4(), q = new THREE.Quaternion(), s = new THREE.Vector3(), v = new THREE.Vector3();
  trees.forEach(([x, y, z, k], i) => {
    trunk.setMatrixAt(i, m.compose(v.set(x, y + 1.2 * k, z), q, s.set(k, k, k)));
    crown.setMatrixAt(i, m.compose(v.set(x, y + 3.6 * k, z), q.setFromAxisAngle(THREE.Object3D.DEFAULT_UP, hash(i, 4) * 6), s.set(k, k * (1 + hash(i, 12) * 0.5), k)));
    crown.setColorAt(i, c.setHSL(0.30 + hash(i, 13) * 0.06, 0.45, 0.22 + hash(i, 14) * 0.12));
  });
  crown.castShadow = true; city.add(trunk, crown); crowns = crown;

  people();
  effects();
  applyEra();
  dress();
  for (const d of P.districts) labelsStatic.push({ text: d.name, cls: 'dist', x: (d.x0 + d.x1) / 2, y: d.elev + 4, z: (d.z0 + d.z1) / 2, far: true });
}
const labelsStatic = [];
// How high the avenue's deck stands at x: flat on land, arched over the water.
// The bridges arch high enough for the river boats to pass beneath.
const BRIDGE_STYLE = ['margaret', 'chain', 'cable', 'liberty', 'plain', 'truss'];
// Where the navigation channel runs under a bridge of each style: mid-way between two piers.
const channelOf = i => ({ margaret: 22.5, plain: 14, truss: 14 }[BRIDGE_STYLE[Math.min(i, 5)]] ?? 9);
const bridgeLift = x => Math.abs(x) < RW + QUAY ? 8.2 * Math.cos(Math.abs(x) / (RW + QUAY) * Math.PI / 2) : 0;

function bridge(a, i, box, add) {
  const style = BRIDGE_STYLE[Math.min(i, 5)];
  const col = { margaret: 0xdcbc62, chain: 0x565a64, cable: 0xf2f2f4, liberty: 0x3e8062, plain: 0x9aa0aa, truss: 0x70788a }[style];
  const L = (RW + QUAY) * 2, W = AVE - 5, g = new THREE.Group(); g.position.z = a.z; city.add(g);
  const N = 28;
  for (let k = 0; k < N; k++) {   // the deck, in a gentle arch
    const x0 = -L / 2 + k * L / N, x1 = x0 + L / N, xm = (x0 + x1) / 2, y = bridgeLift(xm);
    const seg = box(L / N + 0.3, 1.2, W, 0x3a3b43, xm, y - 0.7, 0, g); seg.rotation.z = Math.atan2(bridgeLift(x1) - bridgeLift(x0), L / N);
    for (const s of [-1, 1]) box(L / N + 0.3, 1.1, 0.5, col, xm, y + 0.5, s * W / 2, g);
  }
  const piers = style === 'margaret' ? [-30, -15, 0, 15, 30] : style === 'plain' || style === 'truss' ? [-28, 0, 28] : [-24, 24];
  for (const x of piers) box(5, bridgeLift(x) + 5.6, W + 4, 0xb8b2a4, x, -7, 0, g);
  const curve = (pts, r, c) => { const m = new THREE.Mesh(new THREE.TubeGeometry(new THREE.CatmullRomCurve3(pts.map(p => new THREE.Vector3(...p))), 40, r, 6), flat(c)); m.castShadow = true; g.add(m); };
  if (style === 'chain' || style === 'liberty' || style === 'cable') {
    const top = style === 'cable' ? 26 : 21, stone = style === 'chain' ? 0xdcd4c2 : col;
    for (const x of [-24, 24]) {
      const y = bridgeLift(x);
      for (const s of [-1, 1]) box(style === 'cable' ? 2 : 4, top, 3, stone, x, y, s * (W / 2 + 0.5), g);
      box(style === 'cable' ? 2 : 4, 3, W + 4, stone, x, y + top - 3, 0, g);
      if (style === 'chain') box(5, 1.2, W + 5, 0xcfc6b2, x, y + top, 0, g);
      if (style === 'liberty') for (const s of [-1, 1]) { const b = add(new THREE.Mesh(new THREE.SphereGeometry(1.1, 10, 8), flat(0xe2be50, { metalness: 0.6, roughness: 0.4 }))); b.position.set(x, y + top + 1.6, a.z + s * (W / 2 + 0.5)); }
    }
    for (const s of [-1, 1]) {
      const z = s * (W / 2 + 0.5), sag = style === 'cable' ? 5 : 6, yt = bridgeLift(24) + top - 1;
      curve([[-L / 2 + 2, 1.5, z], [-40, yt * 0.45, z], [-24, yt, z], [-12, lerp(bridgeLift(0) + sag, yt, 0.25), z], [0, bridgeLift(0) + sag, z], [12, lerp(bridgeLift(0) + sag, yt, 0.25), z], [24, yt, z], [40, yt * 0.45, z], [L / 2 - 2, 1.5, z]], style === 'cable' ? 0.28 : 0.45, style === 'chain' ? IRON : col);
      for (let x = -44; x <= 44; x += 4) {
        const t = Math.abs(x) <= 24 ? lerp(bridgeLift(0) + sag, yt, Math.pow(Math.abs(x) / 24, 2)) : lerp(yt, 1.5, (Math.abs(x) - 24) / (L / 2 - 26));
        const y = bridgeLift(x) + 0.6; if (t - y > 1) box(0.22, t - y, 0.22, style === 'chain' ? IRON : col, x, y, z, g);
      }
    }
  } else if (style === 'margaret') {
    for (const s of [-1, 1]) for (let k = 0; k < 6; k++) { const xa = -45 + k * 15; curve([[xa, -1.5, s * W / 2], [xa + 7.5, bridgeLift(xa + 7.5) - 1.6, s * W / 2], [xa + 15, -1.5, s * W / 2]], 0.55, col); }
  } else if (style === 'truss') {
    for (const s of [-1, 1]) { for (let x = -42; x < 42; x += 6) { const y = bridgeLift(x + 3) + 0.4; box(0.5, 7, 0.5, col, x, y, s * W / 2, g); const d = box(0.4, 9.2, 0.4, col, x + 3, y, s * W / 2, g); d.rotation.z = (x / 6 % 2 ? 1 : -1) * 0.7; } box(86, 0.6, 0.6, col, 0, bridgeLift(20) + 7, s * W / 2, g); }
  }
  labelsStatic.push({ text: a.name, cls: 'bridge', x: 0, y: 30, z: a.z, r: 700 });
}

// One building (or park, or airport) on its plot. Local origin: the middle of the plot, at ground level. South is +z.
function makeBuilding(lot, tree) {
  const p = lot.p, role = p.role, id = p.id, g = new THREE.Group(), W = lot.w - 7, D = lot.d - 8, r = k => hash(id, k);
  const tenement = lot.dist.d === 1, buda = lot.dist.side === 'buda';
  lot.mats = []; lot.height = 6;
  const yard = (color, h = 0.25) => { const m = new THREE.Mesh(new THREE.BoxGeometry(lot.w - 3.5, h, lot.d - 3.5), flat(color)); m.position.y = h / 2; g.add(m); return m; };
  const walls = (w, h, d, color, x = 0, y = 0, z = 0, opt = {}) => {
    const mat = new THREE.MeshStandardMaterial({ color, map: WIN, emissiveMap: WIN_LIT, emissive: opt.glow ?? 0xffcf7a, emissiveIntensity: 0, roughness: 0.85 });
    mat.userData = { base: color, wall: true };
    lot.mats.push(mat);
    const m = new THREE.Mesh(windowBox(w, h, d), mat); m.position.set(x, y + h / 2, z); g.add(m); lot.height = Math.max(lot.height, y + h); return m;
  };
  const part = (geo, color, x, y, z, extra) => { const m = new THREE.Mesh(geo, flat(color, extra)); m.position.set(x, y, z); g.add(m); return m; };
  const solid = (w, h, d, color, x = 0, y = 0, z = 0, extra) => { lot.height = Math.max(lot.height, y + h); return part(new THREE.BoxGeometry(w, h, d), color, x, y + h / 2, z, extra); };
  const gable = (w, d, rise, color, x, y, z) => { lot.height = Math.max(lot.height, y + rise); return part(prism(w + 1, d + 1, rise), color, x, y, z); };
  const hipR = (w, d, rise, color, x, y, z) => { lot.height = Math.max(lot.height, y + rise); return part(hip(w + 0.8, d + 0.8, rise), color, x, y, z); };
  const dome = (rad, color, x, y, z, sy = 1) => { const m = part(new THREE.SphereGeometry(rad, 20, 10, 0, Math.PI * 2, 0, Math.PI / 2), color, x, y, z, { roughness: 0.6, metalness: 0.2 }); m.scale.y = sy; lot.height = Math.max(lot.height, y + rad * sy); return m; };
  const spire = (rad, h, color, x, y, z, seg = 8) => { lot.height = Math.max(lot.height, y + h); return part(new THREE.ConeGeometry(rad, h, seg), color, x, y + h / 2, z); };
  const cyl = (rad, h, color, x, y, z) => { lot.height = Math.max(lot.height, y + h); return part(new THREE.CylinderGeometry(rad, rad, h, 14), color, x, y + h / 2, z); };
  const plaster = PLASTER[Math.floor(r(11) * PLASTER.length)], tile = r(12) < 0.33 ? SLATE : new THREE.Color(TERRACOTTA).multiplyScalar(0.9 + r(13) * 0.25).getHex();
  const garden = n => { for (let k = 0; k < n; k++) tree(lot.x + (r(60 + k) - 0.5) * (lot.w - 8), lot.z + (r(70 + k) - 0.5) * (lot.d - 8), 0.7 + r(80 + k) * 0.5); };
  const paving = buda ? 0x8c8674 : 0x8a857a;

  switch (role) {
    case 'park': case 'sports': case 'cemetery': {
      yard(role === 'cemetery' ? 0x5a7058 : role === 'sports' ? 0x3f9a4a : 0x3f8a48, 0.3);
      lot.height = 4;
      if (role === 'park') { garden(9); if (/Lake/.test(p.name)) { const l = part(new THREE.CylinderGeometry(6, 6, 0.1, 24), 0x3f7ec8, 4, 0.36, 1, { roughness: 0.2, metalness: 0.3 }); l.scale.z = 0.6; } }
      if (role === 'sports') { solid(W - 4, 0.05, D - 4, 0x4bb058, 0, 0.3); for (const [w, d, x, z] of [[W - 6, 0.3, 0, -D / 2 + 3], [W - 6, 0.3, 0, D / 2 - 3], [0.3, D - 6, -W / 2 + 3, 0], [0.3, D - 6, W / 2 - 3, 0], [0.3, D - 6, 0, 0]]) solid(w, 0.04, d, 0xf2f2f2, x, 0.36, z); solid(W - 4, 2.5, 2, 0x9aa0ae, 0, 0.3, -D / 2 + 0.5); }
      if (role === 'cemetery') { for (let x = -W / 2 + 2; x < W / 2; x += 3) for (let z = -D / 2 + 2; z < D / 2; z += 3.4) solid(0.9, 1.3, 0.3, 0xd6d6d6, x, 0.3, z); garden(3); }
      break;
    }
    case 'airport': {
      const run = Math.min(p.airport?.runways || 1, 4), term = Math.min(p.airport?.terminals || 1, 6);
      yard(0x4f8a4c, 0.2);
      solid(lot.w - 10, 0.1, 30, 0x8a8c92, 0, 0.2, -lot.d / 2 + 34);
      const tw = Math.min(30, (lot.w * 0.6) / term - 3);
      for (let k = 0; k < term; k++) {
        const x = -lot.w / 2 + 12 + tw / 2 + k * (tw + 3);
        walls(tw, 8, 14, 0xe6e8ee, x, 0.2, -lot.d / 2 + 14); const roof = part(new THREE.CylinderGeometry(7, 7, tw, 16, 1, false, 0, Math.PI), 0x3c78be, x, 8.2, -lot.d / 2 + 14, { metalness: 0.4, roughness: 0.4 }); roof.rotation.z = Math.PI / 2; roof.scale.set(0.35, 1, 1);
        plane(g, x, 0.3, -lot.d / 2 + 34, 0.9, 0);
      }
      const tx = lot.w * 0.18; cyl(1.6, 26, 0xdfe2e8, tx, 0.2, -lot.d / 2 + 12); cyl(3.4, 4, 0x2a3440, tx, 26.2, -lot.d / 2 + 12); const bea = part(new THREE.SphereGeometry(0.8), 0xff4030, tx, 31, -lot.d / 2 + 12, { emissive: 0xff2010, emissiveIntensity: 2 });
      walls(32, 9, 20, 0x969aa4, lot.w / 2 - 26, 0.2, -lot.d / 2 + 16); const hr = part(new THREE.CylinderGeometry(10, 10, 32, 16, 1, false, 0, Math.PI), 0x707682, lot.w / 2 - 26, 9.2, -lot.d / 2 + 16); hr.rotation.z = Math.PI / 2; hr.scale.set(0.4, 1, 1);
      for (let k = 0; k < run; k++) {
        const z = -lot.d / 2 + 62 + k * LOT_D * 0.95; solid(lot.w - 14, 0.1, 13, 0x3c3d44, 0, 0.22, z);
        for (let x = -lot.w / 2 + 26; x < lot.w / 2 - 26; x += 14) solid(7, 0.05, 0.7, 0xf0f0f0, x, 0.33, z);
        for (const s of [-1, 1]) for (let j = -2; j <= 2; j++) solid(8, 0.05, 0.9, 0xf0f0f0, s * (lot.w / 2 - 14), 0.33, z + j * 2.2);
      }
      // Traffic, on one runway: a departure rolls and climbs away east; once it is clear an arrival glides in from
      // the west, touches down, brakes, turns off and taxis to the terminal. Then the next departure.
      const runZ = -lot.d / 2 + 62, apronZ = -lot.d / 2 + 34, x0 = -lot.w / 2 + 20, x1 = lot.w / 2 - 40;
      const dep = plane(g, 0, 0.4, runZ, 1.1, Math.PI / 2), arr = plane(g, 0, 0.4, runZ, 1.1, Math.PI / 2);
      movers.push(t => {
        const s = (t / 34 + (id % 7) * 0.13) % 1;
        // Departure: the first half of the cycle.
        dep.visible = s < 0.5;
        if (dep.visible) { const u = s / 0.5; dep.position.set(lerp(x0, lot.w / 2 + 160, u * u), 0.4 + Math.max(0, u - 0.55) * 260, runZ); dep.rotation.set(0, Math.PI / 2, u > 0.55 ? 0.22 : 0); }
        // Arrival: the second half — approach, touchdown, roll-out, taxi in.
        arr.visible = s >= 0.42;
        if (!arr.visible) return;
        const v = (s - 0.42) / 0.58;
        if (v < 0.5) { const a = v / 0.5; arr.position.set(lerp(x0 - 560, x0 + 10, a), lerp(118, 0.4, a), runZ); arr.rotation.set(0, Math.PI / 2, a > 0.9 ? lerp(0.07, 0, (a - 0.9) / 0.1) : 0.07); }
        else if (v < 0.8) { const b = (v - 0.5) / 0.3; arr.position.set(lerp(x0 + 10, x1, 1 - (1 - b) * (1 - b)), 0.4, runZ); arr.rotation.set(0, Math.PI / 2, 0); }
        else { const c = (v - 0.8) / 0.2, turn = smooth(Math.min(1, c * 1.6)); arr.position.set(x1 - 6 * turn, 0.4, lerp(runZ, apronZ + 6, smooth(c))); arr.rotation.set(0, lerp(Math.PI / 2, Math.PI, turn), 0); }
      });
      lot.height = 32; break;
    }
    case 'construction': {
      yard(0x8a7a62); const pct = p.site?.built_pct || 0, h = 4 + pct * 18;
      solid(W - 6, h, D - 4, 0x96826a, 0, 0.25);
      for (let y = 3; y < h; y += 3.4) solid(W - 5.4, 0.25, D - 3.4, 0xf0be14, 0, y);
      const cx = -W / 2 + 2, cz = -D / 2 + 2, ch = h + 16; solid(1.2, ch, 1.2, 0xf0be14, cx, 0.25, cz); const jib = solid(26, 1, 1, 0xf0be14, cx + 8, ch - 1, cz); solid(3, 2.4, 2.4, 0x55585f, cx - 4.4, ch - 2, cz);
      movers.push(t => { jib.rotation.y = Math.sin(t * 0.2 + id) * 0.8; jib.position.x = cx + 8 * Math.cos(jib.rotation.y); jib.position.z = cz - 8 * Math.sin(jib.rotation.y); });
      break;
    }
    case 'town_hall': {   // Parliament: long along the river, a forest of spires, the great red dome
      yard(0xc9c0aa); const L = lot.d - 8, w = 15, h = 13;
      walls(w, h, L, LIME); gable(L, w, 5, RED_ROOF, 0, h, 0).rotation.y = Math.PI / 2;
      for (const s of [-1, 1]) { walls(w + 5, h + 2, 8, LIME, 0, 0, s * (L / 2 - 4)); hipR(w + 5, 8, 6, RED_ROOF, 0, h + 2, s * (L / 2 - 4)); for (const e of [-1, 1]) { solid(2, h + 9, 2, LIME, e * (w / 2 + 2), 0, s * (L / 2 - 1)); spire(1.6, 7, RED_ROOF, e * (w / 2 + 2), h + 9, s * (L / 2 - 1)); } }
      walls(w + 6, h + 4, 12, LIME); cyl(5.2, 6, LIME, 0, h + 4, 0); dome(5.6, RED_ROOF, 0, h + 10, 0, 1.5); spire(0.9, 10, RED_ROOF, 0, h + 18, 0);
      for (const e of [-1, 1]) { solid(2.4, h + 14, 2.4, LIME, -w / 2 - 2.4, 0, e * 6.5); spire(1.9, 9, RED_ROOF, -w / 2 - 2.4, h + 14, e * 6.5); }
      for (let z = -L / 2 + 5; z < L / 2 - 4; z += 3.4) for (const e of [-1, 1]) if (Math.abs(z) > 7) spire(0.55, 4.5, 0xf2eee2, e * (w / 2 - 0.2), h, z, 6);
      break;
    }
    case 'palace': {     // Buda Castle: a long pale front under a green copper dome
      yard(0xcfc6ae); const w = lot.w - 10, h = 12;
      walls(w, h, 13, 0xe2d4b2); hipR(w, 13, 4, 0x6a7c74, 0, h, 0);
      for (const s of [-1, 1]) { walls(11, h + 2, 17, 0xe2d4b2, s * (w / 2 - 5.5), 0, 0); hipR(11, 17, 5, 0x6a7c74, s * (w / 2 - 5.5), h + 2, 0); }
      walls(14, h + 3, 16, 0xe6d8b8); cyl(5, 5, 0xe6d8b8, 0, h + 3, 0); dome(5.5, COPPER, 0, h + 8, 0, 1.25); spire(0.6, 5, 0xe2be50, 0, h + 14.6, 0);
      break;
    }
    case 'chapel': {     // the Matthias Church: coloured roof tiles, a tall white spire
      yard(0xc9c0aa); const h = 11;
      walls(W - 8, h, 10, LIME, 2, 0, 0);
      const roof = gable(W - 8, 10, 8, 0xd07436, 2, h, 0); roof.material = roofTiles();
      solid(5.5, 26, 5.5, LIME, -W / 2 + 4, 0, 3.5); spire(3.4, 17, 0xcfc8b8, -W / 2 + 4, 26, 3.5); for (const [a, b] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) spire(0.7, 5, 0xcfc8b8, -W / 2 + 4 + a * 2.4, 26, 3.5 + b * 2.4, 6);
      solid(3.4, 15, 3.4, LIME, -W / 2 + 4, 0, -4); spire(2.3, 6, 0x6a7c74, -W / 2 + 4, 15, -4);
      break;
    }
    case 'bank': case 'exchange': case 'court': {
      yard(paving); const h = 13, c = PLASTER[2 + Math.floor(r(11) * 3)];
      walls(W, h, D - 2, c, 0, 0, -1); solid(W + 1, 0.8, D - 1, 0xd9d2c4, 0, h, -1);
      for (let x = -W / 2 + 3; x <= W / 2 - 3; x += 3) cyl(0.55, h - 2.5, 0xf0ece2, x, 0.6, D / 2 - 0.2);
      solid(W - 2, 1.2, 2.6, 0xf0ece2, 0, h - 2, D / 2 - 0.2);
      if (role === 'court') { const ped = gable(W - 2, 2.6, 4, 0xe8e2d2, 0, h - 0.8, D / 2 - 0.2); }
      else { cyl(4.4, 3, c, 0, h + 0.8, -1); dome(4.8, role === 'bank' ? COPPER : 0xd6b240, 0, h + 3.8, -1, 1.1); spire(0.45, 3, 0xe2be50, 0, h + 9, -1); }
      break;
    }
    case 'university': {   // a campus: the great hall and its clock tower, a quad, faculty wings, a domed library, a science block
      yard(0x5f8f52); const c = 0xa8463e, stone = 0xd9cfb8, zn = -D / 2 + 7.5;
      if (W < 60) {
        walls(W, 12, 8, c, 0, 0, -D / 2 + 4); hipR(W, 8, 3.5, SLATE, 0, 12, -D / 2 + 4);
        for (const s of [-1, 1]) { walls(7, 11, D, c, s * (W / 2 - 3.5), 0, 0); hipR(7, D, 3.5, SLATE, s * (W / 2 - 3.5), 11, 0); }
        solid(5.5, 20, 5.5, c, 0, 0, -D / 2 + 4); spire(4, 7, COPPER, 0, 20, -D / 2 + 4, 4).rotation.y = Math.PI / 4; garden(2);
        break;
      }
      solid(W - 30, 0.08, 2.6, stone, 0, 0.25, 6); solid(2.6, 0.08, D - 22, stone, 0, 0.25, 6);          // paths across the quad
      const mw = W * 0.4;
      walls(mw, 14, 11, c, 0, 0, zn); hipR(mw, 11, 4, SLATE, 0, 14, zn);                                     // the great hall
      solid(7, 27, 7, c, 0, 0, zn); solid(7.6, 0.8, 7.6, stone, 0, 21, zn); spire(5, 9, COPPER, 0, 27, zn, 4).rotation.y = Math.PI / 4;
      for (let k = -3; k <= 3; k++) cyl(0.5, 8, 0xf0ece2, k * 1.7, 0.25, zn + 6.6);
      solid(13.5, 1.2, 2.6, 0xf0ece2, 0, 8.25, zn + 6.6); solid(14, 0.5, 4, stone, 0, 0.25, zn + 7.4);
      for (const s of [-1, 1]) {
        walls(W * 0.16, 10.5, 10, 0xb9584a, s * W * 0.34, 0, zn); hipR(W * 0.16, 10, 3.5, SLATE, s * W * 0.34, 10.5, zn);   // colleges either side of the hall
        walls(11, 11, D * 0.46, c, s * (W / 2 - 6.5), 0, 5); hipR(11, D * 0.46, 3.5, SLATE, s * (W / 2 - 6.5), 11, 5);       // faculty wings down the quad
      }
      walls(19, 9, 14, 0xe2d4b2, -W * 0.2, 0, D / 2 - 9); cyl(5, 3, 0xe2d4b2, -W * 0.2, 9, D / 2 - 9); dome(5.4, COPPER, -W * 0.2, 12, D / 2 - 9);   // the library
      walls(22, 13, 12, 0xbadce6, W * 0.2, 0, D / 2 - 8); solid(23, 0.6, 13, 0x3c84a2, W * 0.2, 13, D / 2 - 8);                                      // the science block
      garden(16);
      break;
    }
    case 'hospital': {
      yard(paving); walls(W, 16, 9, 0xf0f0f4, 0, 0, -3); walls(9, 12, D, 0xf0f0f4, -W / 2 + 4.5, 0, 0); solid(W, 0.6, 9, 0xd6d8de, 0, 16, -3);
      solid(6, 1.6, 0.3, 0xd23a3a, 3, 12, 1.6); solid(1.6, 6, 0.3, 0xd23a3a, 3, 9.8, 1.6); part(new THREE.CylinderGeometry(3.6, 3.6, 0.2, 20), 0x3c4048, 4, 16.8, -3);
      break;
    }
    case 'hotel': {
      yard(paving); const h = 30 + r(21) * 10; walls(W - 4, h, D - 4, 0xf0dcbe); solid(W - 3, 1, D - 3, 0x96283c, 0, h, 0); solid(W - 8, 3.4, 0.5, 0xc02c48, 0, h - 5, D / 2 - 1.8, { emissive: 0xff3050, emissiveIntensity: 0.6 }); solid(W, 4.5, D, 0xd9c4a0);
      break;
    }
    case 'tech_works': {   // grows with its staff: a garage, then an office block, then a tower with wings
      const st = techStage(p), teal = 0x00c8aa, glow = { glow: 0x40e6c8 };
      yard(st < 5 ? 0x5f8f52 : 0x5a5e68);
      if (st < 4) {                                              // a handful of people in a garage
        walls(12, 4.2, 9, 0x3a4152, 0, 0, 0, glow); solid(12.6, 0.4, 9.6, teal, 0, 4.2, 0, { emissive: teal, emissiveIntensity: 0.6 }); solid(4, 3, 0.3, 0xc8ccd4, -2, 0.25, 4.6);
        garden(3); break;
      }
      const f = clamp(0.4 + st * 0.045, 0.4, 1), h = 3.4 * Math.round((2 + st * 1.6) / 3.4), wide = W > 50;
      const bw = (wide ? W / 2 - 6 : W - 9) * f + 6, bd = (D - 6) * clamp(f + 0.15, 0.55, 1), cx = wide ? -W / 4 : 0;
      if (st >= 7) walls(Math.min(W, bw + 9), 6.8, Math.min(D, bd + 6), 0x2c3140, cx, 0, 0, glow);            // a podium once it is a real company
      const base = st >= 7 ? 6.8 : 0;
      walls(bw, h, bd, 0x343a4c, cx, base, 0, glow); solid(bw - 1, 0.8, bd - 1, teal, cx, base + h, 0, { emissive: teal, emissiveIntensity: 0.9 });
      if (st >= 9) solid(0.4, 6 + st * 0.3, 0.4, 0xc8ccd4, cx + 2, base + h + 0.8, 0);                          // a mast
      if (st >= 12 && !wide) { walls(W * 0.3, h * 0.55, D * 0.5, 0x3a4152, W / 2 - W * 0.15 - 1, 0, D * 0.2, glow); solid(W * 0.3, 0.6, D * 0.5, teal, W / 2 - W * 0.15 - 1, h * 0.55, D * 0.2, { emissive: teal, emissiveIntensity: 0.6 }); }
      if (wide) {                                                // a second tower and a glass link when it has a double plot
        const h2 = h * 0.72; walls(W / 2 - 12, h2, D - 10, 0x3a4152, W / 4, 0, 0, glow); solid(W / 2 - 13, 0.8, D - 11, teal, W / 4, h2, 0, { emissive: teal, emissiveIntensity: 0.9 });
        walls(14, 10.2, 7, 0xbadce6, 0, 6.8, 0);
      }
      if (st < 7) garden(2);
      break;
    }
    case 'metro': {
      yard(paving); walls(14, 5, 10, 0x3c64d2); solid(15, 0.6, 11, 0x1c2c78, 0, 5, 0); solid(1.2, 9, 1.2, 0xdfe2e8, 9, 0, 4);
      part(new THREE.CylinderGeometry(2.4, 2.4, 0.6, 20), 0xdc2828, 9, 10.5, 4, { emissive: 0xdc2828, emissiveIntensity: 0.7 }).rotation.x = Math.PI / 2;
      lot.height = 13; break;
    }
    case 'police': { yard(paving); walls(W - 6, 12, D - 4, 0x4a6cc0); solid(W - 5, 0.8, D - 3, 0x1e326e, 0, 12, 0); part(new THREE.SphereGeometry(0.9), 0x5a96ff, 0, 13.6, 0, { emissive: 0x3c78ff, emissiveIntensity: 1.5 }); break; }
    case 'jail': { yard(0x6a6a70); walls(W - 8, 10, D - 8, 0x76767c); solid(W - 7, 0.6, D - 7, 0x404046, 0, 10, 0); for (const [w, d, x, z] of [[W, 1, 0, D / 2 - 0.5], [W, 1, 0, -D / 2 + 0.5], [1, D, W / 2 - 0.5, 0], [1, D, -W / 2 + 0.5, 0]]) solid(w, 6, d, 0x8a8a90, x, 0, z); for (const [x, z] of [[1, 1], [-1, 1], [1, -1], [-1, -1]]) solid(2.6, 9, 2.6, 0x8a8a90, x * (W / 2 - 1), 0, z * (D / 2 - 1)); break; }
    case 'school': { yard(0x8a8f76); walls(W - 4, 9, 9, 0xe2b060, 0, 0, -3); gable(W - 4, 9, 3.6, 0xa53e2a, 0, 9, -3); solid(3, 13, 3, 0xe2b060, 0, 0, -3); spire(2.6, 4, 0xa53e2a, 0, 13, -3, 4).rotation.y = Math.PI / 4; garden(2); break; }
    case 'lab': case 'tech_lab': { yard(paving); walls(W - 4, 11, D - 4, 0xbadce6); solid(W - 3, 0.6, D - 3, 0x3c84a2, 0, 11, 0); dome(3.4, 0xf0f4f8, W / 4, 11.6, 0); solid(0.3, 6, 0.3, 0xc8ccd4, -W / 4, 11.6, 0); break; }
    case 'water': {   // a pump house, open filter beds and a water tower on legs
      yard(0x6a7078); walls(W * 0.36, 8, D - 10, 0xb9c4cc, -W / 2 + W * 0.18 + 3, 0, -1); hipR(W * 0.36, D - 10, 2.6, 0x3c6c9c, -W / 2 + W * 0.18 + 3, 8, -1);
      for (let k = 0; k < 2; k++) { const fx = 2 + k * 9; solid(8, 0.9, D - 12, 0xa9b0b8, fx, 0.25, 0); solid(7, 0.2, D - 13, 0x3f86d2, fx, 1.0, 0, { roughness: 0.2, metalness: 0.3 }); }
      const tx = W / 2 - 7, tz = -D / 2 + 7; for (const [a, b] of [[-1, -1], [1, -1], [-1, 1], [1, 1]]) solid(0.5, 15, 0.5, 0x7a8088, tx + a * 2.2, 0.25, tz + b * 2.2);
      cyl(4, 6, 0xdfe6ec, tx, 15, tz); part(new THREE.ConeGeometry(4.3, 2.4, 16), 0x3c6c9c, tx, 22.2, tz); lot.height = Math.max(lot.height, 23.5); solid(3.4, 1, 0.2, 0x3c8cd2, tx, 17.5, tz + 4.02);
      break;
    }
    case 'sewer': {   // round settling tanks, each with its slow scraper arm, and a low control house
      yard(0x5e6258); walls(10, 6, 8, 0x9aa08c, -W / 2 + 8, 0, -D / 2 + 7); solid(10.6, 0.6, 8.6, 0x5c606c, -W / 2 + 8, 6, -D / 2 + 7);
      [[-W * 0.12, D * 0.14, 6.5], [W * 0.26, -D * 0.12, 5.5], [W * 0.28, D * 0.24, 3.6]].forEach(([tx, tz, r], k) => {
        cyl(r, 1.6, 0xa9aaa2, tx, 0.25, tz); const pool = part(new THREE.CylinderGeometry(r - 0.5, r - 0.5, 0.2, 24), 0x55683c, tx, 1.9, tz, { roughness: 0.3 });
        const arm = solid(r * 2 - 1, 0.25, 0.4, 0x7a8088, tx, 2.0, tz); cyl(0.5, 1, 0x7a8088, tx, 1.9, tz); movers.push(t => { arm.rotation.y = t * 0.25 + k; }); pool.receiveShadow = true;
      });
      break;
    }
    case 'power': {   // a brick boiler house, two tall chimneys, a cooling tower and the switchyard
      yard(0x55565e); const bw = Math.min(W * 0.5, 22), bx = -W / 2 + bw / 2 + 3;
      walls(bw, 13, D - 8, 0x8a4f3c, bx, 0, -1); gable(bw, D - 8, 3.2, 0x5c606c, bx, 13, -1);
      for (const k of [-1, 1]) { const cx = bx + k * bw * 0.28, cz = -D / 2 + 5; cyl(1.5, 34, 0x9c5a44, cx, 0, cz); cyl(1.7, 1.2, 0xe9e2d0, cx, 31, cz); smoke(g, cx, 35, cz, id + k); }
      const tx = W / 2 - 9; const tower = part(new THREE.CylinderGeometry(4.2, 6.4, 15, 20, 1, true), 0xcfc9bb, tx, 7.5, -2, { side: THREE.DoubleSide }); tower.castShadow = true; lot.height = Math.max(lot.height, 15); smoke(g, tx, 15.5, -2, id + 7);
      for (let k = 0; k < 3; k++) { const px = tx - 6 + k * 6; solid(0.35, 7, 0.35, 0x8a8f98, px, 0.25, D / 2 - 5); solid(4.4, 0.25, 0.3, 0x8a8f98, px, 6.6, D / 2 - 5); solid(1.6, 1.6, 1.6, 0x4a6470, px, 0.25, D / 2 - 7.5); }
      solid(3, 0.5, 0.3, 0xf0c832, bx, 9, D / 2 - 4.9, { emissive: 0xf0c832, emissiveIntensity: 0.6 });
      break;
    }
    case 'waste': {   // the depot: a lorry shed, the weighbridge, the recycling shed, and the landfill mound behind
      yard(0x5c5a4c); walls(18, 8, 12, 0x5a7a46, -W / 2 + 12, 0, -D / 2 + 9); gable(18, 12, 2.4, 0x3c4a34, -W / 2 + 12, 8, -D / 2 + 9);
      for (let k = 0; k < 3; k++) { const lx = -W / 2 + 6 + k * 6, lz = -D / 2 + 20; solid(2.6, 2.6, 6, 0x3c8a3c, lx, 0.25, lz); solid(2.6, 1.6, 1.8, 0xe8e8e0, lx, 0.25, lz + 3.8); }
      walls(12, 6, 9, 0x8a8f98, -W / 2 + 10, 0, D / 2 - 8); solid(12.6, 0.4, 9.6, 0x4a6a8c, -W / 2 + 10, 6, D / 2 - 8);
      const mound = part(new THREE.SphereGeometry(1, 18, 10, 0, Math.PI * 2, 0, Math.PI / 2), 0x6a5a3c, W / 2 - 18, 0.2, 0); mound.scale.set(16, 7, D / 2 - 4); mound.receiveShadow = true; lot.height = Math.max(lot.height, 7.5);
      for (let k = 0; k < 9; k++) part(new THREE.BoxGeometry(1.4, 0.8, 1.2), [0x8a7a5a, 0x5a6a7a, 0xb0a080][k % 3], W / 2 - 24 + hash(id, k) * 14, 4 + hash(id, k + 9) * 2, -D / 4 + hash(id, k + 20) * D / 2);
      break;
    }
    case 'fire': {   // red-brick engine house: three bay doors, a hose tower and the bell
      yard(paving); walls(W - 6, 10, D - 8, 0xb03a2a, 0, 0, -1); solid(W - 5, 0.6, D - 7, 0x5a2a24, 0, 10, -1);
      for (let k = -1; k <= 1; k++) solid(W / 4.2, 6.5, 0.3, 0xd23a2a, k * W / 3.6, 0, D / 2 - 5, { emissive: 0x501008, emissiveIntensity: 0.3 });
      solid(4.5, 20, 4.5, 0xb03a2a, W / 2 - 6, 0, -D / 2 + 6); solid(5, 0.6, 5, 0x5a2a24, W / 2 - 6, 20, -D / 2 + 6);
      part(new THREE.SphereGeometry(0.9, 10, 8), 0xe0b040, W / 2 - 6, 21.4, -D / 2 + 6, { metalness: 0.6, roughness: 0.3 });
      solid(3, 2.4, 6.5, 0xd8281e, -W / 3.6, 0.25, D / 2 - 1.5); solid(2.6, 0.3, 5.5, 0xd8d8d8, -W / 3.6, 2.65, D / 2 - 1.5);
      break;
    }
    case 'hut': {   // a timber trail hut: log walls, a steep roof, a porch with benches and a signpost
      yard(0x6a7a4a, 0.3); walls(14, 5, 10, 0x8a5a32, 0, 0, 0); gable(14, 10, 5, 0x4a3a2c, 0, 5, 0);
      solid(14, 0.4, 4, 0x6a4a2c, 0, 0.3, 7); for (const s of [-1, 1]) solid(4, 0.8, 1, 0x5a3a24, s * 4, 0.7, 8.4);
      solid(0.4, 5, 0.4, 0x5a3a24, W / 2 - 4, 0, D / 2 - 3); solid(3, 0.8, 0.2, 0xe8e2d0, W / 2 - 3, 4, D / 2 - 3); break;
    }
    case 'cablecar': {   // the valley station: a concrete hall with the bull-wheel under a wide roof
      yard(paving); walls(W - 8, 7, D - 8, 0xd8d4cc, 0, 0, 0); solid(W - 4, 0.8, D - 4, 0xd23a2a, 0, 7, 0);
      const wheel = part(new THREE.TorusGeometry(4, 0.5, 6, 20), 0x5a5e66, 0, 9.5, 0); wheel.rotation.x = Math.PI / 2; lot.height = Math.max(lot.height, 10); break;
    }
    case 'ski': {   // an alpine lodge with a deep roof and ski racks
      yard(0xeef0f2, 0.3); walls(16, 6, 11, 0x8a5a32, 0, 0, 0); gable(16, 11, 6, 0x3a2e28, 0, 6, 0);
      for (let k = 0; k < 5; k++) solid(0.25, 2.2, 0.15, [0xd23a2a, 0x2a7ae8, 0xf0c020][k % 3], -6 + k * 1.2, 0.3, 7.5); break;
    }
    case 'baths': {   // neo-baroque thermal baths: a yellow wing round steaming pools, domes at the corners
      yard(0xd8cdb4); walls(W - 6, 8, 6, 0xe8c45a, 0, 0, -D / 2 + 6); walls(6, 8, D - 12, 0xe8c45a, -W / 2 + 6, 0, 0); walls(6, 8, D - 12, 0xe8c45a, W / 2 - 6, 0, 0);
      for (const s of [-1, 1]) { const dm = part(new THREE.SphereGeometry(4, 16, 10, 0, Math.PI * 2, 0, Math.PI / 2), 0x63a488, s * (W / 2 - 6), 8, -D / 2 + 6); dm.castShadow = true; }
      const pool = part(new THREE.BoxGeometry(W - 22, 0.4, D - 22), 0x4ab4d8, 0, 0.35, 2, { emissive: 0x1a5a7a, emissiveIntensity: 0.3, roughness: 0.15 });
      smoke(g, -4, 1, 2, id + 3); smoke(g, 5, 1, 4, id + 4); lot.height = Math.max(lot.height, 12); void pool; break;
    }
    case 'museum': {   // a classical museum: steps, a row of columns and a pediment
      yard(paving); walls(W - 8, 11, D - 12, 0xe8e2d2, 0, 0, -2); solid(W - 6, 1, 6, 0xd8d2c2, 0, 0, D / 2 - 6);
      for (let k = 0; k < 6; k++) cyl(0.8, 10, 0xf2eee4, -W / 2 + 7 + k * (W - 14) / 5, 1, D / 2 - 5);
      gable(W - 6, 8, 4, 0xd8d2c2, 0, 11, D / 2 - 6); break;
    }
    case 'market': {   // the promenade market: rows of striped stalls under strings of lights, a tree in the middle
      yard(0xb9aa8c, 0.3);
      for (let r = 0; r < 2; r++) for (let k = 0; k < 4; k++) { const x = -W / 2 + 6 + k * (W - 12) / 3, z = r ? 4 : -6; solid(4, 2.4, 3, 0x8a5a32, x, 0.3, z); gable(4, 3, 1.4, [0xd23a2a, 0x2e8a57, 0xf0c020, 0x2a7ae8][k], x, 2.7, z); }
      spire(3, 9, 0x2e6a38, W / 2 - 5, 0.3, D / 2 - 5, 8); break;
    }
    case 'railway': {   // Eden Keleti: a long brick hall under an arched iron-and-glass roof, a clock tower at the road end
      yard(paving); walls(W - 8, 9, D - 10, 0x9c6a4a, 2, 0, 0);
      const roof = part(new THREE.CylinderGeometry(1, 1, D - 8, 20, 1, false, 0, Math.PI), 0x6a7e8c, 2, 9, 0, { metalness: 0.4, roughness: 0.4 });
      roof.rotation.x = Math.PI / 2; roof.rotation.z = -Math.PI / 2; roof.scale.set(4, 1, (W - 7) / 2);
      solid(5, 20, 5, 0x9c6a4a, -W / 2 + 6, 0, -D / 2 + 6); spire(4, 5, 0x5a3a2c, -W / 2 + 6, 20, -D / 2 + 6, 4).rotation.y = Math.PI / 4;
      solid(3, 3, 0.3, 0xf4f0e0, -W / 2 + 6, 15, -D / 2 + 3.4, { emissive: 0xf4f0e0, emissiveIntensity: 0.35 });
      for (let k = 0; k < 5; k++) solid(0.3, 5, 2.4, 0x3a3028, -W / 2 + 3.8, 0, -D / 2 + 14 + k * 8);   // arched doors onto the platform
      break;
    }
    case 'depot': { yard(0x55565e); walls(W - 8, 7, 10, 0xe8c040, 0, 0, -3); const a = part(new THREE.CylinderGeometry(5, 5, W - 8, 16, 1, false, 0, Math.PI), 0x8a7a2c, 0, 7, -3); a.rotation.z = Math.PI / 2; a.scale.set(0.5, 1, 1); for (let k = 0; k < 3; k++) solid(8, 2.8, 2.5, 0xe9b62a, -7 + k * 7, 0.8, D / 2 - 2).rotation.y = 0.1; break; }
    case 'attraction': {   // the Budapest Eye
      yard(0x8a857a); const R = 13, wheel = new THREE.Group(); wheel.position.set(0, R + 3, 0); g.add(wheel);
      wheel.add(new THREE.Mesh(new THREE.TorusGeometry(R, 0.35, 8, 48), flat(0xf4f4f6)));
      for (let k = 0; k < 12; k++) { const a = k / 12 * Math.PI * 2, s = new THREE.Mesh(new THREE.CylinderGeometry(0.12, 0.12, R, 5), flat(0xdfe2e8)); s.position.set(Math.cos(a) * R / 2, Math.sin(a) * R / 2, 0); s.rotation.z = a + Math.PI / 2; wheel.add(s); const cab = new THREE.Mesh(new THREE.BoxGeometry(1.8, 1.8, 1.8), flat([0xe65a8c, 0x5ab4e6, 0xf2c41c][k % 3])); cab.position.set(Math.cos(a) * R, Math.sin(a) * R, 0); wheel.add(cab); }
      for (const s of [-1, 1]) { const leg = solid(0.7, R + 4, 0.7, 0xdfe2e8, s * 4.5, 0, 0); leg.rotation.z = s * 0.32; solid(0.7, R + 4, 0.7, 0xdfe2e8, 0, 0, s * 2).rotation.x = -s * 0.14; }
      movers.push(t => wheel.rotation.z = t * 0.12); lot.height = 2 * R + 4; break;
    }
    case 'cruise': { yard(0xb9aa8c, 0.3); solid(7, 0.5, 16, 0x8a6a48, lot.w / 2 + 2.5, 0, 0); for (const z of [-7, 0, 7]) solid(0.5, 3, 0.5, 0x5a4632, lot.w / 2 + 5.6, -2.4, z); const b = makeBoat('cruise'); b.scale.setScalar(0.8); b.position.set(lot.w / 2 + 9.5, -1.6 - lot.y, 0); b.userData.wake.visible = false; g.add(b); walls(9, 5, 7, 0xeef0f4, 0, 0.3, 0); solid(9.6, 0.4, 7.6, 0x1f4f8a, 0, 5.3, 0); lot.height = 8; break; }
    case 'carworks': case 'showroom': {
      // Cars parked on the lot: the same models that drive the highway, in the maker's colours.
      const V = vehicleGeo().car, CC = [0xb8242c, 0x2c58a8, 0xeeeeee, 0x22252b, 0x9aa0a8, 0xd2a03c, 0x2f6e4a];
      const park = (x, z, rot, k) => { for (const [geo, mat] of [[V.paint, flat(CC[k % CC.length], { roughness: 0.35, metalness: 0.45 })], [V.dark, flat(0x1b1f26, { roughness: 0.3 })], [V.lamp, new THREE.MeshBasicMaterial({ vertexColors: true })]]) { const m = new THREE.Mesh(geo, mat); m.position.set(x, 0.25, z); m.rotation.y = rot; m.scale.setScalar(0.85); g.add(m); } };
      if (role === 'carworks') {
        // The works: a long brick assembly hall under a sawtooth roof, a paint shop, and a yard of finished cars.
        yard(0x5c5a58); const h = 10, hw = W * 0.62, hx = -W / 2 + hw / 2 + 1;
        walls(hw, h, D - 4, 0x9c5038, hx, 0, -1);
        for (let k = 0; k < 5; k++) { const sr = part(prism(D - 4, hw / 5, 2.6), 0x68707c, hx - hw / 2 + (k + 0.5) * hw / 5, h, -1); sr.rotation.y = Math.PI / 2; }
        solid(hw * 0.5, 4.6, 0.4, 0x2a2e36, hx, 0.25, D / 2 - 2.9);                    // the big loading door
        solid(hw * 0.7, 2, 0.3, 0xa83c34, hx, h - 2.6, D / 2 - 2.8, { emissive: 0xa83c34, emissiveIntensity: 0.25 });   // the maker's sign
        cyl(1, h + 10, 0x7a4a3a, hx - hw / 2 + 2.5, 0, -D / 2 + 3); smoke(g, hx - hw / 2 + 2.5, h + 10.5, -D / 2 + 3, id);
        const yx0 = hx + hw / 2 + 2, yx1 = W / 2 - 1;
        solid(yx1 - yx0 + 1, 0.06, D - 3, 0x3a3b42, (yx0 + yx1) / 2, 0.25, -0.5);
        let k = 0; for (let x = yx0 + 1.6; x < yx1 - 1; x += 2.6) for (let z = -D / 2 + 4; z < D / 2 - 3; z += 4.6) park(x, z, 0, k++);
        lot.height = Math.max(lot.height, h + 10);
      } else {
        // The showroom: a tall glass front, cars on the floor inside, more out on the forecourt, a lit sign on top.
        yard(0x9a9690); const h = 8.5, bd = D * 0.55, bz = -D / 2 + bd / 2 + 1;
        walls(W - 2, 1.2, bd, 0xd8dade, 0, 0, bz);
        const glass = new THREE.Mesh(new THREE.BoxGeometry(W - 2, h - 1.2, bd), new THREE.MeshStandardMaterial({ color: 0x9fc4dc, transparent: true, opacity: 0.35, roughness: 0.05, metalness: 0.2 }));
        glass.position.set(0, 1.2 + (h - 1.2) / 2, bz); g.add(glass);
        solid(W - 1, 0.8, bd + 1, 0xe8eaee, 0, h, bz);
        for (let x = -W / 2 + 1.2; x <= W / 2 - 1; x += (W - 2.4) / 4) solid(0.35, h, 0.35, 0xc8ccd2, x, 0, bz + bd / 2);
        const sign = solid(W * 0.6, 1.8, 0.4, 0x3c78c8, 0, h + 0.8, bz + bd / 2 - 0.4, { emissive: 0x3c78c8, emissiveIntensity: 0.6 });
        park(-W / 5, bz, 0.6, 1); park(W / 5, bz, -0.6, 4);
        for (let x = -W / 2 + 3; x < W / 2 - 2; x += 3.2) park(x, D / 2 - 4, 0, Math.floor(x + 20));
        for (const s of [-1, 1]) { cyl(0.12, 6, 0xd0d0d0, s * (W / 2 - 1.2), 0.25, D / 2 - 1.5); solid(1.4, 0.9, 0.05, s < 0 ? 0xc83c3c : 0xe8c040, s * (W / 2 - 1.2) + s * 0.75, 5.2, D / 2 - 1.5); }   // bunting flags
      }
      break;
    }
    case 'factory': case 'mill': { yard(0x5c5a58); const h = 9; walls(W - 2, h, D - 4, 0x966e5a); for (let k = 0; k < 4; k++) { const s = part(prism((D - 4), (W - 2) / 4, 2.6, 0), 0x56606c, -W / 2 + 1 + (k + 0.5) * (W - 2) / 4, h, 0); s.rotation.y = Math.PI / 2; } cyl(1.1, 22, 0x7a4a3a, W / 2 - 4, 0, -D / 2 + 3); lot.height = 22; break; }
    case 'estate': { yard(0x4a8a4c, 0.3); walls(16, 8, 9, 0xf2e8d0); hipR(16, 9, 4, 0x783228, 0, 8, 0); for (const s of [-1, 1]) { walls(5, 10, 10, 0xf2e8d0, s * 7, 0, 0); spire(4, 5, 0x783228, s * 7, 10, 0, 4).rotation.y = Math.PI / 4; } garden(6); break; }
    case 'home': {
      if (tenement) {   // a Pest tenement round its courtyard
        yard(paving); const h = 17 + Math.floor(r(21) * 3) * 3.4;
        walls(W, h, D, plaster); solid(W + 0.6, 0.7, D + 0.6, 0xd9d2c4, 0, h, 0); hipR(W, D, 3.6, tile, 0, h + 0.7, 0); solid(W - 12, 0.3, D - 10, 0x3a3b43, 0, h + 3.6, 0);
        for (let k = 0; k < 3; k++) solid(1, 2.4, 1, 0x6e3c2d, -W / 2 + 4 + k * 8, h + 1.5, -2);
      } else {          // a Buda villa in its garden
        yard(0x4f8a4c, 0.3); const h = 6.5 + r(21) * 2;
        walls(12, h, 9, plaster, -2, 0, -1); gable(12, 9, 3.6, tile, -2, h, -1); walls(6, h - 2.5, 6, plaster, 6, 0, 1.5); gable(6, 6, 2.4, tile, 6, h - 2.5, 1.5).rotation.y = Math.PI / 2; solid(1, 2.6, 1, 0x6e3c2d, -5, h + 1.4, -1); garden(4);
        for (let x = -W / 2; x <= W / 2; x += 2) if (Math.abs(x) > 2) solid(1.6, 1, 0.6, 0x2c6e32, x, 0.3, D / 2 + 1.5);
      }
      break;
    }
    case 'restaurant': {   // a two-storey dining house set back behind a terrace of parasols under string lights
      const accent = [0xb3283a, 0x2f6e4a, 0x1f4f7a, 0x8a3a6a][Math.floor(r(31) * 4)], cream = 0xf4ecd8, warm = 0xffc870;
      const glow = (c, i = 0) => { const m = new THREE.MeshStandardMaterial({ color: c, roughness: 0.6, emissive: c, emissiveIntensity: i }); lot.mats.push(m); return m; };   // own material: lights up at night with this lot
      yard(0xb08a68);                                                                           // warm terracotta paving
      const bd = Math.max(7.5, D * 0.5), bz = -D / 2 + bd / 2, front = bz + bd / 2, h = 12.5;
      const facade = PLASTER[[0, 2, 4, 6][Math.floor(r(32) * 4)]];
      walls(W - 2, h, bd, facade, 0, 0, bz);
      solid(W - 1.2, 0.7, bd + 0.8, 0xeee6d4, 0, h, bz);                                        // cornice
      if (r(33) < 0.5) hipR(W - 2, bd, 4, tile, 0, h + 0.7, bz); else gable(W - 2, bd, 4.5, tile, 0, h + 0.7, bz);
      cyl(0.9, 6, 0x8a6a58, W / 2 - 4, h, bz - bd / 4); smoke(g, W / 2 - 4, h + 6.5, bz - bd / 4, id);   // the kitchen chimney
      // Ground floor: a dark-framed glass front that glows warm at night, and a door in the accent colour.
      solid(W - 2.6, 5.2, 0.4, 0x2a2420, 0, 0.25, front + 0.1);
      const pane = new THREE.Mesh(new THREE.BoxGeometry(W - 4, 4.2, 0.2), glow(warm)); pane.position.set(0, 2.85, front + 0.35); g.add(pane);
      for (let x = -W / 2 + 4; x < W / 2 - 2; x += 4.5) solid(0.35, 4.4, 0.3, 0x2a2420, x, 0.6, front + 0.45);
      solid(2.8, 4.6, 0.5, accent, 0, 0.25, front + 0.5);
      // A deep striped awning the length of the front.
      for (let k = 0; k < 8; k++) { const a = solid((W - 2) / 8, 0.25, 3.2, k % 2 ? cream : accent, -W / 2 + 1 + (k + 0.5) * (W - 2) / 8, 5.2, front + 1.5); a.rotation.x = 0.32; }
      solid(W - 2, 0.6, 0.15, accent, 0, 4.4, front + 3.05);                                     // valance
      // The sign: a lit board over the awning and a hanging blade sign.
      const board = new THREE.Mesh(new THREE.BoxGeometry(Math.min(W - 8, 16), 1.8, 0.3), glow(0xffd76a, 0.25)); board.position.set(0, 7.0, front + 0.3); g.add(board);
      solid(Math.min(W - 7, 17), 2.2, 0.2, accent, 0, 5.9, front + 0.15);
      solid(0.2, 0.2, 2.6, 0x2a2420, -W / 2 + 2, 9.4, front + 1.3);
      const blade = new THREE.Mesh(new THREE.BoxGeometry(0.25, 2.6, 2), glow(accent, 0.2)); blade.position.set(-W / 2 + 2, 7.8, front + 2.2); g.add(blade);
      // Upstairs: flower boxes under the windows.
      for (let x = -W / 2 + 4; x < W / 2 - 3; x += 5) solid(2.6, 0.6, 0.8, 0x6a4a34, x, 9.6, front + 0.4), solid(2.4, 0.5, 0.6, [0xd83a4a, 0xf0c040, 0xe86aa0][Math.floor(r(40 + x) * 3)], x, 10.2, front + 0.4);
      // The terrace: decking, a hedge of planters round it, tables under parasols.
      const tz0 = front + 3.3, tz1 = D / 2 + 2.2, tw = W - 2;
      if (tz1 - tz0 > 3) {
        solid(tw, 0.12, tz1 - tz0, 0x9a6e4c, 0, 0.25, (tz0 + tz1) / 2);
        for (const s of [-1, 1]) solid(1.2, 1.3, tz1 - tz0, 0x3f7a3a, s * (tw / 2 - 0.6), 0.25, (tz0 + tz1) / 2);
        for (const s of [-1, 1]) solid(tw / 2 - 3, 1.3, 1.2, 0x3f7a3a, s * (tw / 4 + 1.5), 0.25, tz1 - 0.6);
        const cols = Math.max(2, Math.floor((tw - 4) / 7)), rows = Math.max(1, Math.floor((tz1 - tz0 - 1.5) / 5.5));
        for (let i = 0; i < cols; i++) for (let j = 0; j < rows; j++) {
          const x = -tw / 2 + 2 + (i + 0.5) * (tw - 4) / cols, z = tz0 + 1 + (j + 0.5) * (tz1 - tz0 - 2) / rows;
          cyl(1.1, 0.12, 0xf4f4f0, x, 1.25, z); cyl(0.12, 1.1, 0x3a3a3a, x, 0.35, z);
          for (const s of [-1, 1]) solid(0.7, 0.9, 0.7, 0x5a3e2c, x + s * 1.7, 0.35, z);
          cyl(0.08, 3.8, 0xdddddd, x, 1.3, z);
          spire(2.6, 1.1, (i + j) % 2 ? cream : accent, x, 4.7, z, 10);
        }
        // String lights from the awning out to two posts at the terrace edge.
        const bulb = glow(0xffe2a0, 0.35), bulbGeo = new THREE.SphereGeometry(0.22, 6, 4);
        for (const s of [-1, 1]) {
          const px = s * (tw / 2 - 1.4); cyl(0.14, 6.8, 0x2a2420, px, 0.25, tz1 - 1.2);
          for (let k = 0; k <= 9; k++) { const u = k / 9, b = new THREE.Mesh(bulbGeo, bulb); b.position.set(lerp(s * 2, px, u), lerp(6.6, 7, u) - Math.sin(u * Math.PI) * 0.6, lerp(front + 3, tz1 - 1.2, u)); g.add(b); }
        }
      }
      // Potted bay trees either side of the door.
      for (const s of [-1, 1]) { cyl(0.7, 1, 0x7a5040, s * 2.6, 0.25, front + 1); part(new THREE.SphereGeometry(1.1, 10, 8), 0x3f8a3e, s * 2.6, 2.6, front + 1); }
      break;
    }
    case 'shop': case 'cafe': case 'pub': case 'store': {
      yard(paving); const h = 13.6 + Math.floor(r(21) * 3) * 3.4, accent = ROLE_COL[role] || [0x2e7a44, 0x8a5a34, 0x6a4420, 0xb24a36][['shop', 'cafe', 'pub', 'restaurant'].indexOf(role)];
      walls(W, h, D - 2, plaster, 0, 0, -1); solid(W + 0.6, 0.6, D - 1.4, 0xd9d2c4, 0, h, -1); hipR(W, D - 2, 3.4, tile, 0, h + 0.6, -1);
      solid(W - 1, 3.6, 0.5, new THREE.Color(plaster).multiplyScalar(0.55).getHex(), 0, 0.25, D / 2 - 1.9);
      for (let k = 0; k < 6; k++) { const a = solid((W - 2) / 6, 0.25, 3, k % 2 ? 0xf4ecd8 : accent, -W / 2 + 1 + (k + 0.5) * (W - 2) / 6, 3.7, D / 2 - 0.2); a.rotation.x = 0.35; }
      if (role !== 'store' && role !== 'shop') for (let k = 0; k < 3; k++) { cyl(0.9, 0.12, 0xf4f4f4, -6 + k * 6, 1.2, D / 2 + 2.6); cyl(0.1, 1.2, 0x55585f, -6 + k * 6, 0.25, D / 2 + 2.6); }
      break;
    }
    default: {   // companies, offices and ventures: five kinds of building so the works don't all look alike
      const kind = Math.floor(r(61) * 6), accent = [0xc4543e, 0x3e80bc, 0xe2b240, 0x4e9c6e, 0x9668b2, 0xdc7c3c][Math.floor(r(62) * 6)];
      if (role === 'office' || role === 'venture' || role === 'rehab' || role === 'transit') {
        yard(paving); const h = 14 + Math.floor(r(21) * 6) * 3.4, c = role === 'venture' ? 0xd2c8f0 : role === 'rehab' ? 0x96c8a0 : plaster;
        walls(W - 2, h, D - 3, c, 0, 0, -1); solid(W - 1.4, 0.7, D - 2.4, 0xd9d2c4, 0, h, -1);
        if (r(22) < 0.5) hipR(W - 2, D - 3, 3.2, role === 'venture' ? 0x6e50aa : tile, 0, h + 0.7, -1); else { solid(4, 2, 3, 0x9aa0a8, -4, h + 0.7, -2); solid(2.4, 1.4, 2.4, 0x9aa0a8, 5, h + 0.7, 1); }
      } else if (kind <= 1) {      // brick works under a sawtooth roof
        yard(0x5c5a58); const h = 8 + r(21) * 3, brick = new THREE.Color(0x9c5038).multiplyScalar(0.85 + r(5) * 0.3).getHex();
        walls(W, h, D - 2, brick, 0, 0, -1);
        for (let k = 0; k < 5; k++) { const s = part(prism(D - 2, W / 5, 2.4), 0x68707c, -W / 2 + (k + 0.5) * W / 5, h, -1); s.rotation.y = Math.PI / 2; }
        if (r(63) < 0.4) { cyl(1, h + 12, 0x7a4a3a, W / 2 - 3, 0, -D / 2 + 2); smoke(g, W / 2 - 3, h + 12.5, -D / 2 + 2, id); }
      } else if (kind === 2) {     // a pale warehouse edged in the firm's colour
        yard(0x5c5a58); const h = 9 + r(21) * 3; walls(W, h, D - 2, 0xcccccf, 0, 0, -1); solid(W + 0.5, 1, D - 1.5, accent, 0, h, -1); solid(W - 1.5, 0.3, D - 3.5, 0xb0b4ba, 0, h + 1, -1); solid(6, 4.4, 0.4, accent, -W / 2 + 6, 0.25, D / 2 - 1.9);
      } else if (kind === 3) {     // a painted steel shed
        yard(0x5c5a58); const h = 7.5 + r(21) * 2.5, c = new THREE.Color(accent).lerp(new THREE.Color(0x78828c), 0.5).getHex(); solid(W, h, D - 2, c, 0, 0.25, -1); gable(W, D - 2, 2.6, new THREE.Color(accent).lerp(new THREE.Color(0xd2d6dc), 0.6).getHex(), 0, h + 0.25, -1); solid(5, 4.6, 0.4, 0x3a3b43, 0, 0.25, D / 2 - 1.9);
      } else if (kind === 4) {     // an office block with a lower wing
        yard(paving); const h = 20 + Math.floor(r(21) * 6) * 3.4, tw = W * 0.55, tx = (r(64) < 0.5 ? -1 : 1) * (W - tw) / 2;
        walls(W, 9, D - 3, 0xb0aa9e, 0, 0, -1); walls(tw, h, D - 3, 0xb0aa9e, tx, 0, -1); solid(tw + 0.5, 0.8, D - 2.5, 0x70747e, tx, h, -1); solid(3, 2, 3, 0x9aa0a8, tx, h + 0.8, -1);
      } else {                    // glass and steel
        yard(paving); const h = 18 + Math.floor(r(21) * 7) * 3.4;
        walls(W - 2, h * 0.6, D - 3, 0x5c6c80, 0, 0, -1, { glow: 0xbfe6ff }); walls(W - 8, h * 0.4, D - 7, 0x66788e, 0, h * 0.6, -1, { glow: 0xbfe6ff }); solid(W - 7.5, 0.6, D - 6.5, 0x96bed6, 0, h, -1);
      }
    }
  }
  return g;
}
let tiles = null;
function roofTiles() {
  if (tiles) return tiles;
  const c = document.createElement('canvas'); c.width = c.height = 64; const x = c.getContext('2d'), cols = ['#d07436', '#e6be54', '#4a7c60', '#d07436'];
  for (let i = 0; i < 8; i++) for (let j = 0; j < 8; j++) { x.fillStyle = cols[(i + j * 2) % 4]; x.fillRect(i * 8, j * 8, 8, 8); }
  const t = new THREE.CanvasTexture(c); t.wrapS = t.wrapT = THREE.RepeatWrapping; t.repeat.set(3, 2); t.magFilter = THREE.NearestFilter; t.colorSpace = THREE.SRGBColorSpace;
  return tiles = new THREE.MeshStandardMaterial({ map: t, roughness: 0.8 });
}
// Road vehicles, nose toward +z, wheels on y = 0: each split into paintwork, dark parts and lamps (lamps carry
// vertex colours: white at the front, red at the back), merged so a whole fleet draws in a few calls.
let VEHICLES = null;
function vehicleGeo() {
  if (VEHICLES) return VEHICLES;
  const B = (w, h, d, x, y, z) => new THREE.BoxGeometry(w, h, d).translate(x, y + h / 2, z);
  const wheel = (x, z, r = 0.36, w = 0.3) => new THREE.CylinderGeometry(r, r, w, 14).rotateZ(Math.PI / 2).translate(x, r, z);
  const lamps = (front, back) => { const parts = [];
    const paint = (g, c) => { const col = new THREE.Color(c), n = g.attributes.position.count, a = new Float32Array(n * 3); for (let i = 0; i < n; i++) col.toArray(a, i * 3); g.setAttribute('color', new THREE.BufferAttribute(a, 3)); return g; };
    for (const [w, h, x, y, z] of front) parts.push(paint(B(w, h, 0.08, x, y, z), 0xfff4d8));
    for (const [w, h, x, y, z] of back) parts.push(paint(B(w, h, 0.08, x, y, z), 0xd8202a));
    return mergeGeometries(parts); };
  // A saloon: a low body with a tapered bonnet and boot, a glass house and a roof.
  const bonnet = new THREE.BoxGeometry(1.9, 0.18, 1.2).rotateX(0.08).translate(0, 0.97, 1.45);
  const car = {
    paint: mergeGeometries([B(2.0, 0.62, 4.4, 0, 0.3, 0), bonnet, B(1.9, 0.16, 0.9, 0, 0.9, -1.7), B(1.74, 0.12, 2.0, 0, 1.56, -0.2), B(1.9, 0.08, 4.0, 0, 0.92, 0)]),
    dark: mergeGeometries([B(1.8, 0.55, 2.2, 0, 1.0, -0.2), B(1.4, 0.22, 0.06, 0, 0.42, 2.21), B(2.04, 0.12, 4.42, 0, 0.26, 0), ...[-1, 1].flatMap(sx => [wheel(sx * 0.9, 1.35), wheel(sx * 0.9, -1.35)])]),
    lamp: lamps([[0.42, 0.16, -0.72, 0.72, 2.2], [0.42, 0.16, 0.72, 0.72, 2.2]], [[0.46, 0.16, -0.72, 0.72, -2.2], [0.46, 0.16, 0.72, 0.72, -2.2]]),
  };
  // A lorry: a cab with a big windscreen, a box trailer behind it, six wheels.
  const lorry = {
    paint: mergeGeometries([B(2.3, 2.0, 1.9, 0, 0.55, 3.25), B(2.3, 0.3, 1.9, 0, 2.55, 3.15), B(2.45, 2.9, 6.4, 0, 0.75, -1.15)]),
    dark: mergeGeometries([B(2.2, 0.9, 0.08, 0, 1.55, 4.21), B(2.32, 0.7, 1.4, 0, 1.6, 3.4), B(2.3, 0.25, 8.6, 0, 0.45, 0.1), B(1.6, 0.5, 0.08, 0, 0.75, 4.21), ...[-1, 1].flatMap(sx => [wheel(sx * 1.0, 3.0, 0.5, 0.42), wheel(sx * 1.0, -2.6, 0.5, 0.42), wheel(sx * 1.0, -3.7, 0.5, 0.42)])]),
    lamp: lamps([[0.4, 0.22, -0.85, 0.75, 4.21], [0.4, 0.22, 0.85, 0.75, 4.21]], [[0.3, 0.3, -1.0, 0.9, -4.36], [0.3, 0.3, 1.0, 0.9, -4.36]]),
  };
  // Every part must carry the same attributes to merge; the box and cylinder geometries all do.
  return (VEHICLES = { car, lorry });
}
// An airliner, nose toward +z: a round fuselage with a nose and tail cone, swept wings with a little dihedral and an
// engine under each, a swept tailplane and fin in the airline's blue, a line of cabin windows, wheels, wingtip lights.
const PLANE_GEO = (() => {
  const flatShape = (pts, depth) => { const s = new THREE.Shape(); pts.forEach(([a, b], i) => (i ? s.lineTo(a, b) : s.moveTo(a, b))); return new THREE.ExtrudeGeometry(s, { depth, bevelEnabled: false }); };
  const wing = flatShape([[0, 1.9], [9.6, -1.5], [9.6, -2.6], [0, -2.3]], 0.22); wing.rotateX(Math.PI / 2);
  const tailplane = flatShape([[0, 0.9], [3.6, -0.9], [3.6, -1.6], [0, -1.1]], 0.16); tailplane.rotateX(Math.PI / 2);
  const fin = flatShape([[-6.4, 0], [-9.6, 4.8], [-10.8, 4.8], [-10.7, 0]], 0.2); fin.rotateY(-Math.PI / 2); fin.translate(0.1, 0, 0);
  const body = new THREE.CylinderGeometry(1.25, 1.25, 13, 20); body.rotateX(Math.PI / 2);
  const nose = new THREE.SphereGeometry(1.25, 20, 12, 0, Math.PI * 2, 0, Math.PI / 2); nose.rotateX(Math.PI / 2); nose.scale(1, 1, 1.9);
  const tail = new THREE.CylinderGeometry(1.25, 0.35, 4.6, 20); tail.rotateX(Math.PI / 2);
  const engine = new THREE.CylinderGeometry(0.62, 0.52, 2.8, 16); engine.rotateX(Math.PI / 2);
  const intake = new THREE.CircleGeometry(0.5, 16);
  const wheel = new THREE.CylinderGeometry(0.32, 0.32, 0.3, 10); wheel.rotateZ(Math.PI / 2);
  return { wing, tailplane, fin, body, nose, tail, engine, intake, wheel, light: new THREE.SphereGeometry(0.16, 8, 6) };
})();
function plane(g, x, y, z, s, rot) {
  const a = new THREE.Group(), G = PLANE_GEO, WHITE = 0xf6f6f8, LIVERY = 0x1e4f9a, Y = 2.5;
  const put = (geo, c, px, py, pz, extra) => { const m = new THREE.Mesh(geo, flat(c, extra)); m.position.set(px, py, pz); a.add(m); return m; };
  const box = (w, h, d, c, px, py, pz, extra) => put(new THREE.BoxGeometry(w, h, d), c, px, py, pz, extra);
  put(G.body, WHITE, 0, Y, 0); put(G.nose, WHITE, 0, Y, 6.5); put(G.tail, WHITE, 0, Y + 0.35, -8.8).scale.set(1, 0.85, 1);
  box(1.3, 0.34, 1.1, 0x1c2430, 0, Y + 0.92, 7.4);                                   // cockpit glass
  for (const sx of [-1, 1]) {
    box(0.04, 0.34, 11, 0x26303c, sx * 1.24, Y + 0.32, 0.3);                           // cabin windows
    box(0.04, 0.22, 13.5, LIVERY, sx * 1.23, Y - 0.25, -0.2);                          // cheat line
    const w = put(G.wing, WHITE, 0, Y - 0.55, 0.2, { side: THREE.DoubleSide }); w.scale.x = sx; w.rotation.z = sx * 0.07;
    const t = put(G.tailplane, WHITE, 0, Y + 0.45, -9.4, { side: THREE.DoubleSide }); t.scale.x = sx;
    put(G.engine, 0xdfe2e8, sx * 3.7, Y - 1.25, 1.3); put(G.intake, 0x2a2e36, sx * 3.7, Y - 1.25, 2.72);
    put(G.engine, LIVERY, sx * 3.7, Y - 1.25, 0.05).scale.set(1.02, 1.02, 0.12);       // a band of livery round each engine
    box(0.3, 0.9, 1.6, 0xdfe2e8, sx * 3.7, Y - 0.75, 1.1);                               // the pylon
    put(G.light, sx < 0 ? 0xff3030 : 0x30ff60, sx * 9.75, Y + 0.15, -1.9, { emissive: sx < 0 ? 0xff2020 : 0x20ff50, emissiveIntensity: 1.5 });
    put(G.wheel, 0x1c1c20, sx * 1.1, 0.32, -0.6); box(0.18, 1.2, 0.18, 0x8a8e96, sx * 1.1, 1.0, -0.6);
  }
  put(G.fin, LIVERY, 0, Y + 0.6, 0); put(G.light, 0xffffff, 0, Y + 5.45, -10.4, { emissive: 0xffffff, emissiveIntensity: 1.2 });
  put(G.wheel, 0x1c1c20, 0, 0.32, 5.6); box(0.16, 1.1, 0.16, 0x8a8e96, 0, 0.95, 5.6);
  a.traverse(o => { if (o.isMesh) o.castShadow = true; });
  a.position.set(x, y, z); a.scale.setScalar(s); a.rotation.y = rot; g.add(a); return a;
}
function smoke(g, x, y, z, id) {
  const puffs = [0, 1, 2].map(k => { const m = new THREE.Mesh(new THREE.SphereGeometry(1.4, 8, 6), flat(0xd8d8d8, { transparent: true, opacity: 0.5 })); m.castShadow = false; g.add(m); return m; });
  movers.push(t => puffs.forEach((m, k) => { const u = (t * 0.25 + k / 3 + id * 0.37) % 1; m.position.set(x + u * 5, y + u * 9, z); m.scale.setScalar(0.6 + u * 1.8); m.visible = !night; }));
}

// ───────────────────────── people
// Everybody in Eden is drawn as themselves: one figure per person, standing where they are and walking the
// roads (and bridges) whenever the world says they have gone somewhere else.
const SKIN = [0xf1c9a5, 0xe0ac7e, 0xc68642, 0x8d5524, 0xffdbac];
const walkers = new Map();
let crowd = null, heads = null, crowdCap = 0, net = null, lastT = null;
// People are built from parts, each part one instanced mesh for the whole town: torso, hips, two legs, two arms,
// head, and one of two hair styles. Limbs hang from their hip or shoulder so they can swing.
const BODY = (() => {
  const limb = (r0, r1, len) => new THREE.CylinderGeometry(r0, r1, len, 8).translate(0, -len / 2, 0);
  const torso = new THREE.CylinderGeometry(0.3, 0.24, 0.6, 10).scale(1, 1, 0.62).translate(0, 0.3, 0);
  const hips = new THREE.CylinderGeometry(0.24, 0.25, 0.22, 10).scale(1, 1, 0.66);
  const skirt = new THREE.CylinderGeometry(0.24, 0.38, 0.46, 12).scale(1, 1, 0.8).translate(0, -0.12, 0);
  const leg = mergeGeometries([limb(0.1, 0.075, 0.86), new THREE.BoxGeometry(0.15, 0.08, 0.28).translate(0, -0.86, 0.06)]);
  const arm = mergeGeometries([limb(0.075, 0.06, 0.62), new THREE.SphereGeometry(0.065, 6, 5).translate(0, -0.65, 0)]);
  const head = mergeGeometries([new THREE.CylinderGeometry(0.06, 0.07, 0.1, 6).translate(0, -0.15, 0), new THREE.SphereGeometry(0.15, 12, 10).scale(0.92, 1.08, 1)]);
  const short = new THREE.SphereGeometry(0.162, 12, 8, 0, Math.PI * 2, 0, Math.PI * 0.55).scale(0.95, 1.08, 1.05).translate(0, 0.01, -0.01);
  const long = mergeGeometries([short.clone(), new THREE.BoxGeometry(0.3, 0.36, 0.1).translate(0, -0.14, -0.12)]);
  return { torso, hips, skirt, leg, arm, head, short, long };
})();
const SHIRTS = [0x1f3a5f, 0xf2f2ee, 0x8a8f98, 0xa8323a, 0x2f6e4a, 0xd2a03c, 0x22252b, 0x8fb4d8, 0xc8b89a, 0x7a3e6a, 0xe07a4a, 0x3a8a8a];
const TROUSERS = [0x2c3e64, 0x22252b, 0xb8a47a, 0x5a5e66, 0x5a4232, 0x3c4a6e];
const SKIRTS = [0x22252b, 0x8a2c3a, 0x2c3e64, 0x6a5a8a, 0xc8a050];
const HAIR = [0x1c1612, 0x2e2018, 0x4a3020, 0x7a5432, 0xc8a060, 0x8a3c1e];
const LIMB = new THREE.Matrix4(), HIP = new THREE.Matrix4(), BASE = new THREE.Matrix4(), RX = new THREE.Matrix4(), TR = new THREE.Matrix4();
const routes = new Map();

// The roads as a graph: a node wherever two of them meet.
function roadNet() {
  const quay = RW + QUAY, segs = P.roads.map(r => ({ ax: Math.min(r.ax, r.bx), az: Math.min(r.az, r.bz), bx: Math.max(r.ax, r.bx), bz: Math.max(r.az, r.bz), w: r.w }));
  for (const a of P.avenues) segs.push({ ax: -quay, az: a.z, bx: quay, bz: a.z, w: AVE - 5 });                                   // the bridges
  for (const s of [-1, 1]) segs.push({ ax: s * (RW + QUAY / 2 + 1), az: -20, bx: s * (RW + QUAY / 2 + 1), bz: P.z1 + 20, w: QUAY - 5 });   // the embankment roads
  if (P.isle) {   // a path down the island, run on to the nearest bridge if none crosses it
    const za = P.avenues.map(a => a.z), mid = (P.isle.z0 + P.isle.z1) / 2; let z0 = P.isle.z0 + 6, z1 = P.isle.z1 - 6;
    if (za.length && !za.some(z => z > z0 && z < z1)) { const n = za.reduce((m, v) => (Math.abs(v - mid) < Math.abs(m - mid) ? v : m)); z0 = Math.min(z0, n); z1 = Math.max(z1, n); }
    segs.push({ ax: 0, az: z0, bx: 0, bz: z1, w: 4 });
  }
  const nodes = [], keys = new Map();
  const node = (x, z) => { const k = Math.round(x) + ',' + Math.round(z); if (!keys.has(k)) { keys.set(k, nodes.length); nodes.push({ x, z, e: [] }); } return keys.get(k); };
  for (const s of segs) { s.h = s.az === s.bz; s.n = [node(s.ax, s.az), node(s.bx, s.bz)]; }
  for (const h of segs) if (h.h) for (const v of segs) if (!v.h) {
    const th = v.w / 2 + 4, tv = h.w / 2 + 4;
    if (v.ax >= h.ax - th && v.ax <= h.bx + th && h.az >= v.az - tv && h.az <= v.bz + tv) { const k = node(v.ax, h.az); h.n.push(k); v.n.push(k); }
  }
  // A lane no road crosses still has a footpath from each end to the nearest proper road.
  const paths = [], lone = new Set(segs.filter(s => s.n.length === 2));
  for (const s of lone) for (const [x, z, k] of [[s.ax, s.az, s.n[0]], [s.bx, s.bz, s.n[1]]]) {
    let best = null;
    for (const o of segs) if (!lone.has(o)) { const px = clamp(x, o.ax, o.bx), pz = clamp(z, o.az, o.bz), d = Math.hypot(px - x, pz - z); if (!best || d < best.d) best = { o, px, pz, d }; }
    if (best) { const q = node(best.px, best.pz); best.o.n.push(q); paths.push([k, q, best.d]); }
  }
  for (const [i, j, d] of paths) if (i !== j) { nodes[i].e.push([j, d]); nodes[j].e.push([i, d]); }
  for (const s of segs) {
    s.n = [...new Set(s.n)].sort((i, j) => (s.h ? nodes[i].x - nodes[j].x : nodes[i].z - nodes[j].z));
    for (let i = 1; i < s.n.length; i++) { const a = nodes[s.n[i - 1]], b = nodes[s.n[i]], d = Math.hypot(a.x - b.x, a.z - b.z); a.e.push([s.n[i], d]); b.e.push([s.n[i - 1], d]); }
  }
  return { segs, nodes };
}
const nearest = (x, z) => {
  let best = null;
  for (const s of net.segs) { const px = clamp(x, s.ax, s.bx), pz = clamp(z, s.az, s.bz), d = Math.hypot(px - x, pz - z); if (!best || d < best.d) best = { s, x: px, z: pz, d }; }
  return best;
};
// Every shortest way out of one junction, worked out the first time somebody needs it and kept.
function tree(k) {
  const T = (net.trees ||= new Map());
  if (T.has(k)) return T.get(k);
  const N = net.nodes, dist = new Float64Array(N.length).fill(Infinity), prev = new Int32Array(N.length).fill(-1), done = new Uint8Array(N.length);
  dist[k] = 0;
  for (;;) {
    let u = -1; for (let i = 0; i < N.length; i++) if (!done[i] && dist[i] < Infinity && (u < 0 || dist[i] < dist[u])) u = i;
    if (u < 0) break;
    done[u] = 1;
    for (const [v, d] of N[u].e) if (dist[u] + d < dist[v]) { dist[v] = dist[u] + d; prev[v] = u; }
  }
  T.set(k, { dist, prev });
  return T.get(k);
}
// The way from one spot to another: out to the nearest road, along the roads, in again.
function route(from, to) {
  const A = nearest(from.x, from.z), B = nearest(to.x, to.z), N = net.nodes, pts = [from];
  if (!A || !B) return [from, to];
  if (A.s !== B.s) {
    let best = Infinity, ka = -1, kb = -1;
    for (const a of A.s.n) { const da = Math.hypot(N[a].x - A.x, N[a].z - A.z), t = tree(a); for (const b of B.s.n) { const d = da + t.dist[b] + Math.hypot(N[b].x - B.x, N[b].z - B.z); if (d < best) { best = d; ka = a; kb = b; } } }
    if (ka < 0) return [from, to];            // no road joins them: straight across the fields
    const mid = [], t = tree(ka); for (let k = kb; k >= 0; k = t.prev[k]) mid.unshift({ x: N[k].x, z: N[k].z, road: true });
    pts.push({ x: A.x, z: A.z, road: true }, ...mid, { x: B.x, z: B.z, road: true });
  } else pts.push({ x: A.x, z: A.z, road: true }, { x: B.x, z: B.z, road: true });
  pts.push(to);
  return pts.filter((p, i) => !i || Math.hypot(p.x - pts[i - 1].x, p.z - pts[i - 1].z) > 0.5);
}
// Where somebody stands at a place: on its forecourt, or anywhere on the grass of a park.
const spotFor = (lot, a) => ({ x: lot.x + (hash(a.id, 1) - 0.5) * Math.max(4, lot.w - 9), z: lot.z + (['park', 'sports'].includes(lot.p.role) ? (hash(a.id, 2) - 0.5) * (lot.d - 9) : lot.d / 2 - 2.6 - hash(a.id, 2) * 1.6) });
const footY = (x, z) => { const g = ground(x, z); return (Math.abs(x) < RW + QUAY && P.avenues.some(a => Math.abs(a.z - z) < AVE / 2) ? Math.max(bridgeLift(x) + 0.45, g) : Math.max(g, -1.5)) + 0.3; };

function people() {
  if (!net) { net = roadNet(); routes.clear(); for (const w of walkers.values()) w.stale = true; }
  const seen = new Set();
  for (const lot of P.lots) for (const a of lot.p.here || []) {
    seen.add(a.id);
    const spot = spotFor(lot, a), asleep = a.status === 'asleep' || a.activity === 'sleeping';
    let w = walkers.get(a.id);
    if (!w) walkers.set(a.id, w = { id: a.id, x: spot.x, z: spot.z, y: 0, hd: hash(a.id, 9) * 6.28, ph: hash(a.id, 3) * 6.28, ox: 0, oz: 0, idle: 9, path: null, pid: lot.p.id, col: new THREE.Color().setHSL(hash(a.id, 4), 0.55, 0.55), skin: new THREE.Color(SKIN[Math.floor(hash(a.id, 6) * SKIN.length)]) });
    else if (w.stale || w.gone) { w.x = spot.x; w.z = spot.z; w.path = null; }
    else if (w.pid !== lot.p.id) {   // they have gone somewhere: walk there
      const k = w.pid + '>' + lot.p.id + (w.path ? '*' : ''), from = { x: w.x, z: w.z };
      let pts = !w.path && routes.get(k);
      if (!pts) { pts = route(from, spot); if (!w.path) routes.set(k, pts); }
      w.path = [from, ...pts.slice(1, -1), spot]; w.i = 0; w.u = 0;
      let len = 0; for (let i = 1; i < w.path.length; i++) len += Math.hypot(w.path[i].x - w.path[i - 1].x, w.path[i].z - w.path[i - 1].z);
      w.speed = len / clamp(len / 45, 1.5, 4);   // a day in Eden lasts seconds, so nobody dawdles: every trip is over in a few
    }
    Object.assign(w, { a, lot, spot, pid: lot.p.id, asleep, stale: false, gone: false, small: a.age < 13 });
  }
  for (const w of walkers.values()) if (!seen.has(w.id)) { w.gone = true; w.path = null; }
  if (!crowd || walkers.size > crowdCap) {
    if (crowd) for (const m of Object.values(crowd)) { m.parent?.remove(m); m.dispose(); }
    crowdCap = Math.max(128, walkers.size * 2);
    const mk = (geo, n, rough = 0.85) => { const m = new THREE.InstancedMesh(geo, new THREE.MeshStandardMaterial({ roughness: rough }), n); m.castShadow = true; m.frustumCulled = false; city.add(m); return m; };
    crowd = { torso: mk(BODY.torso, crowdCap), hips: mk(BODY.hips, crowdCap), skirt: mk(BODY.skirt, crowdCap), legs: mk(BODY.leg, crowdCap * 2), arms: mk(BODY.arm, crowdCap * 2), head: mk(BODY.head, crowdCap, 0.7), short: mk(BODY.short, crowdCap, 0.95), long: mk(BODY.long, crowdCap, 0.95) };
    heads = crowd.head;
  }
  let i = 0;
  for (const w of walkers.values()) {
    w.k = i;
    // Dress them once, from who they are: everyone keeps their own clothes and hair.
    const fem = w.a?.gender === 'female', old = (w.a?.age || 30) > 62, h = k => hash(w.id, k);
    w.skirt = fem && !w.small && h(21) < 0.45; w.longHair = fem ? h(22) < 0.8 : h(22) < 0.08; w.old = (w.a?.age || 30) > 70;
    const shirt = new THREE.Color(SHIRTS[Math.floor(h(23) * SHIRTS.length)]), legs = new THREE.Color(w.skirt ? SKIRTS[Math.floor(h(24) * SKIRTS.length)] : TROUSERS[Math.floor(h(24) * TROUSERS.length)]);
    const hair = new THREE.Color(old && h(25) < 0.75 ? (h(26) < 0.5 ? 0xb8b8b4 : 0xe0ddd6) : HAIR[Math.floor(h(27) * HAIR.length)]);
    crowd.torso.setColorAt(i, shirt); crowd.hips.setColorAt(i, legs); crowd.skirt.setColorAt(i, legs);
    for (const s of [0, 1]) { crowd.legs.setColorAt(i * 2 + s, w.skirt ? w.skin.clone().multiplyScalar(0.92) : legs); crowd.arms.setColorAt(i * 2 + s, h(28) < 0.35 ? w.skin : shirt); }
    crowd.head.setColorAt(i, w.skin); crowd.short.setColorAt(i, hair); crowd.long.setColorAt(i, hair);
    i++;
  }
  for (const [k, m] of Object.entries(crowd)) { m.count = k === 'legs' || k === 'arms' ? i * 2 : i; m.instanceColor.needsUpdate = true; }
}
const M4 = new THREE.Matrix4(), Q4 = new THREE.Quaternion(), S3 = new THREE.Vector3(), V3 = new THREE.Vector3(), UP = new THREE.Vector3(0, 1, 0);
function movePeople(t) {
  if (!crowd) return;
  const dt = lastT == null ? 0 : Math.min(Math.max(t - lastT, 0), 0.1); lastT = t;
  for (const w of walkers.values()) {
    let bob = 0, tx = 0, tz = 0;
    if (w.path) {
      w.u += w.speed * dt;
      let a = w.path[w.i], b = w.path[w.i + 1], len = Math.hypot(b.x - a.x, b.z - a.z);
      while (w.u >= len) { w.u -= len; w.i++; if (w.i >= w.path.length - 1) { w.path = null; break; } a = w.path[w.i]; b = w.path[w.i + 1]; len = Math.hypot(b.x - a.x, b.z - a.z); }
      if (w.path) {
        const ux = (b.x - a.x) / (len || 1), uz = (b.z - a.z) / (len || 1);
        w.x = a.x + ux * w.u; w.z = a.z + uz * w.u;
        if (a.road && b.road) { tx = -uz * (1.4 + hash(w.id, 8) * 1.6); tz = ux * (1.4 + hash(w.id, 8) * 1.6); }   // keep to the right-hand side
        let dh = Math.atan2(ux, uz) - w.hd; dh = Math.atan2(Math.sin(dh), Math.cos(dh)); w.hd += dh * Math.min(1, dt * 8);
        bob = Math.abs(Math.sin(t * 13 + w.ph)) * 0.16;
      } else { w.x = w.spot.x; w.z = w.spot.z; w.idle = 0; }
    }
    w.ox += (tx - w.ox) * Math.min(1, dt * 3); w.oz += (tz - w.oz) * Math.min(1, dt * 3);
    let x = w.x + w.ox, z = w.z + w.oz;
    if (!w.path) {   // at a place: shuffle about a little, children at play a lot
      w.idle += dt; const amp = Math.min(1, w.idle / 2), sp = w.a?.activity === 'playing' ? 2 : 0.6;
      x += Math.sin(t * 0.5 * sp + w.ph) * 1.6 * amp; z += Math.cos(t * 0.37 * sp + w.ph * 2) * 0.9 * amp;
    }
    w.shown = !era && !w.gone && (!!w.path || !w.asleep);
    w.px = x; w.pz = z; w.y = footY(x, z);
    // The figure: scaled for age (children smaller, with bigger heads), stooping a little when old. Walking
    // swings the legs and the opposite arms; standing about, the arms hang and sway.
    const s = w.shown ? (w.small ? 0.66 : 1) * 1.2 : 0, walk = !!w.path, kid = w.small;
    const pace = walk ? (w.old ? 7 : 10) : 0, ph = t * pace + w.ph, swing = walk ? Math.sin(ph) * (w.old ? 0.32 : 0.55) : 0;
    const sway = walk ? 0 : Math.sin(t * 1.3 + w.ph) * (w.a?.activity === 'playing' ? 0.5 : 0.06);
    const lift = walk ? Math.abs(Math.cos(ph)) * 0.04 : 0;
    Q4.setFromAxisAngle(UP, w.hd); S3.set(s, s, s);
    BASE.compose(V3.set(x, w.y + lift * s, z), Q4, S3);
    const put = (mesh, k, m) => mesh.setMatrixAt(k, m);
    // Legs hang from the hips.
    for (const side of [-1, 1]) put(crowd.legs, w.k * 2 + (side > 0 ? 1 : 0), LIMB.copy(BASE).multiply(TR.makeTranslation(side * 0.12, 0.9, 0)).multiply(RX.makeRotationX(side * swing)));
    HIP.copy(BASE).multiply(TR.makeTranslation(0, 0.9, 0)).multiply(RX.makeRotationX(w.old ? 0.18 : 0));
    put(crowd.hips, w.k, LIMB.copy(HIP).multiply(TR.makeTranslation(0, 0.05, 0)));
    put(crowd.skirt, w.k, w.skirt ? LIMB.copy(HIP) : LIMB.makeScale(0, 0, 0));
    put(crowd.torso, w.k, LIMB.copy(HIP).multiply(TR.makeTranslation(0, 0.12, 0)));
    for (const side of [-1, 1]) put(crowd.arms, w.k * 2 + (side > 0 ? 1 : 0), LIMB.copy(HIP).multiply(TR.makeTranslation(side * 0.33, 0.68, 0)).multiply(RX.makeRotationX(-side * swing * 0.8 + side * sway)).multiply(TR.makeRotationZ(side * 0.08)));
    const hs = kid ? 1.25 : 1, headM = LIMB.copy(HIP).multiply(TR.makeTranslation(0, 0.95 + (hs - 1) * 0.1, 0)).multiply(new THREE.Matrix4().makeScale(hs, hs, hs));
    put(crowd.head, w.k, headM);
    put(crowd.short, w.k, w.longHair ? new THREE.Matrix4().makeScale(0, 0, 0) : headM);
    put(crowd.long, w.k, w.longHair ? headM : new THREE.Matrix4().makeScale(0, 0, 0));
  }
  for (const m of Object.values(crowd)) m.instanceMatrix.needsUpdate = true;
}
/** Everybody the city can show, by id: where they are (px, y, pz) and what they are doing. */
export const folk = walkers;
export const doing = w => !w?.a ? '' : w.gone ? 'out of sight' : w.path ? `walking to ${w.lot.p.name}` : w.asleep ? `asleep at ${w.lot.p.name}` : `${w.a.busy ? 'talking' : w.a.activity} at ${w.lot.p.name}`;


// ───────────────────────── things happening
// What the town does shows where it happens: a bubble over whoever did it, a ring on the ground for
// something notable, and for the big moments (a wedding, a birth, a death, an election) a beam of
// light, a burst of confetti and the news written over the building.
const PINK = 0xff7aa8, GOLDC = 0xffd75a, RED = 0xf05a46, BLUE = 0x5aa0ff, GREEN = 0x5ad08a, GREY = 0xaab2c4, VIOLET = 0xa77bf0;
const STYLES = [
  [/^wedding$/, '💍', 3, PINK, 'confetti'], [/^birth$/, '👶', 3, GOLDC, 'confetti'], [/^(death|murder|ascension|funeral)$/, '🕯', 3, GREY, 'beam'],
  [/^engagement$/, '💍', 3, PINK, 'hearts'], [/^(love|kiss|first_night|forgiven|flirt|one_night_stand|party_kiss|anniversary|pregnancy|baby_plans)$/, '❤️', 2, PINK, 'hearts'],
  [/breakup|divorce|heartbreak|cheating|jealous|^affair/, '💔', 2, VIOLET, 'ring'],
  [/^(election_result|council_elected|mayor_gone|recall|election_called)$/, '🗳', 3, BLUE, 'confetti'], [/campaign|candidate|protest|petition|speech|^party_|alliance|law_/, '📣', 1, BLUE],
  [/^(ipo|exchange_opened|tycoon_arrived|investor_arrived|acquisition|takeover|tech_takeover)$/, '📈', 3, GREEN, 'confetti'], [/stock_surge|windfall|dividend|inheritance/, '📈', 2, GREEN, 'ring'],
  [/^(water_cut|water_short|sewer_short)$/, '🚱', 3, GREY, 'beam'], [/^river_fouled$/, '🤢', 3, 0x8a6a30, 'beam'], [/^(water_founded|water_expanded|sewer_expanded)$/, '💧', 3, BLUE, 'confetti'], [/^(water_restored|river_clean)$/, '💧', 2, BLUE, 'ring'], [/^water_hired$/, '🤝', 2, GREEN, 'ring'],
  [/^(river_frozen|skating)$/, '⛸', 3, BLUE, 'confetti'], [/^river_thawed$/, '💧', 2, BLUE, 'ring'], [/^(through_ice|skating_fall)$/, '🧊', 3, RED, 'beam'], [/^(land_market|land_bought)$/, '🏷', 2, GOLDC, 'ring'], [/^moved_out$/, '🚚', 2, GREY, 'ring'], [/^(property_cycle|property_steady)$/, '🏠', 3, GOLDC, 'beam'], [/^premises_cleared$/, '🏚', 2, GREY, 'ring'], [/^fire_major$/, '🔥', 3, RED, 'beam'], [/^fire$/, '🧯', 3, 0xff8a2a, 'ring'], [/^(fire_founded|fire_engine)$/, '🚒', 3, RED, 'confetti'], [/^(waste_founded|waste_expanded|landfill_opened)$/, '🚛', 3, GREEN, 'confetti'], [/^(rubbish_piling|waste_short|landfill_full)$/, '🗑', 3, 0x8a6a30, 'beam'], [/^rubbish_cleared$/, '🧹', 2, GREEN, 'ring'], [/^(smog|smog_warning)$/, '🌫', 3, GREY, 'beam'], [/^(air_clear|scrubbers_fitted)$/, '🌤', 2, BLUE, 'ring'], [/^(fire_hired|waste_hired)$/, '🤝', 2, GREEN, 'ring'],
  [/^(blackout|power_short)$/, '🔌', 3, GREY, 'beam'], [/^(power_founded|power_expanded)$/, '⚡', 3, GOLDC, 'confetti'], [/^power_restored$/, '💡', 2, GOLDC, 'ring'], [/^power_hired$/, '🤝', 2, GREEN, 'ring'],
  [/^(bank_failed|bank_run|business_closed|venture_abandoned|delisted|stock_crash)$/, '📉', 3, RED, 'beam'], [/loan_default|evicted|let_go|rent_missed|loan_overdue|cant_afford/, '💸', 1, RED],
  [/^(business_founded|venture_opened|restaurant_opened|university_opened|tech_lab_opened|metro_opened|line_opened|bus_launched|bank_opened|court_opened|police_founded|land_opened|product_launched|tech_launch|road_built|festival|newcomer|young_newcomer)$/, '🎉', 3, GOLDC, 'confetti'],
  [/theft|fight|arrest|jailed|revenge|attempted|bad_deed|scuffle|sabotage/, '🚨', 2, RED, 'ring'], [/verdict|settled|case_filed/, '⚖️', 2, GREY, 'ring'],
  [/hired|promotion|job_change|staff_bonus|esop_grant|graduated/, '🤝', 2, GREEN, 'ring'], [/talent_show|^match$|^party$|estate_party|birthday|day_out/, '🎈', 2, GOLDC, 'ring'],
  [/^(purchase|dined|tech_sale|car_bought)$/, '🛍', 1], [/drunk|^pub$/, '🍺', 1], [/illness|accident|diagnosis|rehab|^cry$/, '🤒', 1],
  [/^(playful|tease)$/, '😄', 1], [/^(helped|comfort|good_deed|gift|sympathy|cared_for|taught|blessing)$/, '🤲', 1], [/^(small_talk|bond)$/, '💬', 1],
];
const styleOf = kind => { for (const s of STYLES) if (s[0].test(kind)) return s; return null; };
const now = () => performance.now() / 1000;
const happenings = [];              // bubbles and banners, drawn with the labels
let sparks = null, rings = [], beams = [], latest = null;
const SPARKS = 700, sp = { x: new Float32Array(SPARKS * 3), v: new Float32Array(SPARKS * 3), life: new Float32Array(SPARKS), g: new Float32Array(SPARKS), next: 0 };
function effects() {
  sparks = new THREE.InstancedMesh(new THREE.BoxGeometry(0.7, 0.7, 0.14), new THREE.MeshBasicMaterial(), SPARKS); sparks.frustumCulled = false; sp.life.fill(0);
  for (let i = 0; i < SPARKS; i++) { sparks.setMatrixAt(i, M4.makeScale(0, 0, 0)); sparks.setColorAt(i, new THREE.Color(0xffffff)); }
  city.add(sparks);
  rings = Array.from({ length: 14 }, () => { const m = new THREE.Mesh(new THREE.RingGeometry(0.86, 1, 48), new THREE.MeshBasicMaterial({ transparent: true, opacity: 0, depthWrite: false, side: THREE.DoubleSide })); m.rotation.x = -Math.PI / 2; m.visible = false; city.add(m); return m; });
  beams = Array.from({ length: 5 }, () => { const m = new THREE.Mesh(new THREE.CylinderGeometry(2.2, 3.4, 150, 20, 1, true), new THREE.MeshBasicMaterial({ transparent: true, opacity: 0, depthWrite: false, side: THREE.DoubleSide, blending: THREE.AdditiveBlending })); m.visible = false; city.add(m); return m; });
  let last = null;
  movers.push(t => {
    const dt = last == null ? 0 : Math.min(Math.max(t - last, 0), 0.1), n = now(); last = t;
    for (let i = 0; i < SPARKS; i++) {
      if (sp.life[i] <= 0) continue;
      sp.life[i] -= dt; const k = i * 3;
      sp.v[k + 1] -= sp.g[i] * dt; sp.x[k] += sp.v[k] * dt; sp.x[k + 1] += sp.v[k + 1] * dt; sp.x[k + 2] += sp.v[k + 2] * dt;
      const s = sp.life[i] <= 0 ? 0 : Math.min(1, sp.life[i] * 2);
      Q4.setFromAxisAngle(UP, t * 5 + i); S3.set(s, s, s); sparks.setMatrixAt(i, M4.compose(V3.set(sp.x[k], sp.x[k + 1], sp.x[k + 2]), Q4, S3));
    }
    sparks.instanceMatrix.needsUpdate = true;
    for (const m of rings) if (m.visible) { const u = (n - m.userData.born) / 2.2; if (u >= 1) m.visible = false; else { m.scale.setScalar(lerp(3, m.userData.r, smooth(u))); m.material.opacity = 0.85 * (1 - u); } }
    for (const m of beams) if (m.visible) { const u = (n - m.userData.born) / 9; if (u >= 1) m.visible = false; else m.material.opacity = 0.34 * Math.min(1, u * 12) * (1 - u) * (0.85 + 0.15 * Math.sin(t * 6)); }
    for (let i = happenings.length - 1; i >= 0; i--) if (n - happenings[i].born > happenings[i].life) happenings.splice(i, 1);
  });
}
const CONFETTI = [0xff5a6e, 0xffd75a, 0x5ad08a, 0x5aa0ff, 0xffffff, 0xff9a3c];
function burst(kind, x, y, z, colour) {
  const n = kind === 'confetti' ? 90 : 26, c = new THREE.Color();
  for (let j = 0; j < n; j++) {
    const i = sp.next = (sp.next + 1) % SPARKS, k = i * 3, a = Math.random() * 6.28, r = Math.random();
    sp.x[k] = x + Math.cos(a) * 2; sp.x[k + 1] = y; sp.x[k + 2] = z + Math.sin(a) * 2;
    if (kind === 'confetti') { sp.v[k] = Math.cos(a) * (3 + r * 7); sp.v[k + 1] = 12 + Math.random() * 12; sp.v[k + 2] = Math.sin(a) * (3 + r * 7); sp.g[i] = 11; sp.life[i] = 2.6 + Math.random() * 1.6; c.setHex(CONFETTI[j % CONFETTI.length]); }
    else { sp.v[k] = Math.cos(a) * 1.2; sp.v[k + 1] = 3 + Math.random() * 3; sp.v[k + 2] = Math.sin(a) * 1.2; sp.g[i] = 0; sp.life[i] = 2.2 + Math.random() * 1.6; c.setHex(colour); }
    sparks.setColorAt(i, c);
  }
  sparks.instanceColor.needsUpdate = true;
}
const free = pool => pool.find(m => !m.visible) || pool.reduce((a, b) => (a.userData.born < b.userData.born ? a : b));
/** Show what has just happened, where it happened. Returns the big moments among them. */
export function stage(events) {
  if (!P || !sparks) return [];
  const lots = new Map(P.lots.map(l => [l.p.id, l])), big = [], n = now();
  for (const e of events) {
    const st = styleOf(e.kind); if (!st) continue;
    const [, icon, tier, colour, fx] = st, lot = lots.get(e.place), w = walkers.get(e.actor), who = w && w.shown ? w : null;
    if (!lot && !who) continue;
    if (tier === 1) { if (happenings.length < 26) happenings.push({ text: icon, cls: 'ev', who, x: lot?.x, y: lot ? lot.y + lot.height : 0, z: lot?.z, born: n, life: 2.6, rise: 2.2, pri: 0.7 }); continue; }
    const x = lot ? lot.x : who.px, z = lot ? lot.z : who.pz, y = lot ? lot.y : who.y, top = lot ? lot.y + lot.height : who.y + 3;
    const ring = free(rings); ring.position.set(x, y + 0.6, z); ring.userData = { born: n, r: lot ? Math.max(lot.w, lot.d) * 0.62 : 9 }; ring.material.color.setHex(colour); ring.visible = true;
    if (fx === 'hearts' || fx === 'confetti') burst(fx, x, top + 1, z, colour);
    if (tier === 2) { happenings.push({ text: icon, cls: 'ev big', who: lot ? null : who, x, y: top + 2, z, born: n, life: 3.6, rise: 1.6, pri: 2 }); continue; }
    const beam = free(beams); beam.position.set(x, y + 75, z); beam.userData = { born: n }; beam.material.color.setHex(colour); beam.visible = true;
    happenings.push({ text: `${icon} ${e.text.length > 88 ? e.text.slice(0, 86) + '…' : e.text}`, cls: 'news', x, y: top + 7, z, born: n, life: 9, rise: 0, pri: 8 });
    big.push(latest = { id: e.id, icon, text: e.text, place: lot?.p.id ?? null, x, y: top * 0.5 + y * 0.5, z });
  }
  return big;
}
/** The bubbles and banners in the air just now, and the last big moment. */
export const inTheAir = () => happenings;
export const headline = () => latest;

// ───────────────────────── what React uses
const heat = v => v < 0.33 ? 0x5082e6 : v < 0.55 ? 0x5ac86e : v < 0.8 ? 0xe6c846 : 0xf05a46;

// Rolling stock, front toward +z, rail top at y = 0. Split like the road vehicles: paint (instance-coloured
// livery), trim (light grey roof, doors and stripe), dark (glazing, bogies, wheels, underframe) and lamps.
let TRAINS = null;
function trainGeo() {
  if (TRAINS) return TRAINS;
  const B = (w, h, d, x, y, z) => new THREE.BoxGeometry(w, h, d).translate(x, y + h / 2, z);
  const wheel = (x, z) => new THREE.CylinderGeometry(0.46, 0.46, 0.2, 14).rotateZ(Math.PI / 2).translate(x, 0.46, z);
  const roof = (w, d, y, z = 0) => new THREE.CylinderGeometry(w / 2, w / 2, d, 18, 1, false, -Math.PI / 2, Math.PI).rotateX(Math.PI / 2).rotateZ(Math.PI / 2).scale(1, 0.32, 1).translate(0, y, z);
  const tint = (g, c) => { const col = new THREE.Color(c), n = g.attributes.position.count, a = new Float32Array(n * 3); for (let i = 0; i < n; i++) col.toArray(a, i * 3); g.setAttribute('color', new THREE.BufferAttribute(a, 3)); return g; };
  const bogie = z => [B(2.3, 0.55, 2.4, 0, 0.3, z), wheel(-0.86, z - 0.75), wheel(0.86, z - 0.75), wheel(-0.86, z + 0.75), wheel(0.86, z + 0.75), B(2.5, 0.12, 0.3, 0, 0.75, z)];
  // A passenger coach, 8.4 long: a body on two bogies, a band of windows split by pillars, doors at each end,
  // a pale stripe under the windows, a curved grey roof with vents, and gangways to the next coach.
  const L = 8.4, bodyY = 1.15, bodyH = 2.6;
  const pillars = []; for (let z = -2.6; z <= 2.61; z += 1.04) pillars.push(B(2.9, 0.86, 0.22, 0, bodyY + 1.42, z));
  const coach = {
    paint: mergeGeometries([B(2.8, bodyH, L, 0, bodyY, 0), ...pillars]),
    trim: mergeGeometries([roof(2.8, L - 0.1, bodyY + bodyH), B(2.86, 0.14, L - 0.2, 0, bodyY + 1.12, 0), B(2.88, 1.95, 0.85, 0, bodyY + 0.2, -3.45), B(2.88, 1.95, 0.85, 0, bodyY + 0.2, 3.45), B(0.7, 0.18, 1.2, 0, bodyY + bodyH + 0.42, -1.6), B(0.7, 0.18, 1.2, 0, bodyY + bodyH + 0.42, 1.6)]),
    dark: mergeGeometries([B(2.86, 0.86, 5.9, 0, bodyY + 1.42, 0), B(0.06, 1.7, 0.06, 1.445, bodyY + 0.3, -3.45), B(0.06, 1.7, 0.06, -1.445, bodyY + 0.3, -3.45), B(0.06, 1.7, 0.06, 1.445, bodyY + 0.3, 3.45), B(0.06, 1.7, 0.06, -1.445, bodyY + 0.3, 3.45),
      B(2.2, 0.5, L - 2, 0, 0.75, 0), B(1.9, 2.3, 0.5, 0, bodyY + 0.1, -L / 2 - 0.2), B(1.9, 2.3, 0.5, 0, bodyY + 0.1, L / 2 + 0.2), ...bogie(-2.9), ...bogie(2.9)]),
    lamp: mergeGeometries([tint(B(0.3, 0.22, 0.06, -1.0, bodyY + 0.35, -L / 2 - 0.03), 0xd8202a), tint(B(0.3, 0.22, 0.06, 1.0, bodyY + 0.35, -L / 2 - 0.03), 0xd8202a)]),
  };
  // A locomotive, 9.6 long: a long body with grilles and a raked cab nose (big windscreen, yellow warning panel,
  // headlamps), a pantograph on the roof, three-axle bogies and a buffer beam with buffers.
  const nose = new THREE.BoxGeometry(2.9, 1.25, 1.5).translate(0, 0.62, 0);
  const pos = nose.attributes.position; for (let i = 0; i < pos.count; i++) if (pos.getY(i) > 1 && pos.getZ(i) > 0) pos.setZ(i, pos.getZ(i) - 0.9);   // rake the top edge back
  nose.computeVertexNormals(); nose.translate(0, bodyY + 1.55, 4.0);
  const wind = new THREE.BoxGeometry(2.5, 0.95, 0.06).rotateX(-0.62).translate(0, bodyY + 2.2, 4.38);
  const loco = {
    paint: mergeGeometries([B(2.9, 2.85, 7.6, 0, bodyY, -0.6), B(2.9, 1.55, 1.6, 0, bodyY, 4.0), nose]),
    trim: mergeGeometries([roof(2.9, 7.4, bodyY + 2.85, -0.6), B(2.96, 0.14, 9.1, 0, bodyY + 1.05, -0.2), B(1.4, 0.3, 2.2, 0, bodyY + 3.25, -2.6),
      B(0.08, 0.08, 2.2, 0, bodyY + 3.9, -0.9), B(0.08, 1.0, 0.08, 0, bodyY + 3.2, -0.2).rotateX(0), B(1.6, 0.06, 0.12, 0, bodyY + 3.95, -0.9)]),
    dark: mergeGeometries([wind, B(2.96, 0.7, 0.9, 0, bodyY + 1.85, 2.75), ...[-3.4, -2.2, -1.0, 0.2, 1.4].map(z => B(2.96, 1.2, 0.8, 0, bodyY + 0.75, z)),
      B(2.3, 0.6, 8.8, 0, 0.7, -0.1), B(2.7, 0.5, 0.3, 0, 0.9, 4.85), B(0.3, 0.3, 0.4, -0.95, 1.0, 5.15), B(0.3, 0.3, 0.4, 0.95, 1.0, 5.15),
      ...[-3.3, 2.6].flatMap(z => [B(2.3, 0.55, 3.1, 0, 0.3, z), ...[-1.1, 0, 1.1].flatMap(o => [wheel(-0.86, z + o), wheel(0.86, z + o)])])]),
    lamp: mergeGeometries([tint(B(2.92, 0.62, 0.08, 0, bodyY + 0.62, 4.82), 0xf2c230), tint(B(0.42, 0.26, 0.1, -0.95, bodyY + 0.95, 4.86), 0xfff4d8), tint(B(0.42, 0.26, 0.1, 0.95, bodyY + 0.95, 4.86), 0xfff4d8), tint(B(0.5, 0.22, 0.1, 0, bodyY + 2.82, 4.5), 0xfff4d8)]),
  };
  return (TRAINS = { coach, loco });
}
/** Build the whole town. Returns the group to mount, the plan and the fixed labels. */
// The mainline railway: ballast, sleepers and a double track past the M0 (laid north to south while it is
// being built), the platform beside Eden Keleti, trains that stop there, and barriers at the level crossing.
function railway() {
  const R = P.rail, rail = transit?.rail || {};
  if (!R || !rail.stage || rail.stage === 'not yet') return;
  const open = rail.stage === 'open', len = R.z1 - R.z0, laid = open ? len : len * Math.min(1, rail.built_pct || 0);
  const m4 = new THREE.Matrix4(), q4 = new THREE.Quaternion(), s3 = new THREE.Vector3(), v3 = new THREE.Vector3(), up = new THREE.Vector3(0, 1, 0);
  const gy = (x, z) => Math.max(ground(x, z), 0);
  const box = (w, h, d, c, x, y, z) => { const m = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), flat(c)); m.position.set(x, y + h / 2, z); m.castShadow = m.receiveShadow = true; city.add(m); return m; };
  const SEG = 6, nSeg = Math.ceil(len / SEG);
  const bed = new THREE.InstancedMesh(new THREE.BoxGeometry(10, 0.6, SEG + 0.2), flat(0x6e665c), nSeg);
  for (let i = 0; i < nSeg; i++) { const z = R.z0 + (i + 0.5) * SEG; bed.setMatrixAt(i, m4.compose(v3.set(R.x, gy(R.x, z) + 0.3, z), q4.identity(), s3.set(1, 1, 1))); }
  bed.receiveShadow = true; city.add(bed);
  if (R.end) {   // buffer stops at the end of the line: a timber beam on a steel frame, a red lamp on top
    const z = R.z1 + 1.5, y = gy(R.x, z);
    for (const tx of [R.x - 2.2, R.x + 2.2]) { box(2.6, 1.6, 1.4, 0x5a5048, tx, y + 0.6, z); box(2.8, 0.7, 0.5, 0xb8322a, tx, y + 1.3, z - 0.9); box(0.4, 0.4, 0.4, 0xff3a2a, tx, y + 2.3, z); }
    box(10, 0.6, 3, 0x6e665c, R.x, y, z + 1);
    labelsStatic.push({ text: 'Port freight terminal · end of the line', cls: 'land', x: R.x, y: 9, z: R.z1 - 8, r: 450 });
  }
  // The intermodal yard: once the port is open, a freight train waits at the buffers with boxes on flat wagons,
  // lorries queue in a lane beside it, and a gantry crane straddling both swings containers from wagon to lorry.
  if (R.end && P.port && transit?.port?.stage === 'open') {
    const CC = [0xb8322a, 0x2f6fb5, 0x3a8a4a, 0xe0a030, 0x7a4a9a, 0xe07b2a], lx = R.x + 13, z0 = R.z1 - 84, z1 = R.z1 - 4, zm = (z0 + z1) / 2;
    const pave = new THREE.Mesh(new THREE.BoxGeometry(10, 0.4, z1 - z0), flat(0x3a3b42)); pave.position.set(lx, gy(lx, zm) + 0.25, zm); pave.receiveShadow = true; city.add(pave);
    for (let k = 0; k < 5; k++) {   // flat wagons, one waiting to be unloaded
      const z = z0 + 8 + k * 16, y = gy(R.x, z);
      box(3, 0.7, 14, 0x4a4038, R.x, y + 1, z); for (const o of [-5, 5]) box(2.4, 0.9, 1.6, 0x22262c, R.x, y + 0.3, z + o);
      if (k !== 2) box(2.6, 2.6, 12, CC[k], R.x, y + 1.7, z);
    }
    for (let k = 0; k < 3; k++) {   // lorries in the lane, the middle one under the crane
      const z = z0 + 14 + k * 26, y = gy(lx, z) + 0.4;
      box(2.6, 2.6, 3, [0xd8433a, 0x2f6fb5, 0xf0f2f4][k], lx, y + 0.6, z - 8.5); box(2.4, 0.6, 13, 0x33363c, lx, y + 0.6, z + 0.5);
      for (const o of [-8.5, -2, 4]) box(2.8, 1, 1, 0x1a1a1e, lx, y, z + o);
      if (k !== 1) box(2.5, 2.6, 12, CC[(k + 3) % CC.length], lx, y + 1.2, z + 0.5);
    }
    // The gantry: legs on rails either side of track and lane, a girder across, a trolley with a spreader.
    const g = new THREE.Group(), gz = z0 + 8 + 2 * 16, gyb = gy(R.x, gz); g.position.set(0, gyb, gz); city.add(g);
    const gp = (w, h, d, c, x, y, z, parent = g) => { const m = new THREE.Mesh(new THREE.BoxGeometry(w, h, d), flat(c)); m.position.set(x, y, z); m.castShadow = true; parent.add(m); return m; };
    const xa = R.x - 6, xb = lx + 7, H = 15;
    for (const x of [xa, xb]) { for (const o of [-5, 5]) gp(0.9, H, 0.9, 0xe0a030, x, H / 2, o); gp(1.2, 1, 12, 0xe0a030, x, 0.5, 0); gp(1, 1, 11, 0xe0a030, x, H - 3, 0); }
    for (const o of [-4.5, 4.5]) gp(xb - xa + 2, 1.4, 1.2, 0xe0a030, (xa + xb) / 2, H + 0.4, o);
    gp(4, 2.2, 3, 0x33363c, (xa + xb) / 2, H + 2, -5.5);   // the operator's cab
    const trolley = new THREE.Group(); g.add(trolley);
    gp(3.4, 1.4, 10, 0x5a5e66, 0, H + 1.6, 0, trolley);
    const hook = new THREE.Group(); trolley.add(hook);
    const cables = gp(0.12, 1, 0.12, 0x222222, 0, 0, 0, trolley);
    gp(2.9, 0.4, 12.4, 0x33363c, 0, 1.6, 0, hook);           // spreader
    const box1 = gp(2.6, 2.6, 12, CC[2], 0, 0, 0, hook);      // the container it carries
    const wagonTop = 3, lorryTop = gy(lx, gz) + 2.9 - gyb, up = H - 4;
    movers.push(t => {
      const ph = (t % 22) / 22, e = u => u * u * (3 - 2 * u);
      let x, y, carry;
      if (ph < 0.12) { x = R.x; y = lerp(up, wagonTop, e(ph / 0.12)); carry = false; }
      else if (ph < 0.26) { x = R.x; y = lerp(wagonTop, up, e((ph - 0.12) / 0.14)); carry = true; }
      else if (ph < 0.5) { x = lerp(R.x, lx, e((ph - 0.26) / 0.24)); y = up; carry = true; }
      else if (ph < 0.62) { x = lx; y = lerp(up, lorryTop, e((ph - 0.5) / 0.12)); carry = true; }
      else if (ph < 0.76) { x = lx; y = lerp(lorryTop, up, e((ph - 0.62) / 0.14)); carry = false; }
      else { x = lerp(lx, R.x, e((ph - 0.76) / 0.24)); y = up; carry = false; }
      trolley.position.x = x; hook.position.y = y; box1.visible = carry; box1.position.y = 0;
      const len = H + 1 - y; cables.scale.y = Math.max(0.1, len); cables.position.y = y + len / 2;
    });
    labelsStatic.push({ text: 'Container crane · train ⇄ lorry', cls: 'land', x: (xa + xb) / 2, y: H + 6, z: gz, r: 420 });
  }
  const nSl = Math.floor(laid / 2.4) * 2, sl = new THREE.InstancedMesh(new THREE.BoxGeometry(2.8, 0.25, 0.5), flat(0x5a4632), Math.max(nSl, 1));
  const nRs = Math.ceil(laid / SEG) * 4, rs = new THREE.InstancedMesh(new THREE.BoxGeometry(0.22, 0.3, SEG + 0.1), flat(0xa8aeb6, { metalness: 0.6, roughness: 0.35 }), Math.max(nRs, 1));
  let a = 0, b = 0;
  for (const tx of [R.x - 2.2, R.x + 2.2]) {
    for (let z = R.z0 + 1.2; z < R.z0 + laid && a < nSl; z += 2.4) sl.setMatrixAt(a++, m4.compose(v3.set(tx, gy(tx, z) + 0.72, z), q4.identity(), s3.set(1, 1, 1)));
    for (let z = R.z0 + SEG / 2; z < R.z0 + laid + SEG / 2 && b < nRs; z += SEG) for (const o of [-0.75, 0.75]) if (b < nRs) rs.setMatrixAt(b++, m4.compose(v3.set(tx + o, gy(tx, z) + 0.95, z), q4.identity(), s3.set(1, 1, 1)));
  }
  sl.count = a; rs.count = b; city.add(sl, rs);
  // The platform, between the tracks and the station hall.
  const pm = new THREE.Mesh(new THREE.BoxGeometry(4.5, 1.2, 50), flat(0xb9aa8c)); pm.position.set(R.x + 6.4, gy(R.x + 6, R.platZ) + 0.6, R.platZ); pm.receiveShadow = pm.castShadow = true; city.add(pm);
  labelsStatic.push({ get text() { const r = transit?.rail || {}; return r.stage === 'open' ? `Eden Keleti · ${r.trains_today || 0} trains today${r.delayed_today ? ` · ${r.delayed_today} late` : ''}` : `Railway · ${Math.round((r.built_pct || 0) * 100)}% built`; }, cls: 'land', x: R.x, y: 16, z: R.platZ - 40, r: 800 });
  if (!open) return;
  // Two trains, one each way, a locomotive and five coaches; each slows into the platform, waits, and pulls out.
  const CARS = 6, TG = trainGeo(), tint = new THREE.Color();
  const mats = { paint: new THREE.MeshStandardMaterial({ roughness: 0.45, metalness: 0.15 }), trim: flat(0xd6d9dd), dark: flat(0x22262c, { roughness: 0.5 }), lamp: new THREE.MeshBasicMaterial({ vertexColors: true }) };
  const fleet = {};
  for (const kind of ['loco', 'coach']) {
    const n = kind === 'loco' ? 2 : 2 * (CARS - 1);
    fleet[kind] = Object.keys(mats).map(part => { const m = new THREE.InstancedMesh(TG[kind][part], mats[part], n); m.castShadow = part !== 'lamp'; city.add(m); if (part === 'paint') { m.userData.board = { kind: 'train', what: 'Mainline train' }; P.boardables.push(m); } return m; });
    for (let i = 0; i < n; i++) fleet[kind][0].setColorAt(i, tint.setHex(kind === 'loco' ? 0xb8322a : (i < CARS - 1 ? 0x2e7d52 : 0x2a5f99)));
  }
  const rot = [new THREE.Quaternion(), new THREE.Quaternion().setFromAxisAngle(up, Math.PI)];
  const place = (kind, i, x, z, k) => { m4.compose(v3.set(x, gy(x, z) + 1.1, z), rot[k], s3.set(1, 1, 1)); for (const m of fleet[kind]) m.setMatrixAt(i, m4); };
  const where = (t, k) => {   // position of the head of train k at time t
    const p = ((t / 80 + k * 0.5) % 1 + 1) % 1, dir = k ? -1 : 1, from = k ? R.z1 : R.z0, to = k ? R.z0 : R.z1, stop = R.platZ + dir * 22;
    const ease = u => u * u * (3 - 2 * u);
    if (p < 0.42) return { z: from + (stop - from) * (1 - (1 - ease(p / 0.42)) ** 1.4), dir };
    if (p < 0.56) return { z: stop, dir };
    return { z: stop + (to - stop) * ease((p - 0.56) / 0.44) ** 1.4, dir };
  };
  const arms = [];
  // A level crossing wherever a road meets the line: a planked deck across the rails, St Andrew's crosses,
  // twin red lamps that flash while a train is near, and (once Town Hall has paid for them) booms that drop.
  const xings = P.roads.filter(r => r.az === r.bz && Math.min(r.ax, r.bx) < R.x - 6 && Math.max(r.ax, r.bx) > R.x + 6 && r.az > R.z0 + 10 && r.az < R.z1 - 10).map(r => ({ z: r.az, w: r.w, lamps: [] }));
  if (!xings.some(c => Math.abs(c.z - R.crossZ) < 8)) xings.push({ z: R.crossZ, w: 9, lamps: [] });
  const lampOn = new THREE.MeshBasicMaterial({ color: 0xff3a2a }), lampOff = flat(0x3a1a1a);
  for (const c of xings) {
    const y = gy(R.x, c.z);
    box(9.6, 0.35, c.w + 1, 0x5b4a3a, R.x, y + 0.75, c.z);                       // the planked deck, level with the rails
    for (const o of [-1.6, 1.6]) box(0.4, 0.36, c.w + 1, 0x3a3b42, R.x + o, y + 0.78, c.z);
    for (const s of [-1, 1]) {
      const x = R.x + s * 6.5, z = c.z - s * (c.w / 2 + 1.6), yy = gy(x, z);
      box(0.3, 4.2, 0.3, 0xe8e8e8, x, yy, z);
      for (const r of [0.6, -0.6]) { const b = box(3.2, 0.35, 0.12, 0xe8e8e8, x, yy + 3.6, z); b.rotation.z = r; const st = box(0.8, 0.37, 0.14, 0xd23a2a, x, yy + 3.6, z); st.rotation.z = r; }
      for (const o of [-0.55, 0.55]) { const m = new THREE.Mesh(new THREE.SphereGeometry(0.3, 10, 8), lampOff); m.position.set(x + o, yy + 2.6, z - s * 0.2); city.add(m); c.lamps.push(m); }
      if (!rail.barriers) continue;
      const g = new THREE.Group(); g.position.set(x + s * 1, yy + 1.2, z); g.userData.s = s; city.add(g);
      const len = c.w / 2 + 1.5;
      const arm = new THREE.Mesh(new THREE.BoxGeometry(0.4, 0.4, len), flat(0xe8e8e8)); arm.position.z = s * len / 2; g.add(arm);
      for (let i = 0; i < Math.floor(len / 2.2); i++) { const st = new THREE.Mesh(new THREE.BoxGeometry(0.45, 0.45, 1), flat(0xd23a2a)); st.position.z = s * (1 + i * 2.2); g.add(st); }
      const post = new THREE.Mesh(new THREE.BoxGeometry(0.5, 2.4, 0.5), flat(0x4a4a50)); post.position.y = -0.6; g.add(post);
      (c.arms ||= []).push(g);
    }
  }
  movers.push(t => {
    const trains = [];
    for (let k = 0; k < 2; k++) {
      const { z, dir } = where(t, k), tx = k ? R.x + 2.2 : R.x - 2.2;
      place('loco', k, tx, z, k);
      for (let j = 1; j < CARS; j++) place('coach', k * (CARS - 1) + j - 1, tx, z - dir * (j * 9 + 0.6), k);
      trains.push([Math.min(z, z - dir * CARS * 9), Math.max(z, z - dir * CARS * 9)]);
    }
    for (const kind in fleet) for (const m of fleet[kind]) m.instanceMatrix.needsUpdate = true;
    const blink = Math.floor(t * 2.5) % 2;
    for (const c of xings) {
      const near = trains.some(([a, b]) => c.z > a - 45 && c.z < b + 45);
      c.lamps.forEach((m, i) => { m.material = near && (i % 2) === blink ? lampOn : lampOff; });
      for (const g of c.arms || []) g.rotation.x = THREE.MathUtils.lerp(g.rotation.x, near ? 0 : g.userData.s * 1.35, 0.08);
    }
  });
}

// Stations: every stop of every metro, tram, HÉV and ferry line, where it stands in this town. Metro stops are
// stairwells under a glass canopy with the line badges on a tall pole; tram and HÉV stops are platforms with
// shelters; ferry stops are pontoons off the quay. Lines still being dug get site hoardings round their entrances.
const LINE_HEX = { yellow: 0xf2c230, red: 0xd23a2a, blue: 0x2e6da4, green: 0x3c9646, cyan: 0x1fa8c8, purple: 0x7a4ab0, orange: 0xe8842a, brown: 0x8a5a3a, pink: 0xe65a8c };
const lineHex = l => LINE_HEX[l.color] ?? (0x404040 + Math.floor(hash(l.id.length * 31 + l.id.charCodeAt(0), 5) * 0xbfbfbf));
const BADGES = new Map();
function badge(text, hex, wide = 1) {   // a lit sign face: white letters on the line's colour
  const k = text + hex + wide; if (BADGES.has(k)) return BADGES.get(k);
  const cv = document.createElement('canvas'); cv.width = 128 * wide; cv.height = 128; const x = cv.getContext('2d');
  x.fillStyle = '#' + hex.toString(16).padStart(6, '0'); x.beginPath(); x.roundRect?.(4, 4, cv.width - 8, 120, 22); if (!x.roundRect) x.rect(4, 4, cv.width - 8, 120); x.fill();
  x.fillStyle = hex === 0xf2c230 ? '#1a1a1a' : '#ffffff'; x.font = `bold ${text.length > 3 ? 54 : 78}px system-ui, sans-serif`; x.textAlign = 'center'; x.textBaseline = 'middle'; x.fillText(text, cv.width / 2, 68);
  const t = new THREE.CanvasTexture(cv); t.colorSpace = THREE.SRGBColorSpace; t.anisotropy = 4;
  const m = new THREE.MeshBasicMaterial({ map: t, toneMapped: false }); BADGES.set(k, m); return m;
}
const STN_GLASS = new THREE.MeshStandardMaterial({ color: 0x9fc8e0, roughness: 0.1, metalness: 0.3, transparent: true, opacity: 0.45 });
function stationSpot(name) {
  const q = RW + QUAY, pl = P.plaza || { x: (q + P.xe) / 2, z: P.z1 * 0.4, w: 60 }, zS = P.z1;
  const dist = n => { const d = P.districts.find(d => d.name === n); return d && [(d.x0 + d.x1) / 2, (d.z0 + d.z1) / 2]; };
  const lot = re => { const l = P.lots.find(l => re.test(l.p.name)); return l && [l.x + l.w / 2 + 4, l.z + l.d / 2 + 4]; };
  const bridge = n => P.avenues.find(a => a.name === n)?.z;
  const park = dist('CITY PARK') || [P.xe - 20, pl.z + 200], along = f => [lerp(pl.x, park[0], f), lerp(pl.z, park[1], f)];
  const pest = (P.xe + q) / 2, margit = bridge('Margaret Bridge') ?? zS * 0.3, szab = bridge('Liberty Bridge') ?? zS * 0.85;
  const T = {
    "Founders' Square": [pl.x - pl.w * 0.32, pl.z, true], 'Andrássy Avenue': along(0.25), Opera: along(0.45), Oktogon: along(0.65), "Heroes' Square": along(0.86), 'City Park': park,
    'Castle Hill': dist('CASTLE HILL'), 'Batthyány Square': [-q - 9, pl.z - 34], 'Kossuth Square': [q + 10, pl.z - 70], Astoria: [pl.x + 40, pl.z + 42], Keleti: lot(/Keleti/) || (P.rail && [P.rail.x + 14, P.rail.platZ]),
    'Margaret Bridge': [q + 10, margit + 14], 'Jászai Mari Square': [q + 44, margit - 16], 'Blaha Lujza Square': [pl.x + 62, pl.z + 76], Corvin: [pl.x + 12, lerp(pl.z, zS, 0.45)], 'Petőfi Bridge': [q + 10, (bridge('Petőfi Bridge') ?? zS - 30) + 14],
    'Újpest': [pest + 10, 28], 'Lehel Market': [pest + 24, pl.z * 0.55], 'Kálvin Square': [pl.x - 34, lerp(pl.z, zS, 0.3)], 'Kőbánya': [P.xe - 14, lerp(pl.z, zS, 0.72)],
    'Óbuda': dist('ÓBUDA WORKS'), 'Old Mill Workshop': lot(/Old Mill/), 'Eden Airport': lot(/Eden Airport/) || (P.airfield && [P.airfield.x0 - 8, (P.airfield.z0 + P.airfield.z1) / 2]),
    'Buda Villas': dist('BUDA VILLAS'), 'Gellért Hill': P.gellert ? [P.gellert.x + 30, P.gellert.z - 40] : [-q - 30, zS - 20], 'Liberty Bridge': [-q - 9, szab + 14], 'Fővám Square': [q + 10, szab - 16],
    'Vigadó Square': [q + 10, pl.z + 20], 'Rómaifürdő': [-q - 20, 30], 'Margaret Island': P.isle ? [0, (P.isle.z0 + P.isle.z1) / 2, true] : [0, 200, true], Csepel: [-q - 20, zS * 0.8],
  };
  const t = T[name];
  if (t) return t;
  const h = hash(name.length * 977 + name.charCodeAt(0) * 13, name.charCodeAt(name.length - 1));   // a stop this map does not know yet: somewhere in Pest
  return [lerp(q + 20, P.xe - 10, h), lerp(30, zS - 30, hash(h * 1e6, 3))];
}
const FERRY_Z = name => ({ 'Rómaifürdő': 40, 'Batthyány Square': (P.plaza?.z ?? P.z1 * 0.4) - 34, 'Vigadó Square': (P.plaza?.z ?? P.z1 * 0.4) + 20, 'Fővám Square': (P.avenues.find(a => a.name === 'Liberty Bridge')?.z ?? P.z1 * 0.85) - 22, Csepel: P.z1 * 0.8 }[name]);
const FERRY_SIDE = name => ({ 'Rómaifürdő': -1, 'Batthyány Square': -1, Csepel: -1 }[name] ?? 1);
function snapToStreet(x, z) {   // onto the pavement of the nearest street, facing along it
  let best = null, bd = 70;
  for (const r of P.roads) {
    if (r.kind === 'highway') continue;
    const dx = r.bx - r.ax, dz = r.bz - r.az, L2 = dx * dx + dz * dz || 1, u = clamp(((x - r.ax) * dx + (z - r.az) * dz) / L2, 0, 1);
    const px = r.ax + dx * u, pz = r.az + dz * u, d = Math.hypot(x - px, z - pz);
    if (d < bd) { bd = d; best = { r, px, pz, d }; }
  }
  if (!best) return { x, z, rot: 0 };
  const { r, px, pz } = best, L = Math.hypot(r.bx - r.ax, r.bz - r.az) || 1, ux = (r.bx - r.ax) / L, uz = (r.bz - r.az) / L;
  let nx = -uz, nz = ux; if ((x - px) * nx + (z - pz) * nz < 0) { nx = -nx; nz = -nz; }
  const off = r.w / 2 + 2.2;
  let sx = px + nx * off, sz = pz + nz * off;
  const q = RW + QUAY; if (Math.abs(sx) < q + 4) sx = Math.sign(sx || 1) * (q + 5);
  return { x: sx, z: sz, rot: Math.atan2(ux, uz) };
}
function stations() {
  const lines = (transit?.lines || []).filter(l => l.stage === 'open' || l.stage === 'building');
  if (!lines.length) return;
  const stops = new Map();   // name|water -> { name, water, lines[] }
  for (const l of lines) for (const s of l.stations || []) {
    const water = l.kind === 'ferry', k = s + (water ? '|w' : '|l');
    (stops.get(k) || stops.set(k, { name: s, water, lines: [] }).get(k)).lines.push(l);
  }
  const part = (g, geo, mat, x, y, z) => { const m = new THREE.Mesh(geo, mat); m.position.set(x, y, z); m.castShadow = true; m.receiveShadow = true; g.add(m); return m; };
  const B = (g, w, h, d, col, x, y, z, extra) => part(g, new THREE.BoxGeometry(w, h, d), typeof col === 'number' ? flat(col, extra) : col, x, y + h / 2, z);
  const totem = (g, ls, x, z, h = 6) => {   // a pole with the big letter on top and every line's badge under it
    B(g, 0.22, h, 0.22, 0x2a2d33, x, 0, z, { metalness: 0.5 });
    const top = ls.find(l => l.kind === 'metro') ? 'M' : ls[0].kind === 'tram' ? 'T' : ls[0].kind === 'ferry' ? '⚓' : 'H';
    const head = ls.length === 1 ? lineHex(ls[0]) : 0x1e3a6e;
    const sign = B(g, 1.5, 1.5, 0.28, flat(0x22262c), x, h, z);
    for (const s of [1, -1]) { const f = part(g, new THREE.PlaneGeometry(1.4, 1.4), badge(top, head), x, h + 0.75, z + s * 0.15); if (s < 0) f.rotation.y = Math.PI; }
    ls.forEach((l, i) => { const y = h - 0.75 - i * 0.62; B(g, 1.2, 0.55, 0.2, flat(0x22262c), x, y, z); for (const s of [1, -1]) { const f = part(g, new THREE.PlaneGeometry(1.1, 0.5), badge(l.id, lineHex(l), 2), x, y + 0.27, z + s * 0.11); if (s < 0) f.rotation.y = Math.PI; } });
    return sign;
  };
  const hoarding = (g, w, d) => { for (const [hw, hd, hx, hz] of [[w, 0.15, 0, -d / 2], [w, 0.15, 0, d / 2], [0.15, d, -w / 2, 0], [0.15, d, w / 2, 0]]) { B(g, hw, 1.3, hd, 0xe8842a, hx, 0, hz); B(g, hw * 0.98 + 0.02, 0.18, hd + 0.02, 0xf2f2f2, hx, 0.75, hz); } };
  for (const st of stops.values()) {
    const ls = st.lines, open = ls.some(l => l.stage === 'open'), metro = ls.some(l => l.kind === 'metro'), tram = ls.some(l => l.kind === 'tram');
    const g = new THREE.Group(); let x, z, rot = 0, y;
    if (st.water) {
      const isle = st.name === 'Margaret Island' && P.isle, side = isle ? -1 : FERRY_SIDE(st.name);
      x = isle ? P.isle.x0 - 4 : side * (RW - 4); z = isle ? (P.isle.z0 + P.isle.z1) / 2 : (FERRY_Z(st.name) ?? stationSpot(st.name)[1]); y = -1.75;
      g.position.set(x, y, z); city.add(g);
      B(g, 5, 0.7, 14, 0x4a5058, 0, 0, 0); B(g, 5.2, 0.12, 14.2, 0x8a6a4a, 0, 0.7, 0);                                // the pontoon
      for (const s of [-1, 1]) { B(g, 0.06, 0.9, 14, 0xf2f2f2, s * 2.5, 0.82, 0); }
      B(g, 3, 2.4, 3.6, 0x1fa8c8, 0, 0.82, -3.4); B(g, 3.3, 0.2, 4, 0xf2f2f2, 0, 3.22, -3.4);                           // ticket kiosk
      const ramp = B(g, 1.6, 0.15, 8, 0x8a8a90, -side * 6, 0.9, 2); ramp.rotation.z = 0; ramp.position.y = 1.35; ramp.rotation.order = 'YXZ'; ramp.rotation.y = Math.PI / 2; ramp.rotation.x = side * 0.22;
      totem(g, ls, side * 1.8, 5, 4.5);
    } else {
      const [tx, tz, fixed] = stationSpot(st.name) || [P.xe - 30, P.z1 / 2];
      const s = fixed ? { x: tx, z: tz, rot: 0 } : snapToStreet(tx, tz); x = s.x; z = s.z; rot = s.rot; y = st.name === 'Margaret Island' ? 0.8 : st.name === "Founders' Square" && P.plaza ? P.plaza.y + 0.35 : Math.max(ground(x, z), 0);
      g.position.set(x, y, z); g.rotation.y = rot; city.add(g);
      if (metro) {
        B(g, 3.4, 0.06, 6.4, 0x15171b, 0, 0.02, 0);                                                                // the stairwell going down
        for (let k = 0; k < 9; k++) B(g, 2.6, 0.04, 0.12, 0x6a6e76, 0, 0.06, -2.8 + k * 0.62);                     // step nosings
        for (const sx of [-1.6, 1.6]) B(g, 0.35, 1.0, 6.6, 0x9a968c, sx, 0, 0); B(g, 3.55, 1.0, 0.35, 0x9a968c, 0, 0, -3.2);   // granite parapets
        for (const sx of [-1.45, 1.45]) B(g, 0.06, 0.06, 6.4, 0xb8bcc4, sx, 1.05, 0, { metalness: 0.7 });          // handrails
        for (const [px, pz] of [[-1.6, -3], [1.6, -3], [-1.6, 3], [1.6, 3]]) B(g, 0.14, 3.1, 0.14, 0x3a3e46, px, 1, pz, { metalness: 0.5 });
        part(g, new THREE.BoxGeometry(4.2, 0.12, 7.4), STN_GLASS, 0, 4.1, 0);                                      // glass canopy
        B(g, 4.3, 0.18, 0.18, 0x3a3e46, 0, 3.98, -3.7); B(g, 4.3, 0.18, 0.18, 0x3a3e46, 0, 3.98, 3.7);
        const ml = ls.filter(l => l.kind === 'metro');
        for (const s of [1, -1]) { const f = part(g, new THREE.PlaneGeometry(3.4, 0.5), badge(st.name.length > 16 ? st.name.slice(0, 16) + '…' : st.name, ml.length === 1 ? lineHex(ml[0]) : 0x1e3a6e, 6), 0, 3.6, s * 3.72); if (s < 0) f.rotation.y = Math.PI; }
        totem(g, ls, 2.6, 3.4, 6.5);
        if (tram) { B(g, 1.6, 0.25, 9, 0xb9b2a2, -4.5, 0, 0); totem(g, ls.filter(l => l.kind === 'tram'), -4.5, -4, 3.6); }
      } else if (tram) {
        B(g, 2.2, 0.28, 12, 0xb9b2a2, 0, 0, 0); B(g, 0.2, 0.04, 12, 0xf2c230, 0.95, 0.28, 0);                      // raised platform, yellow edge
        B(g, 1.8, 0.1, 4.6, 0x8a8f98, -0.3, 2.6, 0); part(g, new THREE.BoxGeometry(0.06, 2.2, 4.4), STN_GLASS, -1.1, 1.4, 0);
        for (const [px, pz] of [[-1.1, -2.2], [-1.1, 2.2]]) B(g, 0.1, 2.6, 0.1, 0x5a6068, px, 0.28, pz);
        B(g, 0.45, 0.1, 3.4, 0xd9a25a, -0.7, 0.75, 0);
        totem(g, ls, 0.5, 5.4, 4);
      } else {
        B(g, 3.2, 0.7, 18, 0xb9aa8c, 0, 0, 0); B(g, 0.25, 0.04, 18, 0xf2f2f2, 1.45, 0.7, 0);                       // HÉV platform
        B(g, 2.6, 0.14, 9, 0x2e6e4a, 0, 3.7, 0); for (const pz of [-4, 0, 4]) B(g, 0.16, 3, 0.16, 0x3a3e46, -0.6, 0.7, pz);
        for (const pz of [-2, 2]) B(g, 0.45, 0.1, 2.2, 0x6e4a32, -0.8, 1.15, pz);
        totem(g, ls, 0.9, 7.4, 4.6);
      }
      if (!open) hoarding(g, 6, 9);
    }
    const ids = ls.map(l => l.id).join(' '), first = ls.find(l => l.stage === 'open') || ls[0];
    const kind = first.kind === 'suburban' || first.kind === 'hev' || first.kind === 'rail' ? 'hev' : first.kind;
    g.userData.board = open ? { kind, line: first.id, station: st.name } : null;
    g.userData.stationName = st.name;
    if (open) P.boardables.push(g);
    const icon = metro ? 'Ⓜ' : st.water ? '⛴' : tram ? '🚋' : '🚆';
    labelsStatic.push({ text: `${icon} ${st.name} · ${ids}${open ? '' : ' · being dug'}`, cls: 'land stn', x, y: (y || 0) + 9, z, r: 420 });
  }
}

// The mountains: a marked trail up each peak with today's hikers walking it, the peaks' names, and once the mayor
// builds them, the cable car swinging up to the summit of Pilis and the ski runs down from Normafa.
function mountains(ribbon) {
  const M = P.mountains; if (!M) return;
  const mt = () => transit?.mountains || {};
  const along = (pts, u) => {   // a point a fraction u of the way along a path
    const seg = []; let L = 0;
    for (let i = 1; i < pts.length; i++) { const d = Math.hypot(pts[i][0] - pts[i - 1][0], pts[i][1] - pts[i - 1][1]); seg.push(d); L += d; }
    let s = u * L;
    for (let i = 0; i < seg.length; i++) { if (s <= seg[i]) { const f = s / seg[i]; return [pts[i][0] + (pts[i + 1][0] - pts[i][0]) * f, pts[i][1] + (pts[i + 1][1] - pts[i][1]) * f]; } s -= seg[i]; }
    return pts[pts.length - 1];
  };
  for (const tr of M.trails) for (let i = 1; i < tr.pts.length; i++) ribbon({ ax: tr.pts[i - 1][0], az: tr.pts[i - 1][1], bx: tr.pts[i][0], bz: tr.pts[i][1] }, 0x9a7a52, 0.15, 1.8);
  for (const k of M.peaks) labelsStatic.push({ text: `▲ ${k.name} · ${Math.round(300 + k.h * 3)} m`, cls: 'land', x: k.x, y: k.h + 8, z: k.z, r: 1400 });
  labelsStatic.push({ get text() { const n = mt().hikers_today || 0; return n ? `Trailhead · ${n} hiking today` : 'Trailhead'; }, cls: 'land', x: M.head.x, y: 10, z: M.head.z - 10, r: 700 });
  // Hikers: little figures in bright jackets, walking up and back down each trail.
  const N = 90, body = new THREE.InstancedMesh(new THREE.CapsuleGeometry(0.45, 1.0, 3, 6), new THREE.MeshStandardMaterial({ roughness: 0.8 }), N), tint = new THREE.Color();
  for (let i = 0; i < N; i++) body.setColorAt(i, tint.setHex([0xe8402a, 0x2a7ae8, 0xf0c020, 0x2e9a57, 0xe87a2a, 0x8a3cc4][i % 6]));
  body.count = 0; city.add(body);
  const m4 = new THREE.Matrix4(), q4 = new THREE.Quaternion(), s3 = new THREE.Vector3(1, 1, 1), v3 = new THREE.Vector3();
  movers.push(t => {
    const today = Object.fromEntries((mt().trails || []).map(x => [x.name, x.hikers_today || 0]));
    let k = 0;
    M.trails.forEach((tr, ti) => {
      const n = Math.min(today[tr.name] || 0, 24);
      for (let j = 0; j < n && k < N; j++, k++) {
        const ph = ((t / (120 + 40 * ti) + hash(ti * 31 + j, 7)) % 1 + 1) % 1, u = ph < 0.5 ? ph * 2 : 2 - ph * 2;   // up, then back down
        const [x, z] = along(tr.pts, u), side = (hash(j, 9) - 0.5) * 1.2;
        body.setMatrixAt(k, m4.compose(v3.set(x + side, Math.max(ground(x, z), 0) + 1.2, z + side), q4.identity(), s3));
      }
    });
    body.count = k; body.instanceMatrix.needsUpdate = true;
  });
  const dest = key => (mt().destinations || []).find(d => d.key === key);
  // The cable car: pylons up the slope, the cable, and cabins going up and down.
  if (M.cable && dest('cablecar')?.stage === 'open') {
    const c = M.cable, top = c.to, a = [c.x, Math.max(ground(c.x, c.z), 0) + 12, c.z], b = [top.x, top.h + 10, top.z];
    const pts = [], pyl = 5;
    for (let i = 0; i <= pyl; i++) { const u = i / pyl, x = a[0] + (b[0] - a[0]) * u, z = a[2] + (b[2] - a[2]) * u, gy = Math.max(ground(x, z), 0), y = Math.max(a[1] + (b[1] - a[1]) * u, gy + 10); pts.push([x, y, z]); if (i > 0 && i < pyl) { const p = new THREE.Mesh(new THREE.CylinderGeometry(0.5, 0.8, y - gy, 6), flat(0x8a8f98)); p.position.set(x, gy + (y - gy) / 2, z); p.castShadow = true; city.add(p); } }
    const line = []; for (let i = 1; i < pts.length; i++) for (const o of [-1.2, 1.2]) line.push(pts[i - 1][0] + o, pts[i - 1][1], pts[i - 1][2], pts[i][0] + o, pts[i][1], pts[i][2]);
    const lg = new THREE.BufferGeometry(); lg.setAttribute('position', new THREE.Float32BufferAttribute(line, 3)); city.add(new THREE.LineSegments(lg, new THREE.LineBasicMaterial({ color: 0x2c2e34 })));
    const cabs = new THREE.InstancedMesh(new THREE.BoxGeometry(2.6, 2.4, 2.6), flat(0xd23a2a), 8); city.add(cabs);
    const at = u => { const f = u * pyl, i = Math.min(Math.floor(f), pyl - 1), r = f - i, p = pts[i], q = pts[i + 1]; return [p[0] + (q[0] - p[0]) * r, p[1] + (q[1] - p[1]) * r - 2.2, p[2] + (q[2] - p[2]) * r]; };
    movers.push(t => { for (let i = 0; i < 8; i++) { const up = i % 2 === 0, u = ((t / 90 + i / 8) % 1), [x, y, z] = at(up ? u : 1 - u); cabs.setMatrixAt(i, m4.compose(v3.set(x + (up ? -1.2 : 1.2), y, z), q4.identity(), s3)); } cabs.instanceMatrix.needsUpdate = true; });
    labelsStatic.push({ get text() { const d = dest('cablecar') || {}; return `Pilis Cable Car · ${d.visitors_today || 0} riders today`; }, cls: 'land', x: b[0], y: b[1] + 8, z: b[2] + 14, r: 1200 });
  }
  // Ski runs: white ribbons from the top of Normafa down to the lodge, with the lift beside them.
  if (M.ski && dest('ski')?.stage === 'open') {
    const s = M.ski, top = s.from;
    for (const o of [-14, 0, 14]) ribbon({ ax: top.x + o, az: top.z, bx: s.x + o * 0.6, bz: s.z - 12 }, 0xf6f8fa, 0.35, 9);
    const lift = [s.x + 10, Math.max(ground(s.x + 10, s.z), 0) + 6, s.z - 10, top.x + 18, top.h + 6, top.z];
    const lg = new THREE.BufferGeometry(); lg.setAttribute('position', new THREE.Float32BufferAttribute(lift, 3)); city.add(new THREE.LineSegments(lg, new THREE.LineBasicMaterial({ color: 0x2c2e34 })));
  }
}

// Traffic lights and zebra crossings at the town's junctions, as many as Town Hall has put up: the lamps
// change between red and green, and go dark in a blackout or when a set is broken.
function signals() {
  const S = transit?.signals;
  if (!S || !S.junctions || !(S.lights || S.crossings)) return;
  const across = P.roads.filter(r => r.az === r.bz && (r.kind === 'main' || r.kind === 'ring' || r.kind === 'lane'));
  const down = P.roads.filter(r => r.ax === r.bx && (r.kind === 'avenue' || r.kind === 'side' || r.kind === 'ring'));
  const js = [], seen = new Set();
  for (const h of across) for (const v of down) {
    const x = v.ax, z = h.az;
    if (x <= Math.min(h.ax, h.bx) || x >= Math.max(h.ax, h.bx) || z < Math.min(v.az, v.bz) - h.w / 2 - 3 || z > Math.max(v.az, v.bz) + h.w / 2 + 3 || x > P.xe + 40 || x < P.xw - 40) continue;
    const key = Math.round(x / 4) + ',' + Math.round(z / 4); if (seen.has(key)) continue; seen.add(key);
    js.push({ x, z, hw: h.w, vw: v.w, rank: (h.kind === 'lane' ? 3 : 0) + (v.kind === 'avenue' ? 0 : v.kind === 'ring' ? 1 : 2) + Math.abs(x) / 2000 });
  }
  js.sort((a, b) => a.rank - b.rank);
  const nL = Math.min(js.length, Math.round(js.length * Math.min(1, S.lights / S.junctions))), nC = Math.min(js.length, Math.round(js.length * Math.min(1, S.crossings / S.junctions)));
  const m4 = new THREE.Matrix4(), q4 = new THREE.Quaternion(), s3 = new THREE.Vector3(1, 1, 1), v3 = new THREE.Vector3();
  const gy = (x, z) => Math.max(ground(x, z), 0);
  if (nC) {   // zebra stripes across the main road, just before each junction
    const per = [], stripe = new THREE.InstancedMesh(new THREE.BoxGeometry(3.2, 0.06, 0.7), flat(0xf2f2ee), nC * 12);
    js.slice(0, nC).forEach(j => { const x = j.x - j.vw / 2 - 2.6; for (let z = j.z - j.hw / 2 + 1; z <= j.z + j.hw / 2 - 1; z += 1.4) per.push([x, z]); });
    per.slice(0, nC * 12).forEach(([x, z], i) => stripe.setMatrixAt(i, m4.compose(v3.set(x, gy(x, z) + 0.72, z), q4.identity(), s3)));
    stripe.count = Math.min(per.length, nC * 12); city.add(stripe);
  }
  if (!nL) return;
  const pole = new THREE.InstancedMesh(new THREE.CylinderGeometry(0.14, 0.14, 6, 6), flat(0x2c2e34), nL), head = new THREE.InstancedMesh(new THREE.BoxGeometry(0.8, 2.4, 0.8), flat(0x1c1d22), nL);
  const lampG = new THREE.SphereGeometry(0.34, 8, 6), red = new THREE.InstancedMesh(lampG, flat(0xff3a2a, { emissive: 0xff2a1a, emissiveIntensity: 1.6 }), nL), green = new THREE.InstancedMesh(lampG, flat(0x3aff6a, { emissive: 0x2aff5a, emissiveIntensity: 1.6 }), nL);
  const spots = js.slice(0, nL).map(j => { const x = j.x + j.vw / 2 + 1.2, z = j.z - j.hw / 2 - 1.2; return [x, gy(x, z), z]; });
  spots.forEach(([x, y, z], i) => { pole.setMatrixAt(i, m4.compose(v3.set(x, y + 3, z), q4.identity(), s3.set(1, 1, 1))); head.setMatrixAt(i, m4.compose(v3.set(x, y + 6.6, z), q4.identity(), s3.set(1, 1, 1))); });
  pole.castShadow = true; city.add(pole, head, red, green);
  const off = new THREE.Matrix4().makeScale(0, 0, 0);
  movers.push(t => {
    const s = transit?.signals || {}, dark = s.dark, broken = s.faulty || 0;
    spots.forEach(([x, y, z], i) => {
      const lit = !dark && i >= broken, stop = Math.floor(t / 7 + hash(i, 61) * 2) % 2 === 0;
      red.setMatrixAt(i, lit && stop ? m4.compose(v3.set(x, y + 7.3, z - 0.42), q4.identity(), s3.set(1, 1, 1)) : off);
      green.setMatrixAt(i, lit && !stop ? m4.compose(v3.set(x, y + 5.9, z - 0.42), q4.identity(), s3.set(1, 1, 1)) : off);
    });
    red.instanceMatrix.needsUpdate = green.instanceMatrix.needsUpdate = true;
  });
}

export function rebuild(list, tr) {
  places = list; transit = tr || {};
  const t0 = performance.now();
  build();
  Object.assign((globalThis.__eden ||= { n: 0, t0: 0 }), { built: Math.round(performance.now() - t0), builtAt: Math.round(performance.now()) });
  return { group: city, plan: P, labels: labelsStatic };
}
/** Same town, fresh numbers: who is where. */
export function updatePlaces(list) {
  places = list;
  const m = new Map(list.map(p => [p.id, p]));
  P.lots.forEach(l => { l.p = m.get(l.p.id) || l.p; });
  people();
  burn();
}
// Fires: flames, a glow and a column of black smoke over any building burning now.
const flames = new Map();
function burn() {
  const now = new Set();
  for (const lot of P?.lots || []) {
    const f = lot.p.fire;
    if (!f || lot.hidden) continue;
    now.add(lot.p.id);
    if (flames.has(lot.p.id)) continue;
    const g = new THREE.Group(), big = f.contained ? 0.6 : 1.3, h = Math.max(lot.height || 8, 3), id = lot.p.id;
    const tongues = [...Array(7)].map((_, k) => {
      const m = new THREE.Mesh(new THREE.ConeGeometry(1.5 * big, 4.5 * big, 7), new THREE.MeshBasicMaterial({ color: k % 2 ? 0xff7a1a : 0xffc23a, transparent: true, opacity: 0.9 }));
      m.position.set((hash(id, k) - 0.5) * lot.w * 0.5, h + 1.8 * big, (hash(id, k + 7) - 0.5) * lot.d * 0.5); g.add(m); return m;
    });
    const puffs = [...Array(6)].map(() => { const m = new THREE.Mesh(new THREE.SphereGeometry(2.4 * big, 8, 6), new THREE.MeshBasicMaterial({ color: 0x2a2624, transparent: true, opacity: 0.55, depthWrite: false })); g.add(m); return m; });
    const glow = new THREE.PointLight(0xff7a2a, 3 * big, 70 * big); glow.position.set(0, h + 4, 0); g.add(glow);
    g.position.set(lot.x, lot.y, lot.z); city.add(g);
    const tick = t => {
      tongues.forEach((m, k) => { const s = 0.75 + 0.35 * Math.sin(t * 9 + k * 1.7); m.scale.set(s, s * (1 + 0.3 * Math.sin(t * 13 + k)), s); });
      puffs.forEach((m, k) => { const u = (t * 0.18 + k / puffs.length) % 1; m.position.set(u * 9, h + 3 + u * 32 * big, u * 3); m.scale.setScalar(0.6 + u * 2.6); m.material.opacity = 0.55 * (1 - u); });
      glow.intensity = (2.4 + Math.sin(t * 11) * 0.8) * big;
    };
    movers.push(tick);
    flames.set(id, { g, tick });
  }
  for (const [id, f] of flames) if (!now.has(id)) { city.remove(f.g); const i = movers.indexOf(f.tick); if (i >= 0) movers.splice(i, 1); flames.delete(id); }
}
// Looking back: in a past year only what had been built by then stands, each building rising in its last weeks.
let era = null;
function applyEra() {
  for (const lot of P?.lots || []) {
    const f = era ? era.founded.get(lot.p.id) ?? 0 : 0, g = !era || f <= 0.02 ? 1 : clamp((era.year - (f - 0.12)) / 0.12, 0, 1);
    lot.hidden = g <= 0;
    if (lot.group) { lot.group.visible = g > 0; lot.group.scale.y = Math.max(g, 0.02); }
    if (lot.cap && lot.hidden) lot.cap.visible = false;
  }
}
/** Show the town as it stood in `year` (founded: place id → the year it was built); null comes back to today. */
export function setEra(year, founded) { era = year == null ? null : { year, founded }; applyEra(); }
export const inPast = () => !!era;
/** Everything that moves: trams, buses, boats, the wheel, people. */
export function tick(t) {
  for (const m of movers) m(t);
  movePeople(t);
}
// A patch of small waves, repeated all the way down the river.
let rippleTex = null;
function ripples() {
  if (rippleTex) return rippleTex;
  const c = document.createElement('canvas'); c.width = c.height = 128; const x = c.getContext('2d'), img = x.createImageData(128, 128);
  for (let j = 0; j < 128; j++) for (let i = 0; i < 128; i++) {
    const u = i / 128 * 6.283, v = j / 128 * 6.283, h = 0.5 + 0.2 * Math.sin(u * 3 + Math.sin(v * 2) * 1.5) + 0.18 * Math.sin(v * 5 + u) + 0.12 * Math.sin((u + v) * 7);
    img.data.set([h * 255, h * 255, h * 255, 255], (j * 128 + i) * 4);
  }
  x.putImageData(img, 0, 0);
  rippleTex = new THREE.CanvasTexture(c); rippleTex.wrapS = rippleTex.wrapT = THREE.RepeatWrapping; rippleTex.repeat.set(3, 80);
  return rippleTex;
}
// The year turns: fresh green in spring, deep green in summer, gold and rust in autumn, bare branches and snow in winter.
function dress() {
  const c = new THREE.Color(), snow = new THREE.Color(0xeef2f6), blossom = new THREE.Color(0xf29bc4), petal = new THREE.Color(0xfbeef3);
  if (crowns) {
    for (let i = 0; i < crowns.count; i++) {
      const a = hash(i, 13), b = hash(i, 14);
      const bloom = hash(i, 15);
      if (season === 'spring' && bloom < 0.4) c.setHSL(0.93 + a * 0.04, 0.72 + b * 0.2, 0.66 + b * 0.08);   // cherry blossom, pink
      else if (season === 'spring' && bloom < 0.48) c.setHSL(0.95, 0.35, 0.9);                              // and a few white
      else if (season === 'spring') c.setHSL(0.27 + a * 0.06, 0.55, 0.32 + b * 0.12);
      else if (season === 'autumn') c.setHSL(0.04 + a * 0.1, 0.7, 0.3 + b * 0.14);
      else if (season === 'winter') c.setHSL(0.58, 0.08, 0.72 + b * 0.16);
      else c.setHSL(0.30 + a * 0.06, 0.45, 0.22 + b * 0.12);
      crowns.setColorAt(i, c);
    }
    crowns.instanceColor.needsUpdate = true;
  }
  for (const F of farmFields) {
    const col = F.mesh.geometry.attributes.color;
    for (let i = 0; i < col.count; i++) { c.setRGB(F.base[i * 3], F.base[i * 3 + 1], F.base[i * 3 + 2]); if (season === 'winter') c.lerp(snow, 0.75); col.setXYZ(i, c.r, c.g, c.b); }
    col.needsUpdate = true;
  }
  if (land) {
    const col = land.geometry.attributes.color, base = land.userData.base, pos = land.geometry.attributes.position;
    for (let i = 0; i < col.count; i++) {
      c.setRGB(base[i * 3], base[i * 3 + 1], base[i * 3 + 2]);
      const green = c.g > c.r && c.g > c.b && pos.getY(i) > -1;   // grass and woods, not paving or riverbed
      if (season === 'winter' && pos.getY(i) > -1) c.lerp(snow, green ? 0.82 : 0.45);
      else if (season === 'autumn' && green) c.offsetHSL(-0.06, -0.05, 0);
      else if (season === 'spring' && green) {   // fresh grass, dotted with pink and white wildflowers
        c.offsetHSL(0.01, 0.08, 0.03);
        const f = hash(i, 21); if (f < 0.1) c.lerp(f < 0.07 ? blossom : petal, 0.55);
      }
      col.setXYZ(i, c.r, c.g, c.b);
    }
    col.needsUpdate = true;
  }
}
/** How foul the Danube is, 0 (clear) to 1: untreated waste turns it brown. */
let river = null, foul = 0, riverWord = '';
const CLEAR = new THREE.Color(0x2f6aa8), MURK = new THREE.Color(0x6e5a30);
let iceOn = false, skaters = 0;
export function setRiver(r) {
  riverWord = r?.state || ''; foul = clamp(r?.pollution || 0, 0, 1);
  iceOn = !!r?.ice?.frozen; skaters = iceOn ? Math.min(60, r.ice.skaters || 0) : 0;
  if (!river) return;
  if (iceOn) { river.material.color.setHex(r.ice.safe ? 0xe6eff5 : 0xb9cfdf); river.material.opacity = 1; river.material.roughness = 0.15; river.material.bumpScale = 0.15; }
  else { river.material.color.copy(CLEAR).lerp(MURK, Math.min(1, foul * 1.6)); river.material.opacity = 0.93 + 0.07 * foul; river.material.roughness = 0.25; river.material.bumpScale = 0.6; }
}
/** The season of the year: 'spring', 'summer', 'autumn' or 'winter'. */
export function setSeason(v) { if (v && v !== season) { season = v; if (city) dress(); } }
/** Windows light up at night where somebody is in. */
export function setNight(v) {
  night = v;
  boatGlass.emissiveIntensity = v ? 1.3 : 0;
  busGlass.emissiveIntensity = v ? 0.9 : 0;
  for (const lot of P?.lots || []) {
    const n = (lot.p.here || []).length, lit = lot.p.power !== false && (lot.p.role === 'home' ? lot.p.residents > 0 : n > 0);
    for (const m of lot.mats) m.emissiveIntensity = v ? (lit ? 1.5 : lot.p.power === false ? 0 : 0.12) : 0;
  }
}
/** Colour every plot by crowd, mood or money ('normal' clears it). */
let landTop = 1;
const landHeat = v => { const f = Math.min(1, v / landTop); return f < 0.25 ? 0x5082e6 : f < 0.45 ? 0x5ac86e : f < 0.65 ? 0xe6c846 : f < 0.85 ? 0xf0963c : 0xf05a46; };
export function setOverlay(mode) {
  if (mode === 'land') landTop = Math.max(1, ...(P?.lots || []).map(l => l.p.land_price || 0));
  for (const lot of P?.lots || []) {
    const p = lot.p, n = (p.here || []).length;
    const c = mode === 'crowds' ? (n ? heat(n / 12) : 0x55565e) : mode === 'mood' ? (p.mood != null ? heat(1 - p.mood) : 0x55565e) : mode === 'money' ? (p.money != null ? heat(1 - Math.log10(Math.max(p.money, 1)) / 6) : 0x55565e) : mode === 'power' ? (p.power === false ? 0x30323c : p.role === 'power' ? 0xf0c832 : 0x5ac86e) : mode === 'water' ? (p.water === false ? 0xb08a50 : p.role === 'water' || p.role === 'sewer' ? 0xf0f4ff : 0x3c8cd2) : mode === 'land' ? (p.land_price > 0 ? landHeat(p.land_price) : 0x55565e) : mode === 'rubbish' ? (p.fire ? 0xff5a1a : p.role === 'waste' ? 0xf0f4ff : ((d => d < 1 ? 0x5ac86e : d < 3 ? 0xe6c846 : d < 7 ? 0xf0963c : 0xf05a46)(p.rubbish || 0))) : null;
    if (c == null) { if (lot.cap) lot.cap.visible = false; continue; }
    if (!lot.cap) {
      lot.cap = new THREE.Mesh(new THREE.BoxGeometry(lot.w - 5, lot.height + 0.6, lot.d - 5), new THREE.MeshBasicMaterial({ transparent: true, opacity: 0.85 }));
      lot.cap.position.set(lot.x, lot.y + (lot.height + 0.6) / 2, lot.z); lot.cap.userData.pid = p.id; city.add(lot.cap);
    }
    lot.cap.visible = true; lot.cap.material.color.setHex(c);
  }
}
/** Changes only when the town itself does, not when people move about. */
/** Fresh transit numbers (lights dark or broken, trains today) without rebuilding the town. */
export function setTransit(tr) { if (tr) transit = tr; }
export const structureKey = (list, tr) => (tr?.roads?.built ? 'paved|' : 'dirt|') + `farms:${(tr?.farms?.list || []).map(f => f.id + (f.stage || '')[0] + Math.floor((f.growth || 0) * 4)).join(',')}|port:${tr?.port?.stage || ''}:${Math.floor((tr?.port?.built_pct || 0) * 4)}|rail:${tr?.rail?.stage || ''}:${Math.floor((tr?.rail?.built_pct || 0) * 10)}:${tr?.rail?.barriers ? 1 : 0}|sig:${tr?.signals?.lights || 0}:${tr?.signals?.crossings || 0}|mt:${(tr?.mountains?.destinations || []).map(d => d.key + d.stage).join(',')}|` + list.map(p => `${p.id}:${p.role}:${p.role === 'tech_works' ? techStage(p) + ':' : ''}${Math.floor((p.site?.built_pct || 0) * 5)}:${p.airport?.runways || 0}`).join('|');
export { ROLE_TAG, ROLE_COL, LANDMARK, hash, money, clamp };
/** Height of the ground (terraces, hills, beaches) where someone on foot would stand. */
export const groundAt = (x, z) => (P ? ground(x, z) : 0);
/** Open water (the Danube, the sea) — you can't walk on it. */
export const isWater = (x, z) => P && ground(x, z) < -1.55 && !onBridge(x, z);
/** On a bridge deck over the river. */
const onBridge = (x, z) => Math.abs(x) < RW + QUAY + 2 && P.avenues.some(a => Math.abs(a.z - z) < (AVE - 5) / 2 - 0.6);
/** Where your feet are when walking: the bridge deck if you're on one, otherwise the ground. */
export const footAt = (x, z) => (!P ? 0 : onBridge(x, z) ? Math.max(bridgeLift(x) + 0.45, ground(x, z)) : ground(x, z));

export const _debug = { net: () => net, route, plan: () => P };
