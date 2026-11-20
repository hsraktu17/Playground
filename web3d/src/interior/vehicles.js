// Vehicles you can ride: the mainline train, the HÉV, metro cars, the tram, the bus and the Danube ferry.
// Each one is a "building" whose floors are its cars (all at street level, shown one at a time). The front of
// every car is at -z; seats face the front unless they are benches along the walls. Outside, the world slides
// past: track and sleepers, a lit tunnel, a street of shops, or the river, and every so often the vehicle
// slows into a stop and waits there with its platform alongside.
import * as THREE from 'three';
import * as F from './furniture.js';

const PI = Math.PI;
export const VEHICLES = new Set(['train', 'hev', 'subway', 'tram', 'bus', 'ferry']);
export const VEHICLE_WORD = { train: 'train', hev: 'HÉV train', metro: 'metro', subway: 'metro', tram: 'tram', bus: 'bus', ferry: 'ferry' };
const LINE_HEX = { yellow: 0xf2c230, red: 0xd23a2a, blue: 0x2e6da4, green: 0x3c9646, cyan: 0x1fa8c8, purple: 0x7a4ab0, orange: 0xe8842a };
export const lineHex = (l, dflt) => LINE_HEX[l?.color] ?? dflt;

/** The plan of a vehicle: its cars as floors. `place` carries { line } (a transit line) when there is one. */
export function vehiclePlan(kind, place = {}) {
  const line = place.line, tint = lineHex(line, null);
  const car = (name, zones, extra) => ({ name, zones, ...extra });
  switch (kind) {
    case 'train': return {
      W: 3.0, D: 22, unit: 'car', vehicle: { kind, paint: 0x2e7d52, trim: 0xf2f2ee, floor: 0x3a4a6a, outside: 'rail', speed: 22, doors: D => [-D / 2 + 0.9, D / 2 - 0.9], rail: true },
      floors: [
        car('Locomotive cab & first class', [[0, 0, 1, 0.2, 'cab'], [0, 0.2, 1, 1, 'coach', { first: true }]], { cab: 'front' }),
        car('Coach 2', [[0, 0, 1, 1, 'coach']]), car('Buffet car', [[0, 0, 1, 0.42, 'buffet'], [0, 0.42, 1, 1, 'coach']]),
        car('Coach 4', [[0, 0, 1, 1, 'coach']]), car('Coach 5', [[0, 0, 1, 1, 'coach']], { cab: 'back' }),
      ],
    };
    case 'hev': return {
      W: 3.0, D: 20, unit: 'car', vehicle: { kind, paint: tint ?? 0x3c9646, trim: 0xf2f2ee, floor: 0x5a5e66, outside: 'rail', speed: 16, doors: D => [-D / 2 + 3, D / 2 - 3], rail: true },
      floors: [car('Front car', [[0, 0, 1, 0.12, 'cab'], [0, 0.12, 1, 1, 'coach', { bays: true }]], { cab: 'front' }), car('Middle car', [[0, 0, 1, 1, 'coach', { bays: true }]]), car('Rear car', [[0, 0, 1, 1, 'coach', { bays: true }]], { cab: 'back' })],
    };
    case 'subway': return {
      W: 2.8, D: 17, unit: 'car', vehicle: { kind, paint: 0xd8dce2, trim: tint ?? 0x2e6da4, floor: 0x4a4e56, outside: 'tunnel', speed: 15, doors: D => [-D / 2 + 3, 0, D / 2 - 3], rail: true },
      floors: [car('Car 1 · driver', [[0, 0, 1, 0.1, 'cab'], [0, 0.1, 1, 1, 'metro_car']], { cab: 'front' }), car('Car 2', [[0, 0, 1, 1, 'metro_car']]), car('Car 3', [[0, 0, 1, 1, 'metro_car']]), car('Car 4', [[0, 0, 1, 1, 'metro_car']], { cab: 'back' })],
    };
    case 'tram': return {
      W: 2.5, D: 26, unit: 'section', vehicle: { kind, paint: 0xf2c41c, trim: 0xf7f3e6, floor: 0x4a4e56, outside: 'street', speed: 9, doors: D => [-D / 2 + 2.2, -D / 6, D / 6, D / 2 - 2.2], rail: true, joints: D => [-D / 6 + 0.9 - D / 6, D / 6 - 0.9 + D / 6].map(z => z / 2) },
      floors: [car('Combino tram', [[0, 0, 1, 0.07, 'cab'], [0, 0.07, 1, 1, 'tram_car']], { cab: 'front' })],
    };
    case 'bus': return {
      W: 2.55, D: 12, unit: 'deck', vehicle: { kind, paint: 0x1e63b5, trim: 0xf2f2ee, floor: 0x4a4e56, outside: 'street', speed: 10, doors: D => [-D / 2 + 0.9, 0.6], oneSide: true, wheels: true },
      floors: [car('Bus', [[0, 0, 1, 0.14, 'cab', { left: true }], [0, 0.14, 1, 1, 'bus_seats']], { cab: 'front' })],
    };
    case 'ferry': return {
      W: 7, D: 20, unit: 'deck', vehicle: { kind, paint: 0xf2f2ee, trim: tint ?? 0x1fa8c8, floor: 0xb08a5a, outside: 'water', speed: 5 },
      floors: [{ name: 'Passenger deck', deck: true, zones: [[0, 0, 1, 0.22, 'wheelhouse'], [0, 0.22, 1, 1, 'ferry_seats']] }],
    };
  }
  return null;
}

