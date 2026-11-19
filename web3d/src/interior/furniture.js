// Furniture and fittings for building interiors, in metres. Every piece is built in a local frame where the
// person who uses it stands (or sits) at the origin facing +z; `at` places and turns that frame. Each piece
// returns the spots where people go: { x, z, rot, pose, use, y } in the floor's frame.
import * as THREE from 'three';

const MATS = new Map();
export function mat(color, o = {}) {
  const key = color + JSON.stringify(o);
  if (!MATS.has(key)) MATS.set(key, o.basic ? new THREE.MeshBasicMaterial({ color, transparent: !!o.opacity, opacity: o.opacity ?? 1 }) : new THREE.MeshStandardMaterial({ color, roughness: o.rough ?? 0.75, metalness: o.metal ?? 0, transparent: !!o.opacity, opacity: o.opacity ?? 1, emissive: o.glow ? color : 0x000000, emissiveIntensity: o.glow ?? 0 }));
  return MATS.get(key);
}
const BOX = new THREE.BoxGeometry(1, 1, 1), CYL = new THREE.CylinderGeometry(1, 1, 1, 18), SPH = new THREE.SphereGeometry(1, 16, 10);
/** A box with its base at y, centred on x and z. */
export function box(g, w, h, d, x, y, z, color, o) {
  const m = new THREE.Mesh(BOX, mat(color, o)); m.scale.set(w, h, d); m.position.set(x, y + h / 2, z); m.castShadow = !o?.noShadow; m.receiveShadow = true; g.add(m); return m;
}
export function cyl(g, r, h, x, y, z, color, o) {
  const m = new THREE.Mesh(CYL, mat(color, o)); m.scale.set(r, h, r); m.position.set(x, y + h / 2, z); m.castShadow = true; m.receiveShadow = true; g.add(m); return m;
}
export function ball(g, r, x, y, z, color, o) {
  const m = new THREE.Mesh(SPH, mat(color, o)); m.scale.set(r, r, r); m.position.set(x, y, z); m.castShadow = true; g.add(m); return m;
}
/** A local frame at (x, z) turned by rot; spots made inside it are mapped back to the floor's frame. */
export function at(parent, x, z, rot = 0) {
  const g = new THREE.Group(); g.position.set(x, 0, z); g.rotation.y = rot; parent.add(g);
  const c = Math.cos(rot), s = Math.sin(rot);
  g.spot = (lx, lz, lrot, pose, use, y = 0) => ({ x: x + lx * c + lz * s, z: z - lx * s + lz * c, rot: rot + lrot, pose, use, y });
  return g;
}
const pick = (arr, i) => arr[((i % arr.length) + arr.length) % arr.length];
const WOOD = [0x8a5a3c, 0x9c6b45, 0x6e4a32, 0xb08058], FABRIC = [0x3d5a80, 0x7a3b3b, 0x4f6b4a, 0x6b5a7a, 0x8a7a5a, 0x2f4f4f];
const SCREEN = 0x1d2b3a;

