// People indoors: jointed figures (pelvis, torso, head with hair, two-part arms and legs with hands and shoes),
// dressed by who they are and what they do here, posed for what they are doing — typing at a desk, cooking,
// serving at a counter, eating, writing in class, asleep in bed, praying, running on a treadmill — and animated.
import * as THREE from 'three';
import { mat } from './furniture.js';
import { VEHICLES } from './vehicles.js';

const G = {
  torso: new THREE.CylinderGeometry(0.17, 0.15, 0.52, 12).translate(0, 0.27, 0),
  chest: new THREE.SphereGeometry(0.17, 12, 8).scale(1.05, 0.55, 0.75).translate(0, 0.5, 0),
  hips: new THREE.CylinderGeometry(0.15, 0.16, 0.16, 12).translate(0, -0.02, 0),
  skirt: new THREE.CylinderGeometry(0.16, 0.27, 0.42, 14).translate(0, -0.18, 0),
  upper: new THREE.CapsuleGeometry(0.052, 0.24, 4, 8).translate(0, -0.15, 0),
  fore: new THREE.CapsuleGeometry(0.045, 0.22, 4, 8).translate(0, -0.14, 0),
  hand: new THREE.SphereGeometry(0.048, 8, 6).scale(0.8, 1.2, 0.6).translate(0, -0.3, 0),
  thigh: new THREE.CapsuleGeometry(0.07, 0.32, 4, 8).translate(0, -0.21, 0),
  shin: new THREE.CapsuleGeometry(0.058, 0.32, 4, 8).translate(0, -0.2, 0),
  shoe: new THREE.BoxGeometry(0.1, 0.07, 0.24).translate(0, -0.42, 0.05),
  neck: new THREE.CylinderGeometry(0.05, 0.055, 0.1, 8).translate(0, 0.05, 0),
  head: new THREE.SphereGeometry(0.115, 16, 12).scale(0.9, 1.08, 0.98).translate(0, 0.19, 0),
  nose: new THREE.ConeGeometry(0.02, 0.05, 6).rotateX(Math.PI / 2).translate(0, 0.18, 0.115),
  eye: new THREE.SphereGeometry(0.014, 6, 4),
  hairShort: new THREE.SphereGeometry(0.122, 14, 8, 0, Math.PI * 2, 0, Math.PI * 0.52).scale(0.92, 1.0, 1.02).translate(0, 0.205, -0.008),
  hairLong: new THREE.BoxGeometry(0.22, 0.26, 0.08).translate(0, 0.12, -0.08),
  bun: new THREE.SphereGeometry(0.055, 8, 6).translate(0, 0.27, -0.1),
  coat: new THREE.CylinderGeometry(0.19, 0.24, 0.85, 12, 1, true).translate(0, 0.13, 0),
  tie: new THREE.BoxGeometry(0.04, 0.26, 0.02).translate(0, 0.38, 0.155),
  vest: new THREE.CylinderGeometry(0.18, 0.165, 0.34, 12, 1, true).translate(0, 0.38, 0),
  hat: new THREE.CylinderGeometry(0.1, 0.12, 0.16, 12).translate(0, 0.36, 0),
};

const hash = (id, k) => { let h = (id * 2654435761 + k * 40503) >>> 0; h ^= h >>> 15; h = Math.imul(h, 2246822519) >>> 0; h ^= h >>> 13; return (h % 10000) / 10000; };
const pick = (arr, r) => arr[Math.floor(r * arr.length) % arr.length];
const SKIN = [0xf1c8a4, 0xe0ac84, 0xc68a60, 0x9a6440, 0x6e4428, 0xf5d5b8];
const HAIR = [0x2a1a10, 0x4a2e1a, 0x7a4e2a, 0xc8a050, 0x1a1a1a, 0x8a3a1a, 0xd8c890];
const SHIRT = [0x3c64b4, 0xd23a2a, 0x3c9646, 0xe8e2d0, 0x6a4a8a, 0xd8a040, 0x2a8a8a, 0xffffff, 0x8a2a4a, 0x5a7a9a, 0xe87a5a, 0x2a2a2a];
const LEGS = [0x2a3a5a, 0x1a1a1a, 0x5a4a3a, 0x3a3a3a, 0x6a6a72, 0x8a7a5a, 0x2a4a3a];
const SKIRT = [0x7a2a3a, 0x2a3a6a, 0x3a3a3a, 0x8a6a3a, 0x5a2a6a];

