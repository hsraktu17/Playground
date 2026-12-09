import { useEffect, useLayoutEffect, useMemo, useRef } from 'react';
import { useFrame, useThree } from '@react-three/fiber';
import * as THREE from 'three';
import { OrbitControls } from 'three/examples/jsm/controls/OrbitControls.js';
import { rebuild, updatePlaces, tick, setNight, setOverlay, setSeason, setTransit, structureKey, ROLE_TAG, LANDMARK, clamp, folk, doing, inTheAir, headline, inPast, groundAt, isWater, footAt } from '../city/engine.js';

const GOLD = 0xffd75a;
const FOV_K = 0.77; // how much of the distance the 42° camera sees top to bottom

/** The town, its light, the two cameras (3D orbit, 2D plan) and everything that moves. */
export default function Scene({ places, transit, mode, sky, overlay, selected, mapFocus, onSelect, onHover, labelsEl, who, follow, onPerson, onBoard, story, walk, onEnter, active }) {
  const { gl, scene, set, size } = useThree();

  // The town is rebuilt only when it really changes; people moving about just updates it.
  const key = useMemo(() => structureKey(places, transit), [places, transit]);
  const city = useMemo(() => rebuild(places, transit), [key]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    updatePlaces(places);
    setTransit(transit);
    setNight(sky.night);
    setOverlay(overlay);
    setSeason(sky.season);
  }, [places, transit, city, sky.night, overlay, sky.season]);

  // Two cameras and their controls: an orbiting perspective view, and a plan seen from straight above, north up.
  const rig = useMemo(() => {
    const persp = new THREE.PerspectiveCamera(42, 1, 2, 6000);
    const ortho = new THREE.OrthographicCamera(-1, 1, 1, -1, 1, 4000);
    ortho.up.set(0, 0, -1);
    const orbit = new OrbitControls(persp, gl.domElement);
    Object.assign(orbit, { enableDamping: true, maxPolarAngle: Math.PI * 0.49, minDistance: 30, maxDistance: 2600 });
    const pan = new OrbitControls(ortho, gl.domElement);
    Object.assign(pan, { enableRotate: false, enableDamping: true, screenSpacePanning: true, minZoom: 0.4, maxZoom: 16, enabled: false });
    pan.mouseButtons = { LEFT: THREE.MOUSE.PAN, MIDDLE: THREE.MOUSE.DOLLY, RIGHT: THREE.MOUSE.PAN };
    pan.touches = { ONE: THREE.TOUCH.PAN, TWO: THREE.TOUCH.DOLLY_PAN };
    return { persp, ortho, orbit, pan, placed: false, mode: '3d' };
  }, [gl]);
  useEffect(() => () => { rig.orbit.dispose(); rig.pan.dispose(); }, [rig]);

  useLayoutEffect(() => {
    const { persp, ortho } = rig;
    persp.aspect = size.width / size.height;
    persp.updateProjectionMatrix();
    Object.assign(ortho, { left: -size.width / 2, right: size.width / 2, top: size.height / 2, bottom: -size.height / 2 });
    ortho.updateProjectionMatrix();
  }, [rig, size]);

  // Where we first look: from above the Buda bank, across the Danube to Parliament.
  useLayoutEffect(() => {
    if (rig.placed) return;
    const th = city.plan.lots.find(l => l.p.role === 'town_hall') || city.plan.lots[0];
    const t = th ? new THREE.Vector3(th.x * 0.4, 0, th.z) : new THREE.Vector3(0, 0, city.plan.z1 / 2);
    rig.orbit.target.copy(t);
    rig.persp.position.set(t.x - 330, 190, t.z + 250);
    rig.orbit.update();
    rig.placed = true;
  }, [rig, city]);

  // Switching view keeps you over the same spot at the same scale.
  useLayoutEffect(() => {
    const { persp, ortho, orbit, pan } = rig;
    if (mode === '2d' && rig.mode !== '2d') {
      const t = orbit.target;
      ortho.position.set(t.x, 1500, t.z);
      pan.target.set(t.x, 0, t.z);
      ortho.zoom = clamp(size.height / (FOV_K * persp.position.distanceTo(t)), 0.4, 16);
      ortho.updateProjectionMatrix();
    } else if (mode === '3d' && rig.mode !== '3d') {
      const t = pan.target, d = clamp(size.height / (FOV_K * ortho.zoom), 80, 1800);
      orbit.target.set(t.x, 0, t.z);
      persp.position.set(t.x - d * 0.55, d * 0.55, t.z + d * 0.62);
    }
    rig.mode = mode;
    orbit.enabled = mode === '3d';
    pan.enabled = mode === '2d';
    set({ camera: mode === '3d' ? persp : ortho });
  }, [rig, mode, set]); // eslint-disable-line react-hooks/exhaustive-deps

  // The sky.
  // Smog (AQI over 100) yellows the sky and pulls the haze in close.
  const haze = clamp(((sky.smog || 0) - 80) / 170, 0, 1);
  const skyHex = new THREE.Color(sky.night ? 0x0b1226 : sky.dusk ? 0xe7a67a : sky.rain ? 0x9aa4b0 : 0xb9d2ea).lerp(new THREE.Color(sky.night ? 0x2a2418 : 0xb8a888), haze * 0.75).getHex();
  useEffect(() => {
    scene.background = new THREE.Color(skyHex);
    scene.fog = mode === '2d' ? null : new THREE.Fog(skyHex, 500 - haze * 380, 2600 - haze * 1800);
    gl.toneMappingExposure = sky.night ? 1.25 : 1;
  }, [scene, gl, skyHex, mode, sky.night, haze]);

  // Clicking picks a building; hovering names it.
  const fly = useRef(null);
  useEffect(() => {
    const el = gl.domElement, ray = new THREE.Raycaster(), mouse = new THREE.Vector2();
    const pick = e => {
      const r = el.getBoundingClientRect();
      mouse.set(((e.clientX - r.left) / r.width) * 2 - 1, -((e.clientY - r.top) / r.height) * 2 + 1);
      ray.setFromCamera(mouse, rig.mode === '3d' ? rig.persp : rig.ortho);
      for (const hit of ray.intersectObjects(city.plan.lots.filter(l => !l.hidden).flatMap(l => (l.cap?.visible ? [l.group, l.cap] : [l.group])), true)) {
        let o = hit.object;
        while (o && o.userData.pid == null) o = o.parent;
        if (o) return o.userData.pid;
      }
      return null;
    };
    // Vehicles and stations: click one to ride.
    const boarding = e => {
      const r = el.getBoundingClientRect();
      mouse.set(((e.clientX - r.left) / r.width) * 2 - 1, -((e.clientY - r.top) / r.height) * 2 + 1);
      ray.setFromCamera(mouse, rig.mode === '3d' ? rig.persp : rig.ortho);
      const hit = ray.intersectObjects(city.plan.boardables || [], true)[0];
      let o = hit?.object; while (o && !o.userData.board) o = o.parent;
      return o ? { ...o.userData.board, station: o.userData.stationName } : null;
    };
    // People are small, so a click anywhere near one counts.
    const person = e => {
      const r = el.getBoundingClientRect(), cam = rig.mode === '3d' ? rig.persp : rig.ortho;
      let best = null, bd = 13;
      for (const w of folk.values()) {
        if (!w.shown) continue;
        V.set(w.px, w.y + 1.2, w.pz).project(cam);
        if (V.z > 1) continue;
        const d = Math.hypot((V.x * 0.5 + 0.5) * r.width + r.left - e.clientX, (-V.y * 0.5 + 0.5) * r.height + r.top - e.clientY);
        if (d < bd) { bd = d; best = w; }
      }
      return best;
    };
    let down = null, last = 0;
    const onDown = e => { down = [e.clientX, e.clientY]; };
    const onUp = e => {
      if (W.current?.grab) { W.current.grab = false; down = null; return; }   // that click just took the cursor
      if (document.pointerLockElement === el) { const r = el.getBoundingClientRect(); e = { clientX: r.left + r.width / 2, clientY: r.top + r.height / 2 }; down = [e.clientX, e.clientY]; }
      if (down && Math.hypot(e.clientX - down[0], e.clientY - down[1]) < 5) {
        const w = person(e);
        const b = !w && boarding(e);
        if (w) onPerson(w.id);
        else if (b && onBoard) onBoard(b);
        else { const id = pick(e); if (id != null) onSelect(id); }
      }
      down = null;
    };
    const onMove = e => {
      if (document.pointerLockElement === el) return;
      const now = performance.now();
      if (now - last < 70 || e.buttons) return;
      last = now;
      const w = person(e);
      if (w) { el.style.cursor = 'pointer'; return onHover({ x: e.clientX, y: e.clientY, text: `${w.a.name} · ${doing(w)}` }); }
      const b = boarding(e);
      if (b) { el.style.cursor = 'pointer'; return onHover({ x: e.clientX, y: e.clientY, text: `${b.station ? b.station + ' · ' + (b.line || '') : b.what || b.kind} · click to ride` }); }
      const lot = city.plan.lots.find(l => l.p.id === pick(e));
      el.style.cursor = lot ? 'pointer' : '';
      onHover(lot ? { x: e.clientX, y: e.clientY, text: `${lot.p.name} · ${ROLE_TAG[lot.p.role] || lot.p.role}${(lot.p.here || []).length ? ' · ●' + lot.p.here.length : ''}` } : null);
    };
    const onLeave = () => onHover(null);
    el.addEventListener('pointerdown', onDown);
    el.addEventListener('pointerup', onUp);
    el.addEventListener('pointermove', onMove);
    el.addEventListener('pointerleave', onLeave);
    return () => {
      el.removeEventListener('pointerdown', onDown);
      el.removeEventListener('pointerup', onUp);
      el.removeEventListener('pointermove', onMove);
      el.removeEventListener('pointerleave', onLeave);
    };
  }, [gl, rig, city, onSelect, onHover, onPerson, onBoard]);

  // On foot: walk the streets, the hills and the beaches at eye level. WASD or the arrows to walk (shift to run),
  // drag to look around. You can't walk into the Danube or the sea.
  const W = useRef(null), lastWalk = useRef(null);
  const activeRef = useRef(active);
  activeRef.current = active;
  useEffect(() => {
    if (active) {
      if (W.current) W.current.entered = false;
    } else {
      W.current?.keys.clear();
      if (W.current) W.current.drag = null;
      if (document.pointerLockElement === gl.domElement) document.exitPointerLock?.();
    }
  }, [active, gl]);
  // The walls you bump into: every solid part of every building, as boxes on the ground plan.
  const walls = useMemo(() => {
    const grid = new Map(), G = 32, b = new THREE.Box3();
    for (const l of city.plan.lots) {
      if (!l.group) continue;
      l.group.updateWorldMatrix(true, true);
      l.group.traverse(o => {
        if (!o.isMesh || o.isInstancedMesh) return;
        b.setFromObject(o);
        if (b.max.y - b.min.y < 2.2 || b.min.y > (l.y || 0) + 2.5 || b.max.x - b.min.x > 400) return;
        const w = { x0: b.min.x - 0.35, x1: b.max.x + 0.35, z0: b.min.z - 0.35, z1: b.max.z + 0.35, lot: l };
        for (let i = Math.floor(w.x0 / G); i <= Math.floor(w.x1 / G); i++) for (let j = Math.floor(w.z0 / G); j <= Math.floor(w.z1 / G); j++) {
          const k = i + ',' + j; if (!grid.has(k)) grid.set(k, []); grid.get(k).push(w);
        }
      });
    }
    return (x, z) => (grid.get(Math.floor(x / G) + ',' + Math.floor(z / G)) || []).find(w => !w.lot.hidden && x > w.x0 && x < w.x1 && z > w.z0 && z < w.z1);
  }, [city]);
  useEffect(() => {
    const { persp, orbit } = rig;
    if (!walk || mode !== '3d') return;
    const tg = orbit.target, dir = new THREE.Vector3().subVectors(tg, persp.position);
    let x = tg.x, z = tg.z;
    if (isWater(x, z)) {   // start from the nearest dry ground
      outer: for (let r = 4; r < 400; r += 4) for (let a = 0; a < 16; a++) { const nx = tg.x + Math.cos(a * Math.PI / 8) * r, nz = tg.z + Math.sin(a * Math.PI / 8) * r; if (!isWater(nx, nz)) { x = nx; z = nz; break outer; } }
    }
    let yaw = Math.atan2(dir.x, dir.z);
    const lw = lastWalk.current;
    if (lw && Math.hypot(lw.x - tg.x, lw.z - tg.z) < 6) { x = lw.x; z = lw.z; yaw = lw.yaw + Math.PI; }   // back out of the door you went in by
    W.current = { x, z, yaw, pitch: -0.05, keys: new Set(), drag: null, push: 0 };
    orbit.enabled = false;
    persp.near = 0.25; persp.updateProjectionMatrix();
    fly.current = null;
    const el = gl.domElement;
    const MOVE = new Set(['w', 'a', 's', 'd', 'arrowup', 'arrowdown', 'arrowleft', 'arrowright', 'shift', 'q', 'e']);
    const kd = e => { const k = e.key.toLowerCase(); if (activeRef.current && MOVE.has(k) && !/^(INPUT|TEXTAREA|SELECT)$/.test(e.target.tagName)) { W.current?.keys.add(k); e.preventDefault(); } };
    const ku = e => W.current?.keys.delete(e.key.toLowerCase());
    const blur = () => W.current?.keys.clear();
    // Click the city to take the cursor: then just move the mouse to look around (Esc gives it back).
    const locked = () => document.pointerLockElement === el;
    const pd = e => { if (!W.current) return; if (!locked()) { W.current.drag = [e.clientX, e.clientY]; W.current.grab = true; el.requestPointerLock?.()?.catch?.(() => {}); } };
    const pm = e => {
      const w = W.current; if (!w) return;
      if (locked()) { w.yaw -= e.movementX * 0.0028; w.pitch = clamp(w.pitch - e.movementY * 0.0024, -1.2, 1.1); return; }
      if (!w.drag) return;
      w.yaw -= (e.clientX - w.drag[0]) * 0.005; w.pitch = clamp(w.pitch - (e.clientY - w.drag[1]) * 0.004, -1.2, 1.1); w.drag = [e.clientX, e.clientY];
    };
    const pu = () => { if (W.current) W.current.drag = null; };
    window.addEventListener('keydown', kd, true); window.addEventListener('keyup', ku); window.addEventListener('blur', blur);
    el.addEventListener('pointerdown', pd); window.addEventListener('pointermove', pm); window.addEventListener('pointerup', pu);
    return () => {
      window.removeEventListener('keydown', kd, true); window.removeEventListener('keyup', ku); window.removeEventListener('blur', blur);
      el.removeEventListener('pointerdown', pd); window.removeEventListener('pointermove', pm); window.removeEventListener('pointerup', pu);
      // Back up into the sky, looking at where you stood.
      const w = W.current; W.current = null;
      if (locked()) document.exitPointerLock?.();
      if (w) lastWalk.current = { x: w.x, z: w.z, yaw: w.yaw };
      persp.near = 2; persp.updateProjectionMatrix();
      if (w) {
        const gy = groundAt(w.x, w.z);
        orbit.target.set(w.x, gy, w.z);
        persp.position.set(w.x - Math.sin(w.yaw) * 90, gy + 70, w.z - Math.cos(w.yaw) * 90);
      }
      orbit.enabled = rig.mode === '3d';
      orbit.update();
    };
  }, [walk, mode, rig, gl]);

  // The selected plot: fly to it, frame it in gold.
  const lot = useMemo(() => city.plan.lots.find(l => l.p.id === selected), [city, selected]);
  useEffect(() => {
    if (lot) fly.current = { x: lot.x, y: lot.y + lot.height * 0.4, z: lot.z, t: 0 };
  }, [lot, mapFocus]);

  // The person you picked: come in close, then stay with them wherever they walk.
  const closeIn = useRef(false), mark = useRef();
  useEffect(() => {
    closeIn.current = who != null;
    if (who != null) fly.current = null;
  }, [who, mapFocus]);

  const told = useRef(null), cut = useRef(-99), sunAt = useRef(0.42);
  const sun = useRef(), arrow = useRef(), stamp = useRef(0);
  useFrame((state, delta) => {
    const t = state.clock.elapsedTime, ctl = mode === '3d' ? rig.orbit : rig.pan, cam = mode === '3d' ? rig.persp : rig.ortho, tg = ctl.target;
    tick(t);
    { const d = (globalThis.__eden ||= { n: 0, t0: t }); d.frames = (d.frames || 0) + 1; if (d.frames <= 3) d['frame' + d.frames] = Math.round(performance.now()); if (++d.n >= 60) { Object.assign(d, { fps: Math.round(d.n / (t - d.t0)), calls: gl.info.render.calls, triangles: gl.info.render.triangles, n: 0, t0: t }); } }   // for the curious, in the console
    const wk = W.current;
    if (wk && !wk.entered) {
      const k = wk.keys;
      // Small steps, so a slow frame still covers the right distance without tunnelling through walls.
      for (let rem = Math.min(delta, 0.3); rem > 1e-4; rem -= 0.04) { const dt = Math.min(rem, 0.04);
      const fwd = (k.has('w') || k.has('arrowup') ? 1 : 0) - (k.has('s') || k.has('arrowdown') ? 1 : 0);
      const side = (k.has('d') ? 1 : 0) - (k.has('a') ? 1 : 0);
      wk.yaw += ((k.has('arrowleft') || k.has('q') ? 1 : 0) - (k.has('arrowright') || k.has('e') ? 1 : 0)) * 1.8 * dt;
      if (fwd || side) {
        const sp = (k.has('shift') ? 34 : 11) * dt, sx = Math.sin(wk.yaw), cz = Math.cos(wk.yaw);
        const nx = wk.x + (sx * fwd - cz * side) * sp, nz = wk.z + (cz * fwd + sx * side) * sp;
        const inWall = walls(wk.x, wk.z);   // started inside one: let them walk out
        const ok = (x, z) => { if (isWater(x, z)) return false; const h = walls(x, z); return !h || h === inWall; };
        const hit = walls(nx, nz);
        if (ok(nx, nz)) { wk.x = nx; wk.z = nz; wk.push = Math.max(0, wk.push - dt); }
        else if (ok(nx, wk.z)) wk.x = nx;   // slide along the shore or the wall
        else if (ok(wk.x, nz)) wk.z = nz;
        // Keep walking into a building and you go inside.
        if (hit && hit !== inWall && fwd > 0 && hit.lot.p?.id != null && onEnter) {
          wk.push += dt;
          if (wk.push > 0.45 && !wk.entered) { wk.push = 0; wk.keys.clear(); wk.entered = true; onEnter(hit.lot.p.id); }
        }
      } else wk.push = Math.max(0, wk.push - dt);
      }
      const gy = footAt(wk.x, wk.z) + 1.7;
      cam.position.y += (gy - cam.position.y) * (Math.abs(gy - cam.position.y) > 30 ? 1 : 0.35);
      cam.position.x = wk.x; cam.position.z = wk.z;
      const cp = Math.cos(wk.pitch);
      tg.set(wk.x + Math.sin(wk.yaw) * cp * 30, cam.position.y + Math.sin(wk.pitch) * 30, wk.z + Math.cos(wk.yaw) * cp * 30);
      cam.lookAt(tg);
      if (globalThis.__eden) { globalThis.__eden.walk = { x: Math.round(wk.x), z: Math.round(wk.z), y: +cam.position.y.toFixed(1), yaw: +wk.yaw.toFixed(2) }; }
    }
    // The story camera: whenever something big happens, go and look (unless you are following somebody).
    const h = headline();
    if (h && h.id !== told.current && !wk) {
      if (!story || (who != null && follow)) told.current = h.id;
      else if (t - cut.current > 6) { told.current = h.id; cut.current = t; fly.current = { x: h.x, y: h.y, z: h.z, t: 0, near: true }; }
    }
    if (fly.current && !wk) {
      if (fly.current.near && mode === '3d') { const d = cam.position.distanceTo(tg); if (d > 260) cam.position.sub(tg).multiplyScalar(0.965).add(tg); }
      const f = fly.current, k = 0.12, dx = (f.x - tg.x) * k, dy = mode === '3d' ? (f.y - tg.y) * k : 0, dz = (f.z - tg.z) * k;
      tg.x += dx; tg.y += dy; tg.z += dz;
      cam.position.x += dx; cam.position.y += dy; cam.position.z += dz;
      if ((f.t += f.near ? 0.02 : 0.04) > 1.6) fly.current = null;
    }
    const me = who != null ? folk.get(who) : null;
    if (me && !me.gone && (follow || closeIn.current) && !wk) {
      const k = 0.1, dx = (me.px - tg.x) * k, dy = mode === '3d' ? (me.y - tg.y) * k : 0, dz = (me.pz - tg.z) * k;
      tg.x += dx; tg.y += dy; tg.z += dz;
      cam.position.x += dx; cam.position.y += dy; cam.position.z += dz;
      if (closeIn.current && mode === '3d') {
        const d = cam.position.distanceTo(tg);
        if (d > 150) cam.position.sub(tg).multiplyScalar(Math.max(140 / d, 0.95)).add(tg);
        else if (Math.hypot(dx, dy, dz) < 0.1) closeIn.current = false;
      } else if (closeIn.current) {
        if (rig.ortho.zoom < 3.5) { rig.ortho.zoom = Math.min(3.6, rig.ortho.zoom * 1.05); rig.ortho.updateProjectionMatrix(); } else if (Math.hypot(dx, dz) < 0.1) closeIn.current = false;
      }
    }
    if (mark.current) {
      mark.current.visible = !!me;
      if (me) { mark.current.position.set(me.px, me.y + (me.shown ? 4.6 : 2) + Math.sin(t * 3) * 0.35, me.pz); mark.current.rotation.y = t * 1.5; }
    }
    if (!wk) ctl.update();
    if (arrow.current && lot) {
      arrow.current.position.y = lot.height + 7 + Math.sin(t * 3) * 1.2;
      arrow.current.rotation.y = t;
    }
    // The sun and its shadows follow what you are looking at.
    if (sun.current) {
      const s = sun.current, span = mode === '2d' ? clamp(size.height / rig.ortho.zoom, 150, 700) : clamp(rig.persp.position.distanceTo(tg) * 0.9, 150, 700);
      // The sun crosses from the Pest side in the morning to the Buda hills by evening; at night the moon stands still.
      const want = sky.hour == null || sky.night ? 0.42 : clamp((sky.hour - 6.5) / 13.5, 0.06, 0.94);
      const day = (sunAt.current += (want - sunAt.current) * 0.03), up = Math.sin(day * Math.PI);
      s.position.set(tg.x + Math.cos(day * Math.PI) * 420, 140 + up * 330, tg.z + 260);
      s.target.position.set(tg.x, 0, tg.z);
      s.target.updateMatrixWorld();
      const c = s.shadow.camera;
      if (Math.abs(c.right - span) > 20) {
        Object.assign(c, { left: -span, right: span, top: span, bottom: -span, near: 50, far: 1400 });
        c.updateProjectionMatrix();
      }
    }
    if (t - stamp.current > 0.05 && labelsEl.current) {
      stamp.current = t;
      drawLabels(labelsEl.current, city, cam, tg, mode, selected, size, rig, who);
    }
  });

  return (
    <>
      <hemisphereLight color={sky.night ? 0x44558c : 0xcfe3ff} groundColor={0x6b6250} intensity={sky.night ? (mode === '2d' ? 2.4 : 1.0) : sky.rain ? 1.3 : 1.5} />
      <directionalLight ref={sun} castShadow color={sky.night ? 0x8fa8ff : sky.dusk ? 0xffb37a : 0xfff0d6} intensity={sky.night ? 0.7 : sky.dusk ? 1.8 : sky.rain ? 1.2 : 3.2} shadow-mapSize={[4096, 4096]} shadow-bias={-0.0004} shadow-normalBias={0.6} />
      <primitive object={city.group} />
      {sky.rain && mode === '3d' && <Weather snow={sky.season === 'winter'} rig={rig} />}
      <mesh ref={mark} rotation={[Math.PI, 0, 0]} visible={false}>
        <coneGeometry args={[0.9, 2, 4]} />
        <meshBasicMaterial color={GOLD} />
      </mesh>
      {lot && (
        <group position={[lot.x, lot.y + 0.6, lot.z]}>
          {[[lot.w - 2, 0.9, 0, (lot.d - 2) / 2], [lot.w - 2, 0.9, 0, -(lot.d - 2) / 2], [0.9, lot.d - 2, (lot.w - 2) / 2, 0], [0.9, lot.d - 2, -(lot.w - 2) / 2, 0]].map(([w, d, x, z], i) => (
            <mesh key={i} position={[x, 0, z]}>
              <boxGeometry args={[w, 1.2, d]} />
              <meshBasicMaterial color={GOLD} />
            </mesh>
          ))}
          <mesh ref={arrow} rotation={[Math.PI, 0, 0]}>
            <coneGeometry args={[2.2, 5, 4]} />
            <meshBasicMaterial color={GOLD} />
          </mesh>
        </group>
      )}
    </>
  );
}