// ---------- fittings ----------
const FABRIC = { train: [0x2a4a7a, 0x7a2a3a], hev: [0x3a5a3a, 0x2a4a7a], subway: [0x2a4a7a], tram: [0x6a2a3a], bus: [0x2a3a6a, 0x3a3a46], ferry: [0x8a5a3c] };
function seat(g, x, z, rot, col, head = 0xd8d8d0) {
  const s = F.at(g, x, z, rot);
  F.box(s, 0.44, 0.4, 0.42, 0, 0, 0.02, 0x2a2d33); F.box(s, 0.48, 0.1, 0.46, 0, 0.4, 0.02, col); F.box(s, 0.48, 0.72, 0.1, 0, 0.45, -0.22, col);
  F.box(s, 0.48, 0.14, 0.12, 0, 1.12, -0.22, head);
  return s.spot(0, 0.05, 0, 'sit', 'seat', 0.47);
}
const pole = (g, x, z, h = 2.25, c = 0xf2c230) => F.cyl(g, 0.03, h, x, 0, z, c, { metal: 0.5, rough: 0.3 });
const stand = (x, z, rot) => ({ x, z, rot, pose: 'stand', use: 'stand', y: 0 });

export function fillVehicleZone(g, kind, x0, z0, x1, z1, o, i, plan) {
  const w = x1 - x0, d = z1 - z0, cx = (x0 + x1) / 2, cz = (z0 + z1) / 2, S = [], V = plan.vehicle;
  const fab = FABRIC[V.kind] || [0x2a4a7a], doors = V.doors ? V.doors(plan.D) : [];
  const nearDoor = z => doors.some(dz => Math.abs(dz - z) < 1.0);
  switch (kind) {
    case 'cab': {
      const dx = o.left ? -w / 2 + 0.7 : 0;
      F.box(g, w - 0.2, 0.95, 0.5, cx, 0, z0 + 0.3, 0x2a2d33);                                     // the desk under the windscreen
      F.box(g, 0.5, 0.04, 0.3, dx - 0.3, 0.97, z0 + 0.32, 0x2a8ad5, { glow: 0.7 }); F.box(g, 0.4, 0.04, 0.3, dx + 0.35, 0.97, z0 + 0.32, 0x2ad58a, { glow: 0.6 });
      if (V.wheels) { const wh = F.cyl(g, 0.24, 0.04, dx, 0.95, z0 + 0.7, 0x1a1a1a); wh.rotation.x = -1.0; }
      else F.box(g, 0.1, 0.25, 0.1, dx + 0.25, 0.95, z0 + 0.65, 0x1a1a1a);                         // the controller
      S.push(seat(g, dx, z0 + 1.15, PI, 0x2a2d33, 0x2a2d33)); S[S.length - 1].use = 'drive';
      if (!o.left) { F.box(g, (w - 0.9) / 2, 2.1, 0.06, x0 + (w - 0.9) / 4, 0, z1 - 0.03, 0xd8dce2); F.box(g, (w - 0.9) / 2, 2.1, 0.06, x1 - (w - 0.9) / 4, 0, z1 - 0.03, 0xd8dce2); }
      else { F.box(g, 0.06, 1.2, 1.0, dx + 0.55, 0, z0 + 1.2, 0xd8dce2); F.box(g, 0.5, 1.0, 0.4, x1 - 0.4, 0, z0 + 0.6, 0x5a6068); F.box(g, 0.3, 0.2, 0.2, x1 - 0.4, 1.0, z0 + 0.6, 0x2ad58a, { glow: 0.5 }); }  // the bus's ticket validator
      break;
    }
    case 'coach': {   // 2 + 2 seats, an aisle, racks overhead; first class gets tables between facing pairs
      const sx = [x0 + 0.38, x0 + 0.88, x1 - 0.88, x1 - 0.38], pitch = o.first || o.bays ? 1.0 : 0.92, col = fab[o.first ? 1 % fab.length : 0];
      let r = 0;
      for (let z = z0 + 1.8; z < z1 - 1.5; z += pitch, r++) {
        if (nearDoor(z)) continue;
        const face = (o.first || o.bays) && r % 2 === 1 ? 0 : PI;   // in bays every other row turns round to face its neighbour
        for (const x of sx) S.push(seat(g, x, z, face, col));
        if ((o.first || o.bays) && r % 2 === 1) for (const side of [-1, 1]) F.box(g, 0.9, 0.04, 0.5, side < 0 ? (sx[0] + sx[1]) / 2 : (sx[2] + sx[3]) / 2, 0.72, z - pitch / 2, o.first ? 0x6e4a32 : 0x8a8f98);
      }
      for (const x of [x0 + 0.24, x1 - 0.24]) { F.box(g, 0.4, 0.03, d - 3, x, 1.95, cz, 0xb8bcc4, { metal: 0.7, opacity: 0.6 }); for (let z = z0 + 2; z < z1 - 2; z += 3.1) F.box(g, 0.34, 0.22, 0.42, x, 1.98, z + ((z * 7) % 1), [0x3a3a46, 0x8a2a2a, 0x2a5a8a, 0x6a5a3a][Math.abs(Math.round(z)) % 4]); }
      F.box(g, 0.5, 0.012, d - 0.4, cx, 0.024, cz, 0x8a2a2a, { noShadow: true });               // aisle carpet
      S.push({ x: cx, z: cz, rot: PI, pose: 'stand', use: 'work', y: 0 });                      // the conductor's beat
      for (const dz of doors) if (dz > z0 && dz < z1) S.push(stand(cx - 0.5, dz, PI / 2), stand(cx + 0.5, dz, -PI / 2));
      break;
    }
    case 'buffet': {
      F.box(g, 0.6, 1.0, d - 1.6, x1 - 0.35, 0, cz, 0x6e4a32); F.box(g, 0.65, 0.05, d - 1.5, x1 - 0.35, 1.0, cz, 0xd8d0c0);
      F.box(g, 0.5, 0.4, 0.35, x1 - 0.35, 1.05, cz - 1, 0x2a2d33); F.cyl(g, 0.12, 0.2, x1 - 0.35, 1.05, cz + 0.6, 0xc8c8c8, { metal: 0.6 });
      S.push({ x: x1 - 0.95, z: cz, rot: PI / 2, pose: 'serve', use: 'work', y: 0 });
      for (let z = z0 + 1.4; z < z1 - 1; z += 1.6) { F.box(g, 0.5, 0.05, 0.5, x0 + 0.5, 1.05, z, 0xd8d0c0); F.cyl(g, 0.04, 1.05, x0 + 0.5, 0, z, 0x777777); S.push({ x: x0 + 0.95, z, rot: -PI / 2, pose: 'eat', use: 'seat', y: 0 }); }
      break;
    }
    case 'metro_car': {   // long benches between the doors, poles down the middle, rails overhead
      const segs = [], edges = [z0 + 0.2, ...doors.filter(z => z > z0 && z < z1).flatMap(z => [z - 0.75, z + 0.75]), z1 - 0.2];
      for (let k = 0; k + 1 < edges.length; k += 2) if (edges[k + 1] - edges[k] > 1.2) segs.push([edges[k], edges[k + 1]]);
      for (const [a, b] of segs) for (const [x, rot] of [[x0 + 0.3, PI / 2], [x1 - 0.3, -PI / 2]]) {
        const n = Math.floor((b - a) / 0.55); F.box(g, 0.45, 0.42, b - a - 0.1, x + (rot > 0 ? 0 : 0), 0, (a + b) / 2, 0x2a2d33);
        F.box(g, 0.48, 0.08, b - a - 0.1, x, 0.42, (a + b) / 2, fab[0]); F.box(g, 0.08, 0.6, b - a - 0.1, x + (rot > 0 ? -0.22 : 0.22), 0.5, (a + b) / 2, fab[0]);
        for (let k = 0; k < n; k++) S.push({ x: x + (rot > 0 ? 0.08 : -0.08), z: a + 0.3 + k * (b - a - 0.4) / Math.max(1, n - 1), rot, pose: 'sit', use: 'seat', y: 0.47 });
      }
      for (let z = z0 + 1.2; z < z1 - 0.8; z += 2.1) { pole(g, cx, z); S.push(stand(cx + 0.3, z + 0.3, PI * ((z * 13) % 2)), stand(cx - 0.3, z - 0.3, PI * ((z * 7) % 2) + 0.5)); }
      for (const x of [cx - 0.55, cx + 0.55]) { const r = F.cyl(g, 0.025, d - 0.4, x, 1.95, cz, 0xc8ccd4, { metal: 0.7 }); r.rotation.x = PI / 2; r.position.y = 1.95; }
      break;
    }
    case 'tram_car': {   // single seats along the windows facing forward, a wide aisle for standing, poles
      const sx = [x0 + 0.35, x1 - 0.35];
      for (let z = z0 + 1.2; z < z1 - 0.8; z += 0.9) { if (nearDoor(z) || (V.joints && V.joints(plan.D).some(j => Math.abs(j - z) < 0.8))) continue; for (const x of sx) S.push(seat(g, x, z, PI, fab[0])); }
      for (let z = z0 + 1.5; z < z1 - 1; z += 2.4) { pole(g, cx - 0.35, z); S.push(stand(cx, z, PI)); }
      for (const j of (V.joints ? V.joints(plan.D) : [])) { F.box(g, w - 0.1, 0.03, 1.2, cx, 0.03, j, 0x2a2a2a); const t = F.cyl(g, 0.6, 0.04, cx, 0.04, j, 0x5a5e66, { metal: 0.6 }); t.scale.y = 1; S.push(stand(cx + 0.3, j, -PI / 2)); }
      const r = F.cyl(g, 0.025, d - 0.4, cx, 1.95, cz, 0xc8ccd4, { metal: 0.7 }); r.rotation.x = PI / 2; r.position.y = 1.95;
      break;
    }
    case 'bus_seats': {
      const rows = [], back = z1 - 2.4;
      for (let z = z0 + 0.6; z < back; z += 0.85) if (!nearDoor(z)) rows.push(z);
      for (const z of rows) for (const x of [x0 + 0.35, x0 + 0.83, x1 - 0.83, x1 - 0.35]) if (!(x > cx && Math.abs(z - doors[1]) < 1.4)) S.push(seat(g, x, z, PI, fab[0], 0x2a3a6a));
      F.box(g, w - 0.2, 0.35, 2.2, cx, 0, z1 - 1.2, 0x2a2d33); for (let k = 0; k < 5; k++) S.push(seat(g, x0 + 0.3 + k * (w - 0.6) / 4, z1 - 0.8, PI, fab[0], 0x2a3a6a)), (S[S.length - 1].y = 0.82);   // the raised back row
      for (const z of [doors[1] - 0.9, doors[1] + 0.9, z0 + 1.6]) { pole(g, cx + 0.5, z); S.push(stand(cx + 0.2, z, PI)); }
      F.box(g, 0.9, 0.012, 1.6, x1 - 0.6, 0.024, doors[1], 0x3a64b4, { noShadow: true });       // the pram space
      S.push(stand(x1 - 0.6, doors[1] - 0.3, PI), stand(x1 - 0.6, doors[1] + 0.4, PI / 2));
      break;
    }
    case 'wheelhouse': {
      F.box(g, w - 2, 2.3, 0.1, cx, 0, z1, 0xf2f2ee); F.box(g, 0.1, 2.3, d, x0 + 1, 0, cz, 0xf2f2ee); F.box(g, 0.1, 2.3, d, x1 - 1, 0, cz, 0xf2f2ee);
      F.box(g, w - 2, 0.9, 0.1, cx, 0, z0 + 0.1, 0xf2f2ee); F.box(g, w - 2, 1.0, 0.06, cx, 0.9, z0 + 0.1, 0x9ad0f0, { opacity: 0.35 });
      F.box(g, 2.4, 0.95, 0.6, cx, 0, z0 + 0.6, 0x2a2d33); const helm = F.cyl(g, 0.35, 0.05, cx, 1.1, z0 + 1.0, 0x8a5a3c); helm.rotation.x = PI / 2;
      S.push({ x: cx, z: z0 + 1.5, rot: PI, pose: 'stand', use: 'drive', y: 0 });
      F.box(g, 1.2, 1.0, 0.5, x1 - 2.2, 0, z1 - 0.6, 0x1fa8c8); S.push({ x: x1 - 2.2, z: z1 - 1.2, rot: PI, pose: 'serve', use: 'work', y: 0 });
      break;
    }
    case 'ferry_seats': {
      for (let z = z0 + 1.6; z < z1 - 3; z += 1.5) for (const x of [cx - 1.3, cx + 1.3]) for (const s of F.bench(g, x, z, PI, 2.2, i)) { s.use = 'seat'; S.push(s); }
      for (let z = z0 + 1.5; z < z1 - 0.5; z += 1.6) S.push({ x: x0 + 0.5, z, rot: -PI / 2, pose: 'look', use: 'stand', y: 0 }, { x: x1 - 0.5, z, rot: PI / 2, pose: 'look', use: 'stand', y: 0 });
      for (const x of [x0 + 0.06, x1 - 0.06]) for (const z of [z0 + 2, z1 - 3]) { const b = F.cyl(g, 0.32, 0.08, x, 0.9, z, 0xf27a1a); b.rotation.z = PI / 2; b.position.y = 0.9; }
      S.push({ x: cx, z: z1 - 1.2, rot: 0, pose: 'look', use: 'stand', y: 0 });
      break;
    }
  }
  return S;
}