// ---------- seats and tables ----------
export function chair(g, x, z, rot, color = 0x2a2d33, office = true) {
  const c = at(g, x, z, rot);
  if (office) {
    cyl(c, 0.28, 0.04, 0, 0.04, -0.05, 0x1a1a1a); cyl(c, 0.03, 0.36, 0, 0.06, -0.05, 0x777777, { metal: 0.6 });
    box(c, 0.48, 0.08, 0.46, 0, 0.42, -0.05, color); box(c, 0.46, 0.55, 0.07, 0, 0.5, -0.3, color).rotation.x = -0.12;
  } else {
    box(c, 0.44, 0.05, 0.42, 0, 0.42, -0.05, color);
    for (const [a, b] of [[-0.19, 0.12], [0.19, 0.12], [-0.19, -0.22], [0.19, -0.22]]) box(c, 0.04, 0.42, 0.04, a, 0, b, color);
    box(c, 0.44, 0.48, 0.04, 0, 0.47, -0.25, color);
  }
  return c.spot(0, 0, 0, 'sit', 'seat', 0.46);
}
export function workstation(g, x, z, rot, i = 0, screens = 1) {
  const d = at(g, x, z, rot), top = pick([0xd8d2c4, 0xeee9df, 0x9c7a56], i);
  box(d, 1.4, 0.04, 0.72, 0, 0.72, 0.62, top);
  for (const sx of [-0.66, 0.66]) box(d, 0.04, 0.72, 0.66, sx, 0, 0.62, 0x5a5f66);
  box(d, 1.3, 0.35, 0.02, 0, 0.35, 0.96, 0x5a5f66);   // modesty panel
  for (let k = 0; k < screens; k++) {
    const ox = (k - (screens - 1) / 2) * 0.58, tilt = (k - (screens - 1) / 2) * -0.35;
    const m = at(d, ox, 0.86, Math.PI + tilt);
    box(m, 0.55, 0.34, 0.03, 0, 0.94, 0, 0x15171b); box(m, 0.5, 0.29, 0.01, 0, 0.965, -0.02, pick([0x3a7bd5, 0x2e8a57, 0x7a5ad5, 0x1d2b3a, 0xd58a3a], i + k), { glow: 0.6 });
    box(m, 0.05, 0.2, 0.05, 0, 0.74, 0.03, 0x2a2a2a); box(m, 0.2, 0.02, 0.15, 0, 0.74, 0.03, 0x2a2a2a);
  }
  box(d, 0.45, 0.02, 0.14, 0, 0.74, 0.42, 0x222428); box(d, 0.07, 0.02, 0.1, 0.32, 0.74, 0.44, 0x222428);   // keyboard, mouse
  if (i % 3 === 0) cyl(d, 0.04, 0.1, -0.55, 0.74, 0.5, pick([0xffffff, 0xd23a2a, 0x3c64b4], i));        // mug
  if (i % 4 === 1) { box(d, 0.25, 0.06, 0.32, 0.5, 0.74, 0.75, 0xf2efe6); box(d, 0.24, 0.06, 0.3, 0.5, 0.8, 0.74, 0xe8e2d0); }   // papers
  if (i % 5 === 2) { cyl(d, 0.07, 0.12, -0.55, 0.74, 0.82, 0xb06a3a); ball(d, 0.11, -0.55, 0.95, 0.82, 0x3f8a3f); }   // desk plant
  chair(d, 0, 0, 0, pick([0x2a2d33, 0x3d5a80, 0x7a3b3b], i));
  return d.spot(0, 0.05, 0, 'type', 'work', 0.46);
}
export function execDesk(g, x, z, rot) {
  const d = at(g, x, z, rot);
  box(d, 2.0, 0.06, 0.95, 0, 0.72, 0.7, 0x5a3a26, { rough: 0.4 }); box(d, 0.5, 0.72, 0.85, -0.7, 0, 0.7, 0x4a2e1e); box(d, 0.5, 0.72, 0.85, 0.7, 0, 0.7, 0x4a2e1e);
  const m = at(d, 0, 1.0, Math.PI); box(m, 0.7, 0.42, 0.03, 0, 0.9, 0, 0x15171b); box(m, 0.64, 0.36, 0.01, 0, 0.93, -0.02, 0x3a7bd5, { glow: 0.5 }); box(m, 0.05, 0.16, 0.05, 0, 0.78, 0.03, 0x2a2a2a);
  box(d, 0.45, 0.02, 0.14, 0, 0.78, 0.45, 0x222428); cyl(d, 0.06, 0.02, 0.7, 0.78, 0.6, 0xd8b04a, { metal: 0.6 }); box(d, 0.3, 0.2, 0.03, -0.75, 0.78, 0.9, 0xd8b04a).rotation.x = -0.2;   // nameplate frame
  const c = at(d, 0, -0.05, 0); box(c, 0.6, 0.1, 0.55, 0, 0.42, 0, 0x2a1a12); box(c, 0.6, 0.85, 0.12, 0, 0.5, -0.3, 0x2a1a12); cyl(c, 0.3, 0.04, 0, 0.04, 0, 0x1a1a1a); cyl(c, 0.03, 0.36, 0, 0.06, 0, 0x777777);
  for (const sx of [-0.45, 0.45]) chair(d, sx, 1.75, Math.PI, 0x6a4a32, false);   // visitors' chairs
  return [d.spot(0, 0, 0, 'type', 'work', 0.46), d.spot(-0.45, 1.75, Math.PI, 'sit', 'visit', 0.46), d.spot(0.45, 1.75, Math.PI, 'sit', 'visit', 0.46)];
}
/** A long table with chairs both sides (n per side) and one at each end. */
export function meetingTable(g, x, z, rot, n = 3, color = 0x5a3a26) {
  const t = at(g, x, z, rot), len = n * 0.8 + 0.6, out = [];
  box(t, 1.2, 0.05, len, 0, 0.72, 0, color, { rough: 0.35 }); box(t, 0.3, 0.7, len - 0.8, 0, 0, 0, 0x2a2a2a);
  for (let k = 0; k < n; k++) {
    const zz = -len / 2 + 0.7 + k * 0.8;
    for (const sx of [-1, 1]) { chair(t, sx * 0.95, zz, sx < 0 ? Math.PI / 2 : -Math.PI / 2); out.push(t.spot(sx * 0.95, zz, sx < 0 ? Math.PI / 2 : -Math.PI / 2, 'sit', 'meet', 0.46)); }
    if (k % 2 === 0) box(t, 0.22, 0.01, 0.3, -0.35, 0.77, zz, 0xf2efe6);
  }
  for (const sz of [-1, 1]) { chair(t, 0, sz * (len / 2 + 0.45), sz < 0 ? 0 : Math.PI); out.push(t.spot(0, sz * (len / 2 + 0.45), sz < 0 ? 0 : Math.PI, 'sit', 'meet', 0.46)); }
  cyl(t, 0.08, 0.04, 0, 0.77, 0, 0x222222); // speakerphone
  return out;
}
export function diningTable(g, x, z, rot, i = 0, cloth = null) {
  const t = at(g, x, z, rot), top = cloth ?? pick(WOOD, i), out = [];
  if (cloth) box(t, 0.95, 0.3, 0.95, 0, 0.47, 0, cloth); box(t, 0.9, 0.04, 0.9, 0, 0.74, 0, top);
  cyl(t, 0.05, 0.72, 0, 0, 0, 0x2a2a2a); cyl(t, 0.25, 0.03, 0, 0, 0, 0x2a2a2a);
  for (let k = 0; k < 4; k++) {
    const a = k * Math.PI / 2, cx = Math.sin(a) * 0.72, cz = Math.cos(a) * 0.72;
    chair(t, cx, cz, a + Math.PI, pick(WOOD, i + 1), false); out.push(t.spot(cx, cz, a + Math.PI, 'eat', 'eat', 0.46));
    cyl(t, 0.11, 0.015, Math.sin(a) * 0.28, 0.78, Math.cos(a) * 0.28, 0xffffff); ball(t, 0.05, Math.sin(a) * 0.28, 0.8, Math.cos(a) * 0.28, pick([0xd8a040, 0x6aa84f, 0xc0503a], i + k));
    cyl(t, 0.03, 0.12, Math.sin(a) * 0.36 + 0.12, 0.78, Math.cos(a) * 0.36, 0xd8eef8, { opacity: 0.6 });
  }
  cyl(t, 0.025, 0.18, 0, 0.78, 0, 0xf5f0e0); ball(t, 0.03, 0, 0.99, 0, 0xffc860, { basic: true });   // candle
  return out;
}
export function sofa(g, x, z, rot, i = 0, seats = 3) {
  const s = at(g, x, z, rot), w = seats * 0.7 + 0.3, c = pick(FABRIC, i), out = [];
  box(s, w, 0.42, 0.85, 0, 0, -0.1, c); box(s, w, 0.6, 0.22, 0, 0.35, -0.45, c);
  for (const sx of [-1, 1]) box(s, 0.18, 0.62, 0.85, sx * (w / 2 - 0.09), 0, -0.1, c);
  for (let k = 0; k < seats; k++) { const xx = (k - (seats - 1) / 2) * 0.7; box(s, 0.64, 0.12, 0.62, xx, 0.42, 0, c); out.push(s.spot(xx, 0.05, 0, 'sit', 'rest', 0.5)); }
  if (i % 2 === 0) box(s, 0.38, 0.32, 0.12, -w / 2 + 0.45, 0.55, -0.3, pick([0xe8c45a, 0xf2efe6, 0xd2603a], i)).rotation.z = 0.25;   // cushion
  return out;
}
export function coffeeTable(g, x, z, rot = 0) {
  const t = at(g, x, z, rot); box(t, 1.1, 0.05, 0.6, 0, 0.4, 0, 0x6e4a32, { rough: 0.3 });
  for (const [a, b] of [[-0.5, -0.25], [0.5, -0.25], [-0.5, 0.25], [0.5, 0.25]]) box(t, 0.04, 0.4, 0.04, a, 0, b, 0x3a2a1e);
  box(t, 0.3, 0.03, 0.22, -0.2, 0.45, 0, 0xc04040); cyl(t, 0.05, 0.1, 0.3, 0.45, 0.05, 0xffffff);
}
export function plant(g, x, z, big = true) {
  cyl(g, big ? 0.25 : 0.15, big ? 0.45 : 0.3, x, 0, z, 0xb06a3a); cyl(g, 0.03, big ? 0.6 : 0.3, x, 0.4, z, 0x4a3a2a);
  ball(g, big ? 0.45 : 0.25, x, big ? 1.2 : 0.75, z, 0x3f8a3f); ball(g, big ? 0.3 : 0.18, x + 0.2, big ? 1.45 : 0.9, z - 0.1, 0x4f9a4f);
}
export function bookshelf(g, x, z, rot, w = 1.6) {
  const b = at(g, x, z, rot); box(b, w, 2.0, 0.35, 0, 0, 0, 0x5a3a26);
  for (let k = 0; k < 4; k++) {
    box(b, w - 0.08, 0.03, 0.3, 0, 0.35 + k * 0.45, 0.02, 0x6e4a32);
    let xx = -w / 2 + 0.08; let j = k * 7;
    while (xx < w / 2 - 0.12) { const bw = 0.04 + ((j * 37) % 5) * 0.012, bh = 0.25 + ((j * 13) % 4) * 0.03; box(b, bw, bh, 0.22, xx + bw / 2, 0.38 + k * 0.45, 0.04, pick([0x8a2a2a, 0x2a4a8a, 0x2a6a3a, 0xd8b04a, 0x5a3a6a, 0xe8e2d0], j)); xx += bw + 0.005; j++; }
  }
}
export function waterCooler(g, x, z) { box(g, 0.35, 1.0, 0.35, x, 0, z, 0xe8e8e8); cyl(g, 0.15, 0.4, x, 1.0, z, 0x9ad0f0, { opacity: 0.7 }); }
export function printer(g, x, z, rot) { const p = at(g, x, z, rot); box(p, 0.8, 0.9, 0.6, 0, 0, 0, 0xd8d8d4); box(p, 0.7, 0.05, 0.4, 0, 0.9, 0, 0x555555); box(p, 0.3, 0.05, 0.2, 0.15, 0.95, 0.15, 0x3a7bd5, { glow: 0.4 }); return p.spot(0, 0.75, Math.PI, 'stand', 'work'); }
export function rug(g, x, z, w, d, color) { box(g, w, 0.012, d, x, 0.024, z, color, { noShadow: true }); }
export function tv(g, x, z, rot, w = 1.4) { const t = at(g, x, z, rot); box(t, w + 0.2, 0.5, 0.45, 0, 0, 0, 0x3a2a1e); box(t, w, w * 0.56, 0.05, 0, 0.6, 0, 0x111111); box(t, w - 0.06, w * 0.56 - 0.06, 0.01, 0, 0.63, 0.03, 0x3a6ad5, { glow: 0.5 }); }
export function whiteboard(g, x, z, rot, w = 2.4) {
  const b = at(g, x, z, rot); box(b, w, 1.2, 0.04, 0, 0.9, 0, 0xf8f8f8); box(b, w, 0.05, 0.1, 0, 0.88, 0.05, 0x999999);
  for (let k = 0; k < 4; k++) box(b, 0.4 + (k % 2) * 0.5, 0.03, 0.01, -w / 2 + 0.5 + (k % 2) * 0.2, 1.75 - k * 0.2, 0.025, pick([0x2a4a8a, 0xc03030, 0x2a2a2a], k));
}