/** What someone wears at work here: role → { shirt, legs, coat, vest, hat, tie }. */
function uniform(role, zone, title = '') {
  const t = title.toLowerCase();
  if (/ceo|cfo|cto|coo|chief|director|vp|head|president|mayor|manager|partner/.test(t)) return { shirt: 0xf2f2f2, legs: 0x23262e, jacket: 0x23262e, tie: 0x8a1a2a };
  if (role === 'hospital') return /doctor|surgeon/.test(t) || zone === 'surgery' ? { shirt: 0x5ab8a8, legs: 0x5ab8a8, coat: 0xf8f8f8 } : { shirt: 0x5a8ad8, legs: 0x5a8ad8 };
  if (VEHICLES.has(role)) return { shirt: 0x24324e, legs: 0x24324e, jacket: 0x24324e, tie: 0xd23a2a, hat: 0x24324e };
  if (role === 'police' || role === 'jail') return { shirt: 0x1e2a4a, legs: 0x1e2a4a, hat: 0x1e2a4a };
  if (role === 'fire') return { shirt: 0xc89a4a, legs: 0xc89a4a, vest: 0xe8e040 };
  if (role === 'court') return { shirt: 0x111111, legs: 0x111111, coat: 0x111111 };
  if (role === 'chapel') return { shirt: 0x111111, legs: 0x111111, coat: 0x1a1a1a };
  if (zone === 'kitchen') return { shirt: 0xf8f8f8, legs: 0x2a2a2a, hat: 0xf8f8f8 };
  if (zone === 'lab' || zone === 'surgery') return { coat: 0xf8f8f8 };
  if (['assembly', 'workshop', 'press', 'garage', 'sorting', 'turbines', 'tanks', 'site', 'storage', 'packing'].includes(zone)) return { shirt: 0x2a4a7a, legs: 0x2a4a7a, vest: 0xf27a1a, hat: zone === 'site' || zone === 'assembly' ? 0xf2c230 : null };
  if (['bank_hall', 'trading', 'exec', 'courtroom', 'council'].includes(zone)) return { shirt: 0xf2f2f2, legs: 0x2a2e3a, jacket: 0x2a2e3a, tie: 0x2a4a8a };
  if (['cafe_bar', 'bar', 'dining'].includes(zone)) return { shirt: 0x1a1a1a, legs: 0x1a1a1a, vest: 0x8a2a2a };
  if (['shop', 'checkout'].includes(zone)) return { shirt: 0x2e8a57 };
  return null;
}