/** Rain (or, in winter, snow) falling round wherever you are looking. */
function Weather({ snow, rig }) {
  const ref = useRef();
  const N = snow ? 1800 : 2600, R = 260, H = 190;
  const geo = useMemo(() => {
    const p = new Float32Array(N * 3);
    for (let i = 0; i < N; i++) p.set([(Math.random() - 0.5) * 2 * R, Math.random() * H, (Math.random() - 0.5) * 2 * R], i * 3);
    return new THREE.BufferGeometry().setAttribute('position', new THREE.BufferAttribute(p, 3));
  }, [N]);
  useFrame((_, dt) => {
    const a = geo.attributes.position, fall = (snow ? 14 : 150) * Math.min(dt, 0.05);
    for (let i = 0; i < N; i++) { let y = a.getY(i) - fall * (0.7 + (i % 7) * 0.08); if (y < 0) y += H; a.setY(i, y); if (snow) a.setX(i, a.getX(i) + Math.sin(y * 0.1 + i) * 0.03); }
    a.needsUpdate = true;
    ref.current.position.set(rig.orbit.target.x, 0, rig.orbit.target.z);
  });
  return (
    <points ref={ref} geometry={geo} frustumCulled={false}>
      <pointsMaterial color={snow ? 0xffffff : 0xb8c8dc} size={snow ? 1.5 : 0.9} transparent opacity={snow ? 0.9 : 0.55} depthWrite={false} />
    </points>
  );
}