// ---------- counters, kitchens, shops ----------
/** A counter with someone working behind it (facing +z) and customers in front. */
export function counter(g, x, z, rot, w = 3, kind = 'reception', i = 0) {
  const c = at(g, x, z, rot), out = [], col = { reception: 0xe8e2d0, bar: 0x4a2e1e, checkout: 0xd8d8d4, cafe: 0x6e4a32, ticket: 0x2e5a8a, nurse: 0xe8eef2, bank: 0x3a2a20 }[kind] || 0xd8d2c4;
  box(c, w, 1.05, 0.6, 0, 0, 0.75, col, { rough: 0.4 }); box(c, w + 0.1, 0.05, 0.7, 0, 1.05, 0.75, kind === 'bar' ? 0x2a1a12 : 0x6a6a6a, { rough: 0.25 });
  const staff = Math.max(1, Math.round(w / 1.6));
  for (let k = 0; k < staff; k++) {
    const xx = (k - (staff - 1) / 2) * (w / staff);
    out.push(c.spot(xx, 0.1, 0, kind === 'bar' || kind === 'cafe' ? 'serve' : 'stand', 'work'));
    if (kind === 'checkout') { box(c, 0.35, 0.25, 0.3, xx + 0.3, 1.1, 0.7, 0x2a2a2a); box(c, 0.3, 0.2, 0.02, xx + 0.3, 1.35, 0.6, 0x3a7bd5, { glow: 0.5 }); }
    if (kind === 'reception' || kind === 'ticket' || kind === 'nurse' || kind === 'bank') { const m = at(c, xx, 0.6, Math.PI); box(m, 0.45, 0.3, 0.03, 0, 1.12, 0, 0x15171b); box(m, 0.4, 0.25, 0.01, 0, 1.14, -0.02, 0x3a7bd5, { glow: 0.5 }); }
    if (kind === 'bank') { box(c, w / staff - 0.1, 0.7, 0.02, xx, 1.1, 1.05, 0xd8eef8, { opacity: 0.35 }); }
    out.push(c.spot(xx, 1.55, Math.PI, 'stand', 'customer'));
  }
  if (kind === 'bar' || kind === 'cafe') {
    for (let k = 0; k < Math.floor(w / 0.75); k++) { const xx = -w / 2 + 0.4 + k * 0.75; cyl(c, 0.2, 0.05, xx, 0.75, 1.5, 0x8a2a2a); cyl(c, 0.03, 0.75, xx, 0, 1.5, 0x777777, { metal: 0.6 }); out.push(c.spot(xx, 1.5, Math.PI, 'sit', 'eat', 0.78)); }
    box(c, w, 2.2, 0.4, 0, 0, -0.9, 0x3a2a1e);   // back shelf with bottles / machine
    for (let k = 0; k < 3; k++) for (let j = 0; j < w * 4; j++) cyl(c, 0.04, 0.24, -w / 2 + 0.15 + j * 0.25, 0.9 + k * 0.5, -0.85, pick([0x2a6a3a, 0x8a5a2a, 0xd8d8c0, 0x6a2a2a, 0xd8b04a], j + k), { opacity: 0.85 });
    if (kind === 'cafe') { box(c, 0.6, 0.5, 0.5, w / 2 - 0.5, 1.1, 0.7, 0xb0b0b0, { metal: 0.7, rough: 0.3 }); box(c, 1.2, 0.35, 0.5, -w / 2 + 0.8, 1.1, 0.75, 0xd8eef8, { opacity: 0.4 }); for (let k = 0; k < 4; k++) ball(c, 0.07, -w / 2 + 0.4 + k * 0.25, 1.2, 0.75, pick([0xc08040, 0xd8a050, 0x8a4a2a], k)); }
  }
  if (kind === 'reception') box(c, 1.2, 0.35, 0.05, 0, 1.4, -0.3, 0xd8b04a, { metal: 0.5 });
  return out;
}
export function kitchen(g, x0, z0, x1, z1, i = 0) {
  const out = [], w = x1 - x0;
  box(g, w, 0.9, 0.65, (x0 + x1) / 2, 0, z0 + 0.33, 0xb8bcc2, { metal: 0.5, rough: 0.35 });   // steel line along the back wall
  box(g, w, 0.04, 0.7, (x0 + x1) / 2, 0.9, z0 + 0.35, 0xd0d4d8, { metal: 0.7, rough: 0.25 });
  box(g, w, 0.7, 0.4, (x0 + x1) / 2, 1.6, z0 + 0.2, 0xc8ccd2, { metal: 0.5 });                 // extractor hood
  const n = Math.max(1, Math.floor(w / 1.4));
  for (let k = 0; k < n; k++) {
    const xx = x0 + 0.7 + k * (w - 1.4) / Math.max(1, n - 1 || 1);
    if (k % 3 === 0) { for (const [a, b] of [[-0.18, -0.12], [0.18, -0.12], [-0.18, 0.15], [0.18, 0.15]]) cyl(g, 0.1, 0.02, xx + a, 0.94, z0 + 0.35 + b, 0x222222); cyl(g, 0.13, 0.14, xx - 0.18, 0.96, z0 + 0.25, 0x888888, { metal: 0.7 }); }
    else if (k % 3 === 1) { box(g, 0.5, 0.05, 0.4, xx, 0.92, z0 + 0.35, 0x9aa0a8, { metal: 0.8 }); cyl(g, 0.02, 0.3, xx, 0.92, z0 + 0.1, 0xcccccc, { metal: 0.8 }); }
    else { box(g, 0.4, 0.03, 0.3, xx, 0.94, z0 + 0.35, 0xc8a070); ball(g, 0.05, xx + 0.1, 0.99, z0 + 0.35, 0xd84a3a); ball(g, 0.04, xx - 0.05, 0.98, z0 + 0.3, 0x6aa84f); }
    out.push({ x: xx, z: z0 + 0.95, rot: Math.PI, pose: 'cook', use: 'work', y: 0 });
  }
  box(g, 0.75, 2.0, 0.7, x1 - 0.45, 0, z1 - 0.45, 0xd8dce0, { metal: 0.6, rough: 0.3 });   // fridge
  if (z1 - z0 > 3) { box(g, Math.min(2.4, w - 1.6), 0.9, 0.9, (x0 + x1) / 2, 0, (z0 + z1) / 2 + 0.4, 0xb8bcc2, { metal: 0.5 }); out.push({ x: (x0 + x1) / 2, z: (z0 + z1) / 2 + 1.15, rot: Math.PI, pose: 'cook', use: 'work', y: 0 }); }
  return out;
}
export function kitchenette(g, x, z, rot, i = 0) {
  const k = at(g, x, z, rot); box(k, 2.2, 0.9, 0.6, 0, 0, -0.3, pick([0xe8e2d0, 0x6a8aa8, 0x8a6a4a], i)); box(k, 2.24, 0.04, 0.64, 0, 0.9, -0.3, 0x3a3a3a);
  box(k, 2.2, 0.7, 0.35, 0, 1.5, -0.42, pick([0xe8e2d0, 0x6a8aa8, 0x8a6a4a], i)); box(k, 0.6, 1.8, 0.6, 1.45, 0, -0.3, 0xe8e8e8);
  for (const sx of [-0.7, -0.4]) cyl(k, 0.09, 0.02, sx, 0.94, -0.3, 0x222222); box(k, 0.45, 0.04, 0.35, 0.3, 0.92, -0.3, 0xaaaaaa, { metal: 0.8 });
  return k.spot(-0.3, 0.35, Math.PI, 'cook', 'cook');
}
export function shelfRow(g, x, z, rot, len = 4, i = 0) {
  const s = at(g, x, z, rot), out = [];
  box(s, 0.6, 1.7, len, 0, 0, 0, 0xd8d8d4);
  for (let k = 0; k < 4; k++) for (const side of [-1, 1]) {
    box(s, 0.05, 0.03, len, side * 0.31, 0.25 + k * 0.4, 0, 0xaaaaaa);
    for (let j = 0; j < len * 3; j++) box(s, 0.18, 0.2 + ((j + k) % 3) * 0.05, 0.25, side * 0.22, 0.28 + k * 0.4, -len / 2 + 0.17 + j * 0.33, pick([0xd23a2a, 0xe8c040, 0x3c78be, 0x3c9646, 0xf2efe6, 0xd2603a, 0x8a3a8a], j * 3 + k + i));
  }
  for (const side of [-1, 1]) for (const zz of [-len / 4, len / 4]) out.push(s.spot(side * 0.85, zz, side < 0 ? Math.PI / 2 : -Math.PI / 2, 'browse', 'shop'));
  return out;
}
export function fridgeWall(g, x0, x1, z, rot = 0) {
  const n = Math.floor((x1 - x0) / 1.0);
  for (let k = 0; k < n; k++) { const xx = x0 + 0.5 + k; box(g, 0.95, 2.0, 0.7, xx, 0, z, 0xe8eef2, { metal: 0.3 }); box(g, 0.85, 1.7, 0.02, xx, 0.15, z + 0.36 * Math.cos(rot), 0xbfe6f8, { opacity: 0.45 }); for (let j = 0; j < 4; j++) box(g, 0.75, 0.25, 0.4, xx, 0.25 + j * 0.42, z, pick([0xe8c040, 0xf2efe6, 0x3c9646, 0xd23a2a], j + k)); }
}

