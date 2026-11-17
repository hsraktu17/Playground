//! The town as a real 3D model. The flat map's layout is extruded into a
//! height field (one cell per map column, two per map row, so the world is
//! square): terrain, the river below its quays, bridges, and every building
//! as a solid with its own roof (gables, domes, spires, towers). Each frame
//! a ray is cast per pixel from an orbiting perspective camera, with sun
//! shadows, lit windows at night, fog and a sky. Eight rays go through each
//! terminal cell; they are averaged into its four quarters and drawn as a
//! two-colour quadrant block, so edges are smooth and twice as fine across
//! as a cell. Labels are projected on top.
//!
//! The town is dressed as Budapest: wooded Buda hills, Castle Hill with the
//! palace's green dome and the Fisherman's Bastion's white turrets, the
//! Matthias Church's tiled roof, Parliament on the Pest bank, a broad Danube
//! under the Chain, Liberty, Elisabeth and Margaret bridges, ochre tenements
//! under terracotta roofs, yellow trams on the Grand Ring, Heroes' Square.

use super::*;
use std::time::Instant;

type C = (u8, u8, u8);
type V3 = [f32; 3];

/// The layout is always this many map columns wide, whatever the terminal.
const LW: u16 = 250;
const F_WATER: u8 = 1;
const F_WIN: u8 = 2;
const F_GLOW: u8 = 4;
const F_BLD: u8 = 8;
const F_DOOR: u8 = 16;
const F_TECH: u8 = 32;
const TAN: f32 = 0.364; // tan(20°): a 40° vertical field of view
const HI: C = (255, 225, 90);
/// Budapest plaster: ochres, creams and Habsburg yellow.
const PLASTER: [C; 8] = [(226, 196, 138), (216, 180, 120), (236, 222, 190), (206, 172, 122), (228, 208, 160), (198, 164, 116), (234, 208, 140), (214, 194, 156)];
const TERRACOTTA: C = (156, 78, 56);
const SLATE: C = (92, 96, 108);
const LIMESTONE: C = (232, 226, 210);

/// The orbiting camera. `*_to` are where it is heading; it eases there.
pub(in crate::tui) struct Cam {
    pub on: bool,
    /// Looking straight down, north up: the same model as a 2D plan.
    pub plan: bool,
    /// The small flat map in the corner of the 3D view.
    pub mini: bool,
    pub orbit: bool,
    pub moving: bool,
    instant: bool,
    init: bool,
    yaw: f32,
    yaw_to: f32,
    pitch: f32,
    pitch_to: f32,
    dist: f32,
    dist_to: f32,
    tx: f32,
    tz: f32,
    last: Instant,
    drag: Option<(u16, u16, bool)>,
}

impl Cam {
    pub fn new(instant: bool) -> Self {
        Cam { on: true, plan: true, mini: true, orbit: false, moving: false, instant, init: false, yaw: 0.45, yaw_to: 0.45, pitch: 0.62, pitch_to: 0.62, dist: 120.0, dist_to: 120.0, tx: 0.0, tz: 0.0, last: Instant::now(), drag: None }
    }
    pub fn rotate(&mut self, d: f32) {
        self.yaw_to += d;
    }
    pub fn tilt(&mut self, d: f32) {
        self.pitch_to = (self.pitch_to + d).clamp(0.2, 1.45);
    }
    pub fn zoom(&mut self, k: f32) {
        self.dist_to = (self.dist_to * k).clamp(25.0, 600.0);
    }
    /// `g`: the 2D plan, then the 3D city, then the classic drawn map.
    pub fn cycle(&mut self) {
        (self.on, self.plan) = match (self.on, self.plan) {
            (true, true) => (true, false),
            (true, false) => (false, false),
            _ => (true, true),
        };
    }
    pub fn mode_name(&self) -> &'static str {
        match (self.on, self.plan) {
            (true, false) => "3D city",
            (true, true) => "2D plan",
            _ => "classic map",
        }
    }
    pub fn reset(&mut self) {
        let n = (self.yaw_to / std::f32::consts::TAU).round() * std::f32::consts::TAU;
        self.yaw_to = n + 0.45;
        self.pitch_to = 0.62;
        self.dist_to = 120.0;
        self.orbit = false;
    }
    /// The map direction a screen direction means, with the view turned as it is.
    pub fn screen_dir(&self, dx: i32, dy: i32) -> (i32, i32) {
        if self.plan {
            return (dx, dy);
        }
        let (s, c) = self.yaw_to.sin_cos();
        let wx = c * dx as f32 + s * dy as f32;
        let wz = -s * dx as f32 + c * dy as f32;
        if wx.abs() >= wz.abs() { (wx.signum() as i32, 0) } else { (0, wz.signum() as i32) }
    }
    fn step(&mut self, tx: f32, tz: f32) {
        let dt = self.last.elapsed().as_secs_f32().min(0.25);
        self.last = Instant::now();
        if self.orbit {
            self.yaw_to += dt * 0.2;
        }
        let k = if self.instant || !self.init { 1.0 } else { 1.0 - (-dt * 7.0).exp() };
        self.yaw += (self.yaw_to - self.yaw) * k;
        self.pitch += (self.pitch_to - self.pitch) * k;
        self.dist += (self.dist_to - self.dist) * k;
        self.tx += (tx - self.tx) * k;
        self.tz += (tz - self.tz) * k;
        self.moving = self.orbit || (self.yaw_to - self.yaw).abs() > 0.003 || (self.pitch_to - self.pitch).abs() > 0.003 || (self.dist_to - self.dist).abs() > 0.4 || (tx - self.tx).abs() + (tz - self.tz).abs() > 0.4;
        self.init = true;
    }
}

struct Env {
    night: bool,
    dusk: bool,
    rainy: bool,
    secs: f32,
    tick: u64,
    /// World units one sample covers, per unit of distance.
    fp: f32,
    /// The 2D plan: no haze with distance.
    plan: bool,
}

struct Label {
    p: V3,
    text: String,
    fg: Color,
    bg: Color,
    pri: i32,
    id: Option<u64>,
    /// Shown even when hidden behind something (the selection).
    always: bool,
    /// How wide the thing is in the world: the label shows once that is wide enough on screen.
    span: f32,
}

/// What a building is made of, while it is being put up.
struct Bld {
    g: f32,
    wall: C,
    roof: C,
    tid: u32,
    lit: u8,
    fl: u8,
}

struct Scene {
    w: i32,
    h: i32,
    ht: Vec<f32>,
    top: Vec<C>,
    side: Vec<C>,
    /// Where a building's walls start and where its roof begins (windows in between).
    base: Vec<f32>,
    wtop: Vec<f32>,
    id: Vec<u32>,
    fl: Vec<u8>,
    lit: Vec<u8>,
    /// Lamp light at night.
    light: Vec<u8>,
    max_h: f32,
    ids: Vec<u64>,
    /// The river's banks on each grid row.
    banks: Vec<Option<(i32, i32)>>,
}

struct Hit {
    t: f32,
    i: usize,
    /// 0 a top, 1 a wall across x, 2 a wall across z.
    face: u8,
}

fn mix(a: C, b: C, k: f32) -> C {
    let k = k.clamp(0.0, 1.0);
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * k) as u8;
    (f(a.0, b.0), f(a.1, b.1), f(a.2, b.2))
}

fn rgb_of(c: Color) -> C {
    if let Color::Rgb(r, g, b) = c { (r, g, b) } else { (200, 200, 200) }
}

fn unit(a: u64, b: u64) -> f32 {
    (hsh(a, b) % 1000) as f32 / 1000.0
}

/// Smooth noise in 0..1 for the Buda hills.
fn vnoise(x: f32, z: f32) -> f32 {
    let (fx, fz) = (x / 14.0, z / 14.0);
    let (ix, iz) = (fx.floor(), fz.floor());
    let s = |u: f32| u * u * (3.0 - 2.0 * u);
    let (ux, uz) = (s(fx - ix), s(fz - iz));
    let g = |a: f32, b: f32| unit(a as i64 as u64, b as i64 as u64);
    let top = g(ix, iz) + (g(ix + 1.0, iz) - g(ix, iz)) * ux;
    let bot = g(ix, iz + 1.0) + (g(ix + 1.0, iz + 1.0) - g(ix, iz + 1.0)) * ux;
    top + (bot - top) * uz
}