/** A figure for this person; its `pose(t, kind)` sets the joints each frame. */
export function makePerson(a, role, spot) {
  const r = k => hash(a.id, k), female = a.gender === 'female', age = a.age ?? 35, kid = age < 14, old = age > 66;
  const working = a.works_here && /work|lab/.test(a.activity || '');
  const u = working ? uniform(role, spot?.zone, a.title || '') : null;
  const skin = pick(SKIN, r(1)), hairC = old ? (r(9) < 0.5 ? 0xd8d8d0 : 0x9a9a94) : pick(HAIR, r(2));
  const shirt = u?.shirt ?? pick(SHIRT, r(3)), legsC = u?.legs ?? pick(LEGS, r(4)), skirt = !u && female && !kid && r(5) < 0.45;
  const M = c => mat(c, { rough: 0.85 });
  const root = new THREE.Group(), body = new THREE.Group(); root.add(body);
  const pelvis = new THREE.Group(); pelvis.position.y = 0.94; body.add(pelvis);
  const part = (geo, c, parent, x = 0, y = 0, z = 0) => { const m = new THREE.Mesh(geo, M(c)); m.position.set(x, y, z); m.castShadow = true; m.userData.person = a.id; parent.add(m); return m; };
  const chest = new THREE.Group(); pelvis.add(chest);
  part(G.torso, u?.jacket ?? shirt, chest); part(G.chest, u?.jacket ?? shirt, chest); part(G.hips, legsC, pelvis);
  if (u?.tie) { part(G.tie, u.shirt, chest).scale.set(2.2, 1, 1); part(G.tie, u.tie, chest).position.z = 0.012; }
  if (u?.vest) part(G.vest, u.vest, chest).material = mat(u.vest, { rough: 0.6 });
  if (u?.coat) { const c = part(G.coat, u.coat, chest); c.material = new THREE.MeshStandardMaterial({ color: u.coat, side: THREE.DoubleSide, roughness: 0.8 }); }
  if (skirt) part(G.skirt, pick(SKIRT, r(6)), pelvis);
  const neck = new THREE.Group(); neck.position.y = 0.6; chest.add(neck);
  part(G.neck, skin, neck); part(G.head, skin, neck); part(G.nose, skin, neck);
  for (const sx of [-0.042, 0.042]) part(G.eye, 0x1a1a1a, neck, sx, 0.21, 0.098);
  const longHair = female ? r(7) < 0.75 : r(7) < 0.05;
  if (u?.hat) part(G.hat, u.hat, neck); else if (!(old && !female && r(8) < 0.5)) part(G.hairShort, hairC, neck);
  if (longHair && !u?.hat) { if (r(10) < 0.3) part(G.bun, hairC, neck); else part(G.hairLong, hairC, neck).scale.set(1, kid ? 0.8 : 1 + r(11) * 0.6, 1); }
  const arm = side => {
    const sh = new THREE.Group(); sh.position.set(side * 0.215, 0.52, 0); chest.add(sh);
    part(G.upper, u?.jacket ?? u?.coat ?? shirt, sh);
    const el = new THREE.Group(); el.position.y = -0.29; sh.add(el);
    part(G.fore, u?.coat ?? (r(12) < 0.4 && !u?.jacket ? skin : (u?.jacket ?? shirt)), el); part(G.hand, skin, el);
    return { sh, el };
  };
  const leg = side => {
    const hp = new THREE.Group(); hp.position.set(side * 0.09, -0.04, 0); pelvis.add(hp);
    part(G.thigh, skirt ? skin : legsC, hp);
    const kn = new THREE.Group(); kn.position.y = -0.43; hp.add(kn);
    part(G.shin, skirt ? skin : legsC, kn); part(G.shoe, pick([0x1a1a1a, 0x4a2e1a, 0xf2f2f2, 0x8a2a2a], r(13)), kn);
    return { hp, kn };
  };
  const L = { arm: [arm(-1), arm(1)], leg: [leg(-1), leg(1)], pelvis, chest, neck, body };
  const s = (kid ? 0.62 + age / 40 : 1) * (female ? 0.95 : 1.02) * (0.96 + r(14) * 0.08);
  root.scale.setScalar(s); if (kid) neck.scale.setScalar(1.2);
  const phase = r(15) * 10, pace = old ? 0.7 : 1;

  /** Set the joints for a pose at time t (seconds). */
  root.pose = (t, kind, seatY = 0) => {
    const T = t + phase, [la, ra] = L.arm, [ll, rl] = L.leg;
    for (const j of [la.sh, ra.sh, la.el, ra.el, ll.hp, rl.hp, ll.kn, rl.kn]) j.rotation.set(0, 0, 0);
    body.rotation.set(0, 0, 0); body.position.set(0, 0, 0); pelvis.position.y = 0.94; chest.rotation.set(old ? 0.18 : 0, 0, 0); neck.rotation.set(0, 0, 0);
    la.sh.rotation.z = -0.08; ra.sh.rotation.z = 0.08;
    const sit = () => { pelvis.position.y = seatY / s + 0.06; for (const l of [ll, rl]) { l.hp.rotation.x = -1.5; l.kn.rotation.x = 1.45; } };
    switch (kind) {
      case 'walk': case 'run': {
        const sp = (kind === 'run' ? 11 : 6.5) * pace, sw = kind === 'run' ? 0.85 : 0.5 * (old ? 0.6 : 1);
        const p = Math.sin(T * sp); ll.hp.rotation.x = p * sw; rl.hp.rotation.x = -p * sw;
        ll.kn.rotation.x = Math.max(0, -Math.cos(T * sp)) * sw * 1.6; rl.kn.rotation.x = Math.max(0, Math.cos(T * sp)) * sw * 1.6;
        la.sh.rotation.x = -p * sw * 0.8; ra.sh.rotation.x = p * sw * 0.8; la.el.rotation.x = ra.el.rotation.x = kind === 'run' ? -1.3 : -0.25;
        pelvis.position.y = 0.94 + Math.abs(Math.cos(T * sp)) * (kind === 'run' ? 0.06 : 0.025); if (kind === 'run') chest.rotation.x = 0.15;
        if (seatY) body.position.y = seatY / s; break;
      }
      case 'type': sit(); chest.rotation.x = 0.08; for (const [k, a2] of [[0, la], [1, ra]]) { a2.sh.rotation.x = -0.55; a2.sh.rotation.z = (k ? -1 : 1) * 0.25; a2.el.rotation.x = -1.05 + Math.sin(T * 14 + k * 2) * 0.06; } neck.rotation.x = 0.1 + Math.sin(T * 0.4) * 0.05; neck.rotation.y = Math.sin(T * 0.3) * 0.15; break;
      case 'write': sit(); chest.rotation.x = 0.28; ra.sh.rotation.x = -0.6; ra.el.rotation.x = -1.1 + Math.sin(T * 6) * 0.08; ra.sh.rotation.z = -0.2; la.sh.rotation.x = -0.5; la.el.rotation.x = -1.2; la.sh.rotation.z = 0.3; neck.rotation.x = 0.35; break;
      case 'eat': { sit(); const up = (Math.sin(T * 1.6) + 1) / 2; ra.sh.rotation.x = -0.4 - up * 0.6; ra.el.rotation.x = -1.0 - up * 1.0; ra.sh.rotation.z = -0.15; la.sh.rotation.x = -0.5; la.el.rotation.x = -1.0; chest.rotation.x = 0.12; break; }
      case 'sit': sit(); la.sh.rotation.x = ra.sh.rotation.x = -0.35; la.el.rotation.x = ra.el.rotation.x = -0.9; neck.rotation.y = Math.sin(T * 0.5) * 0.35; chest.rotation.x = -0.05; break;
      case 'pray': sit(); chest.rotation.x = 0.15; neck.rotation.x = 0.4; for (const [k, a2] of [[0, la], [1, ra]]) { a2.sh.rotation.x = -0.75; a2.sh.rotation.z = (k ? -1 : 1) * 0.45; a2.el.rotation.x = -1.35; a2.el.rotation.z = (k ? 1 : -1) * 0.5; } break;
      case 'lift': sit(); { const up = (Math.sin(T * 2) + 1) / 2; for (const a2 of [la, ra]) { a2.sh.rotation.x = -1.4 - up * 1.4; a2.el.rotation.x = -0.4 - (1 - up) * 1.2; } } break;
      case 'lie': body.rotation.x = -Math.PI / 2; body.position.set(0, seatY / s + 0.13, 0.95); la.sh.rotation.z = -0.12; ra.sh.rotation.z = 0.12; ll.hp.rotation.z = 0.04; rl.hp.rotation.z = -0.04; chest.rotation.x = Math.sin(T * 1.1) * 0.02; neck.rotation.y = 0.35; break;
      case 'bathe': sit(); body.position.y = -0.45; la.sh.rotation.z = -0.5; ra.sh.rotation.z = 0.5; neck.rotation.y = Math.sin(T * 0.4) * 0.4; break;
      case 'cook': case 'serve': { const k = kind === 'cook' ? 3 : 2.2; la.sh.rotation.x = -0.65 + Math.sin(T * k) * 0.15; ra.sh.rotation.x = -0.75 + Math.sin(T * k + 1.8) * 0.2; la.el.rotation.x = -0.9; ra.el.rotation.x = -0.8 + Math.sin(T * k * 1.5) * 0.25; chest.rotation.x = 0.12; neck.rotation.x = 0.3; neck.rotation.y = Math.sin(T * 0.6) * 0.2; ll.hp.rotation.x = 0.02; break; }
      case 'talk': { ra.sh.rotation.x = -0.5 + Math.sin(T * 2.4) * 0.35; ra.el.rotation.x = -0.9 + Math.sin(T * 3.1) * 0.3; ra.sh.rotation.z = -0.25; la.sh.rotation.x = -0.15; neck.rotation.y = Math.sin(T * 0.8) * 0.3; neck.rotation.x = Math.sin(T * 2.6) * 0.05; break; }
      case 'browse': { const reach = Math.max(0, Math.sin(T * 0.7)); ra.sh.rotation.x = -reach * 1.3; ra.el.rotation.x = -0.2; neck.rotation.y = Math.sin(T * 0.5) * 0.5; neck.rotation.x = -0.1 + reach * 0.15; la.sh.rotation.x = -0.4; la.el.rotation.x = -1.2; break; }
      case 'throw': { const w2 = (Math.sin(T * 1.5) + 1) / 2; ra.sh.rotation.x = -1.6 - w2 * 0.8; ra.el.rotation.x = -1.6 + w2 * 1.4; ll.hp.rotation.x = -0.2; break; }
      case 'mourn': neck.rotation.x = 0.55; chest.rotation.x = 0.12; la.sh.rotation.x = ra.sh.rotation.x = -0.4; la.sh.rotation.z = 0.35; ra.sh.rotation.z = -0.35; la.el.rotation.x = ra.el.rotation.x = -0.9; break;
      case 'look': for (const [k, a2] of [[0, la], [1, ra]]) { a2.sh.rotation.x = 0.35; a2.sh.rotation.z = (k ? -1 : 1) * 0.15; a2.el.rotation.x = -0.6; } neck.rotation.x = -0.05 + Math.sin(T * 0.3) * 0.1; neck.rotation.y = Math.sin(T * 0.25) * 0.3; break;
      default: { la.sh.rotation.x = Math.sin(T * 0.9) * 0.05; ra.sh.rotation.x = -Math.sin(T * 0.9) * 0.05; neck.rotation.y = Math.sin(T * 0.35) * 0.4; chest.rotation.y = Math.sin(T * 0.5) * 0.04; }
    }
  };
  root.userData.person = a.id;
  return root;
}