// ---------- beds and rooms ----------
export function bed(g, x, z, rot, i = 0, double = false, hospital = false) {
  const b = at(g, x, z, rot), w = double ? 1.6 : 0.95, frame = hospital ? 0xd8dce0 : pick(WOOD, i);
  box(b, w, 0.35, 2.05, 0, 0, 0, frame); box(b, w - 0.06, 0.2, 1.95, 0, 0.35, 0, 0xf4f2ec);
  box(b, w - 0.04, 0.08, 1.4, 0, 0.55, 0.3, hospital ? 0x9ac8e0 : pick([0x3d5a80, 0x7a3b3b, 0x4f6b4a, 0xd8c8a8, 0x6b5a7a], i));
  box(b, w, hospital ? 0.6 : 1.0, 0.08, 0, 0, -1.02, frame);
  for (const sx of double ? [-0.4, 0.4] : [0]) box(b, 0.6, 0.12, 0.35, sx, 0.55, -0.75, 0xffffff);
  const out = double ? [b.spot(-0.4, 0, 0, 'lie', 'bed', 0.62), b.spot(0.4, 0, 0, 'lie', 'bed', 0.62)] : [b.spot(0, 0, 0, 'lie', 'bed', 0.62)];
  if (hospital) {
    cyl(b, 0.02, 1.8, w / 2 + 0.3, 0, -0.6, 0xcccccc, { metal: 0.7 }); box(b, 0.15, 0.25, 0.05, w / 2 + 0.3, 1.6, -0.6, 0xd8f0f8, { opacity: 0.7 });   // drip
    box(b, 0.45, 0.6, 0.35, -w / 2 - 0.35, 0, -0.7, 0xe8e8e8); box(b, 0.35, 0.25, 0.08, -w / 2 - 0.35, 1.3, -1.0, 0x15171b); box(b, 0.3, 0.2, 0.01, -w / 2 - 0.35, 1.32, -0.95, 0x2ad58a, { glow: 0.7 });   // monitor
    box(b, 0.02, 2.0, 2.4, w / 2 + 0.75, 0, 0, 0x9ad0c8, { opacity: 0.55 });   // curtain
    out.push(b.spot(w / 2 + 0.3, 0.4, -Math.PI / 2, 'stand', 'work'));
  } else {
    box(b, 0.45, 0.5, 0.4, w / 2 + 0.3, 0, -0.8, frame); cyl(b, 0.1, 0.25, w / 2 + 0.3, 0.5, -0.8, 0xf2e6c8, { glow: 0.3 });
  }
  return out;
}
export function wardrobe(g, x, z, rot, i = 0) { const w = at(g, x, z, rot); box(w, 1.2, 2.0, 0.55, 0, 0, 0, pick(WOOD, i + 2)); box(w, 0.02, 1.8, 0.01, 0, 0.1, 0.28, 0x2a1a12); for (const sx of [-0.08, 0.08]) box(w, 0.03, 0.15, 0.04, sx, 1.0, 0.3, 0xd8b04a, { metal: 0.7 }); }
export function bathroom(g, x0, z0, x1, z1) {
  box(g, 0.45, 0.4, 0.65, x0 + 0.4, 0, z0 + 0.45, 0xffffff); box(g, 0.4, 0.4, 0.15, x0 + 0.4, 0.4, z0 + 0.15, 0xffffff);
  box(g, 0.6, 0.85, 0.45, x1 - 0.5, 0, z0 + 0.3, 0xffffff); box(g, 0.5, 0.6, 0.02, x1 - 0.5, 1.1, z0 + 0.03, 0xd8eef8, { metal: 0.9, rough: 0.05 });
  if (z1 - z0 > 2) { box(g, x1 - x0 - 0.3, 0.55, 0.8, (x0 + x1) / 2, 0, z1 - 0.5, 0xffffff); box(g, x1 - x0 - 0.5, 0.05, 0.6, (x0 + x1) / 2, 0.5, z1 - 0.5, 0x9ad0f0, { opacity: 0.6 }); }
}
export function bunk(g, x, z, rot, i = 0) {
  const b = at(g, x, z, rot), out = [];
  for (const y of [0.3, 1.45]) { box(b, 0.9, 0.12, 2.0, 0, y, 0, 0x777777, { metal: 0.6 }); box(b, 0.86, 0.15, 1.9, 0, y + 0.12, 0, pick([0xd8d0b0, 0x8a8a7a], i)); box(b, 0.55, 0.1, 0.3, 0, y + 0.27, -0.75, 0xffffff); }
  for (const [a, c] of [[-0.45, -1], [0.45, -1], [-0.45, 1], [0.45, 1]]) box(b, 0.05, 2.2, 0.05, a, 0, c, 0x666666, { metal: 0.6 });
  out.push(b.spot(0, 0, 0, 'lie', 'bed', 0.42), b.spot(0, 0, 0, 'lie', 'bed', 1.57));
  return out;
}