impl Scene {
    fn new(w: i32, h: i32) -> Self {
        let n = (w * h) as usize;
        Scene { w, h, ht: vec![0.3; n], top: vec![(30, 66, 38); n], side: vec![(60, 52, 40); n], base: vec![0.0; n], wtop: vec![-99.0; n], id: vec![0; n], fl: vec![0; n], lit: vec![0; n], light: vec![0; n], max_h: 1.0, ids: vec![], banks: vec![None; h as usize] }
    }
    fn idx(&self, x: i32, z: i32) -> Option<usize> {
        (x >= 0 && z >= 0 && x < self.w && z < self.h).then(|| (z * self.w + x) as usize)
    }
    fn height(&self, x: i32, z: i32) -> f32 {
        self.idx(x, z).map(|i| self.ht[i]).unwrap_or(0.3)
    }
    /// A plain solid cell: ground, a tree, a kerb.
    fn put(&mut self, x: i32, z: i32, h: f32, top: C, side: C) {
        if let Some(i) = self.idx(x, z) {
            self.ht[i] = h;
            self.top[i] = top;
            self.side[i] = side;
            self.fl[i] = 0;
            self.wtop[i] = -99.0;
        }
    }
    fn paint(&mut self, x: i32, z: i32, top: C) {
        if let Some(i) = self.idx(x, z) {
            self.top[i] = top;
        }
    }
    fn flag(&mut self, x: i32, z: i32, f: u8) {
        if let Some(i) = self.idx(x, z) {
            self.fl[i] |= f;
        }
    }
    fn fill(&mut self, x0: i32, z0: i32, w: i32, d: i32, h: f32, top: C, side: C) {
        for z in z0..z0 + d {
            for x in x0..x0 + w {
                self.put(x, z, h, top, side);
            }
        }
    }
    /// Warm light on the ground round a lamp or a lit doorway.
    fn splash(&mut self, x: i32, z: i32, r: i32, amt: f32) {
        for dz in -r..=r {
            for dx in -r..=r {
                let k = 1.0 - ((dx * dx + dz * dz) as f32).sqrt() / (r as f32 + 0.5);
                if k > 0.0 {
                    if let Some(i) = self.idx(x + dx, z + dz) {
                        self.light[i] = self.light[i].max((k * amt * 255.0) as u8);
                    }
                }
            }
        }
    }
    fn tree(&mut self, x: i32, z: i32, seed: u64) {
        let Some(i) = self.idx(x, z) else { return };
        if self.fl[i] & (F_BLD | F_WATER) != 0 {
            return;
        }
        let k = unit(seed, 3);
        let g = self.ht[i];
        self.put(x, z, g + 1.8 + k * 1.6, shade((34, 112, 44), 0.8 + k * 0.5), (22, 74, 30));
    }
    fn lamp(&mut self, x: i32, z: i32, night: bool) {
        let g = self.height(x, z);
        self.put(x, z, g + 2.2, if night { (255, 225, 120) } else { (78, 78, 86) }, (58, 58, 64));
        self.flag(x, z, F_GLOW);
        self.splash(x, z, 4, 0.9);
    }
    /// The walls of a building, flat-topped at the eaves.
    fn walls(&mut self, b: &Bld, x0: i32, z0: i32, w: i32, d: i32, eave: f32) {
        for z in z0..z0 + d {
            for x in x0..x0 + w {
                if let Some(i) = self.idx(x, z) {
                    self.ht[i] = eave;
                    self.top[i] = b.roof;
                    self.side[i] = b.wall;
                    self.base[i] = b.g;
                    self.wtop[i] = eave;
                    self.fl[i] = F_BLD | F_WIN | b.fl;
                    self.lit[i] = b.lit;
                    self.id[i] = b.tid;
                }
            }
        }
    }
    /// Roof above the eaves.
    fn raise(&mut self, x: i32, z: i32, h: f32, top: C) {
        if let Some(i) = self.idx(x, z) {
            if h > self.ht[i] {
                self.ht[i] = h;
            }
            self.top[i] = top;
        }
    }
    /// A pitched roof with its ridge running east-west.
    fn gable(&mut self, b: &Bld, x0: i32, z0: i32, w: i32, d: i32, eave: f32, rise: f32) {
        for dz in 0..d {
            let k = 1.0 - ((dz as f32 + 0.5) - d as f32 / 2.0).abs() / (d as f32 / 2.0);
            let south = dz as f32 + 0.5 > d as f32 / 2.0;
            for x in x0..x0 + w {
                self.raise(x, z0 + dz, eave + rise * k, shade(b.roof, if south { 1.1 } else { 0.8 }));
            }
        }
    }
    fn parapet(&mut self, b: &Bld, x0: i32, z0: i32, w: i32, d: i32, eave: f32) {
        for dz in 0..d {
            for dx in 0..w {
                if dx == 0 || dz == 0 || dx == w - 1 || dz == d - 1 {
                    self.raise(x0 + dx, z0 + dz, eave + 0.5, shade(b.wall, 0.82));
                }
            }
        }
    }
    fn dome(&mut self, cx: i32, cz: i32, r: i32, hb: f32, c: C) {
        for dz in -r..=r {
            for dx in -r..=r {
                let d2 = (dx * dx + dz * dz) as f32;
                let r2 = (r as f32 + 0.4).powi(2);
                if d2 < r2 {
                    let k = 0.85 + 0.3 * (dz - dx) as f32 / (2.0 * r as f32);
                    self.raise(cx + dx, cz + dz, hb + (r2 - d2).sqrt() * 0.9, shade(c, k));
                }
            }
        }
    }
    /// A pyramid cap or spire.
    fn spire(&mut self, cx: i32, cz: i32, half: i32, hb: f32, rise: f32, c: C) {
        for dz in -half..=half {
            for dx in -half..=half {
                let k = 1.0 - dx.abs().max(dz.abs()) as f32 / (half as f32 + 1.0);
                self.raise(cx + dx, cz + dz, hb + rise * k, shade(c, if dz > 0 || dx < 0 { 1.1 } else { 0.8 }));
            }
        }
    }
    fn tower(&mut self, b: &Bld, x0: i32, z0: i32, w: i32, d: i32, h: f32) {
        for z in z0..z0 + d {
            for x in x0..x0 + w {
                if let Some(i) = self.idx(x, z) {
                    self.ht[i] = h;
                    self.wtop[i] = h;
                    self.top[i] = b.roof;
                }
            }
        }
    }
    fn person(&mut self, x: i32, z: i32, shirt: C, me: bool) {
        let Some(i) = self.idx(x, z) else { return };
        if self.fl[i] & (F_BLD | F_WATER) != 0 {
            return;
        }
        let g = self.ht[i];
        self.put(x, z, g + if me { 2.4 } else { 1.7 }, if me { HI } else { (70, 50, 38) }, if me { HI } else { shirt });
        if me {
            self.flag(x, z, F_GLOW);
        }
    }
    fn plane(&mut self, x: i32, z: i32, g: f32) {
        let (white, blue) = ((240, 242, 246), (60, 120, 190));
        for dx in 0..7 {
            self.put(x + dx, z, g + 1.3, white, white);
        }
        for dz in -3..=3 {
            self.put(x + 3, z + dz, g + 1.0, white, (200, 204, 212));
        }
        self.put(x, z, g + 2.4, blue, blue);
        self.put(x, z - 1, g + 1.0, white, white);
        self.put(x, z + 1, g + 1.0, white, white);
    }

    fn finish(&mut self) {
        self.max_h = self.ht.iter().cloned().fold(1.0, f32::max) + 0.5;
    }

    /// Ground beyond the edge of the model.
    fn outside(&self, x: f32, z: f32) -> C {
        let row = (z.floor() as i32).clamp(0, self.h - 1) as usize;
        if let Some((bx, px)) = self.banks[row] {
            if x >= bx as f32 && x < px as f32 {
                return (36, 84, 150);
            }
        }
        shade((30, 64, 38), 0.85 + 0.3 * vnoise(x * 0.5, z * 0.5))
    }

    /// Walks the ray through the grid to the first solid it meets.
    fn cast(&self, o: V3, d: V3) -> Option<Hit> {
        let (mut t0, mut t1, mut ax) = (0.0f32, f32::MAX, 1u8);
        for (a, lo, hi) in [(0usize, 0.0, self.w as f32), (1, -3.0, self.max_h), (2, 0.0, self.h as f32)] {
            if d[a].abs() < 1e-9 {
                if o[a] < lo || o[a] > hi {
                    return None;
                }
                continue;
            }
            let (mut ta, mut tb) = ((lo - o[a]) / d[a], (hi - o[a]) / d[a]);
            if ta > tb {
                std::mem::swap(&mut ta, &mut tb);
            }
            if ta > t0 {
                t0 = ta;
                ax = a as u8;
            }
            t1 = t1.min(tb);
        }
        if t0 >= t1 {
            return None;
        }
        let mut t = t0 + 1e-3;
        let (px, pz) = (o[0] + d[0] * t, o[2] + d[2] * t);
        let mut ix = (px.floor() as i32).clamp(0, self.w - 1);
        let mut iz = (pz.floor() as i32).clamp(0, self.h - 1);
        let (sx, sz) = (if d[0] > 0.0 { 1 } else { -1 }, if d[2] > 0.0 { 1 } else { -1 });
        let inv = |v: f32| if v.abs() < 1e-9 { f32::MAX } else { 1.0 / v.abs() };
        let (ivx, ivz) = (inv(d[0]), inv(d[2]));
        let mut tmx = if ivx == f32::MAX { f32::MAX } else { t + if d[0] > 0.0 { ix as f32 + 1.0 - px } else { px - ix as f32 } * ivx };
        let mut tmz = if ivz == f32::MAX { f32::MAX } else { t + if d[2] > 0.0 { iz as f32 + 1.0 - pz } else { pz - iz as f32 } * ivz };
        let mut face = if ax == 1 { 0 } else if ax == 0 { 1 } else { 2 };
        loop {
            let i = (iz * self.w + ix) as usize;
            let h = self.ht[i];
            if o[1] + d[1] * t <= h {
                return Some(Hit { t, i, face });
            }
            let tn = tmx.min(tmz);
            if d[1] < 0.0 && o[1] + d[1] * tn.min(t1) <= h {
                return Some(Hit { t: (h - o[1]) / d[1], i, face: 0 });
            }
            if tn >= t1 {
                return None;
            }
            if tmx < tmz {
                ix += sx;
                t = tmx;
                tmx += ivx;
                face = 1;
            } else {
                iz += sz;
                t = tmz;
                tmz += ivz;
                face = 2;
            }
            if ix < 0 || iz < 0 || ix >= self.w || iz >= self.h {
                return None;
            }
        }
    }

    /// Is the point in something's shadow? The sun stands in the south-west.
    fn shadowed(&self, p: V3) -> bool {
        const L: V3 = [-0.5, 0.62, 0.6];
        let mut q = p;
        for _ in 0..40 {
            q = [q[0] + L[0] * 0.7, q[1] + L[1] * 0.7, q[2] + L[2] * 0.7];
            if q[1] > self.max_h {
                return false;
            }
            match self.idx(q[0].floor() as i32, q[2].floor() as i32) {
                Some(i) if self.ht[i] > q[1] => return true,
                Some(_) => {}
                None => return false,
            }
        }
        false
    }

    fn colour(&self, env: &Env, o: V3, d: V3, hit: &Hit, haze: C) -> C {
        let i = hit.i;
        let p = [o[0] + d[0] * hit.t, o[1] + d[1] * hit.t, o[2] + d[2] * hit.t];
        let fl = self.fl[i];
        // How much one-unit detail survives at this distance: beyond that it
        // would only shimmer, so it fades to its average.
        let fine = (1.9 - hit.t * env.fp * 1.3).clamp(0.0, 1.0);
        let (ix, iz) = (i as i32 % self.w, i as i32 / self.w);
        let mut emit = if fl & F_GLOW != 0 && env.night { 1.0 } else { 0.0 };
        let mut emit_c = self.top[i];
        // Corners and the feet of walls are darker: that is what makes it read as solid.
        let occ;
        let c = if hit.face == 0 {
            let h = self.ht[i];
            let mut sum = 0.0;
            for (dx, dz, k) in [(1, 0, 1.0), (-1, 0, 1.0), (0, 1, 1.0), (0, -1, 1.0), (2, 0, 0.5), (-2, 0, 0.5), (0, 2, 0.5), (0, -2, 0.5), (1, 1, 0.7), (-1, 1, 0.7), (1, -1, 0.7), (-1, -1, 0.7)] {
                sum += (self.height(ix + dx, iz + dz) - h).clamp(0.0, 2.5) * k;
            }
            occ = 1.0 - (sum * 0.045).min(0.42);
            if fl & F_WATER != 0 {
                let r = hsh(p[0].floor() as i64 as u64, (p[2].floor() as i64 as u64).wrapping_sub(env.tick / 2));
                let rip = if r % 7 == 0 { (104, 152, 214) } else if r % 7 == 1 { (34, 80, 146) } else { self.top[i] };
                mix(self.top[i], rip, fine)
            } else {
                self.top[i]
            }
        } else {
            let (nx, nz) = if hit.face == 1 { (ix - if d[0] > 0.0 { 1 } else { -1 }, iz) } else { (ix, iz - if d[2] > 0.0 { 1 } else { -1 }) };
            occ = 0.66 + 0.34 * ((p[1] - self.height(nx, nz)) / 3.0).clamp(0.0, 1.0);
            if fl & F_WIN != 0 && p[1] <= self.wtop[i] {
                let wall = self.side[i];
                let u = if hit.face == 1 { p[2] } else { p[0] }.floor() as i32;
                let vy = (p[1] - self.base[i]).max(0.0);
                let (floor, fy) = ((vy / 2.0).floor(), (vy / 2.0).fract());
                let lit = self.lit[i] as u64;
                let warm = if fl & F_TECH != 0 { (40, 230, 200) } else { (255, 215, 100) };
                emit_c = warm;
                if fl & F_DOOR != 0 && hit.face == 2 && d[2] < 0.0 && vy < 1.8 {
                    emit = 0.0;
                    shade(wall, 0.35)
                } else {
                    let pane = u.rem_euclid(2) == 0 && fy > 0.3 && fy < 0.82;
                    let on = hsh(self.id[i] as u64 * 31 + u as u64, floor as u64) % 8 < lit;
                    let near = if !pane { wall } else if on { mix(warm, (225, 235, 240), 0.7) } else { shade(wall, 0.45) };
                    let far_e = lit as f32 / 8.0 * 0.22;
                    emit = if env.night { far_e + (if pane && on { 1.0 } else { 0.0 } - far_e) * fine } else { 0.0 };
                    mix(shade(wall, 0.88), near, fine)
                }
            } else if fl & F_BLD != 0 && p[1] > self.wtop[i] {
                emit_c = shade(self.top[i], 0.8);
                emit_c
            } else {
                emit_c = self.side[i];
                self.side[i]
            }
        };
        let fog = if env.plan { 0.0 } else { ((hit.t - 220.0) / 1100.0).clamp(0.0, 0.55) };
        if emit >= 1.0 {
            return mix(emit_c, haze, fog * 0.6);
        }
        // Light: the sun from the south-west, so south and west walls are bright.
        let sunny = match hit.face {
            0 => true,
            1 => d[0] > 0.0,
            _ => d[2] < 0.0,
        };
        let shadow = sunny && !env.night && !env.rainy && {
            let q = match hit.face {
                0 => [p[0], p[1] + 0.03, p[2]],
                1 => [p[0] - 0.03, p[1], p[2]],
                _ => [p[0], p[1], p[2] + 0.03],
            };
            self.shadowed(q)
        };
        let lf = match (hit.face, sunny, shadow) {
            (0, _, false) => 1.0,
            (0, _, true) => 0.56,
            (_, true, true) => 0.5,
            (1, true, _) => 0.74,
            (_, true, _) => 0.88,
            (1, false, _) => 0.56,
            _ => 0.48,
        };
        let lf = if env.rainy && !env.night { 0.55 + lf * 0.3 } else { lf } * occ;
        // Warm where the sun falls, cool in the shade.
        let (tr, tg, tb) = if env.rainy || env.night { (1.0, 1.0, 1.0) } else if sunny && !shadow { (1.07, 1.02, 0.9) } else { (0.88, 0.95, 1.1) };
        let lit_c = ((c.0 as f32 * lf * tr).min(255.0) as u8, (c.1 as f32 * lf * tg).min(255.0) as u8, (c.2 as f32 * lf * tb).min(255.0) as u8);
        let out = if env.night {
            mix(night_tint(lit_c, true), mix(lit_c, (255, 210, 130), 0.25), self.light[i] as f32 / 255.0 * 0.85)
        } else if env.dusk {
            mix(shade(lit_c, 0.82), (255, 170, 110), 0.12)
        } else {
            lit_c
        };
        mix(mix(out, emit_c, emit), haze, fog)
    }
}