/** How someone is posed at a spot: their activity first, then what the spot is for. */
export function poseFor(a, spot) {
  const act = a.activity || '', doing = a.doing || '';
  if (a.status === 'asleep' || act === 'sleeping' || doing === 'asleep') return spot.pose === 'lie' ? 'lie' : 'sit';
  if (spot.use === 'roam') return 'walk';
  if (a.busy) return spot.pose === 'sit' || spot.pose === 'eat' || spot.pose === 'type' ? 'sit' : 'talk';
  if (act === 'eating' && ['eat', 'sit', 'type'].includes(spot.pose)) return 'eat';
  return spot.pose || 'stand';
}

/** Which spots suit someone, best first, given their activity and whether they work here. */
export function wants(a, role) {
  const act = a.activity || '';
  if (VEHICLES.has(role)) return a.works_here ? (a.crew === 'driver' ? ['drive', 'work', 'stand'] : ['work', 'stand', 'seat']) : a.standing ? ['stand', 'seat'] : ['seat', 'stand'];
  if (a.status === 'asleep' || act === 'sleeping') return ['bed', 'rest', 'patient', 'wait'];
  if (act === 'recovering') return ['bed', 'patient', 'rest', 'wait'];
  if (a.works_here && (act === 'working' || act === 'researching')) {
    if (role === 'school' || role === 'university') return ['teach', 'work', 'meet'];
    if (act === 'researching') return ['lab', 'work'];
    return ['work', 'lab', 'teach', 'meet'];
  }
  if (act === 'researching') return ['lab', 'work', 'class'];
  if (act === 'studying') return ['class', 'seat', 'meet', 'work'];
  if (act === 'eating') return ['eat', 'seat', 'rest'];
  if (act === 'shopping') return ['shop', 'customer', 'look', 'roam'];
  if (act === 'playing') return ['play', 'exercise', 'roam'];
  if (act === 'socializing' || a.busy) return ['eat', 'rest', 'meet', 'seat', 'visit', 'roam'];
  if (act === 'strolling') return ['roam', 'look'];
  if (act === 'resting') return ['rest', 'seat', 'pray', 'wait', 'bed', 'eat'];
  if (role === 'chapel') return ['pray'];
  return ['customer', 'wait', 'visit', 'rest', 'seat', 'roam'];
}