// ---------- learning, labs, work ----------
export function classDesk(g, x, z, rot, i = 0) { const d = at(g, x, z, rot); box(d, 0.7, 0.04, 0.5, 0, 0.7, 0.45, pick([0xd8c8a0, 0xc8b890], i)); for (const sx of [-0.32, 0.32]) box(d, 0.04, 0.7, 0.45, sx, 0, 0.45, 0x555555); box(d, 0.25, 0.02, 0.32, 0.1, 0.74, 0.45, 0xf8f8f8); chair(d, 0, 0, 0, pick([0x3c64b4, 0xd23a2a, 0x3c9646, 0xe8c040], i), false); return d.spot(0, 0.05, 0, 'write', 'class', 0.46); }
export function labBench(g, x, z, rot, i = 0) {
  const b = at(g, x, z, rot), out = [];
  box(b, 2.4, 0.9, 0.9, 0, 0, 0.75, 0xe8eef2); box(b, 2.44, 0.05, 0.95, 0, 0.9, 0.75, 0x2a2d33, { rough: 0.3 });
  box(b, 2.4, 0.5, 0.25, 0, 1.4, 1.1, 0xd8dce0); box(b, 2.4, 0.03, 0.3, 0, 1.4, 1.05, 0xaaaaaa);
  ball(b, 0.08, -0.8, 1.0, 0.7, 0x9ad0f0, { opacity: 0.6 }); cyl(b, 0.025, 0.15, -0.8, 1.05, 0.7, 0x9ad0f0, { opacity: 0.6 });
  for (let k = 0; k < 5; k++) cyl(b, 0.025, 0.14, -0.3 + k * 0.08, 0.95, 0.95, pick([0x6ad58a, 0xd56a8a, 0x6a8ad5, 0xe8c040], k + i), { opacity: 0.8 });   // test tubes
  box(b, 0.25, 0.04, 0.25, 0.6, 0.95, 0.75, 0x333333); cyl(b, 0.04, 0.35, 0.6, 0.95, 0.65, 0x333333); cyl(b, 0.06, 0.1, 0.6, 1.25, 0.72, 0x222222);   // microscope
  box(b, 0.5, 0.3, 0.35, 0.95, 0.95, 0.85, 0xd8d8d4); box(b, 0.3, 0.12, 0.01, 0.95, 1.1, 0.67, 0x2ad58a, { glow: 0.5 });   // analyser
  for (const sx of [-0.6, 0.6]) out.push(b.spot(sx, 0.1, 0, 'serve', 'lab'));
  return out;
}
export function fumeHood(g, x, z, rot) { const f = at(g, x, z, rot); box(f, 1.5, 2.3, 0.85, 0, 0, 0.45, 0xe8eef2); box(f, 1.3, 0.8, 0.02, 0, 1.0, 0.88, 0xd8eef8, { opacity: 0.4 }); box(f, 1.3, 0.04, 0.7, 0, 0.95, 0.45, 0x2a2d33); cyl(f, 0.06, 0.2, -0.3, 0.97, 0.4, 0x9a6ad5, { opacity: 0.7 }); return f.spot(0, 0.1, 0, 'serve', 'lab'); }
export function workbench(g, x, z, rot, i = 0) {
  const b = at(g, x, z, rot); box(b, 2.0, 0.08, 0.8, 0, 0.88, 0.6, 0x9c6b45); for (const [a, c] of [[-0.9, 0.25], [0.9, 0.25], [-0.9, 0.95], [0.9, 0.95]]) box(b, 0.08, 0.88, 0.08, a, 0, c, 0x555555);
  box(b, 2.0, 1.1, 0.04, 0, 1.0, 1.0, 0x7a7a72); for (let k = 0; k < 6; k++) box(b, 0.05, 0.3, 0.03, -0.8 + k * 0.3, 1.45, 0.97, pick([0xd23a2a, 0x555555, 0xe8c040, 0x3c64b4], k));   // pegboard with tools
  box(b, 0.3, 0.18, 0.2, -0.5, 0.96, 0.55, 0x3c64b4); box(b, 0.45, 0.06, 0.3, 0.3, 0.96, 0.6, pick([0xb0b0b0, 0xd8a050, 0x6a6a6a], i), { metal: 0.6 });
  return b.spot(0, 0.05, 0, 'serve', 'work');
}
export function machine(g, x, z, rot, i = 0, color = 0x3c6a8a) {
  const m = at(g, x, z, rot); box(m, 1.6, 1.1, 1.2, 0, 0, 0.95, color, { metal: 0.4 }); box(m, 1.2, 0.5, 0.9, 0.1, 1.1, 0.95, color, { metal: 0.4 });
  box(m, 0.5, 0.35, 0.05, -0.4, 1.0, 0.33, 0x15171b); box(m, 0.42, 0.28, 0.01, -0.4, 1.03, 0.3, 0x2ad58a, { glow: 0.6 });
  cyl(m, 0.12, 0.08, 0.4, 0.9, 0.34, 0xd23a2a, { glow: 0.3 }); cyl(m, 0.18, 0.5, 0.35, 1.6, 0.95, 0xa0a0a0, { metal: 0.8 });
  box(m, 1.7, 0.02, 0.06, 0, 0.01, 0.3, 0xe8c040, { noShadow: true });
  return m.spot(0, 0, 0, 'serve', 'work');
}
export function conveyor(g, x0, x1, z) { const w = x1 - x0; box(g, w, 0.75, 0.9, (x0 + x1) / 2, 0, z, 0x4a4a50, { metal: 0.5 }); box(g, w, 0.04, 0.8, (x0 + x1) / 2, 0.75, z, 0x222222); for (let xx = x0 + 0.6; xx < x1; xx += 1.5) box(g, 0.5, 0.35, 0.5, xx, 0.79, z, 0xb08050); }
export function carBody(g, x, z, rot, color = 0xd23a2a, done = 1) {
  const c = at(g, x, z, rot); box(c, 1.8, 0.6, 4.2, 0, 0.3, 0, color, { metal: 0.5, rough: 0.3 });
  if (done > 0.4) box(c, 1.6, 0.55, 2.0, 0, 0.9, -0.2, done > 0.7 ? 0x1d2b3a : color, { metal: 0.3, rough: 0.2, opacity: done > 0.7 ? 0.8 : 1 });
  for (const [a, b] of [[-0.85, 1.3], [0.85, 1.3], [-0.85, -1.3], [0.85, -1.3]]) { const w = cyl(c, 0.33, 0.25, a, 0.33, b, done > 0.2 ? 0x1a1a1a : 0x666666); w.rotation.z = Math.PI / 2; w.position.y = 0.33; }
  if (done > 0.7) for (const sx of [-0.6, 0.6]) box(c, 0.35, 0.12, 0.05, sx, 0.65, 2.1, 0xfff4d8, { glow: 0.6 });
}
export function robotArm(g, x, z, color = 0xe8a030) { cyl(g, 0.35, 0.4, x, 0, z, 0x3a3a3a); cyl(g, 0.2, 0.5, x, 0.4, z, color); const a = box(g, 0.2, 1.3, 0.2, x + 0.3, 0.8, z, color); a.rotation.z = -0.7; const b = box(g, 0.15, 0.9, 0.15, x + 1.0, 1.5, z, color); b.rotation.z = 1.2; }

