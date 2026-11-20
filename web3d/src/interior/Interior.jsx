import { useEffect, useMemo, useRef, useState } from 'react';
import * as THREE from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { mergeGeometries } from 'three/examples/jsm/utils/BufferGeometryUtils.js';
import { planFor, buildFloor, STOREY } from './plans.js';
import { makePerson, poseFor, wants } from './people.js';
import { makeScenery } from './vehicles.js';
import { useWorld } from '../ui/bits.jsx';

const hash = (id, k) => { let h = (id * 2654435761 + k * 40503) >>> 0; h ^= h >>> 15; h = Math.imul(h, 2246822519) >>> 0; return (h % 10000) / 10000; };

/** Merge a floor's furniture into one mesh per material (walls stay separate so they can be cut away). */
function bake(group) {
  group.updateMatrixWorld(true);
  const byMat = new Map(), drop = [];
  group.traverse(o => {
    if (!o.isMesh || o.parent?.userData?.normal) return;
    const g = o.geometry.clone().applyMatrix4(o.matrixWorld);
    for (const k of Object.keys(g.attributes)) if (!['position', 'normal', 'uv'].includes(k)) g.deleteAttribute(k);
    if (!g.index) return;
    (byMat.get(o.material) || byMat.set(o.material, []).get(o.material)).push(g); drop.push(o);
  });
  for (const o of drop) o.parent.remove(o);
  for (const [m, geos] of byMat) { const merged = mergeGeometries(geos); if (!merged) continue; const mesh = new THREE.Mesh(merged, m); mesh.castShadow = mesh.receiveShadow = true; group.add(mesh); }
  // empty helper groups left behind are harmless
}

/** Who goes where: each person gets a spot on some floor that suits what they are doing. */
function assign(people, floors, role, staffRank, plan) {
  const taken = new Set(), out = new Map(), top = floors.length - 1;
  const order = [...people].sort((a, b) => (staffRank.get(b.id) ?? -1) - (staffRank.get(a.id) ?? -1) || a.id - b.id);
  for (const a of order) {
    const uses = wants(a, role), rank = staffRank.get(a.id);
    // Which floors to try first: bosses up top, residents on their own floor, visitors on the ground.
    let pref;
    if (plan.vehicle) pref = [uses[0] === 'drive' ? 0 : Math.floor(hash(a.id, 5) * floors.length)];
    else if (role === 'home' || role === 'hotel') pref = [Math.floor(hash(a.id, 3) * floors.length)];
    else if (rank != null && rank >= 4) pref = [top];
    else if (a.works_here) pref = [Math.floor(hash(a.id, 4) * floors.length)];
    else pref = [0];
    const fl = [...pref, ...floors.map((_, i) => i).filter(i => !pref.includes(i))];
    let got = null;
    for (const u of uses) {
      for (const fi of fl) {
        const free = floors[fi].spots.map((s, i) => [s, i]).filter(([s, i]) => s.use === u && !taken.has(fi + ':' + i));
        if (!free.length) continue;
        const [s, i] = free[Math.floor(hash(a.id, 7 + fi) * free.length)];
        if (u !== 'roam') taken.add(fi + ':' + i);
        got = { fi, s }; break;
      }
      if (got) break;
    }
    if (!got) { const fi = fl[0], f = floors[fi]; got = { fi, s: { x: (hash(a.id, 9) - 0.5) * (plan.W - 3), z: (hash(a.id, 10) - 0.5) * (plan.D - 3), rot: hash(a.id, 11) * 6, pose: 'stand', use: 'roam', y: 0 } }; f.extraRoam = true; }
    out.set(a.id, got);
  }
  return out;
}