fn building_height(role: &str, tenement: bool, hv: f32) -> f32 {
    match role {
        "tech_works" => 15.0 + hv * 9.0,
        "hotel" => 13.0 + hv * 4.0,
        "office" | "venture" | "company" => 7.0 + hv * 7.0,
        "hospital" => 9.0,
        "university" | "court" | "exchange" | "bank" | "palace" | "town_hall" => 8.0,
        "chapel" | "police" | "store" | "factory" | "estate" => 6.0,
        "home" if tenement => 7.0 + hv * 4.0,
        "home" => 3.6 + hv * 1.2,
        "shop" | "cafe" | "pub" | "restaurant" => 6.0 + hv * 3.0,
        "lab" | "tech_lab" => 7.0,
        "metro" => 2.6,
        "depot" | "transit" => 4.0,
        "school" | "jail" | "mill" | "rehab" => 5.0,
        _ => 6.0,
    }
}

impl App {
    fn scene3d(&self, lay: &MapLayout, env: &Env) -> (Scene, Vec<Label>) {
        let (gw, gh) = (LW as i32, lay.height as i32 * 2);
        let mut sc = Scene::new(gw, gh.max(2));
        let mut labels: Vec<Label> = vec![];
        let places: std::collections::HashMap<u64, &Value> = self.places.iter().filter_map(|p| Some((p["id"].as_u64()?, p))).collect();
        let ov = OVERLAYS[self.map_overlay % OVERLAYS.len()];
        let tr = &self.transit;
        let built = tr["roads"]["built"].as_bool() != Some(false);
        let asphalt = if built { (58, 58, 66) } else { (120, 96, 64) };
        let dash = mix(asphalt, (226, 206, 130), 0.6);
        let pavement = (96, 96, 102);
        let stone = (196, 188, 170);
        let hill = (36, 80, 42);

        // The land: hills rising west of the river, the Danube below its
        // quays, the flat Pest plain.
        for my in 0..lay.height {
            let rv = lay.river_at(my).map(|(a, b)| (a as i32, b as i32));
            for z in [my as i32 * 2, my as i32 * 2 + 1] {
                sc.banks[z as usize] = rv;
                for x in 0..gw {
                    let r = hsh(x as u64 * 3 + 1, z as u64);
                    match rv {
                        Some((bx, px)) if x >= bx && x < px => {
                            sc.put(x, z, -1.2, (36, 84, 150), (20, 50, 100));
                            sc.flag(x, z, F_WATER);
                        }
                        Some((bx, px)) if x == bx - 1 || x == px => sc.put(x, z, 0.5, (150, 144, 130), (118, 112, 100)),
                        Some((bx, _)) if x < bx => {
                            let n = vnoise(x as f32, z as f32);
                            let rise = ((bx - x) as f32 / 18.0).min(1.0);
                            sc.put(x, z, 0.35 + rise * (1.0 + 8.0 * n), shade(hill, 0.8 + 0.5 * n), (70, 58, 42));
                            if r % 4 == 0 {
                                sc.tree(x, z, r);
                            }
                        }
                        _ => {
                            sc.put(x, z, 0.3, shade((34, 74, 42), 0.96 + (r % 8) as f32 / 100.0), (60, 52, 40));
                            if r % 47 == 0 {
                                sc.tree(x, z, r);
                            }
                        }
                    }
                }
            }
        }

        // Quarters: terraces on the Buda side, cobbles, lamps along the kerb.
        for (d, r) in &lay.districts {
            let buda = lay.river_at(r.y).map(|(bx, _)| r.x < bx).unwrap_or(false);
            let (x0, z0, w, dp) = (r.x as i32, r.y as i32 * 2, r.width as i32, r.height as i32 * 2);
            let (name, col) = DISTRICTS[*d];
            let g = if *d == 12 {
                0.35
            } else if buda {
                match *d { 11 => 5.5, 10 => 3.5, 3 => 2.4, 2 => 1.6, _ => 0.8 }
            } else {
                0.35
            };
            for dz in 0..dp {
                for dx in 0..w {
                    let (x, z) = (x0 + dx, z0 + dz);
                    let r2 = hsh(x as u64 * 5, z as u64);
                    if *d == 12 {
                        // Margaret Island: sandy shores tapering to points.
                        let end = dz.min(dp - 1 - dz);
                        let inset = match end { 0 | 1 => 4, 2 | 3 => 2, 4 | 5 => 1, _ => 0 };
                        if dx < inset || dx >= w - inset {
                            continue;
                        }
                        let shore = end < 2 || dx == inset || dx == w - inset - 1;
                        sc.put(x, z, g, if shore { (208, 190, 136) } else { shade(GROUND[12], 0.9 + (r2 % 20) as f32 / 100.0) }, (150, 136, 100));
                        if !shore && r2 % 19 == 0 {
                            sc.tree(x, z, r2);
                        }
                        continue;
                    }
                    let edge = dx == 0 || dx == w - 1 || dz < 2 || dz >= dp - 2;
                    let top = if edge { pavement } else { shade(GROUND[*d], 0.97 + (r2 % 7) as f32 / 100.0) };
                    sc.put(x, z, g, top, if *d == 11 { (214, 208, 194) } else if buda { (124, 114, 98) } else { (70, 66, 60) });
                    if !edge && matches!(*d, 4 | 10) && r2 % 23 == 0 {
                        sc.tree(x, z, r2);
                    }
                }
            }
            if *d != 12 {
                for dx in (3..w - 1).step_by(16) {
                    sc.lamp(x0 + dx, z0, env.night);
                    sc.lamp(x0 + dx, z0 + dp - 1, env.night);
                }
            }
            let inside = |t: &&MapTile| t.r.y > r.y && t.r.y < r.y + r.height && t.r.x >= r.x && t.r.x < r.x + r.width;
            let people: usize = lay.tiles.iter().filter(inside).filter_map(|t| places.get(&t.id)).map(|p| p["here"].as_array().map(|h| h.len()).unwrap_or(0)).sum();
            labels.push(Label { p: [x0 as f32 + w as f32 / 2.0, g + 0.5, z0 as f32 + 1.5], text: format!(" {name} · {people} "), fg: Color::Rgb(20, 20, 24), bg: col, pri: 40, id: None, always: false, span: w as f32 * 0.8 });
        }

        // Founders' Square: paving in rings round a fountain, plane trees.
        if let Some(pz) = lay.plaza {
            let (x0, z0, w, dp) = (pz.x as i32, pz.y as i32 * 2, pz.width as i32, pz.height as i32 * 2);
            let (cx, cz) = (x0 + w / 2, z0 + dp / 2);
            for dz in 0..dp {
                for dx in 0..w {
                    let (x, z) = (x0 + dx, z0 + dz);
                    let rr = (((x - cx).pow(2) + (z - cz).pow(2)) as f32).sqrt();
                    let c = if (rr as i32) % 4 == 0 { (146, 134, 112) } else { (160, 146, 122) };
                    if rr < 2.2 {
                        sc.put(x, z, 0.5, (60, 130, 210), (200, 200, 205));
                        sc.flag(x, z, F_WATER);
                    } else if rr < 3.4 {
                        sc.put(x, z, 1.0, (214, 214, 220), (190, 190, 196));
                    } else {
                        sc.put(x, z, 0.4, c, (120, 110, 94));
                    }
                }
            }
            sc.put(cx, cz, 2.2 + 0.8 * (env.secs * 3.0).sin().abs(), (220, 240, 255), (170, 215, 255));
            for (tx, tz) in [(x0 + 3, z0 + 2), (x0 + w - 4, z0 + 2), (x0 + 3, z0 + dp - 3), (x0 + w - 4, z0 + dp - 3), (cx - 12, cz), (cx + 12, cz)] {
                sc.tree(tx, tz, (tx * 7 + tz) as u64);
            }
            labels.push(Label { p: [cx as f32, 3.5, cz as f32], text: " FOUNDERS' SQUARE ".into(), fg: Color::Rgb(60, 50, 40), bg: Color::Rgb(200, 186, 150), pri: 35, id: None, always: false, span: 44.0 });
        }

        // Roads across town, each over the Danube on its own bridge.
        let mut bus_lanes: Vec<(i32, i32, i32)> = vec![];
        for road in &lay.roads {
            let (bx0, bx1) = lay.river_at(road.y + 1).map(|(a, b)| (a as i32, b as i32)).unwrap_or((0, 0));
            let z0 = road.y as i32 * 2;
            let dp = road.h as i32 * 2;
            for dz in 0..dp {
                for x in 0..gw {
                    let z = z0 + dz;
                    let on_bridge = x >= bx0 && x < bx1;
                    let line = built && dz == dp / 2 && x % 8 < 4;
                    let top = if line { dash } else { asphalt };
                    if on_bridge {
                        let rail = dz == 0 || dz == dp - 1;
                        sc.put(x, z, if rail { 1.7 } else { 1.0 }, if rail { stone } else { top }, shade(stone, 0.8));
                    } else {
                        // The road climbs gently on to the bridge.
                        let ramp = if x < bx0 { (1.0 - (bx0 - x) as f32 / 8.0).max(0.0) } else { (1.0 - (x - bx1 + 1) as f32 / 8.0).max(0.0) };
                        sc.put(x, z, if x < bx0 { 0.45 } else { 0.3 } + ramp * 0.5, top, (60, 56, 52));
                    }
                }
            }
            // Each bridge in its own dress: the Chain Bridge's stone gates and
            // iron chains, green Liberty, white Elisabeth, yellow Margaret,
            // steel trusses further out.
            let span = bx1 - bx0;
            let nm = BRIDGES.get(road.n).copied().unwrap_or("Footbridge");
            let (iron, gate, style): (C, C, u8) = match nm {
                "Chain Bridge" => ((84, 88, 98), (220, 212, 194), 1),
                "Liberty Bridge" => ((62, 128, 98), (62, 128, 98), 1),
                "Elisabeth Bridge" => ((240, 240, 242), (240, 240, 242), 1),
                "Margaret Bridge" => ((222, 190, 98), stone, 0),
                "Petőfi Bridge" | "Árpád Bridge" => ((150, 156, 166), stone, 0),
                _ => ((112, 120, 132), stone, 2),
            };
            if span >= 8 {
                let (pa, pb) = (bx0 + span / 4, bx1 - span / 4 - 1);
                for x in bx0..bx1 {
                    for pz in [z0, z0 + dp - 1] {
                        sc.put(x, pz, 1.6, iron, shade(iron, 0.8));
                    }
                    let cable = match style {
                        1 => {
                            // The chain hangs between the gates and runs down to each bank.
                            let k = if x < pa { (x - bx0) as f32 / (pa - bx0).max(1) as f32 } else if x > pb { (bx1 - 1 - x) as f32 / (bx1 - 1 - pb).max(1) as f32 } else { ((x - pa) as f32 / (pb - pa).max(1) as f32 * 2.0 - 1.0).powi(2) * 0.72 + 0.28 };
                            1.6 + 6.4 * k
                        }
                        2 => 4.4,
                        _ => 0.0,
                    };
                    if cable > 0.0 && (x - bx0) % 2 == 0 {
                        for pz in [z0, z0 + dp - 1] {
                            sc.put(x, pz, cable, iron, shade(iron, 0.8));
                        }
                    }
                }
                if style == 1 {
                    for px in [pa, pb] {
                        for pz in [z0 - 1, z0, z0 + dp - 1, z0 + dp] {
                            sc.put(px, pz, 8.6, gate, shade(gate, 0.85));
                        }
                        sc.put(px, z0, 9.4, if nm == "Liberty Bridge" { (226, 190, 80) } else { gate }, shade(gate, 0.85));
                        sc.put(px, z0 + dp - 1, 9.4, if nm == "Liberty Bridge" { (226, 190, 80) } else { gate }, shade(gate, 0.85));
                    }
                }
                for x in (bx0 + 1..bx1).step_by(5) {
                    if env.night {
                        sc.put(x, z0, 2.6, (255, 225, 120), stone);
                        sc.flag(x, z0, F_GLOW);
                    }
                    sc.splash(x, z0 + dp / 2, 3, 0.7);
                }
            }
            bus_lanes.push((bx0, z0, dp));
            labels.push(Label { p: [(bx0 + bx1) as f32 / 2.0, 10.5, z0 as f32 + dp as f32 / 2.0], text: format!(" {nm} "), fg: Color::Rgb(236, 242, 255), bg: Color::Rgb(36, 70, 140), pri: 20, id: None, always: false, span: 30.0 });
        }
        for v in &lay.vroads {
            let (x0, w) = (v.x as i32, v.w as i32);
            for z in v.y0 as i32 * 2..v.y1 as i32 * 2 {
                for dx in 0..w {
                    let line = built && dx == w / 2 && z % 8 < 4;
                    let g = sc.height(x0 + dx, z).min(0.5);
                    sc.put(x0 + dx, z, g.max(0.3), if line { dash } else { asphalt }, (60, 56, 52));
                }
                // Heroes' Square at the avenue's far end: the column, and the
                // colonnade curving behind it.
                if v.avenue && z == v.y1 as i32 * 2 - 3 {
                    sc.put(x0 + w / 2, z, 9.5, (96, 150, 124), LIMESTONE);
                    for k in -5..=5i32 {
                        if k.abs() >= 2 {
                            sc.put(x0 + w / 2 + k, z + 2 - (25 - k * k).isqrt().min(4) / 2, 3.4, LIMESTONE, shade(LIMESTONE, 0.85));
                        }
                    }
                }
                // The avenue is lined with trees.
                if v.avenue && z % 4 == 0 {
                    for x in [x0, x0 + w - 1] {
                        sc.put(x, z, 0.35, (52, 96, 50), (60, 56, 52));
                        sc.tree(x, z, (x * 13 + z) as u64);
                    }
                }
            }
        }
        // The Grand Ring round the square, and its yellow trams.
        if let Some(rr) = lay.ring {
            let (x0, z0, w, dp, rg) = (rr.x as i32, rr.y as i32 * 2, rr.width as i32, rr.height as i32 * 2, RING as i32);
            let arms = [(x0, z0, w, rg * 2), (x0, z0 + dp - rg * 2, w, rg * 2), (x0 + w - rg, z0, rg, dp)];
            for (ax, az, aw, ad) in arms {
                for dz in 0..ad {
                    for dx in 0..aw {
                        let rail = if aw > ad { dz == ad / 2 } else { dx == aw / 2 };
                        sc.put(ax + dx, az + dz, 0.35, if rail { (150, 150, 158) } else { asphalt }, (60, 56, 52));
                    }
                }
            }
            let (ty, by, ex) = (z0 + rg, z0 + dp - rg, x0 + w - rg / 2 - 1);
            let pts = vec![(x0, ty), (ex, ty), (ex, by), (x0, by)];
            let len = poly_len(&pts);
            for k in 0..2 {
                let d0 = (env.secs * 5.0 + k as f32 * len / 2.0) % len;
                for j in 0..5 {
                    let (x, z) = polyline_at(&pts, (d0 + j as f32).min(len));
                    sc.put(x, z, 2.2, (255, 222, 80), (250, 205, 30));
                    sc.flag(x, z, F_GLOW);
                }
            }
        }
        // The royal palace on Castle Hill: bastion walls, corner towers, a
        // keep with a green dome.
        if let Some(c) = lay.castle {
            let (x0, z0, w, dp) = (c.x as i32 + 1, c.y as i32 * 2, c.width as i32 - 2, c.height as i32 * 2);
            let g = sc.height(x0 + w / 2, z0 + dp / 2);
            let b = Bld { g, wall: (226, 212, 178), roof: (96, 156, 128), tid: 0, lit: if env.night { 5 } else { 0 }, fl: 0 };
            for dz in 0..dp {
                for dx in 0..w {
                    if dx == 0 || dx == w - 1 || dz == 0 || dz == dp - 1 {
                        sc.put(x0 + dx, z0 + dz, g + 2.6 + if (dx + dz) % 2 == 0 { 0.7 } else { 0.0 }, (240, 238, 230), (214, 208, 196));
                    }
                }
            }
            // The Fisherman's Bastion: white turrets with pointed caps along the wall.
            let wb = Bld { wall: (240, 238, 230), roof: (196, 190, 178), ..b };
            let mut turrets = vec![(x0, z0), (x0 + w - 3, z0), (x0, z0 + dp - 3), (x0 + w - 3, z0 + dp - 3)];
            for k in 1..(w / 9).max(1) {
                turrets.push((x0 + k * 9, z0 + dp - 3));
            }
            for (tx, tz) in turrets {
                sc.walls(&wb, tx, tz, 3, 3, g + 4.5);
                sc.spire(tx + 1, tz + 1, 1, g + 4.5, 3.5, wb.roof);
            }
            let kw = (w - 10).clamp(8, 26);
            let kx = x0 + (w - kw) / 2;
            sc.walls(&b, kx, z0 + 3, kw, dp - 6, g + 7.0);
            sc.parapet(&b, kx, z0 + 3, kw, dp - 6, g + 7.0);
            sc.dome(kx + kw / 2, z0 + dp / 2, 3, g + 7.0, b.roof);
            sc.raise(kx + kw / 2, z0 + dp / 2, g + 12.5, (230, 200, 90));
        }

        // Buildings.
        let sel = self.sel_place;
        for t in &lay.tiles {
            let Some(pl) = places.get(&t.id) else { continue };
            let role = pl["role"].as_str().unwrap_or("");
            let name = pl["name"].as_str().unwrap_or("");
            let here = pl["here"].as_array().cloned().unwrap_or_default();
            let n = here.len();
            let awake = here.iter().filter(|a| a["status"] != "asleep" && a["activity"] != "sleeping").count();
            let is_sel = t.id == sel;
            let district = lay.districts.iter().find(|(_, d)| t.r.x >= d.x && t.r.x < d.x + d.width && t.r.y >= d.y && t.r.y < d.y + d.height).map(|(d, _)| *d).unwrap_or(0);
            let (x0, z0, w, dp) = (t.r.x as i32, t.r.y as i32 * 2, t.r.width as i32, t.r.height as i32 * 2);
            let g = sc.height(x0 + w / 2, z0 + dp / 2);
            sc.ids.push(t.id);
            let tid = sc.ids.len() as u32;
            let (mut wall, mut roof) = palette(role);
            if ov == "normal" {
                match role {
                    "home" | "shop" | "cafe" | "pub" | "restaurant" | "office" | "school" | "store" | "hotel" => {
                        wall = PLASTER[(hsh(t.id, 11) % PLASTER.len() as u64) as usize];
                        if role != "hotel" {
                            roof = if hsh(t.id, 12) % 3 == 0 { SLATE } else { shade(TERRACOTTA, 0.9 + (hsh(t.id, 13) % 20) as f32 / 100.0) };
                        }
                    }
                    // Parliament: pale limestone under dark red roofs.
                    "town_hall" => (wall, roof) = (LIMESTONE, (132, 56, 52)),
                    // The Matthias Church: white stone, a roof of coloured tiles.
                    "chapel" => (wall, roof) = (LIMESTONE, (208, 116, 54)),
                    "bank" | "exchange" | "court" | "university" => wall = PLASTER[(hsh(t.id, 11) % 3) as usize + 2],
                    _ => {}
                }
            }
            // The works are not all brick sheds: warehouses, steel sheds and
            // office blocks stand among them.
            let works = (hsh(t.id, 61) % 6) as u8;
            if t.compact && ov == "normal" {
                let accent = [(196, 84, 62), (62, 128, 188), (226, 178, 64), (78, 156, 110), (150, 104, 178), (220, 124, 60)][(hsh(t.id, 62) % 6) as usize];
                (wall, roof) = match works {
                    0 | 1 => (shade((156, 80, 58), 0.88 + (hsh(t.id, 5) % 24) as f32 / 100.0), (104, 110, 122)),
                    2 => ((204, 204, 208), accent),
                    3 => (mix(accent, (120, 130, 140), 0.55), mix(accent, (210, 214, 220), 0.6)),
                    4 => ((176, 170, 158), (112, 116, 126)),
                    _ => ((92, 108, 128), (150, 190, 214)),
                };
            }
            match ov {
                "crowds" => wall = if n == 0 { (70, 70, 76) } else { heat(n as f64 / 12.0) },
                "mood" => wall = pl["mood"].as_f64().map(|m| heat(1.0 - m)).unwrap_or((70, 70, 76)),
                "money" => wall = pl["money"].as_f64().map(|v| heat(1.0 - v.max(1.0).log10() / 6.0)).unwrap_or((70, 70, 76)),
                _ => {}
            }
            if ov != "normal" {
                roof = shade(wall, 0.75);
            }
            if is_sel {
                roof = shade(HI, 0.85 + 0.15 * (env.secs * 4.0).sin());
            }
            let lit = if n == 0 { 0 } else { ((awake.max(if env.night { n } else { 0 }) as f64 / 5.0).min(1.0) * 8.0).ceil() as u8 };
            let b = Bld { g, wall, roof, tid, lit, fl: if role == "tech_works" { F_TECH } else { 0 } };
            // The whole plot answers to a click, and the selected one is edged in gold.
            for dz in 0..dp {
                for dx in 0..w {
                    if let Some(i) = sc.idx(x0 + dx, z0 + dz) {
                        sc.id[i] = tid;
                        sc.ht[i] = g;
                        if is_sel && (dx == 0 || dz == 0 || dx == w - 1 || dz == dp - 1) {
                            sc.top[i] = HI;
                            sc.fl[i] |= F_GLOW;
                        }
                    }
                }
            }
            let hv = unit(t.id, 21);
            let (cx, cz) = (x0 + w / 2, z0 + dp / 2);
            let mut top_h = g + 2.0;
            let flat = matches!(role, "park" | "sports" | "cemetery");
            if flat {
                let base = match role {
                    "park" => (52, 128, 62),
                    "sports" => (60, 150, 70),
                    _ => (82, 98, 82),
                };
                for dz in 1..dp - 1 {
                    for dx in 1..w - 1 {
                        let (x, z) = (x0 + dx, z0 + dz);
                        let r = hsh(x as u64 * 7 + t.id, z as u64);
                        sc.put(x, z, g, shade(base, 0.9 + (r % 20) as f32 / 100.0), (70, 66, 60));
                        match role {
                            "park" if r % 9 == 0 => sc.tree(x, z, r),
                            "park" if r % 31 == 0 => sc.paint(x, z, (240, 160, 200)),
                            "cemetery" if dx % 3 == 1 && dz % 4 == 1 => sc.put(x, z, g + 0.8, (214, 214, 214), (170, 170, 174)),
                            "cemetery" if r % 37 == 0 => sc.tree(x, z, r),
                            _ => {}
                        }
                    }
                }
                if name.contains("Lake") {
                    for dz in -2..=2i32 {
                        for dx in -5..=5i32 {
                            if dx * dx + dz * dz * 5 <= 26 {
                                sc.put(x0 + w - 8 + dx, cz + dz, g - 0.4, (44, 100, 180), (36, 84, 150));
                                sc.flag(x0 + w - 8 + dx, cz + dz, F_WATER);
                            }
                        }
                    }
                }
                if role == "sports" {
                    let white = (236, 236, 236);
                    for dz in 2..dp - 2 {
                        for dx in 3..w - 3 {
                            let line = dx == 3 || dx == w - 4 || dz == 2 || dz == dp - 3 || dx == w / 2;
                            sc.put(x0 + dx, z0 + dz, g, if line { white } else if (dx / 3) % 2 == 0 { (70, 165, 80) } else { (62, 150, 72) }, (70, 66, 60));
                        }
                    }
                    for dx in 2..w - 2 {
                        sc.put(x0 + dx, z0 + 1, g + 1.6, (150, 154, 166), (110, 112, 124));
                    }
                    for gx in [x0 + 3, x0 + w - 4] {
                        sc.put(gx, cz - 1, g + 1.4, white, white);
                        sc.put(gx, cz + 1, g + 1.4, white, white);
                    }
                }
            } else if role == "airport" && t.r.height >= AIRPORT_H {
                let runways = pl["airport"]["runways"].as_u64().unwrap_or(1).clamp(1, 6) as i32;
                let terminals = pl["airport"]["terminals"].as_u64().unwrap_or(1).clamp(1, 8) as i32;
                let (tarmac, apron) = ((62, 62, 70), (138, 140, 146));
                for dz in 0..dp {
                    for dx in 1..w - 1 {
                        let c = if (8..14).contains(&dz) { apron } else if (14..18).contains(&dz) { if dz == 16 && dx % 8 < 4 { (190, 174, 110) } else { tarmac } } else { (52, 104, 58) };
                        sc.put(x0 + dx, z0 + dz, g, c, (70, 66, 60));
                    }
                }
                let tw = ((w * 55 / 100) / terminals).clamp(6, 14);
                for k in 0..terminals {
                    let bx = x0 + 2 + k * (tw + 1);
                    sc.walls(&b, bx, z0 + 2, tw, 5, g + 4.0);
                    sc.parapet(&b, bx, z0 + 2, tw, 5, g + 4.0);
                    sc.plane(bx + 1, z0 + 11, g);
                }
                let tx = x0 + w * 62 / 100;
                sc.walls(&b, tx, z0 + 3, 2, 2, g + 10.0);
                for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    sc.raise(tx + dx, z0 + 3 + dz, g + 11.0, (255, 70, 60));
                    sc.flag(tx + dx, z0 + 3 + dz, F_GLOW);
                }
                let hx = x0 + w - 16;
                let hb = Bld { wall: (150, 154, 164), roof: (112, 118, 130), ..b };
                sc.walls(&hb, hx, z0 + 2, 12, 6, g + 3.0);
                for dz in 0..6 {
                    for dx in 0..12 {
                        sc.raise(hx + dx, z0 + 2 + dz, g + 3.0 + (1.0 - (dz as f32 - 2.5).abs() / 3.0) * 2.4, shade(hb.roof, if dz > 2 { 1.1 } else { 0.85 }));
                    }
                }
                for k in 0..runways {
                    let zr = z0 + (9 + 4 * k) * 2 + 2;
                    for dz in 0..4 {
                        for dx in 2..w - 2 {
                            let mark = (dz == 1 || dz == 2) && (dx < 8 || dx >= w - 8) && dx % 2 == 0 || dz == 2 && dx >= 12 && dx < w - 12 && (dx / 4) % 2 == 0;
                            sc.put(x0 + dx, zr + dz, g, if mark { (214, 214, 218) } else { tarmac }, (70, 66, 60));
                        }
                    }
                    if env.night {
                        for dx in (2..w - 2).step_by(6) {
                            for z in [zr - 1, zr + 4] {
                                sc.put(x0 + dx, z, g + 0.4, (255, 225, 120), (80, 80, 80));
                                sc.flag(x0 + dx, z, F_GLOW);
                            }
                        }
                    }
                }
                // A plane rolls down the first runway now and then.
                let cyc = (env.secs + (t.id % 17) as f32) % 40.0;
                if cyc < 12.0 && w > 24 {
                    sc.plane(x0 + 3 + ((w - 14) as f32 * cyc / 12.0) as i32, z0 + 20 + 2, g);
                }
                top_h = g + 11.0;
            } else if role == "construction" {
                let pct = pl["site"]["built_pct"].as_f64().unwrap_or(0.0) as f32;
                let sb = Bld { wall: (150, 130, 100), roof: (120, 110, 96), lit: 0, ..b };
                let h = g + 1.0 + pct * 8.0;
                sc.walls(&sb, x0 + 2, z0 + 2, w - 4, dp - 5, h);
                for dz in 0..dp - 5 {
                    for dx in 0..w - 4 {
                        if (dx + dz) % 4 == 0 {
                            sc.raise(x0 + 2 + dx, z0 + 2 + dz, h + 0.6, (240, 190, 20));
                        }
                    }
                }
                // The crane's mast, a red light on top.
                sc.put(x0 + 1, z0 + 1, g + 16.0, (255, 80, 60), (240, 190, 20));
                sc.flag(x0 + 1, z0 + 1, F_GLOW);
                top_h = h + 1.0;
                labels.push(Label { p: [x0 as f32 + 1.5, g + 17.0, z0 as f32 + 1.5], text: format!(" {:.0}% ", pct * 100.0), fg: Color::Rgb(24, 20, 6), bg: Color::Rgb(240, 190, 20), pri: 25, id: Some(t.id), always: false, span: 22.0 });
            } else if t.compact {
                let (bx, bz, bw) = (x0 + 1, z0 + 1, w - 2);
                match works {
                    0 | 1 => {
                        // Brick works: a north-light sawtooth roof, sometimes a chimney.
                        let h = g + 3.2 + hv * 1.6;
                        sc.walls(&b, bx, bz, bw, 4, h);
                        for dz in 0..4 {
                            for dx in 0..bw {
                                sc.raise(bx + dx, bz + dz, h + (dx % 6) as f32 * 0.3, roof);
                            }
                        }
                        top_h = h + 1.8;
                        if hsh(t.id, 63) % 3 == 0 {
                            let smoke = if awake > 0 && !env.night { (env.secs * 2.0 + t.id as f32).sin().abs() * 0.8 } else { 0.0 };
                            sc.put(bx + bw - 2, bz + 1, h + 5.0 + smoke, if smoke > 0.0 { (206, 206, 206) } else { (70, 44, 36) }, (118, 64, 48));
                            top_h = h + 5.0;
                        }
                    }
                    2 => {
                        // A pale warehouse, its roof edged in the firm's colour.
                        let h = g + 3.6 + hv * 1.4;
                        sc.walls(&Bld { roof: (176, 180, 186), ..b }, bx, bz, bw, 4, h);
                        for dz in 0..4 {
                            for dx in 0..bw {
                                if dx == 0 || dz == 0 || dx == bw - 1 || dz == 3 {
                                    sc.raise(bx + dx, bz + dz, h + 0.4, roof);
                                }
                            }
                        }
                        top_h = h + 0.4;
                    }
                    3 => {
                        // A painted steel shed under a low pitched roof.
                        let h = g + 3.0 + hv * 1.5;
                        sc.walls(&b, bx, bz, bw, 4, h);
                        sc.gable(&b, bx, bz, bw, 4, h, 1.3);
                        top_h = h + 1.3;
                    }
                    4 => {
                        // Offices: a taller block with a lower wing.
                        let h = g + 6.0 + hv * 5.0;
                        let tw = bw * 3 / 5;
                        let tx = if hsh(t.id, 64) % 2 == 0 { bx } else { bx + bw - tw };
                        sc.walls(&b, bx, bz, bw, 4, g + 3.0);
                        sc.walls(&b, tx, bz, tw, 4, h);
                        sc.parapet(&b, tx, bz, tw, 4, h);
                        top_h = h + 0.5;
                    }
                    _ => {
                        // Glass and steel, stepped back on top.
                        let h = g + 5.0 + hv * 4.0;
                        sc.walls(&b, bx, bz, bw, 4, h - 2.0);
                        sc.walls(&b, bx + 3, bz + 1, bw - 6, 2, h);
                        top_h = h;
                    }
                }
            } else if role == "attraction" {
                // A striped big top with a flag.
                let r = (dp / 2 - 1).min(w / 2 - 1).max(2);
                for dz in -r..=r {
                    for dx in -r..=r {
                        let d = ((dx * dx + dz * dz) as f32).sqrt();
                        if d <= r as f32 + 0.3 {
                            let stripe = ((dz as f32).atan2(dx as f32) * 3.0).floor() as i32 % 2 == 0;
                            let c = if is_sel { roof } else if stripe { (230, 90, 140) } else { (245, 240, 230) };
                            sc.put(cx + dx, cz + dz, g + 1.5 + (1.0 - d / (r as f32 + 0.3)) * 5.5, c, shade(c, 0.8));
                            if let Some(i) = sc.idx(cx + dx, cz + dz) {
                                sc.id[i] = tid;
                            }
                        }
                    }
                }
                sc.put(cx, cz, g + 9.0, (255, 220, 60), (120, 200, 230));
                top_h = g + 9.0;
            } else {
                let tenement = district == 1;
                let villa = matches!(role, "home" | "estate") && !tenement;
                let (bx, bw) = if villa { (x0 + w / 2 - 6, 12) } else { (x0 + 1, w - 2) };
                let (bz, bd) = (z0 + 1, (dp - 4).max(2));
                let h = g + building_height(role, tenement, hv);
                top_h = h;
                sc.walls(&b, bx, bz, bw, bd, h);
                for dx in -1..1 {
                    sc.flag(bx + bw / 2 + dx, bz + bd - 1, F_DOOR);
                }
                if n > 0 {
                    sc.splash(bx + bw / 2, bz + bd + 1, 3, 0.8);
                }
                let gabled = matches!(role, "home" | "shop" | "cafe" | "pub" | "restaurant" | "school" | "mill" | "estate" | "rehab" | "chapel" | "town_hall" | "store" | "office");
                if gabled {
                    let rise = if role == "chapel" { 4.0 } else if tenement || role == "office" { 1.4 } else { 2.2 };
                    sc.gable(&b, bx, bz, bw, bd, h, rise);
                    top_h = h + rise;
                    if matches!(role, "home" | "mill" | "pub" | "estate") {
                        sc.raise(bx + 2, bz + 1, h + rise + 1.0, (110, 60, 45));
                    }
                } else {
                    sc.parapet(&b, bx, bz, bw, bd, h);
                    // Plant on the roof.
                    for k in 0..2u64 {
                        let (ax, az) = (bx + 2 + (hsh(t.id, 40 + k) % (bw - 4).max(1) as u64) as i32, bz + 1 + (hsh(t.id, 50 + k) % (bd - 2).max(1) as u64) as i32);
                        sc.raise(ax, az, h + 0.9, (150, 154, 160));
                    }
                }
                match role {
                    "chapel" => {
                        // Diamonds of orange, gold and green tile, and the tall white spire.
                        if !is_sel && ov == "normal" {
                            for dz in 0..bd {
                                for dx in 0..bw {
                                    let c = [(208, 116, 54), (230, 190, 84), (208, 116, 54), (74, 124, 96)][((dx + dz * 2) % 4) as usize];
                                    sc.paint(bx + dx, bz + dz, shade(c, if dz >= bd / 2 { 1.08 } else { 0.84 }));
                                }
                            }
                        }
                        let sb = Bld { roof: (206, 200, 186), ..b };
                        sc.tower(&sb, bx, bz + bd - 3, 3, 3, h + 9.0);
                        sc.spire(bx + 1, bz + bd - 2, 1, h + 9.0, 9.0, sb.roof);
                        top_h = h + 18.0;
                    }
                    "town_hall" => {
                        // Parliament: a forest of pinnacles, two towers on the
                        // river front and the great dome with its spire.
                        for dx in (0..bw).step_by(3) {
                            sc.raise(bx + dx, bz, h + 3.6, LIMESTONE);
                            sc.raise(bx + dx, bz + bd - 1, h + 3.6, LIMESTONE);
                        }
                        let mid = bz + bd / 2;
                        sc.tower(&b, cx - 3, bz, 6, bd, h + 2.6);
                        sc.dome(cx, mid, 3, h + 2.6, roof);
                        sc.spire(cx, mid, 1, h + 5.6, 7.5, roof);
                        for tx in [cx - 6, cx + 5] {
                            sc.tower(&b, tx, bz + bd - 2, 2, 2, h + 6.0);
                            for (dx, dz) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                                sc.raise(tx + dx, bz + bd - 2 + dz, h + 6.0 + if dx == dz { 3.2 } else { 1.6 }, roof);
                            }
                        }
                        top_h = h + 13.0;
                    }
                    "palace" => {
                        for tx in [bx, bx + bw - 4] {
                            sc.tower(&b, tx, bz, 4, bd, h + 2.0);
                        }
                        sc.dome(cx, bz + bd / 2, 3, h, roof);
                        sc.raise(cx, bz + bd / 2, h + 5.0, (230, 200, 90));
                        top_h = h + 5.0;
                    }
                    "bank" | "exchange" => {
                        sc.dome(cx, bz + bd / 2, 3, h, if is_sel { roof } else if role == "bank" { (96, 168, 146) } else { (214, 178, 64) });
                        top_h = h + 3.5;
                    }
                    "court" => {
                        // A pediment over the entrance.
                        for dx in -4..=4i32 {
                            sc.raise(cx + dx, bz + bd - 1, h + 2.4 - dx.abs() as f32 * 0.5, shade(wall, 0.92));
                        }
                        top_h = h + 2.4;
                    }
                    "university" => {
                        sc.tower(&b, cx - 2, bz + 1, 4, 4, h + 5.0);
                        sc.spire(cx - 1, bz + 2, 2, h + 5.0, 3.0, roof);
                        top_h = h + 8.0;
                    }
                    "hospital" => {
                        for k in -2..=2i32 {
                            sc.raise(cx + k, bz + bd / 2, h + 0.2, (205, 55, 55));
                            if k.abs() <= 1 {
                                sc.raise(cx, bz + bd / 2 + k, h + 0.2, (205, 55, 55));
                            }
                        }
                    }
                    "hotel" => {
                        for dx in 2..bw - 2 {
                            sc.raise(bx + dx, bz + bd - 1, h + 1.4, (255, 90, 110));
                            sc.flag(bx + dx, bz + bd - 1, F_GLOW);
                        }
                        top_h = h + 1.4;
                    }
                    "tech_works" => {
                        // A podium, then the glass tower set back from it.
                        sc.walls(&b, bx, bz, bw, bd, g + 5.0);
                        sc.walls(&b, bx + 4, bz + 1, bw - 8, bd - 2, h);
                        sc.parapet(&b, bx + 4, bz + 1, bw - 8, bd - 2, h);
                        sc.raise(cx, bz + bd / 2, h + 4.5, (0, 220, 190));
                        sc.flag(cx, bz + bd / 2, F_GLOW);
                        top_h = h + 4.5;
                    }
                    "police" => {
                        sc.raise(cx, bz + bd / 2, h + 1.2, (90, 150, 255));
                        sc.flag(cx, bz + bd / 2, F_GLOW);
                    }
                    "metro" => {
                        // A white M on the roof.
                        for (k, row) in ["#...#", "##.##", "#.#.#", "#...#", "#...#"].iter().enumerate() {
                            for (j, ch) in row.chars().enumerate() {
                                if ch == '#' {
                                    sc.raise(cx - 2 + j as i32, bz + k as i32, h + 0.2, (250, 250, 250));
                                }
                            }
                        }
                    }
                    "jail" => {
                        for dx in 0..w {
                            sc.put(x0 + dx, z0 + dp - 2, g + 2.6, (100, 100, 106), (88, 88, 94));
                        }
                    }
                    "factory" | "mill" => {
                        sc.put(bx + bw - 2, bz + 1, h + 6.0, (70, 44, 36), (118, 64, 48));
                        top_h = h + 6.0;
                    }
                    "depot" => {
                        for k in 0..3 {
                            sc.fill(x0 + 2 + k * 6, z0 + dp - 3, 4, 2, g + 1.8, (250, 215, 70), (240, 200, 50));
                        }
                    }
                    "shop" | "cafe" | "pub" | "restaurant" => {
                        // A striped awning over the pavement.
                        for dx in 1..bw - 1 {
                            let c = if (dx / 2) % 2 == 0 { shade(roof, 1.25) } else { (240, 232, 214) };
                            sc.put(bx + dx, bz + bd, g + 1.7, c, if n > 0 { (250, 240, 200) } else { shade(wall, 0.5) });
                            if n > 0 {
                                sc.flag(bx + dx, bz + bd, F_GLOW);
                            }
                            if let Some(i) = sc.idx(bx + dx, bz + bd) {
                                sc.id[i] = tid;
                            }
                        }
                    }
                    _ => {}
                }
                if villa {
                    // A garden: hedge along the front, a tree or two.
                    for (k, tx) in [x0 + 2, x0 + w - 3, x0 + 4].iter().enumerate() {
                        if hsh(t.id, 70 + k as u64) % 3 != 0 {
                            sc.tree(*tx, z0 + 2 + (hsh(t.id, 80 + k as u64) % 5) as i32, t.id + k as u64);
                        }
                    }
                    for dx in 1..w - 1 {
                        if (dx - w / 2).abs() > 1 && sc.idx(x0 + dx, z0 + dp - 2).map(|i| sc.fl[i] & F_BLD == 0).unwrap_or(false) {
                            sc.put(x0 + dx, z0 + dp - 2, g + 0.7, (44, 110, 50), (34, 86, 40));
                        }
                    }
                }
            }
            let landmark = storeys(role) == 2 || role == "airport";
            let short: String = name.chars().take(20).collect();
            let text = if is_sel { format!(" ▼ {name}{} ", if n > 0 { format!(" ●{n}") } else { String::new() }) } else if n > 0 { format!(" {short} ●{n} ") } else { format!(" {short} ") };
            labels.push(Label {
                p: [cx as f32 + 0.5, top_h + 1.5, z0 as f32 + dp as f32 * 0.4],
                text,
                fg: if is_sel { Color::Rgb(24, 20, 6) } else if n > 0 { Color::Rgb(255, 235, 150) } else { Color::Rgb(226, 226, 232) },
                bg: if is_sel { Color::Rgb(HI.0, HI.1, HI.2) } else { Color::Rgb(24, 26, 36) },
                pri: if is_sel { 100 } else if landmark { 30 } else { 10 + n.min(9) as i32 },
                id: Some(t.id),
                always: is_sel,
                span: if is_sel { 0.0 } else if landmark { w as f32 * 2.5 } else if n > 0 { w as f32 * 0.8 } else { w as f32 * 0.55 },
            });
        }

        // Transit lines laid on the ground, a pillar at each station.
        if self.show_transit {
            let offs: [i32; 6] = [0, 1, -1, 2, -2, 3];
            let mut named: Vec<String> = vec![];
            for (li, line) in tr["lines"].as_array().cloned().unwrap_or_default().iter().enumerate() {
                let stage = line["stage"].as_str().unwrap_or("planned");
                let col = line_rgb(line["color"].as_str().unwrap_or(""));
                let o = if line["kind"] == "tram" || line["kind"] == "ferry" { 0 } else { offs[li % offs.len()] };
                let pts: Vec<(String, (i32, i32))> = line_points(lay, &self.places, line).into_iter().map(|(n, (x, y))| (n, ((x as i32 + o).max(0), (y as i32 + o).max(0) * 2))).collect();
                let strip = |sc: &mut Scene, x: i32, z: i32| {
                    let dash = match stage { "open" => true, "building" => (x + z) % 4 < 2, _ => (x + z) % 4 == 0 };
                    if dash && sc.idx(x, z).map(|i| sc.fl[i] & F_BLD == 0).unwrap_or(false) {
                        sc.paint(x, z, col);
                        if stage == "open" {
                            sc.flag(x, z, F_GLOW);
                        }
                    }
                };
                for w2 in pts.windows(2) {
                    let ((xa, za), (xb, zb)) = (w2[0].1, w2[1].1);
                    for x in xa.min(xb)..=xa.max(xb) {
                        strip(&mut sc, x, za);
                    }
                    for z in za.min(zb)..=za.max(zb) {
                        strip(&mut sc, xb, z);
                    }
                }
                for (nm, (x, z)) in pts {
                    let g = sc.height(x, z);
                    if sc.idx(x, z).map(|i| sc.fl[i] & F_BLD == 0).unwrap_or(false) {
                        sc.put(x, z, g + 1.8, (250, 250, 250), col);
                        sc.flag(x, z, F_GLOW);
                    }
                    if stage != "planned" && !named.contains(&nm) {
                        labels.push(Label { p: [x as f32 + 0.5, g + 3.0, z as f32 + 0.5], text: format!(" {nm} "), fg: Color::Rgb(250, 250, 250), bg: Color::Rgb(col.0 / 2, col.1 / 2, col.2 / 2), pri: 28, id: None, always: false, span: 16.0 });
                        named.push(nm);
                    }
                }
            }
        }

        // Real traffic: Eden's buses on the roads and bridges, and cyclists.
        let buses = tr["bus"]["buses"].as_u64().unwrap_or(0) as usize;
        let running = tr["bus"]["running"].as_bool() != Some(false);
        let nroads = bus_lanes.len().max(1);
        let lane_cols = [(230, 80, 70), (90, 150, 240), (240, 220, 90), (235, 235, 235), (110, 210, 120), (200, 120, 220)];
        let year = self.status["year"].as_f64().unwrap_or(0.0);
        let hour = (year * 365.0 * 24.0) % 24.0;
        let weekend = self.status["weekend"].as_bool() == Some(true);
        let rush = !env.night && !weekend && ((7.0..9.5).contains(&hour) || (16.5..18.5).contains(&hour));
        let bikes = (tr["commutes"]["cycles"].as_u64().unwrap_or(0) as f64 * if env.night { 0.03 } else if rush { 0.5 } else { 0.12 }).round() as usize;
        for (i, (bx0, z0, dp)) in bus_lanes.iter().enumerate() {
            let span = (gw - bx0 - 6).max(6) as f32;
            for k in (0..if running { buses } else { 0 }).filter(|k| k % nroads == i) {
                let east = k % 2 == 0;
                let off = unit(k as u64, 99) * span;
                let pos = if east { (off + env.secs * 6.0) % span } else { span - (off + env.secs * 6.0) % span };
                let (x, z) = (bx0 + pos as i32, z0 + if east { dp - 2 } else { 1 });
                for dx in 0..5 {
                    let g = sc.height(x + dx, z);
                    sc.put(x + dx, z, g + 2.0, (252, 222, 90), (240, 200, 50));
                    if env.night && (dx == 0 || dx == 4) {
                        sc.flag(x + dx, z, F_GLOW);
                    }
                }
            }
            for k in (0..bikes).filter(|k| k % nroads == i) {
                let east = k % 4 < 2;
                let off = unit(k as u64, 7 + i as u64) * span;
                let pos = if east { (off + env.secs * 3.0) % span } else { span - (off + env.secs * 3.0) % span };
                let (x, z) = (bx0 + pos as i32, z0 + if east { dp - 1 } else { 0 });
                let g = sc.height(x, z);
                if g < 1.5 {
                    sc.put(x, z, g + 1.3, lane_cols[k % 6], lane_cols[k % 6]);
                }
            }
        }
        // The ferry shuttles up and down the river.
        for line in tr["lines"].as_array().cloned().unwrap_or_default().iter().filter(|l| l["kind"] == "ferry" && l["stage"] == "open") {
            let pts = line_points(lay, &self.places, line);
            if pts.len() >= 2 {
                let (ya, yb) = (pts[0].1.1 as f32 * 2.0, pts[pts.len() - 1].1.1 as f32 * 2.0);
                let span = (yb - ya).max(1.0);
                let k = (env.secs * 2.0) % (2.0 * span);
                let z = (ya + if k < span { k } else { 2.0 * span - k }) as i32;
                let x = pts[0].1.0 as i32;
                for dz in 0..5 {
                    for dx in 0..2 {
                        sc.put(x + dx, z + dz, if dz == 2 { 1.4 } else { 0.2 }, (250, 250, 250), (30, 120, 150));
                    }
                }
            }
        }

        // People on their way from door to door, and out for a stroll.
        let me = self.selected_id();
        let behind = |x: i32, y: i32| lay.tiles.iter().any(|t| x >= t.r.x as i32 && x < (t.r.x + t.r.width) as i32 && y >= t.r.y as i32 && y < (t.r.y + t.r.height) as i32);
        let walk = |sc: &mut Scene, x: i32, y: i32, a: &Value| {
            if x < 0 || y < 0 || behind(x, y) {
                return;
            }
            let l = crate::tui::portrait::look(a);
            sc.person(x, y * 2, rgb_of(l.shirt), me == a["id"].as_u64() && self.focus == Focus::Agent);
        };
        let now = Instant::now();
        for w in &self.walkers {
            let Some(a) = self.agents.iter().find(|a| a["id"].as_u64() == Some(w.id)) else { continue };
            let Some(pts) = Self::route(lay, w.from, w.to) else { continue };
            let d = now.duration_since(w.start).as_secs_f32() * WALK_SPEED;
            if d <= poly_len(&pts) {
                let (x, y) = polyline_at(&pts, d);
                walk(&mut sc, x, y, a);
            }
        }
        let id_of: std::collections::HashMap<&str, u64> = self.places.iter().filter_map(|pl| Some((pl["name"].as_str()?, pl["id"].as_u64()?))).collect();
        for a in &self.agents {
            let act = a["activity"].as_str().unwrap_or("");
            let id = a["id"].as_u64().unwrap_or(0);
            if !matches!(act, "strolling" | "playing") || a["status"] != "alive" || self.walkers.iter().any(|w| w.id == id) {
                continue;
            }
            let Some(t) = a["place"].as_str().and_then(|n| id_of.get(n)).and_then(|pid| lay.tiles.iter().find(|t| t.id == *pid)) else { continue };
            let r = t.r;
            let (xa, ya, xb, yb) = (r.x as i32 - 1, r.y as i32 - 1, (r.x + r.width) as i32, (r.y + r.height) as i32);
            let pts = vec![(xa, yb), (xb, yb), (xb, ya), (xa, ya), (xa, yb)];
            let len = poly_len(&pts);
            let d = (unit(id, 7) * len + env.secs * if act == "playing" { 5.0 } else { 2.5 }) % len;
            let (x, y) = polyline_at(&pts, d);
            walk(&mut sc, x, y, a);
        }
        sc.finish();
        (sc, labels)
    }

    pub(in crate::tui) fn draw_map3d(&mut self, f: &mut Frame, area: Rect) {
        let side_w = if area.width >= 130 { 44 } else { 0 };
        let parts = Layout::horizontal([Constraint::Min(40), Constraint::Length(side_w)]).split(area);
        let (area, side) = (parts[0], parts[1]);
        let lay = self.map_layout(LW);
        let year = self.status["year"].as_f64().unwrap_or(0.0);
        let hour = if std::env::var("EDEN_SNAP_DAY").is_ok() { 12.0 } else if std::env::var("EDEN_SNAP_NIGHT").is_ok() { 23.0 } else { (year * 365.0 * 24.0) % 24.0 };
        let night = !(6.5..20.0).contains(&hour);
        let rainy = self.status["rainy"].as_bool() == Some(true);
        let snowy = rainy && self.status["season"].as_str() == Some("winter");
        let env = Env { night, dusk: (18.5..20.0).contains(&hour) || (6.5..7.5).contains(&hour), rainy, secs: self.started.elapsed().as_secs_f32(), tick: self.started.elapsed().as_millis() as u64 / 350, fp: 2.0 * TAN / (area.height.max(1) as f32 * 4.0), plan: self.cam.plan };

        // The camera circles the selected building.
        let (tx, tz) = lay
            .tiles
            .iter()
            .find(|t| t.id == self.sel_place)
            .map(|t| (t.r.x as f32 + t.r.width as f32 / 2.0, t.r.y as f32 * 2.0 + t.r.height as f32))
            .or(lay.plaza.map(|p| (p.x as f32 + p.width as f32 / 2.0, p.y as f32 * 2.0 + p.height as f32)))
            .unwrap_or((LW as f32 / 2.0, lay.height as f32));
        self.cam.step(tx, tz);
        let (sc, mut labels) = self.scene3d(&lay, &env);

        // Eight samples to a cell (two across, four down), so edges come out
        // smooth and each cell can show two colours side by side.
        let (cw, w, h) = (area.width as usize, area.width as usize * 2, area.height as usize * 4);
        if w == 0 || h == 0 {
            return;
        }
        let (sy, cy) = self.cam.yaw.sin_cos();
        let (sp, cp) = self.cam.pitch.sin_cos();
        let dist = self.cam.dist;
        let (plan, ctx, ctz) = (self.cam.plan, self.cam.tx, self.cam.tz);
        let eye: V3 = [self.cam.tx + dist * sy * cp, 0.5 + dist * sp, self.cam.tz + dist * cy * cp];
        let fwd: V3 = [-sy * cp, -sp, -cy * cp];
        let right: V3 = [cy, 0.0, -sy];
        let up: V3 = [-sy * sp, cp, -cy * sp];
        let aspect = w as f32 / h as f32;
        let (zenith, haze): (C, C) = if rainy && !night {
            ((110, 120, 134), (150, 156, 164))
        } else if night {
            ((8, 10, 28), (26, 32, 62))
        } else if env.dusk {
            ((60, 70, 130), (240, 160, 110))
        } else {
            ((70, 130, 210), (176, 208, 236))
        };

        let mut px: Vec<C> = vec![(0, 0, 0); w * h];
        let mut depth: Vec<f32> = vec![f32::MAX; w * h];
        let mut pick: Vec<u32> = vec![0; w * h];
        let row = |y: usize, px: &mut [C], depth: &mut [f32], pick: &mut [u32]| {
            let v = (1.0 - (y as f32 + 0.5) / h as f32 * 2.0) * TAN;
            for x in 0..w {
                let u = ((x as f32 + 0.5) / w as f32 * 2.0 - 1.0) * TAN * aspect;
                // The plan looks straight down everywhere; the city view fans out from the eye.
                let (eye, d): (V3, V3) = if plan { ([ctx + u * dist, dist, ctz - v * dist], [0.0, -1.0, 0.0]) } else { (eye, [fwd[0] + right[0] * u + up[0] * v, fwd[1] + right[1] * u + up[1] * v, fwd[2] + right[2] * u + up[2] * v]) };
                // Where the ray meets the plain, if that is before it reaches the model.
                let tp = if d[1] < -1e-4 { (0.3 - eye[1]) / d[1] } else { f32::MAX };
                let (gx, gz) = (eye[0] + d[0] * tp, eye[2] + d[2] * tp);
                let short = tp < f32::MAX && (gx < 0.0 || gz < 0.0 || gx >= sc.w as f32 || gz >= sc.h as f32);
                if let Some(hit) = sc.cast(eye, d).filter(|h| !short || h.t < tp) {
                    px[x] = sc.colour(&env, eye, d, &hit, haze);
                    depth[x] = hit.t;
                    pick[x] = sc.id[hit.i];
                } else if d[1] < -1e-4 {
                    // The plain beyond the model, fading into the haze.
                    let c = sc.outside(gx, gz);
                    let c = if night { night_tint(c, true) } else { c };
                    px[x] = if plan { c } else { mix(c, haze, ((tp - 160.0) / 900.0).clamp(0.0, 0.92)) };
                    depth[x] = tp;
                } else {
                    let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                    let c = mix(haze, zenith, (d[1] / len * 2.2).clamp(0.0, 1.0).powf(0.7));
                    px[x] = if night && hsh(x as u64 * 131, y as u64 * 71) % 331 == 0 { (235, 238, 250) } else { c };
                }
            }
        };
        // Bands of rows, one per core.
        let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4).min(16);
        let band = h.div_ceil(cores).max(1) * w;
        std::thread::scope(|s| {
            for (k, ((p, d), i)) in px.chunks_mut(band).zip(depth.chunks_mut(band)).zip(pick.chunks_mut(band)).enumerate() {
                let row = &row;
                s.spawn(move || {
                    for (j, ((p, d), i)) in p.chunks_mut(w).zip(d.chunks_mut(w)).zip(i.chunks_mut(w)).enumerate() {
                        row(k * (band / w) + j, p, d, i);
                    }
                });
            }
        });

        // A thin dark line where one thing stands in front of another, fading
        // out with distance: it keeps every building distinct.
        for y in 0..h - 1 {
            for x in 0..w - 1 {
                let k = y * w + x;
                let a = depth[k];
                for n in [k + 1, k + w] {
                    let b = depth[n];
                    if a == f32::MAX || b == f32::MAX {
                        continue;
                    }
                    let near = a.min(b);
                    if (a - b).abs() > if plan { 1.2 } else { 0.9 + 0.05 * near } {
                        let s = (1.7 - near * env.fp * 1.2).clamp(0.0, 1.0) * 0.34;
                        let far = if a > b { k } else { n };
                        px[far] = shade(px[far], 1.0 - s);
                    }
                }
            }
        }

        // Each cell: its four quarters (two samples each), split into the two
        // colours that fit them best and drawn with the matching block.
        const QUAD: [char; 8] = [' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛'];
        let buf = f.buffer_mut();
        for cy in 0..area.height as usize {
            for cx in 0..cw {
                let q: [[f32; 3]; 4] = std::array::from_fn(|k| {
                    let (x, y) = (cx * 2 + k % 2, cy * 4 + (k / 2) * 2);
                    let (a, b) = (px[y * w + x], px[(y + 1) * w + x]);
                    [(a.0 as f32 + b.0 as f32) / 2.0, (a.1 as f32 + b.1 as f32) / 2.0, (a.2 as f32 + b.2 as f32) / 2.0]
                });
                let mut best = (f32::MAX, 0usize, [0.0f32; 3], [0.0f32; 3]);
                for m in 0..8usize {
                    let (mut fg, mut bg, mut nf) = ([0.0f32; 3], [0.0f32; 3], 0.0f32);
                    for k in 0..4 {
                        let on = m >> k & 1 == 1;
                        for c in 0..3 {
                            if on { fg[c] += q[k][c] } else { bg[c] += q[k][c] }
                        }
                        nf += on as u8 as f32;
                    }
                    for c in 0..3 {
                        fg[c] /= nf.max(1.0);
                        bg[c] /= 4.0 - nf;
                    }
                    let err: f32 = (0..4).map(|k| (0..3).map(|c| (q[k][c] - if m >> k & 1 == 1 { fg[c] } else { bg[c] }).powi(2)).sum::<f32>()).sum();
                    // A plain cell unless splitting it really is closer.
                    if err + if m == 0 { 0.0 } else { 40.0 } < best.0 {
                        best = (err, m, fg, bg);
                    }
                }
                let (_, m, fg, bg) = best;
                let to = |c: [f32; 3]| Color::Rgb(c[0] as u8, c[1] as u8, c[2] as u8);
                if let Some(c) = buf.cell_mut((area.x + cx as u16, area.y + cy as u16)) {
                    c.set_char(QUAD[m]).set_fg(to(fg)).set_bg(to(bg));
                    if rainy && hsh(cx as u64 * 31 + env.tick, cy as u64 * 17 + env.tick / 2) % 29 == 0 {
                        let all = [(q[0][0] + q[1][0] + q[2][0] + q[3][0]) / 4.0, (q[0][1] + q[1][1] + q[2][1] + q[3][1]) / 4.0, (q[0][2] + q[1][2] + q[2][2] + q[3][2]) / 4.0];
                        c.set_char(if snowy { '❄' } else { '╱' }).set_fg(if snowy { Color::White } else { Color::Rgb(150, 180, 240) }).set_bg(to(all));
                    }
                }
            }
        }

        // Labels, most important first, where they fit and can be seen.
        let project = |p: V3| -> Option<(f32, f32, f32)> {
            if plan {
                return Some((((p[0] - ctx) / (TAN * aspect * dist) * 0.5 + 0.5) * w as f32, ((p[2] - ctz) / (TAN * dist) * 0.5 + 0.5) * h as f32, dist - p[1]));
            }
            let v = [p[0] - eye[0], p[1] - eye[1], p[2] - eye[2]];
            let zc = v[0] * fwd[0] + v[1] * fwd[1] + v[2] * fwd[2];
            if zc < 1.0 {
                return None;
            }
            let xs = (v[0] * right[0] + v[2] * right[2]) / (zc * TAN * aspect);
            let ys = (v[0] * up[0] + v[1] * up[1] + v[2] * up[2]) / (zc * TAN);
            Some(((xs * 0.5 + 0.5) * w as f32, (0.5 - ys * 0.5) * h as f32, zc))
        };
        labels.sort_by_key(|l| -l.pri);
        let mut rects: Vec<(Rect, u64)> = vec![];
        let mut taken: Vec<Rect> = vec![Rect { x: area.x, y: area.y, width: 34.min(area.width), height: 1 }];
        for l in &labels {
            let Some((sx, sy2, zc)) = project(l.p) else { continue };
            let len = l.text.chars().count() as i32;
            let (cx, cy) = ((sx / 2.0) as i32 - len / 2, (sy2 / 4.0) as i32);
            if !l.always {
                let on_screen = l.span * cw as f32 / (2.0 * zc * TAN * aspect);
                if cx < 0 || cx + len > cw as i32 || cy < 0 || cy >= area.height as i32 || on_screen < len as f32 * 1.15 {
                    continue;
                }
                let k = (sy2 as usize).min(h - 1) * w + (sx as usize).min(w - 1);
                if depth[k] < zc - 3.0 {
                    continue;
                }
            }
            let cx = cx.clamp(0, (cw as i32 - len).max(0));
            let cy = cy.clamp(0, area.height as i32 - 1);
            let r = Rect { x: area.x + cx as u16, y: area.y + cy as u16, width: (len as u16).min(area.width), height: 1 };
            if taken.iter().any(|t| t.y == r.y && r.x < t.x + t.width + 1 && t.x < r.x + r.width + 1) {
                continue;
            }
            for (k, ch) in l.text.chars().take(r.width as usize).enumerate() {
                if let Some(c) = buf.cell_mut((r.x + k as u16, r.y)) {
                    c.set_char(ch).set_style(Style::new().fg(l.fg).bg(l.bg).add_modifier(Modifier::BOLD));
                }
            }
            taken.push(r);
            if let Some(id) = l.id {
                rects.push((r, id));
            }
        }

        // The flat map in the corner: the whole town from above, north up,
        // the selection in gold and an arrow showing which way the camera looks.
        if self.cam.mini && area.width >= 80 && area.height >= 24 {
            let max_h = (area.height as i32 * 45 / 100).max(6);
            let mut mw = (area.width as i32 / 5).clamp(14, 44);
            let mut mh = (mw * sc.h / sc.w.max(1) / 2).max(3);
            if mh > max_h {
                mh = max_h;
                mw = (mh * 2 * sc.w / sc.h.max(1)).clamp(8, 44);
            }
            let (mx, my) = (area.x as i32 + 1, area.y as i32 + area.height as i32 - mh - 1);
            // One map pixel: the average of the ground and roofs under it.
            let sample = |pxx: i32, pyy: i32| -> (C, u32, bool) {
                let (xa, xb) = (pxx * sc.w / mw, ((pxx + 1) * sc.w / mw).max(pxx * sc.w / mw + 1));
                let (za, zb) = (pyy * sc.h / (mh * 2), ((pyy + 1) * sc.h / (mh * 2)).max(pyy * sc.h / (mh * 2) + 1));
                let (mut r, mut g, mut b, mut n, mut id, mut hot) = (0u32, 0u32, 0u32, 0u32, 0u32, false);
                for z in za..zb.min(sc.h) {
                    for x in xa..xb.min(sc.w) {
                        let i = (z * sc.w + x) as usize;
                        let c = sc.top[i];
                        r += c.0 as u32;
                        g += c.1 as u32;
                        b += c.2 as u32;
                        n += 1;
                        if sc.id[i] != 0 {
                            id = sc.id[i];
                            hot |= sc.ids[id as usize - 1] == self.sel_place;
                        }
                    }
                }
                let n = n.max(1);
                let c = ((r / n) as u8, (g / n) as u8, (b / n) as u8);
                (if hot { HI } else if night { night_tint(c, true) } else { c }, id, hot)
            };
            let title = " MAP · n hide ";
            for (k, ch) in title.chars().take(mw as usize).enumerate() {
                if let Some(c) = buf.cell_mut((mx as u16 + k as u16, (my - 1) as u16)) {
                    c.set_char(ch).set_style(Style::new().fg(Color::Rgb(230, 230, 236)).bg(Color::Rgb(24, 26, 36)).add_modifier(Modifier::BOLD));
                }
            }
            for cy in 0..mh {
                for cx in 0..mw {
                    let (t, id, _) = sample(cx, cy * 2);
                    let (b, id2, _) = sample(cx, cy * 2 + 1);
                    let cell = Rect { x: (mx + cx) as u16, y: (my + cy) as u16, width: 1, height: 1 };
                    if let Some(c) = buf.cell_mut((cell.x, cell.y)) {
                        c.set_char('▀').set_style(Style::new().fg(rgbc(t)).bg(rgbc(b)).remove_modifier(Modifier::BOLD));
                    }
                    let id = if id != 0 { id } else { id2 };
                    rects.push((cell, if id != 0 { sc.ids[id as usize - 1] } else { u64::MAX }));
                }
            }
            // Where the camera is looking, and which way.
            let look = if plan { '●' } else { ['↑', '↖', '←', '↙', '↓', '↘', '→', '↗'][(self.cam.yaw / std::f32::consts::FRAC_PI_4).round().rem_euclid(8.0) as usize % 8] };
            let (ax, ay) = ((self.cam.tx / sc.w as f32 * mw as f32) as i32, (self.cam.tz / sc.h as f32 * mh as f32) as i32);
            if let Some(c) = buf.cell_mut(((mx + ax.clamp(0, mw - 1)) as u16, (my + ay.clamp(0, mh - 1)) as u16)) {
                c.set_char(look).set_style(Style::new().fg(Color::Rgb(20, 16, 4)).bg(Color::Rgb(HI.0, HI.1, HI.2)).add_modifier(Modifier::BOLD));
            }
        }

        // What a click lands on: runs of cells showing the same building.
        for cy in 0..area.height as usize {
            let mut cx = 0;
            while cx < cw {
                // Whichever building shows most in the cell: try the lower samples first.
                let at = |cx: usize| [(0, 2), (1, 2), (0, 1), (1, 1), (0, 3), (1, 3), (0, 0), (1, 0)].iter().map(|(dx, dy)| pick[(cy * 4 + dy) * w + cx * 2 + dx]).find(|v| *v != 0).unwrap_or(0);
                let id = at(cx);
                let start = cx;
                while cx < cw && at(cx) == id {
                    cx += 1;
                }
                if id != 0 {
                    rects.push((Rect { x: area.x + start as u16, y: area.y + cy as u16, width: (cx - start) as u16, height: 1 }, sc.ids[id as usize - 1]));
                }
            }
        }
        self.tile_rects = rects;

        // Compass and what is switched on.
        let arrows = ['↑', '↗', '→', '↘', '↓', '↙', '←', '↖'];
        let turn = (self.cam.yaw / std::f32::consts::FRAC_PI_4).round() as i32;
        let ov = OVERLAYS[self.map_overlay % OVERLAYS.len()];
        let mut hud = vec![
            Span::styled(if plan { " 2D " } else { " 3D " }, Style::new().fg(Color::Rgb(10, 20, 24)).bg(Color::Rgb(120, 220, 230)).bold()),
            Span::styled(format!(" N{} ", if plan { '↑' } else { arrows[turn.rem_euclid(8) as usize] }), Style::new().fg(Color::White).bg(Color::Rgb(40, 44, 60)).bold()),
        ];
        if self.cam.orbit {
            hud.push(Span::styled(" orbit ", Style::new().fg(Color::Black).bg(Color::Yellow)));
        }
        if ov != "normal" {
            hud.push(Span::styled(format!(" {ov} "), Style::new().fg(Color::Black).bg(Color::LightGreen)));
        }
        if self.show_transit {
            hud.push(Span::styled(" transit ", Style::new().fg(Color::White).bg(Color::Rgb(90, 40, 140))));
        }
        let hud = Line::from(hud);
        let hw = (hud.width() as u16).min(area.width);
        f.render_widget(Paragraph::new(hud), Rect { x: area.x, y: area.y, width: hw, height: 1 });

        self.map_tiles = lay.tiles;
        if side.width > 0 {
            self.draw_inspector(f, side);
        }
    }

    /// Mouse on the 3D map: drag to turn and tilt, click to pick. True if it was used.
    pub(in crate::tui) fn mouse3d(&mut self, m: &ratatui::crossterm::event::MouseEvent) -> bool {
        if !self.cam.on || self.screen() != Screen::Map || self.mode != Mode::Normal {
            return false;
        }
        match m.kind {
            MouseEventKind::Down(MouseButton::Left) => self.cam.drag = Some((m.column, m.row, false)),
            MouseEventKind::Drag(MouseButton::Left) => {
                let Some((x, y, moved)) = self.cam.drag else { return true };
                let (dx, dy) = (m.column as f32 - x as f32, m.row as f32 - y as f32);
                if moved || dx.abs() + dy.abs() >= 2.0 {
                    self.cam.rotate(-dx * 0.03);
                    self.cam.tilt(dy * 0.05);
                    self.cam.orbit = false;
                    self.cam.drag = Some((m.column, m.row, true));
                }
            }
            MouseEventKind::Up(MouseButton::Left) => {
                if let Some((x, y, false)) = self.cam.drag.take() {
                    self.click(x, y);
                }
            }
            _ => return false,
        }
        true
    }
}