// ---------- civic, faith, law ----------
export function pew(g, x, z, rot, w = 3.6) {
  const p = at(g, x, z, rot), out = [];
  box(p, w, 0.06, 0.45, 0, 0.44, 0, 0x6e4a32); box(p, w, 0.6, 0.06, 0, 0.5, -0.24, 0x6e4a32); box(p, w, 0.12, 0.2, 0, 0.88, 0.45, 0x5a3a26);
  for (const sx of [-w / 2, w / 2]) box(p, 0.06, 1.0, 0.6, sx, 0, 0.05, 0x5a3a26);
  for (let k = 0; k < Math.floor(w / 0.7); k++) out.push(p.spot(-w / 2 + 0.4 + k * 0.7, 0.02, 0, 'pray', 'pray', 0.47));
  return out;
}
export function altar(g, x, z, rot) {
  const a = at(g, x, z, rot); box(a, 6, 0.3, 3, 0, 0, 0, 0xc8b898); box(a, 2.2, 1.0, 0.8, 0, 0.3, -0.6, 0xf2efe6); box(a, 2.3, 0.05, 0.9, 0, 1.3, -0.6, 0xd8b04a, { metal: 0.6 });
  for (const sx of [-0.8, 0.8]) { cyl(a, 0.05, 0.6, sx, 1.35, -0.6, 0xd8b04a, { metal: 0.7 }); cyl(a, 0.03, 0.2, sx, 1.95, -0.6, 0xf8f4e8); ball(a, 0.04, sx, 2.2, -0.6, 0xffc860, { basic: true }); }
  box(a, 0.12, 1.6, 0.12, 0, 1.35, -0.6, 0xd8b04a, { metal: 0.7 }); box(a, 0.8, 0.12, 0.12, 0, 2.5, -0.6, 0xd8b04a, { metal: 0.7 });
  box(a, 0.7, 1.2, 0.5, 1.8, 0.3, 0.6, 0x6e4a32);
  return a.spot(1.8, 0.1, Math.PI, 'talk', 'work', 0.3);
}
export function judgeBench(g, x, z, rot) {
  const j = at(g, x, z, rot); box(j, 3.5, 0.5, 2, 0, 0, -0.2, 0x5a3a26); box(j, 3.5, 1.3, 0.3, 0, 0.5, 0.75, 0x4a2e1e); box(j, 3.5, 0.06, 0.8, 0, 1.8, 0.5, 0x3a2416);
  chair(j, 0, -0.1, 0, 0x2a1a12); cyl(j, 0.05, 0.08, 0.6, 1.86, 0.5, 0x5a3a26);
  box(j, 1.4, 0.9, 0.02, 0, 2.2, -1.2, 0xd8b04a, { metal: 0.5 });   // crest
  return j.spot(0, -0.05, 0, 'sit', 'work', 0.96);
}
export function podium(g, x, z, rot) { const p = at(g, x, z, rot); box(p, 0.7, 1.15, 0.5, 0, 0, 0.45, 0x5a3a26); box(p, 0.75, 0.05, 0.55, 0, 1.15, 0.45, 0x3a2416).rotation.x = -0.2; cyl(p, 0.01, 0.35, 0.15, 1.15, 0.35, 0x333333); return p.spot(0, 0, 0, 'talk', 'work'); }
export function cell(g, x0, z0, x1, z1, i = 0) {
  const out = [], w = x1 - x0;
  for (let xx = x0 + 0.15; xx < x1; xx += 0.15) cyl(g, 0.015, 2.4, xx, 0, z1, 0x666666, { metal: 0.8 });
  box(g, w, 0.08, 0.08, (x0 + x1) / 2, 2.35, z1, 0x555555, { metal: 0.8 });
  const b = at(g, x0 + 0.55, (z0 + z1) / 2, 0); box(b, 0.8, 0.45, 1.9, 0, 0, 0, 0x777777, { metal: 0.5 }); box(b, 0.75, 0.1, 1.8, 0, 0.45, 0, 0xc8c0a8);
  out.push(b.spot(0, 0, 0, 'lie', 'bed', 0.6));
  box(g, 0.45, 0.4, 0.5, x1 - 0.35, 0, z0 + 0.35, 0xd8d8d8, { metal: 0.6 });
  out.push({ x: x1 - 0.7, z: (z0 + z1) / 2 + 0.3, rot: -Math.PI / 2, pose: 'sit', use: 'rest', y: 0.46 });
  return out;
}
export function tradingDesk(g, x, z, rot, i = 0) { return workstation(g, x, z, rot, i, 3); }
export function tickerWall(g, x, z, rot, w = 8) {
  const t = at(g, x, z, rot); box(t, w, 2.0, 0.1, 0, 1.0, 0, 0x0a0d12);
  for (let r = 0; r < 4; r++) for (let k = 0; k < Math.floor(w / 0.9); k++) box(t, 0.7, 0.32, 0.01, -w / 2 + 0.5 + k * 0.9, 1.15 + r * 0.45, 0.06, (k * 7 + r * 3) % 5 < 3 ? 0x2ad58a : 0xd54a3a, { glow: 0.8 });
}
export function vault(g, x, z, rot) { const v = at(g, x, z, rot); box(v, 3.2, 2.6, 0.5, 0, 0, 0, 0x6a6a6a, { metal: 0.6 }); cyl(v, 1.0, 0.3, 0, 1.25, 0.3, 0xa0a0a0, { metal: 0.9, rough: 0.2 }).rotation.x = Math.PI / 2; for (let k = 0; k < 6; k++) { const s = box(v, 0.08, 0.6, 0.08, 0, 1.25, 0.55, 0xd8b04a, { metal: 0.8 }); s.rotation.z = k * Math.PI / 3; } }
export function safeBoxes(g, x, z, rot, w = 3) { const s = at(g, x, z, rot); box(s, w, 2.2, 0.45, 0, 0, 0, 0xa08a50, { metal: 0.7 }); for (let r = 0; r < 7; r++) for (let k = 0; k < w / 0.3; k++) box(s, 0.26, 0.26, 0.02, -w / 2 + 0.15 + k * 0.3, 0.1 + r * 0.3, 0.23, 0xc8a860, { metal: 0.8 }); }