// Names floating over the town: drawn as plain elements over the canvas, the
// most important first, skipping any that would sit on top of another.
const V = new THREE.Vector3();
function drawLabels(root, city, camera, target, mode, selected, size, rig, who) {
  const pool = root.children, want = [], past = inPast();
  const zoomed = mode === '2d' ? size.height / (FOV_K * rig.ortho.zoom) : rig.persp.position.distanceTo(target);
  for (const s of city.labels) if (s.far ? zoomed > 520 : zoomed < (s.r || 500) * 1.6) want.push({ ...s, pri: s.far ? 5 : 3 });
  for (const lot of city.plan.lots) {
    if (lot.hidden) continue;
    const p = lot.p, sel = p.id === selected, land = LANDMARK.has(p.role), d = Math.hypot(lot.x - target.x, lot.z - target.z);
    if (!sel && !(land && zoomed < 1100) && !(zoomed < 330 && d < zoomed * 0.9)) continue;
    want.push({ text: p.name, n: past ? 0 : (p.here || []).length, cls: sel ? 'sel' : land ? 'land' : '', x: lot.x, y: lot.y + lot.height + 3, z: lot.z, pri: sel ? 9 : land ? 4 : 1 - d / 1e4 });
  }
  // People get their first names once you are close; the one you picked always shows, with what they are doing.
  for (const w of folk.values()) {
    if (w.id === who && w.a) { want.push({ text: `${w.a.name} · ${doing(w)}`, cls: 'sel', x: w.px, y: w.y + 6.4, z: w.pz, pri: 10 }); continue; }
    if (!w.shown || zoomed > 230) continue;
    const d = Math.hypot(w.px - target.x, w.pz - target.z);
    if (d < zoomed * 0.8) want.push({ text: w.a.name.split(' ')[0], cls: 'pp', x: w.px, y: w.y + 3.2, z: w.pz, pri: 0.6 - d / 1e4 });
  }
  // What is happening this second: bubbles drift up from whoever did it, big news hangs over the building.
  const n = performance.now() / 1000;
  for (const b of inTheAir()) {
    const age = n - b.born, w = b.who;
    if (b.cls !== 'news' && zoomed > (b.pri > 1 ? 900 : 420)) continue;
    want.push({ text: b.text, cls: b.cls, x: w ? w.px : b.x, y: (w ? w.y + 3.4 : b.y) + b.rise * age, z: w ? w.pz : b.z, pri: b.pri, free: b.cls !== 'news', fade: Math.min(1, (b.life - age) * 2) });
  }
  want.sort((a, b) => b.pri - a.pri);
  const taken = [];
  let used = 0;
  for (const w of want) {
    V.set(w.x, w.y, w.z).project(camera);
    if (V.z > 1 || Math.abs(V.x) > 1.05 || Math.abs(V.y) > 1.05) continue;
    const x = (V.x * 0.5 + 0.5) * size.width, y = (-V.y * 0.5 + 0.5) * size.height, wd = w.cls === 'news' ? Math.min(w.text.length * 7.4 + 20, 420) : w.text.length * 6.6 + (w.n ? 34 : 16), r = [x - wd / 2, y - (w.cls === 'news' ? 46 : 20), x + wd / 2, y];
    if (w.cls !== 'sel' && !w.free && taken.some(o => r[0] < o[2] + 4 && o[0] < r[2] + 4 && r[1] < o[3] + 2 && o[1] < r[3] + 2)) continue;
    if (!w.free) taken.push(r);
    const el = pool[used] || root.appendChild(document.createElement('div'));
    used++;
    const text = w.text + (w.n ? ` ●${w.n}` : '');
    if (el._t !== text) { el.textContent = text; el._t = text; }
    el.className = 'lb ' + (w.cls || '');
    el.style.display = '';
    el.style.opacity = w.fade ?? '';
    el.style.transform = `translate(-50%,-100%) translate(${x.toFixed(1)}px,${y.toFixed(1)}px)`;
    if (used > 120) break;
  }
  for (let i = used; i < pool.length; i++) pool[i].style.display = 'none';
}