// ---------- the body ----------
/** Sides, ends, doors, wheels: built per car into wall groups (so the side facing you is cut away). */
export function vehicleShell(g, plan, f, walls) {
  const { W, D } = plan, V = plan.vehicle, H = 2.35, doors = V.doors ? V.doors(D) : [];
  if (f.deck) {   // the ferry: a white hull with a coloured band, waterline below
    F.box(g, W + 0.4, 1.3, D, 0, -1.3, 0, V.paint); F.box(g, W + 0.42, 0.25, D + 0.02, 0, -0.7, 0, V.trim); F.box(g, W + 0.44, 0.3, D + 0.04, 0, -1.3, 0, 0x8a2a2a);
    return;
  }
  F.box(g, W - 0.1, 0.45, D - 0.2, 0, -0.45, 0, 0x22252b);                       // underframe
  if (V.rail) for (const bz of [-D / 2 + 2.6, D / 2 - 2.6]) {                      // bogies
    F.box(g, 2.2, 0.35, 2.6, 0, -0.85, bz, 0x2a2a2a);
    for (const az of [-0.8, 0.8]) for (const ax of [-0.75, 0.75]) { const wh = F.cyl(g, 0.4, 0.14, ax, -0.82, bz + az, 0x3a3a3a, { metal: 0.6 }); wh.rotation.z = PI / 2; wh.position.y = -0.85; }
  }
  if (V.wheels) for (const wz of [-D / 2 + 2.4, D / 2 - 2.6]) for (const sx of [-1, 1]) { const wh = F.cyl(g, 0.48, 0.3, sx * (W / 2 - 0.2), 0, wz, 0x1a1a1a); wh.rotation.z = PI / 2; wh.position.y = -0.32; F.box(g, 0.05, 0.62, 1.2, sx * (W / 2 + 0.02), -0.6, wz, V.paint); }
  const glass = { opacity: 0.25, rough: 0.05 };
  for (const [sx] of [[-1], [1]]) {   // the two sides
    const wg = new THREE.Group(); g.add(wg); wg.userData.normal = new THREE.Vector3(sx, 0, 0); walls.push(wg);
    const x = sx * W / 2, mine = V.oneSide && sx < 0 ? [] : doors, gaps = mine.map(z => [z - 0.65, z + 0.65]).sort((a, b) => a[0] - b[0]);
    const runs = []; let s = -D / 2; for (const [a, b] of gaps) { if (a > s) runs.push([s, a]); s = b; } if (s < D / 2) runs.push([s, D / 2]);
    const P = (z0, z1, y, h, col, o) => F.box(wg, 0.08, h, z1 - z0, x, y, (z0 + z1) / 2, col, o);
    for (const [a, b] of runs) {
      P(a, b, 0, 0.95, V.paint); P(a, b, 0.95, 1.05, 0x9ad0f0, glass); P(a, b, 2.0, H - 2.0, V.paint);
      F.box(wg, 0.1, 0.12, b - a, x + sx * 0.01, 0.82, (a + b) / 2, V.trim);                        // livery band
      for (let z = a; z <= b + 0.01; z += Math.max(0.6, (b - a) / Math.max(1, Math.round((b - a) / 1.9)))) P(z - 0.06, z + 0.06, 0.95, 1.05, V.paint);   // window pillars
    }
    for (const [a, b] of gaps) {   // closed doors: two leaves with tall windows, a yellow edge, the header above
      for (const [p, q] of [[a, (a + b) / 2 - 0.01], [(a + b) / 2 + 0.01, b]]) { P(p, q, 0, 0.9, V.kind === 'subway' ? 0x9aa0a8 : V.paint); P(p, q, 0.9, 1.1, 0x9ad0f0, glass); P(p, q, 2.0, 0.08, V.kind === 'subway' ? 0x9aa0a8 : V.paint); }
      P(a, a + 0.05, 0, 2.05, 0xf2c230); P(b - 0.05, b, 0, 2.05, 0xf2c230); P(a, b, 2.05, H - 2.05, V.paint);
    }
    F.box(wg, 0.14, 0.08, D, x, H, 0, 0x8a8f98);                                                     // cantrail
    if (V.kind === 'subway') F.box(wg, 0.02, 0.16, D - 0.6, x - sx * 0.06, 2.04, 0, V.trim, { glow: 0.3 });   // the line-colour strip inside
  }
  for (const [sz] of [[-1], [1]]) {   // the ends: a windscreen where there is a cab, a gangway to the next car otherwise
    const wg = new THREE.Group(); g.add(wg); wg.userData.normal = new THREE.Vector3(0, 0, sz); walls.push(wg);
    const z = sz * D / 2, cab = (f.cab === 'front' && sz < 0) || (f.cab === 'back' && sz > 0) || (V.kind === 'tram' && true) || V.kind === 'bus';
    const P = (x0, x1, y, h, col, o) => F.box(wg, x1 - x0, h, 0.1, (x0 + x1) / 2, y, z, col, o);
    if (cab) {
      P(-W / 2, W / 2, 0, 1.0, V.paint); P(-W / 2, W / 2, 1.0, 1.15, 0x9ad0f0, { opacity: 0.3, rough: 0.05 }); P(-W / 2, W / 2, 2.15, H - 2.15, V.paint);
      for (const lx of [-W / 2 + 0.4, W / 2 - 0.4]) F.box(wg, 0.3, 0.16, 0.05, lx, 0.6, z + sz * 0.06, sz < 0 ? 0xfff4d8 : 0xd23a2a, { glow: 0.9 });
      if (sz < 0) F.box(wg, W * 0.7, 0.22, 0.05, 0, 2.18, z - 0.06, 0x111111), F.box(wg, W * 0.5, 0.12, 0.02, 0, 2.23, z - 0.09, 0xf2a030, { glow: 0.9 });   // the destination blind
    } else {
      P(-W / 2, -0.45, 0, H, V.paint); P(0.45, W / 2, 0, H, V.paint); P(-0.45, 0.45, 2.0, H - 2.0, V.paint);
      F.box(wg, 1.3, 2.1, 0.5, 0, 0, z + sz * 0.3, 0x1a1a1a);                                      // the bellows to the next car
    }
  }
}