// ---------- travel, leisure, utilities ----------
export function bench(g, x, z, rot, w = 2, i = 0) { const b = at(g, x, z, rot), out = []; box(b, w, 0.06, 0.45, 0, 0.44, 0, pick([0x6e4a32, 0x3c64b4, 0x777777], i)); box(b, w, 0.45, 0.05, 0, 0.5, -0.22, pick([0x6e4a32, 0x3c64b4, 0x777777], i)); for (const sx of [-w / 2 + 0.1, w / 2 - 0.1]) box(b, 0.06, 0.44, 0.4, sx, 0, 0, 0x333333); for (let k = 0; k < Math.floor(w / 0.65); k++) out.push(b.spot(-w / 2 + 0.35 + k * 0.65, 0.02, 0, 'sit', 'wait', 0.47)); return out; }
export function board(g, x, z, rot, w = 3, color = 0x0a0d12, rows = 5) { const b = at(g, x, z, rot); box(b, w, 1.2, 0.1, 0, 1.9, 0, color); for (let r = 0; r < rows; r++) { box(b, w * 0.55, 0.1, 0.01, -w * 0.18, 2.0 + r * 0.2, 0.06, 0xf2c230, { glow: 0.8 }); box(b, w * 0.25, 0.1, 0.01, w * 0.32, 2.0 + r * 0.2, 0.06, r % 3 ? 0x2ad58a : 0xd54a3a, { glow: 0.8 }); } }
export function treadmill(g, x, z, rot, i = 0) { const t = at(g, x, z, rot); box(t, 0.8, 0.2, 1.8, 0, 0, 0, 0x2a2a2a); box(t, 0.6, 0.03, 1.5, 0, 0.2, 0.05, 0x111111); for (const sx of [-0.35, 0.35]) box(t, 0.05, 1.1, 0.05, sx, 0.2, 0.75, 0x888888, { metal: 0.6 }); box(t, 0.8, 0.25, 0.15, 0, 1.25, 0.75, 0x333333); box(t, 0.3, 0.18, 0.01, 0, 1.3, 0.67, 0x3a7bd5, { glow: 0.6 }); return t.spot(0, 0, 0, 'run', 'exercise', 0.22); }
export function weights(g, x, z, rot) { const w = at(g, x, z, rot); box(w, 2.0, 0.9, 0.4, 0, 0, -0.4, 0x333333); for (let k = 0; k < 6; k++) { const d = cyl(w, 0.09, 0.3, -0.8 + k * 0.32, 0.95, -0.4, 0x555555, { metal: 0.6 }); d.rotation.z = Math.PI / 2; } box(w, 0.5, 0.45, 1.3, 0, 0, 0.9, 0x2a2a2a); return w.spot(0, 0.9, 0, 'lift', 'exercise', 0.47); }
export function gameCabinet(g, x, z, rot, i = 0) { const c = at(g, x, z, rot); box(c, 0.75, 1.8, 0.8, 0, 0, 0.6, pick([0x8a2ad5, 0xd52a8a, 0x2a8ad5, 0xd5a02a], i)); box(c, 0.6, 0.45, 0.02, 0, 1.15, 0.19, 0x2ad5d5, { glow: 0.9 }); box(c, 0.7, 0.1, 0.3, 0, 0.95, 0.15, 0x222222); box(c, 0.75, 0.2, 0.8, 0, 1.8, 0.6, 0xffe060, { glow: 0.6 }); return c.spot(0, -0.25, 0, 'serve', 'play'); }
export function bus(g, x, z, rot, color = 0xe8c040, fire = false) {
  const b = at(g, x, z, rot), L = fire ? 7.5 : 10;
  box(b, 2.5, 2.6, L, 0, 0.4, 0, color, { metal: 0.3, rough: 0.4 }); box(b, 2.52, 0.8, L - 1.2, 0, 1.8, -0.3, 0x1d2b3a, { opacity: 0.85 });
  box(b, 2.3, 1.1, 0.05, 0, 1.6, L / 2 + 0.01, 0x1d2b3a);
  for (const zz of [L / 2 - 1.6, -L / 2 + 1.8]) for (const sx of [-1.15, 1.15]) { const w = cyl(b, 0.5, 0.35, sx, 0.5, zz, 0x1a1a1a); w.rotation.z = Math.PI / 2; w.position.y = 0.5; }
  for (const sx of [-0.9, 0.9]) box(b, 0.35, 0.18, 0.05, sx, 0.8, L / 2 + 0.01, 0xfff4d8, { glow: 0.6 });
  if (fire) { box(b, 0.6, 0.3, L - 2, 0, 3.0, -0.5, 0xcccccc, { metal: 0.7 }); box(b, 2.0, 0.15, 0.15, 0, 3.0, L / 2 - 0.5, 0x3c64ff, { glow: 0.9 }); }
  return [b.spot(1.8, 0, -Math.PI / 2, 'serve', 'work'), b.spot(-1.8, L / 3, Math.PI / 2, 'serve', 'work')];
}
export function lockers(g, x, z, rot, n = 6) { const l = at(g, x, z, rot); for (let k = 0; k < n; k++) { box(l, 0.45, 1.9, 0.5, -n * 0.23 + k * 0.46, 0, 0, pick([0x5a7a9a, 0x6a8aaa], k), { metal: 0.4 }); box(l, 0.25, 0.04, 0.01, -n * 0.23 + k * 0.46, 1.6, 0.26, 0x333333); } }
export function turbine(g, x, z, rot) {
  const t = at(g, x, z, rot); const c = cyl(t, 1.3, 6, 0, 1.4, 0, 0x3c78be, { metal: 0.5, rough: 0.35 }); c.rotation.x = Math.PI / 2; c.position.y = 1.4;
  box(t, 3.0, 0.5, 7, 0, 0, 0, 0x555555); const g2 = cyl(t, 1.0, 1.6, 0, 1.4, -4.0, 0xd23a2a, { metal: 0.4 }); g2.rotation.x = Math.PI / 2; g2.position.y = 1.4;
  for (let k = 0; k < 4; k++) { const r = cyl(t, 1.36, 0.12, 0, 1.4, -2.4 + k * 1.6, 0xd8b04a, { metal: 0.7 }); r.rotation.x = Math.PI / 2; r.position.y = 1.4; }
  return [t.spot(2.2, 0, -Math.PI / 2, 'stand', 'work')];
}
export function tank(g, x, z, r = 1.6, h = 3, color = 0x6a9ab8) { cyl(g, r, h, x, 0, z, color, { metal: 0.6, rough: 0.35 }); cyl(g, r + 0.05, 0.15, x, h, z, 0x888888, { metal: 0.7 }); cyl(g, 0.15, h + 0.6, x + r + 0.3, 0, z, 0x999999, { metal: 0.8 }); box(g, 0.3, 0.3, 0.05, x, 1.4, z + r + 0.03, 0x15171b); }
export function pipeRun(g, x0, x1, z, y = 2.6, color = 0x8a8a8a) { const p = cyl(g, 0.15, x1 - x0, (x0 + x1) / 2, y, z, color, { metal: 0.8 }); p.rotation.z = Math.PI / 2; p.position.y = y; }
export function controlDesk(g, x, z, rot, w = 4) {
  const c = at(g, x, z, rot), out = []; box(c, w, 0.85, 0.9, 0, 0, 0.6, 0x3a4048); box(c, w, 0.05, 1.0, 0, 0.85, 0.55, 0x22262c).rotation.x = -0.25;
  for (let k = 0; k < w / 0.4; k++) ball(c, 0.03, -w / 2 + 0.2 + k * 0.4, 0.94, 0.5, pick([0x2ad58a, 0xd54a3a, 0xf2c230], k), { basic: true });
  box(c, w, 1.3, 0.1, 0, 1.6, 1.4, 0x0a0d12); for (let k = 0; k < w / 1.3; k++) box(c, 1.1, 0.7, 0.01, -w / 2 + 0.7 + k * 1.3, 1.9, 1.34, pick([0x2a6ad5, 0x2ad58a, 0x6a2ad5], k), { glow: 0.6 });
  for (let k = 0; k < Math.max(1, Math.floor(w / 1.6)); k++) { const xx = -w / 2 + 0.8 + k * 1.6; chair(c, xx, 0, 0); out.push(c.spot(xx, 0.05, 0, 'type', 'work', 0.46)); }
  return out;
}
export function tree(g, x, z, s = 1, i = 0) { cyl(g, 0.15 * s, 2.2 * s, x, 0, z, 0x5a3e2a); ball(g, 1.2 * s, x, 2.6 * s, z, pick([0x3f8a3f, 0x4f9a3f, 0x6a9a3a, 0xc08a3a], i)); ball(g, 0.8 * s, x + 0.6 * s, 2.3 * s, z + 0.3 * s, pick([0x4f9a4f, 0x3a7a3a], i)); }
export function grave(g, x, z, rot, i = 0) { const s = at(g, x, z, rot); box(s, 0.6, 0.8 + (i % 3) * 0.15, 0.15, 0, 0, -0.9, pick([0x9a9a94, 0x8a8a84, 0xb0aca0], i)); if (i % 4 === 0) { box(s, 0.12, 0.9, 0.12, 0, 0.8, -0.9, 0x9a9a94); box(s, 0.5, 0.12, 0.12, 0, 1.4, -0.9, 0x9a9a94); } box(s, 0.7, 0.08, 1.6, 0, 0, 0, 0x4a6a3a); if (i % 3 === 1) ball(s, 0.08, 0.15, 0.12, -0.6, 0xd23a5a); }
export function plinth(g, x, z, rot, i = 0) {
  const p = at(g, x, z, rot); box(p, 0.8, 1.0, 0.8, 0, 0, 0, 0xf2efe6);
  if (i % 3 === 0) { box(p, 0.6, 0.6, 0.6, 0, 1.0, 0, 0xd8eef8, { opacity: 0.3 }); ball(p, 0.15, 0, 1.2, 0, 0xd8b04a, { metal: 0.8 }); }
  else if (i % 3 === 1) { cyl(p, 0.18, 0.5, 0, 1.0, 0, 0xb06a3a); cyl(p, 0.12, 0.15, 0, 1.5, 0, 0x8a4a2a); }
  else { box(p, 0.25, 0.7, 0.25, 0, 1.0, 0, 0xe8e2d8); ball(p, 0.16, 0, 1.85, 0, 0xe8e2d8); }
  for (const [a, b] of [[-0.7, 0.7], [0.7, 0.7]]) cyl(p, 0.03, 0.9, a, 0, b, 0xd8b04a, { metal: 0.7 });
  box(p, 1.4, 0.04, 0.04, 0, 0.85, 0.7, 0xa02a2a);
  return p.spot(0, 1.4, Math.PI, 'stand', 'look');
}
export function painting(g, x, y, z, rot, w = 1.2, h = 0.9, i = 0) { const p = at(g, x, z, rot); box(p, w + 0.12, h + 0.12, 0.05, 0, y, 0, 0xc8a040, { metal: 0.6 }); box(p, w, h, 0.02, 0, y + 0.06, 0.03, pick([0x3a6a8a, 0x8a5a3a, 0x5a8a4a, 0xa04a4a, 0x6a4a8a, 0xd8a050], i)); box(p, w * 0.5, h * 0.4, 0.01, -w * 0.1, y + h * 0.35, 0.045, pick([0xe8c860, 0x3a4a6a, 0xf2efe6, 0x2a5a3a], i + 2)); }
export function stairs(g, x, z, rot, H) {
  const s = at(g, x, z, rot), n = 14, rise = H / n;
  for (let k = 0; k < n; k++) box(s, 1.2, rise, 0.3, 0, k * rise, -2.0 + k * 0.29, 0xb8b0a0);
  box(s, 0.05, 1.0, 4.2, 0.62, 0.0, 0, 0x777777, { metal: 0.7 }).rotation.x = -Math.atan2(H, 4.06);
  return s;
}
export function elevator(g, x, z, rot) { const e = at(g, x, z, rot); box(e, 1.7, 2.4, 0.15, 0, 0, 0, 0x9aa0a8, { metal: 0.7, rough: 0.25 }); box(e, 0.02, 2.2, 0.16, 0, 0, 0, 0x555a60); box(e, 0.12, 0.2, 0.05, 1.0, 1.1, 0.06, 0x333333); ball(e, 0.03, 1.0, 1.2, 0.1, 0xf2c230, { basic: true }); box(e, 0.6, 0.12, 0.02, 0, 2.5, 0.08, 0x111111); box(e, 0.3, 0.08, 0.01, 0, 2.52, 0.09, 0xd54a3a, { glow: 0.8 }); }
export function ceilingLight(g, x, z, y, on) { box(g, 1.2, 0.05, 0.3, x, y - 0.06, z, on ? 0xfff6e0 : 0xd8d8d0, on ? { basic: true } : {}); }