/** Walk inside a building: every floor furnished for what it is, everyone here at their place, doing their thing. */
export default function Interior({ d, role, stops }) {
  const w = useWorld();
  const host = useRef(null), labels = useRef(null), st = useRef(null), ride = useRef(null);
  const [floor, setFloor] = useState(0), [hover, setHover] = useState(null), [counts, setCounts] = useState([]);
  const plan = useMemo(() => planFor(role, d), [d.id, role]);   // fixed per place: floors don't jump as people come and go
  const hour = d.hour ?? 12, night = hour < 6.5 || hour > 19.5;

  // The scene: built once per place.
  useEffect(() => {
    const el = host.current, R = new THREE.WebGLRenderer({ antialias: true });
    R.setPixelRatio(Math.min(2, window.devicePixelRatio)); R.shadowMap.enabled = true; R.shadowMap.type = THREE.PCFSoftShadowMap;
    R.outputColorSpace = THREE.SRGBColorSpace; R.toneMapping = THREE.ACESFilmicToneMapping; R.toneMappingExposure = 1.05;
    el.appendChild(R.domElement);
    const scene = new THREE.Scene(); scene.background = new THREE.Color(0xbfd8ec); scene.fog = new THREE.Fog(0xbfd8ec, 80, 200);
    const cam = new THREE.PerspectiveCamera(40, 1, 0.1, 500);
    const span = Math.max(plan.W, plan.D), yOf = fi => (plan.vehicle ? 0 : fi * STOREY);
    if (plan.vehicle) cam.position.set(Math.max(6, plan.W * 1.6), 6.5, plan.D * 0.45); else cam.position.set(span * 0.55, span * 0.75, span * 0.85);
    const ctl = new OrbitControls(cam, R.domElement); Object.assign(ctl, { enableDamping: true, maxPolarAngle: Math.PI * 0.47, minDistance: 4, maxDistance: span * 2.4, target: new THREE.Vector3(0, 0, 0) });
    const hemi = new THREE.HemisphereLight(0xffffff, 0x8a7a60, 1.0); scene.add(hemi);
    const sun = new THREE.DirectionalLight(0xfff2dc, 1.6); sun.position.set(span * 0.4, span * 1.2, span * 0.6); sun.castShadow = true;
    sun.shadow.mapSize.set(2048, 2048); Object.assign(sun.shadow.camera, { left: -span * 0.7, right: span * 0.7, top: span * 0.7, bottom: -span * 0.7, near: 1, far: span * 4 }); sun.shadow.bias = -0.0005; sun.shadow.normalBias = 0.02;
    scene.add(sun, sun.target);
    // The street outside.
    const ground = new THREE.Mesh(new THREE.PlaneGeometry(400, 400), new THREE.MeshStandardMaterial({ color: 0x6a8a5a, roughness: 1 })); ground.rotation.x = -Math.PI / 2; ground.position.y = -0.26; ground.receiveShadow = true; scene.add(ground);
    const floors = plan.floors.map((f, fi) => { const b = buildFloor(plan, f, fi, false); bake(b.group); b.group.position.y = yOf(fi); scene.add(b.group); return { ...b, name: f.name, people: new Map() }; });
    // A vehicle: the world outside slides past and the stops come and go.
    const sc = plan.vehicle ? makeScenery(plan, stops || []) : null;
    if (sc) { scene.add(sc.group); ground.position.y = sc.groundY - 0.02; ground.material.color.set(sc.groundCol); ground.userData.col = sc.groundCol; }
    const ray = new THREE.Raycaster(), mouse = new THREE.Vector2();
    const s = st.current = { R, scene, cam, ctl, sun, hemi, ground, floors, cur: 0, people: new Map(), ray, mouse, t0: performance.now(), aim: 0, sc };
    let said = '';
    const resize = () => { const r = el.getBoundingClientRect(); R.setSize(r.width, r.height); cam.aspect = r.width / Math.max(1, r.height); cam.updateProjectionMatrix(); };
    resize(); const ro = new ResizeObserver(resize); ro.observe(el);
    const v = new THREE.Vector3(), dir = new THREE.Vector3();
    let raf;
    const loop = () => {
      raf = requestAnimationFrame(loop);
      const t = (performance.now() - s.t0) / 1000, cur = s.cur, y = yOf(cur);
      if (sc) {
        const j = sc.update(t), text = j.stopped ? `stopped at ${j.next || 'the stop'} · doors open` : j.next ? `next stop: ${j.next} · ${Math.round(j.eta)} s · ${Math.round(j.speed * 3.6)} km/h` : `${Math.round(j.speed * 3.6)} km/h`;
        if (text !== said && ride.current) { said = text; ride.current.textContent = text; }
      }
      // Glide up or down to the floor being shown.
      const dy = (y - ctl.target.y) * 0.12; ctl.target.y += dy; cam.position.y += dy;
      sun.target.position.set(ctl.target.x, y, ctl.target.z); sun.position.set(ctl.target.x + span * 0.4, y + span * 1.2, ctl.target.z + span * 0.6);
      floors.forEach((f, i) => { f.group.visible = i === cur; });
      // Cut away the outer walls facing the camera, so you can see in.
      dir.subVectors(cam.position, ctl.target).setY(0).normalize();
      for (const wg of sc ? [...floors[cur].walls, ...sc.walls] : floors[cur].walls) { const facing = wg.userData.normal.dot(dir) > 0.25; wg.scale.y += ((facing ? 0.1 : 1) - wg.scale.y) * 0.2; }
      // Move and pose everyone on this floor.
      for (const p of s.people.values()) {
        if (p.fi !== cur) { p.fig.visible = false; if (p.tag) p.tag.style.display = 'none'; continue; }
        p.fig.visible = true;
        if (p.walk) {
          const W = p.walk;
          if (W.wait > 0) { W.wait -= 1 / 60; p.fig.pose(t, 'stand'); }
          else {
            const dx = W.tx - p.fig.position.x, dz = W.tz - p.fig.position.z, dist = Math.hypot(dx, dz);
            if (dist < 0.2) { W.wait = 2 + Math.random() * 5; const n = W.pts[Math.floor(Math.random() * W.pts.length)]; W.tx = n.x + (Math.random() - 0.5) * 1.5; W.tz = n.z + (Math.random() - 0.5) * 1.5; }
            else { const sp = 1.1 * (p.old ? 0.6 : 1) / 60; p.fig.position.x += dx / dist * sp; p.fig.position.z += dz / dist * sp; const want = Math.atan2(dx, dz); let dr = want - p.fig.rotation.y; dr = Math.atan2(Math.sin(dr), Math.cos(dr)); p.fig.rotation.y += dr * 0.15; p.fig.pose(t, 'walk'); }
          }
        } else p.fig.pose(t, p.kind, p.s.y);
        // Name tags follow heads.
        if (p.tag) {
          v.set(p.fig.position.x, p.fig.position.y + (p.kind === 'lie' ? 0.9 : 2.05), p.fig.position.z).applyMatrix4(floors[cur].group.matrixWorld).project(cam);
          const r = el.getBoundingClientRect(), on = v.z < 1 && Math.abs(v.x) < 1.05 && Math.abs(v.y) < 1.05;
          p.tag.style.display = on ? 'block' : 'none';
          if (on) p.tag.style.transform = `translate(${(v.x + 1) / 2 * r.width}px, ${(1 - v.y) / 2 * r.height}px) translate(-50%, -100%)`;
        }
      }
      ctl.update(); R.render(scene, cam);
    };
    loop();
    const pickAt = e => {
      const r = el.getBoundingClientRect(); mouse.set((e.clientX - r.left) / r.width * 2 - 1, -(e.clientY - r.top) / r.height * 2 + 1); ray.setFromCamera(mouse, cam);
      const figs = [...s.people.values()].filter(p => p.fi === s.cur).map(p => p.fig);
      const hit = ray.intersectObjects(figs, true)[0]; return hit ? hit.object.userData.person ?? null : null;
    };
    const move = e => { const id = pickAt(e); const p = id != null && s.people.get(id); setHover(p ? { id, x: e.clientX - el.getBoundingClientRect().left, y: e.clientY - el.getBoundingClientRect().top, a: p.a } : null); el.style.cursor = p ? 'pointer' : 'grab'; };
    let down = null;
    const pd = e => { down = [e.clientX, e.clientY]; };
    const click = e => { if (down && Math.hypot(e.clientX - down[0], e.clientY - down[1]) > 5) return; const id = pickAt(e); if (id != null) w.openPerson(id); };
    // Double-click anywhere to walk the view over there (and closer).
    const focus = e => {
      const r = el.getBoundingClientRect(); mouse.set((e.clientX - r.left) / r.width * 2 - 1, -(e.clientY - r.top) / r.height * 2 + 1); ray.setFromCamera(mouse, cam);
      const hit = ray.intersectObject(floors[s.cur].group, true)[0]; if (!hit) return;
      const dx = hit.point.x - ctl.target.x, dz = hit.point.z - ctl.target.z; ctl.target.x += dx; ctl.target.z += dz; cam.position.x += dx; cam.position.z += dz;
      const off = cam.position.clone().sub(ctl.target); if (off.length() > 9) cam.position.copy(ctl.target).add(off.setLength(Math.max(9, off.length() * 0.55)));
    };
    R.domElement.addEventListener('dblclick', focus);
    R.domElement.addEventListener('pointermove', move); R.domElement.addEventListener('pointerdown', pd); R.domElement.addEventListener('click', click);
    return () => {
      cancelAnimationFrame(raf); ro.disconnect(); ctl.dispose();
      scene.traverse(o => { if (o.isMesh && o.geometry && !o.geometry.parameters) o.geometry.dispose(); });
      R.dispose(); R.domElement.remove(); st.current = null;
      if (labels.current) labels.current.innerHTML = '';
    };
  }, [plan]);

  // Lights follow the clock (days pass quickly in Eden, so this changes in place rather than rebuilding).
  useEffect(() => {
    const s = st.current; if (!s) return;
    s.scene.background.set(night ? 0x0d1424 : 0xbfd8ec); s.scene.fog.color.set(night ? 0x0d1424 : 0xbfd8ec);
    s.hemi.color.set(night ? 0x8090c0 : 0xffffff); s.hemi.groundColor.set(night ? 0x202028 : 0x8a7a60); s.hemi.intensity = night ? 0.75 : 1.0;
    s.sun.color.set(night ? 0xffe0b0 : 0xfff2dc); s.sun.intensity = night ? 1.1 : 1.6; s.ground.material.color.set(s.ground.userData.col != null ? (night ? new THREE.Color(s.ground.userData.col).multiplyScalar(0.35).getHex() : s.ground.userData.col) : night ? 0x1a2018 : 0x6a8a5a); s.R.toneMappingExposure = night ? 0.9 : 1.05;
    if (s.sc?.dark) { s.scene.background.set(0x0b0d10); s.scene.fog.color.set(0x0b0d10); s.scene.fog.near = 20; s.scene.fog.far = 90; s.sun.intensity = 0.5; s.hemi.intensity = 1.25; s.hemi.color.set(0xfff4e0); }
  }, [night, plan]);

  // People: placed (and re-placed) whenever who is here changes.
  const here = d.here || [];
  const key = here.map(a => `${a.id}:${a.activity}:${a.busy ? 1 : 0}:${a.status}`).join('|');
  useEffect(() => {
    const s = st.current; if (!s) return;
    const staffRank = new Map((d.staff || []).map(x => [x.id, x.rank ?? 0]));
    const spots = assign(here, s.floors, role, staffRank, plan);
    const keep = new Set();
    for (const a of here) {
      const got = spots.get(a.id); if (!got) continue; keep.add(a.id);
      const old = s.people.get(a.id);
      const sig = `${got.fi}:${got.s.x.toFixed(2)}:${got.s.z.toFixed(2)}:${a.activity}:${a.busy}:${a.status}`;
      if (old && old.sig === sig) { old.a = a; continue; }
      if (old) { old.fig.parent?.remove(old.fig); old.tag?.remove(); }
      const fig = makePerson(a, role, got.s), kind = poseFor(a, got.s);
      fig.position.set(got.s.x, 0, got.s.z); fig.rotation.y = got.s.rot;
      s.floors[got.fi].group.add(fig);
      const p = { a, fig, fi: got.fi, s: got.s, kind, sig, old: (a.age ?? 30) > 66 };
      if (kind === 'walk') p.walk = { tx: got.s.x, tz: got.s.z, wait: Math.random() * 3, pts: s.floors[got.fi].spots.filter(x => x.use === 'roam').concat([got.s]) };
      if (labels.current) {
        const tag = document.createElement('div'); tag.className = 'int-tag' + (a.works_here ? ' staff' : ''); tag.style.display = 'none'; tag.textContent = a.name.split(' ')[0];
        tag.onclick = () => w.openPerson(a.id); labels.current.appendChild(tag); p.tag = tag;
      }
      s.people.set(a.id, p);
    }
    for (const [id, p] of s.people) if (!keep.has(id)) { p.fig.parent?.remove(p.fig); p.tag?.remove(); s.people.delete(id); }
    setCounts(s.floors.map((_, i) => [...s.people.values()].filter(p => p.fi === i).length));
  }, [key, plan]);

  useEffect(() => { if (st.current) st.current.cur = floor; }, [floor]);
  useEffect(() => { setFloor(f => Math.min(f, plan.floors.length - 1)); }, [plan]);

  const staffAway = (d.staff || []).filter(x => !x.here).length;
  const hh = Math.floor(hour), mm = Math.floor((hour % 1) * 60);
  return (
    <div className="interior">
      <div ref={host} className="int-canvas" />
      <div ref={labels} className="int-labels" />
      <div className="int-head">
        <b>{plan.floors[floor]?.name}</b>
        {plan.vehicle && <span className="int-ride" ref={ride} />}
        <span className="dim">{plan.unit ? (plan.floors.length > 1 ? `${plan.unit} ${floor + 1} of ${plan.floors.length}` : plan.unit) : plan.levels ? `level ${plan.levels[floor]}` : plan.floors.length > 1 ? `floor ${floor === 0 ? 'G' : floor} of ${plan.floors.length}` : 'single storey'} · {String(hh).padStart(2, '0')}:{String(mm).padStart(2, '0')}{night ? ' · night' : ''}</span>
        <small className="dim">drag to turn · double-click to look closer · wheel to zoom · click someone to open them</small>
        <span className="dim">{counts[floor] || 0} {plan.unit ? `in this ${plan.unit}` : 'on this floor'} · {here.length} {plan.vehicle ? 'aboard' : 'in the building'}{staffAway ? ` · ${staffAway} staff away` : ''}</span>
      </div>
      {plan.floors.length > 1 && (
        <div className="int-floors">
          <button disabled={floor >= plan.floors.length - 1} onClick={() => setFloor(f => f + 1)}>▲</button>
          {[...plan.floors.keys()].reverse().map(i => (
            <button key={i} className={i === floor ? 'on' : ''} onClick={() => setFloor(i)} title={plan.floors[i].name}>
              <span>{plan.levels ? plan.levels[i] : plan.unit ? i + 1 : i === 0 ? 'G' : i}</span><small>{plan.floors[i].name}</small>{counts[i] ? <i>{counts[i]}</i> : null}
            </button>
          ))}
          <button disabled={floor <= 0} onClick={() => setFloor(f => f - 1)}>▼</button>
        </div>
      )}
      {here.length === 0 && plan.vehicle && <div className="int-empty">Nobody is aboard this run. The seats are empty.</div>}
      {here.length === 0 && !plan.vehicle && <div className="int-empty">Nobody is here right now{staffAway ? ` — ${staffAway} staff have gone home` : ''}. The rooms are as they left them.</div>}
      {hover && (
        <div className="int-hover" style={{ left: hover.x + 14, top: hover.y + 10 }}>
          <b>{hover.a.name}</b>
          <span>{hover.a.doing || hover.a.activity}</span>
          <span className="dim">{hover.a.title || (hover.a.works_here ? 'works here' : 'visiting')} · {hover.a.emotion} · mood {Math.round((hover.a.mood ?? 0) * 100)}%</span>
          <span className="dim">click to open</span>
        </div>
      )}
    </div>
  );
}