// ---------- outside ----------
const NAMES = new Map();
function nameSign(text, hex) {
  const k = text + hex; if (NAMES.has(k)) return NAMES.get(k);
  const cv = document.createElement('canvas'); cv.width = 512; cv.height = 96; const x = cv.getContext('2d');
  x.fillStyle = '#' + hex.toString(16).padStart(6, '0'); x.fillRect(0, 0, 512, 96); x.fillStyle = hex === 0xf2c230 ? '#111' : '#fff';
  x.font = 'bold 54px system-ui, sans-serif'; x.textAlign = 'center'; x.textBaseline = 'middle'; x.fillText(text, 256, 52);
  const t = new THREE.CanvasTexture(cv); t.colorSpace = THREE.SRGBColorSpace;
  const m = new THREE.MeshBasicMaterial({ map: t, toneMapped: false }); NAMES.set(k, m); return m;
}
const SPAN = 220;   // scenery repeats over this length
/** The world sliding past. Returns { group, ground, dark, update(t) → { stopped, leg, frac } }. */
export function makeScenery(plan, stops = []) {
  const V = plan.vehicle, out = V.outside, g = new THREE.Group(), movers = [], walls = [];   // movers: [object, baseZ, period]
  const add = (o, z, period = SPAN) => { movers.push([o, z, period]); return o; };
  const B = (w, h, d, x, y, z, col, o) => F.box(g, w, h, d, x, y, z, col, o);
  const rnd = (k, j = 0) => { let h = (k * 2654435761 + j * 40503) >>> 0; h ^= h >>> 15; h = Math.imul(h, 2246822519) >>> 0; return (h % 10000) / 10000; };
  let groundY = -1.25, groundCol = 0x5a7a4a, dark = false;
  if (out === 'rail' || out === 'tunnel') {
    groundY = out === 'tunnel' ? -1.3 : -1.45;
    B(4, 0.3, 600, 0, groundY - 0.05, 0, out === 'tunnel' ? 0x3a3a3c : 0x7a7468);
    for (const x of [-0.75, 0.75]) B(0.08, 0.14, 600, x, groundY + 0.25, 0, 0xa8aeb6, { metal: 0.7, rough: 0.3 });
    const sleepers = new THREE.InstancedMesh(new THREE.BoxGeometry(2.4, 0.12, 0.24), F.mat(out === 'tunnel' ? 0x4a4a4c : 0x5a4632), 400);
    sleepers.userData.step = 0.65; sleepers.position.y = groundY + 0.2; g.add(sleepers); movers.push([sleepers, 0, 0.65]);
    const m4 = new THREE.Matrix4(); for (let k = 0; k < 400; k++) sleepers.setMatrixAt(k, m4.makeTranslation(0, 0, -130 + k * 0.65));
  }
  if (out === 'tunnel') {
    dark = true; groundCol = 0x16181c;
    for (const sx of [-1, 1]) {   // the tunnel walls, each one cut away when it is between you and the car
      const wg = new THREE.Group(); wg.position.y = groundY; wg.userData.normal = new THREE.Vector3(sx, 0, 0); g.add(wg); walls.push(wg);
      F.box(wg, 0.4, 4.4, 600, sx * 2.6, 0, 0, 0x2e3034); F.box(wg, 0.3, 0.08, 600, sx * 2.35, 2.2, 0, 0x1a1a1a); F.box(wg, 0.3, 0.08, 600, sx * 2.35, 2.4, 0, 0x8a3a1a);
      for (let k = 0; k < 28; k++) { const l = F.box(wg, 0.1, 0.12, 1.4, sx * 2.38, 3.2, 0, 0xfff2c8, { basic: true }); add(l, -SPAN / 2 + k * SPAN / 28 + (sx > 0 ? 3 : 0)); }
    }
  } else if (out === 'rail') {
    for (let k = 0; k < 6; k++) { const p = new THREE.Group(); F.box(p, 0.25, 6.5, 0.25, 2.8, groundY, 0, 0x6a6e76, { metal: 0.5 }); F.box(p, 2.6, 0.12, 0.12, 1.6, groundY + 6, 0, 0x6a6e76); g.add(p); add(p, -SPAN / 2 + k * SPAN / 6); }
    B(0.03, 0.03, 600, 0, groundY + 5.6, 0, 0x2a2a2a);
    for (let k = 0; k < 40; k++) { const t = new THREE.Group(), sx = rnd(k, 1) < 0.5 ? -1 : 1, x = sx * (7 + rnd(k, 2) * 40); F.tree(t, x, 0, 1.2 + rnd(k, 3) * 1.6, k); t.position.y = groundY; g.add(t); add(t, -SPAN / 2 + rnd(k, 4) * SPAN); }
    for (let k = 0; k < 10; k++) { const h = new THREE.Group(), sx = rnd(k, 5) < 0.5 ? -1 : 1; F.box(h, 6, 4, 8, sx * (30 + rnd(k, 6) * 40), 0, 0, [0xe2c48a, 0xd8b478, 0xecdebe][k % 3]); F.box(h, 6.4, 0.3, 8.4, sx * (30 + rnd(k, 6) * 40), 4, 0, 0x9c4e38); h.position.y = groundY; g.add(h); add(h, -SPAN / 2 + rnd(k, 7) * SPAN); }
  } else if (out === 'street') {
    groundY = V.kind === 'bus' ? -0.8 : -1.0; groundCol = 0x6a8a5a;
    B(16, 0.05, 600, 0, groundY, 0, 0x3a3c42); for (const sx of [-1, 1]) B(4, 0.2, 600, sx * 10, groundY, 0, 0xb8b2a6);
    if (V.kind === 'tram') for (const x of [-0.72, 0.72]) B(0.1, 0.03, 600, x, groundY + 0.05, 0, 0x9aa0a8, { metal: 0.6 });
    for (let k = 0; k < 30; k++) add(B(0.15, 0.02, 3, V.kind === 'tram' ? 3.2 : -2.2, groundY + 0.05, 0, 0xf2f2ee, { noShadow: true }), -SPAN / 2 + k * SPAN / 30);
    for (let k = 0; k < 12; k++) for (const sx of [-1, 1]) { const l = new THREE.Group(); F.box(l, 0.15, 5, 0.15, sx * 8.6, 0, 0, 0x3a3e46); F.box(l, 1.2, 0.15, 0.3, sx * 8.1, 5, 0, 0x3a3e46); F.box(l, 0.4, 0.06, 0.25, sx * 7.7, 4.92, 0, 0xfff2c8, { glow: 0.6 }); l.position.y = groundY; g.add(l); add(l, -SPAN / 2 + k * SPAN / 12 + (sx > 0 ? 9 : 0)); }
    for (let k = 0; k < 26; k++) for (const sx of [-1, 1]) {   // a terrace of shops and flats along each side
      const h = new THREE.Group(), tall = 8 + rnd(k, sx + 3) * 14, col = [0xe2c48a, 0xd8b478, 0xecdebe, 0xceac7a, 0xe4d0a0, 0xc6a474][(k + (sx > 0 ? 3 : 0)) % 6];
      F.box(h, 8, tall, 8.2, sx * 16.5, 0, 0, col); F.box(h, 0.1, 2.6, 7, sx * 12.45, 0.2, 0, 0x2a3a4a, { opacity: 0.8 }); F.box(h, 0.8, 0.15, 7.4, sx * 12.2, 3, 0, [0xd23a2a, 0x2e6da4, 0x3c9646, 0xe8c040][k % 4]);
      for (let fy = 4.5; fy < tall - 1; fy += 3) for (const fz of [-2.5, 0, 2.5]) F.box(h, 0.05, 1.4, 1, sx * 12.48, fy, fz, 0x2a3550);
      h.position.y = groundY; g.add(h); add(h, -SPAN / 2 + k * SPAN / 26);
    }
  } else if (out === 'water') {
    groundY = -1.0; groundCol = 0x2f6aa8;
    for (let k = 0; k < 40; k++) add(B(0.6 + rnd(k) * 1.4, 0.02, 0.15, (rnd(k, 1) - 0.5) * 40, groundY + 0.02, 0, 0xdfe9f2, { opacity: 0.6, noShadow: true }), -SPAN / 2 + rnd(k, 2) * SPAN);
    for (const sx of [-1, 1]) { B(6, 3, 600, sx * 48, groundY - 1, 0, 0x8e8a80); for (let k = 0; k < 14; k++) { const h = new THREE.Group(), tall = 10 + rnd(k, sx + 9) * 16; F.box(h, 10, tall, 14, sx * 58, 0, 0, [0xe2c48a, 0xd8b478, 0xecdebe, 0xceac7a][k % 4]); F.box(h, 10.4, 2, 14.4, sx * 58, tall, 0, 0x84383a); h.position.y = groundY + 2; g.add(h); add(h, -SPAN / 2 + k * SPAN / 14); } }
  }
  // The stop: a platform (or shelter, or pontoon) that slides in, waits alongside, and slides away.
  const stop = new THREE.Group(), side = V.kind === 'bus' || V.kind === 'tram' ? 1 : V.kind === 'ferry' ? -1 : 1, sign = { mesh: null };
  const signHex = V.kind === 'subway' ? V.trim : V.kind === 'bus' ? 0x1e63b5 : V.kind === 'tram' ? 0xf2c230 : V.kind === 'ferry' ? 0x1fa8c8 : 0x2e6e4a;
  if (V.kind === 'subway' || V.kind === 'train' || V.kind === 'hev') {
    const len = V.kind === 'subway' ? 80 : 120, px = side * (plan.W / 2 + 1.7);
    F.box(stop, 3.2, -groundY, len, px, groundY, 0, V.kind === 'subway' ? 0xd8d2c4 : 0xb9aa8c); F.box(stop, 0.3, 0.02, len, px - side * 1.4, -0.02, 0, 0xf2c230);
    if (V.kind === 'subway') { F.box(stop, 0.3, 4.5, len, px + side * 1.8, groundY, 0, 0xe8e2d2); for (let z = -len / 2 + 6; z < len / 2; z += 12) F.box(stop, 0.4, 0.3, 3, px, 3.2, z, 0xfff6e0, { basic: true }); }
    else { F.box(stop, 3.4, 0.15, len * 0.5, px, 3.4, 0, 0x5a5e66); for (let z = -len / 4; z <= len / 4; z += 10) F.box(stop, 0.14, 3.4, 0.14, px + side * 0.8, 0, z, 0x3a3e46); }
    for (const z of [-20, 0, 20]) { const s = new THREE.Mesh(new THREE.PlaneGeometry(3.6, 0.68), nameSign('—', signHex)); s.position.set(px + side * (V.kind === 'subway' ? 1.62 : 0), 2.4, z); s.rotation.y = -side * PI / 2; stop.add(s); (sign.list ||= []).push(s); }
    for (let k = 0; k < 7; k++) for (const s of F.bench(stop, px + side * 0.6, -len / 3 + k * len / 9, -side * PI / 2, 1.6)) void s;
  } else if (V.kind === 'tram' || V.kind === 'bus') {
    const px = 9.5;
    F.box(stop, 1.6, 0.12, 4.6, px, 2.5, 0, 0x8a8f98); F.box(stop, 0.06, 2.2, 4.4, px + 0.7, 0.3, 0, 0x9ad0f0, { opacity: 0.4 });
    for (const s of F.bench(stop, px + 0.3, 0, -PI / 2, 3)) void s;
    const s = new THREE.Mesh(new THREE.PlaneGeometry(3.2, 0.6), nameSign('—', signHex)); s.position.set(px - 0.75, 2.9, 0); s.rotation.y = -PI / 2; stop.add(s); sign.list = [s];
    stop.position.y = groundY + 0.2;
  } else if (V.kind === 'ferry') {
    const px = -(plan.W / 2 + 3);
    F.box(stop, 5, 0.7, 16, px, groundY - 0.4, 0, 0x4a5058); F.box(stop, 5.2, 0.12, 16.2, px, groundY + 0.3, 0, 0x8a6a4a); F.box(stop, 3, 2.4, 3.6, px - 0.5, groundY + 0.42, -4, 0x1fa8c8);
    const s = new THREE.Mesh(new THREE.PlaneGeometry(3.2, 0.6), nameSign('—', signHex)); s.position.set(px + 1.02, groundY + 2.2, -4); s.rotation.y = PI / 2; stop.add(s); sign.list = [s];
  }
  g.add(stop);
  // The run: cruise, slow down, stand at the stop, pull away. Distances come from integrating that speed.
  const v = V.speed, CRUISE = 26, BRAKE = 5, DWELL = 9, ACC = 5, CYCLE = CRUISE + BRAKE + DWELL + ACC;
  const dist = tc => {   // distance covered in a cycle up to time tc
    if (tc < ACC) return v * tc * tc / (2 * ACC);
    let s = v * ACC / 2; tc -= ACC;
    if (tc < CRUISE) return s + v * tc;
    s += v * CRUISE; tc -= CRUISE;
    if (tc < BRAKE) return s + v * tc - v * tc * tc / (2 * BRAKE);
    return s + v * BRAKE / 2;
  };
  const LEG = dist(CYCLE - DWELL);
  let lastLeg = -1;
  const update = t => {
    const leg = Math.floor(t / CYCLE), tc = t - leg * CYCLE, travelled = leg * LEG + Math.min(dist(tc), LEG);
    for (const [o, z0, period] of movers) {
      if (o.isInstancedMesh) { o.position.z = travelled % period; continue; }
      const z = ((z0 + travelled) % period + period * 1.5) % period - period / 2; o.position.z = z;
    }
    // This leg's stop sits LEG ahead of where the leg began; it comes alongside as the leg ends.
    const ahead = Math.min(dist(tc), LEG) - LEG;   // ≤ 0, reaching 0 at the stop
    stop.position.z = tc >= CYCLE - DWELL ? 0 : ahead;
    stop.visible = Math.abs(stop.position.z) < 160;
    if (leg !== lastLeg && stops.length) {
      lastLeg = leg; const name = stops[(leg + 1) % stops.length];
      const m = nameSign(name, signHex); for (const s of sign.list || []) s.material = m;
    }
    const stopped = tc >= CYCLE - DWELL - ACC && tc < CYCLE - ACC + ACC && tc >= CYCLE - DWELL ? true : false;
    const speed = tc < ACC ? v * tc / ACC : tc < ACC + CRUISE ? v : tc < ACC + CRUISE + BRAKE ? v * (1 - (tc - ACC - CRUISE) / BRAKE) : 0;
    return { stopped, speed, leg, next: stops.length ? stops[(leg + 1) % stops.length] : null, eta: Math.max(0, CYCLE - DWELL - tc) };
  };
  return { group: g, groundY, groundCol, dark, update, walls };
}
