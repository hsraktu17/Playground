//! The town map, painted cell by cell as an old European town: an old
//! town around Founders' Square (fountain, town hall with its clock, chapel
//! spire, domed bank and exchange) ringed by terraces of shops and cafés
//! with striped awnings; quarters of shared-wall buildings with gabled,
//! stepped and slate roofs and pastel fronts on cobbled lanes; industry
//! spread over three brick works quarters; boulevards with real buses and
//! cyclists; lamps that light at night; rain and snow. Walkers go from door
//! to door along the lanes. An inspector on the right shows the selection.

use super::portrait::face;
use super::*;
use ratatui::buffer::Buffer;

pub(super) const DISTRICTS: [(&str, Color); 11] = [
    ("OLD TOWN · FOUNDERS' SQUARE", Color::Rgb(255, 215, 120)),
    ("MARKET STREET", Color::Rgb(255, 160, 110)),
    ("UNIVERSITY QUARTER", Color::Rgb(140, 200, 255)),
    ("RESIDENTIAL", Color::Rgb(170, 200, 140)),
    ("GARDENS", Color::Rgb(140, 220, 140)),
    ("CIVIC QUARTER", Color::Rgb(200, 190, 230)),
    ("AIRPORT FIELDS · NEW EDGE OF TOWN", Color::Rgb(160, 220, 230)),
    ("NORTH WORKS", Color::Rgb(220, 150, 120)),
    ("RIVERSIDE WORKS", Color::Rgb(150, 190, 220)),
    ("CANAL YARDS", Color::Rgb(200, 180, 140)),
    ("THE RIDGE · PRIVATE ESTATES, PAST THE EDGE OF TOWN", Color::Rgb(230, 200, 140)),
];
/// Cobbled lanes inside each quarter.
const GROUND: [(u8, u8, u8); 11] = [
    (88, 80, 70),
    (84, 72, 64),
    (70, 74, 86),
    (78, 80, 70),
    (40, 86, 46),
    (80, 78, 90),
    (66, 74, 70),
    (74, 64, 60),
    (64, 70, 78),
    (72, 68, 60),
    (46, 92, 50),
];
const ROAD_NAMES: [&str; 3] = ["Grand Boulevard", "Via Mercato", "Canal Promenade"];
pub(super) const OVERLAYS: [&str; 4] = ["normal", "crowds", "mood", "money"];
/// Pastel house fronts, as on an old European street.
const PASTELS: [(u8, u8, u8); 8] = [(232, 200, 140), (214, 140, 110), (238, 226, 200), (170, 196, 214), (176, 210, 180), (226, 180, 186), (240, 214, 120), (200, 190, 226)];

const TW: u16 = 22;
const TH: u16 = 5;
const CW: u16 = 24;
const CH: u16 = 3;
const BAND: u16 = 3;
const VROAD: u16 = 3;
const PLAZA: u16 = 7;
/// The airport complex: as wide as the quarter allows, up to this, and this tall.
const AIRPORT_W: u16 = 96;
const AIRPORT_H: u16 = 13;

/// Which quarter a place belongs to. Companies are spread over the three
/// works quarters by `nth` (their order among companies).
pub(super) fn district_of(role: &str) -> usize {
    match role {
        "town_hall" | "court" | "exchange" | "bank" | "chapel" | "metro" => 0,
        "shop" | "cafe" | "pub" | "restaurant" => 0, // shops and cafés line the square
        "school" | "university" | "lab" | "tech_lab" => 2,
        "home" => 3,
        "park" | "sports" | "cemetery" => 4,
        "police" | "jail" | "rehab" | "hospital" | "office" => 5,
        "depot" | "mill" => 9,
        // Out on the new land past the canal, with room for runways.
        "airport" => 6,
        "tech_works" => 2,
        "hotel" | "store" => 0,
        "attraction" => 4,
        "factory" | "transit" => 8,
        "venture" => 5,
        // Out in the open country, well away from town.
        "estate" => 10,
        _ => 7,
    }
}

fn is_works(d: usize) -> bool {
    (7..=9).contains(&d)
}

pub(super) fn role_icon(role: &str, kind: &str) -> &'static str {
    match role {
        "town_hall" => "🏛",
        "court" => "⚖",
        "police" => "🚓",
        "jail" => "🔒",
        "rehab" => "🌱",
        "exchange" => "📈",
        "school" => "🏫",
        "university" => "🎓",
        "tech_lab" => "⚙",
        "depot" => "🚌",
        "metro" => "🚇",
        "airport" => "✈",
        "construction" => "🚧",
        "tech_works" => "💻",
        "hotel" => "🏨",
        "attraction" => "🎡",
        "factory" => "🏭",
        "store" => "🛍",
        "transit" => "🚉",
        "venture" => "★",
        "estate" => "♜",
        "mill" => "🪚",
        "company" => "🏭",
        _ => kind_icon(kind),
    }
}

fn role_tag(role: &str) -> &'static str {
    match role {
        "town_hall" => "TOWN HALL",
        "court" => "COURT",
        "police" => "POLICE",
        "jail" => "JAIL",
        "rehab" => "REHAB",
        "exchange" => "EXCHANGE",
        "bank" => "BANK",
        "hospital" => "HOSPITAL",
        "chapel" => "CHAPEL",
        "shop" => "GROCER",
        "cafe" => "CAFE",
        "pub" => "PUB",
        "restaurant" => "RESTAURANT",
        "school" => "SCHOOL",
        "university" => "UNIVERSITY",
        "lab" => "LAB",
        "home" => "HOMES",
        "park" => "PARK",
        "sports" => "SPORTS",
        "cemetery" => "CEMETERY",
        "depot" => "BUS DEPOT",
        "metro" => "METRO",
        "airport" => "AIRPORT",
        "construction" => "BUILDING SITE",
        "tech_works" => "TECH CO",
        "hotel" => "HOTEL",
        "attraction" => "ATTRACTION",
        "factory" => "FACTORY",
        "store" => "STORE",
        "transit" => "TRANSIT",
        "venture" => "VENTURE",
        "estate" => "PRIVATE ESTATE",
        "mill" => "WORKSHOP",
        "company" => "FACTORY",
        _ => "OFFICE",
    }
}

/// Wall and roof colours for each kind of building.
fn palette(role: &str) -> ((u8, u8, u8), (u8, u8, u8)) {
    match role {
        "town_hall" => ((214, 202, 170), (150, 60, 50)),
        "court" => ((196, 188, 210), (95, 80, 140)),
        "police" => ((70, 100, 180), (30, 50, 110)),
        "jail" => ((118, 118, 124), (64, 64, 70)),
        "rehab" => ((150, 200, 160), (60, 120, 80)),
        "exchange" => ((44, 66, 100), (210, 175, 60)),
        "bank" => ((220, 210, 178), (40, 100, 66)),
        "hospital" => ((236, 236, 242), (205, 55, 55)),
        "chapel" => ((226, 216, 196), (125, 95, 160)),
        "shop" => ((96, 176, 116), (40, 110, 60)),
        "cafe" => ((200, 150, 100), (110, 70, 40)),
        "pub" => ((160, 108, 56), (82, 50, 22)),
        "restaurant" => ((215, 118, 88), (140, 52, 40)),
        "school" => ((226, 176, 96), (165, 62, 42)),
        "university" => ((168, 64, 64), (92, 32, 32)),
        "lab" => ((186, 224, 234), (60, 132, 162)),
        "home" => ((226, 206, 176), (156, 84, 62)),
        "depot" => ((232, 192, 64), (120, 100, 30)),
        "metro" => ((60, 100, 210), (20, 40, 120)),
        "airport" => ((230, 232, 238), (60, 120, 190)),
        "construction" => ((150, 130, 100), (240, 190, 20)),
        "tech_works" => ((40, 44, 56), (0, 200, 170)),
        "hotel" => ((240, 220, 190), (150, 40, 60)),
        "attraction" => ((120, 200, 230), (230, 90, 140)),
        "factory" => ((150, 110, 90), (80, 60, 50)),
        "store" => ((240, 200, 210), (170, 60, 110)),
        "transit" => ((200, 200, 160), (90, 90, 60)),
        "venture" => ((210, 200, 240), (110, 80, 170)),
        "estate" => ((242, 232, 208), (120, 50, 40)),
        "mill" => ((156, 116, 76), (92, 62, 40)),
        "company" => ((136, 142, 152), (82, 88, 100)),
        _ => ((180, 180, 190), (100, 100, 110)),
    }
}

fn rgbc(c: (u8, u8, u8)) -> Color {
    Color::Rgb(c.0, c.1, c.2)
}

fn shade(c: (u8, u8, u8), k: f32) -> (u8, u8, u8) {
    ((c.0 as f32 * k).min(255.0) as u8, (c.1 as f32 * k).min(255.0) as u8, (c.2 as f32 * k).min(255.0) as u8)
}

fn night_tint(c: (u8, u8, u8), night: bool) -> (u8, u8, u8) {
    if !night {
        return c;
    }
    ((c.0 as f32 * 0.45) as u8 + 8, (c.1 as f32 * 0.45) as u8 + 10, (c.2 as f32 * 0.55) as u8 + 28)
}

fn heat(v: f64) -> (u8, u8, u8) {
    let v = v.clamp(0.0, 1.0);
    if v < 0.33 {
        (80, 130, 230)
    } else if v < 0.55 {
        (90, 200, 110)
    } else if v < 0.8 {
        (230, 200, 70)
    } else {
        (240, 90, 70)
    }
}

fn readable(bg: (u8, u8, u8)) -> Color {
    let l = 0.299 * bg.0 as f32 + 0.587 * bg.1 as f32 + 0.114 * bg.2 as f32;
    if l > 140.0 { Color::Rgb(25, 25, 30) } else { Color::Rgb(245, 245, 245) }
}

fn hsh(a: u64, b: u64) -> u64 {
    let mut x = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    x ^= x >> 29;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^ (x >> 32)
}

/// Paints into the frame buffer in map coordinates (scrolled, clipped).
struct Painter<'a> {
    buf: &'a mut Buffer,
    clip: Rect,
    scroll: u16,
}

impl Painter<'_> {
    fn cell(&mut self, x: u16, y: u16) -> Option<&mut ratatui::buffer::Cell> {
        if y < self.scroll {
            return None;
        }
        let (sx, sy) = (self.clip.x + x, self.clip.y + y - self.scroll);
        if sx >= self.clip.x + self.clip.width || sy >= self.clip.y + self.clip.height {
            return None;
        }
        self.buf.cell_mut((sx, sy))
    }
    fn put(&mut self, x: u16, y: u16, s: &str, fg: Color, bg: Color, bold: bool) {
        let mut cx = x;
        for ch in s.chars() {
            if let Some(c) = self.cell(cx, y) {
                c.set_char(ch).set_fg(fg).set_bg(bg);
                if bold {
                    c.set_style(Style::new().add_modifier(Modifier::BOLD));
                }
            }
            cx += 1;
        }
    }
    fn glyph(&mut self, x: u16, y: u16, ch: char, fg: Color) {
        if let Some(c) = self.cell(x, y) {
            c.set_char(ch).set_fg(fg);
        }
    }
    fn fill(&mut self, r: Rect, ch: char, fg: Color, bg: Color) {
        for y in r.y..r.y + r.height {
            for x in r.x..r.x + r.width {
                if let Some(c) = self.cell(x, y) {
                    c.set_char(ch).set_fg(fg).set_bg(bg);
                }
            }
        }
    }
    fn centered(&mut self, r: Rect, y: u16, s: &str, fg: Color, bg: Color, bold: bool) {
        let s: String = s.chars().take(r.width as usize).collect();
        let x = r.x + (r.width.saturating_sub(s.chars().count() as u16)) / 2;
        self.put(x, y, &s, fg, bg, bold);
    }
}


/// Someone on their way from one building to another.
pub(super) struct Walker {
    pub id: u64,
    pub from: u64,
    pub to: u64,
    pub start: std::time::Instant,
}

fn polyline_at(pts: &[(i32, i32)], d: f32) -> (i32, i32) {
    let mut left = d;
    for w in pts.windows(2) {
        let seg = ((w[1].0 - w[0].0).abs() + (w[1].1 - w[0].1).abs()) as f32;
        if left <= seg {
            let k = if seg == 0.0 { 0.0 } else { left / seg };
            return (w[0].0 + ((w[1].0 - w[0].0) as f32 * k).round() as i32, w[0].1 + ((w[1].1 - w[0].1) as f32 * k).round() as i32);
        }
        left -= seg;
    }
    *pts.last().unwrap_or(&(0, 0))
}

fn poly_len(pts: &[(i32, i32)]) -> f32 {
    pts.windows(2).map(|w| ((w[1].0 - w[0].0).abs() + (w[1].1 - w[0].1).abs()) as f32).sum()
}

pub(super) const WALK_SPEED: f32 = 14.0; // cells per second

impl App {
    /// The route between two buildings: out of the door, along the gap to
    /// the pavement by the nearest road, along it, across, and in.
    pub(super) fn route(lay: &MapLayout, from: u64, to: u64) -> Option<Vec<(i32, i32)>> {
        let a = lay.tiles.iter().find(|t| t.id == from)?.r;
        let b = lay.tiles.iter().find(|t| t.id == to)?.r;
        let door = |r: Rect| ((r.x + r.width / 2) as i32, (r.y + r.height) as i32);
        let (ax, ay) = door(a);
        let (bx, by) = door(b);
        if ay == by {
            return Some(vec![(ax, ay), (bx, by)]);
        }
        // Along the lane to the quarter's pavement, then to the road.
        let edge = |r: Rect| lay.districts.iter().find(|(_, d)| r.x >= d.x && r.x < d.x + d.width && r.y >= d.y && r.y < d.y + d.height).map(|(_, d)| d.x as i32).unwrap_or(r.x as i32 - 1);
        let (e1, e2) = (edge(a), edge(b));
        let py = match lay.roads.iter().min_by_key(|ry| (**ry as i32 - ay).abs()) {
            Some(ry) if (*ry as i32) >= ay => *ry as i32 - 1,
            Some(ry) => (*ry + BAND) as i32,
            None => ay,
        };
        Some(vec![(ax, ay), (e1, ay), (e1, py), (e2, py), (e2, by), (bx, by)])
    }

    fn paint_people(&self, p: &mut Painter, lay: &MapLayout) {
        let now = std::time::Instant::now();
        let secs = self.started.elapsed().as_secs_f32();
        let sel = self.selected_id();
        let behind = |x: i32, y: i32| lay.tiles.iter().any(|t| x >= t.r.x as i32 && x < (t.r.x + t.r.width) as i32 && y >= t.r.y as i32 && y < (t.r.y + t.r.height) as i32);
        let by_id = |id: u64| self.agents.iter().find(|a| a["id"].as_u64() == Some(id));
        let draw = |p: &mut Painter, x: i32, y: i32, a: &Value, step: bool| {
            if x < 0 || y < 0 || behind(x, y) {
                return;
            }
            let l = super::portrait::look(a);
            let me = sel == a["id"].as_u64();
            p.glyph(x as u16, y as u16, if me { '◉' } else if step { '☻' } else { '☺' }, if me { Color::Yellow } else { l.shirt });
            if me {
                let n: String = a["name"].as_str().unwrap_or("").split(' ').next().unwrap_or("").to_string();
                p.put(x as u16 + 1, y as u16, &n, Color::Yellow, Color::Rgb(30, 30, 30), true);
            }
        };
        // Commuters.
        for w in &self.walkers {
            let Some(a) = by_id(w.id) else { continue };
            let Some(pts) = Self::route(lay, w.from, w.to) else { continue };
            let d = now.duration_since(w.start).as_secs_f32() * WALK_SPEED;
            if d > poly_len(&pts) {
                continue;
            }
            let (x, y) = polyline_at(&pts, d);
            draw(p, x, y, a, (d as i32) % 2 == 0);
        }
        // Strollers and players circle the place they are at.
        let id_of: std::collections::HashMap<&str, u64> = self.places.iter().filter_map(|pl| Some((pl["name"].as_str()?, pl["id"].as_u64()?))).collect();
        for a in &self.agents {
            let act = a["activity"].as_str().unwrap_or("");
            if !matches!(act, "strolling" | "playing") || a["status"] != "alive" {
                continue;
            }
            let id = a["id"].as_u64().unwrap_or(0);
            if self.walkers.iter().any(|w| w.id == id) {
                continue;
            }
            let Some(t) = a["place"].as_str().and_then(|n| id_of.get(n)).and_then(|pid| lay.tiles.iter().find(|t| t.id == *pid)) else { continue };
            let r = t.r;
            let (x0, y0, x1, y1) = (r.x as i32 - 1, r.y as i32 - 1, (r.x + r.width) as i32, (r.y + r.height) as i32);
            let pts = vec![(x0, y1), (x1, y1), (x1, y0), (x0, y0), (x0, y1)];
            let len = poly_len(&pts);
            let speed = if act == "playing" { 5.0 } else { 2.5 };
            let d = ((hsh(id, 7) % 1000) as f32 / 1000.0 * len + secs * speed) % len;
            let (x, y) = polyline_at(&pts, d);
            draw(p, x, y, a, (d as i32) % 2 == 0);
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct MapTile {
    pub id: u64,
    pub r: Rect,
    pub compact: bool,
}

pub(super) struct MapLayout {
    pub tiles: Vec<MapTile>,
    pub districts: Vec<(usize, Rect)>,
    pub roads: Vec<u16>,
    pub vroads: Vec<(u16, u16, u16)>, // x, y0, y1
    pub plaza: Option<Rect>,
    pub height: u16,
}

impl App {
    pub(super) fn map_layout(&self, w: u16) -> MapLayout {
        let mut groups: [Vec<&Value>; 11] = Default::default();
        let mut nth = 0usize;
        for p in &self.places {
            let role = p["role"].as_str().unwrap_or("");
            // A building site stands where the finished building will go.
            let mut d = if role == "construction" { district_of(p["site"]["site_for"].as_str().unwrap_or("")) } else { district_of(role) };
            if d == 7 {
                d = [7, 8, 9][nth % 3];
                nth += 1;
            }
            groups[d].push(p);
        }
        // Civic buildings first so they get the rows facing the square.
        groups[0].sort_by_key(|p| !matches!(p["role"].as_str().unwrap_or(""), "town_hall" | "metro" | "chapel" | "court" | "bank" | "exchange"));
        let sides: u16 = if groups[0].len() > 6 { 2 } else { 1 };
        let per_row: u16 = (groups[0].len() as u16).div_ceil(2 * sides).max(1);
        let square_h: u16 = 4 + 2 * sides * (TH + 1) - 2 + PLAZA;
        // North to south: learning and the north works; the old town around
        // its square, with the civic quarter east; homes,
        // gardens and the riverside works; the canal yards; and out past
        // them, on the new edge of town, the airport fields.
        let rows: [&[usize]; 6] = [&[2, 7], &[0, 5], &[3, 4, 8], &[9], &[6], &[10]];
        let mut out = MapLayout { tiles: vec![], districts: vec![], roads: vec![], vroads: vec![], plaza: None, height: 0 };
        let size = |d: usize| if is_works(d) { (CW, CH) } else { (TW, TH) };
        let min_w = |d: usize| {
            let (cw, _) = size(d);
            let n = groups[d].len() as u16;
            if d == 0 { per_row * cw + 2 } else { cw + 2 + if n > 1 { 2 } else { 0 } }
        };
        // Split rows that do not fit the width into several.
        let mut chunks: Vec<Vec<usize>> = vec![];
        for row in rows.iter() {
            let mut cur: Vec<usize> = vec![];
            let mut used = 0u16;
            for d in row.iter().copied().filter(|d| !groups[*d].is_empty()) {
                let need = min_w(d) + if cur.is_empty() { 0 } else { VROAD };
                if !cur.is_empty() && used + need > w {
                    chunks.push(std::mem::take(&mut cur));
                    used = 0;
                }
                used += min_w(d) + if cur.is_empty() { 0 } else { VROAD };
                cur.push(d);
            }
            if !cur.is_empty() {
                chunks.push(cur);
            }
        }
        let mut y = 0u16;
        let nrows = chunks.len();
        for (ri, ds) in chunks.iter().enumerate() {
            // Give columns, one at a time, to whichever quarter is tallest,
            // so the quarters in a row come out about the same height.
            let gaps = VROAD * (ds.len() as u16 - 1);
            let mut cols: Vec<u16> = ds.iter().map(|d| if *d == 0 { per_row } else { 1 }).collect();
            let width_of = |d: usize, c: u16| c * size(d).0 + 2;
            let height_of = |d: usize, c: u16| {
                let n = groups[d].len() as u16;
                if d == 0 { square_h } else if d == 6 && groups[6].iter().any(|p| p["role"] == "airport") { 3 + (AIRPORT_H + 1) * n } else { 3 + n.div_ceil(c.max(1)) * (size(d).1 + 1) }
            };
            loop {
                let used: u16 = ds.iter().zip(&cols).map(|(d, c)| width_of(*d, *c)).sum::<u16>() + gaps;
                let Some(k) = (0..ds.len())
                    .filter(|k| ds[*k] != 0 && cols[*k] < groups[ds[*k]].len() as u16 && used + size(ds[*k]).0 <= w)
                    .max_by_key(|k| height_of(ds[*k], cols[*k]))
                else {
                    break;
                };
                cols[k] += 1;
            }
            let used: u16 = ds.iter().zip(&cols).map(|(d, c)| width_of(*d, *c)).sum::<u16>() + gaps;
            let spare = w.saturating_sub(used);
            let mut x = 0u16;
            let mut row_h = 0u16;
            for (k, d) in ds.iter().enumerate() {
                let (cw, ch) = size(*d);
                let dw = if k == ds.len() - 1 { w.saturating_sub(x) } else { width_of(*d, cols[k]) + spare / ds.len() as u16 };
                let n = groups[*d].len() as u16;
                let cols = if *d == 0 { (dw.saturating_sub(2) / cw).max(1) } else { cols[k] };
                let ids: Vec<u64> = groups[*d].iter().map(|p| p["id"].as_u64().unwrap_or(0)).collect();
                let dh;
                if *d == 0 && cols >= per_row {
                    // The square: civic buildings face each other across it,
                    // with a second terrace of shops and cafés behind them.
                    let inner_top = y + 2 + (sides - 1) * (TH + 1);
                    let plaza_y = inner_top + TH;
                    let inner_bot = plaza_y + PLAZA;
                    let mut slots = vec![inner_top, inner_bot];
                    if sides == 2 {
                        slots.push(y + 2);
                        slots.push(inner_bot + TH + 1);
                    }
                    let x0 = x + 1 + (dw.saturating_sub(2 + per_row * cw)) / 2;
                    for (i, id) in ids.iter().enumerate() {
                        let (slot, c) = (i as u16 / per_row, i as u16 % per_row);
                        let Some(ty) = slots.get(slot as usize) else { break };
                        out.tiles.push(MapTile { id: *id, r: Rect { x: x0 + c * cw, y: *ty, width: cw, height: ch }, compact: false });
                    }
                    out.plaza = Some(Rect { x: x + 1, y: plaza_y, width: dw.saturating_sub(2), height: PLAZA });
                    dh = square_h;
                } else if *d == 6 && groups[6].iter().any(|p| p["role"] == "airport") {
                    // The airport fields: each airport is a whole complex
                    // (terminal, tower, apron, hangar, runway), the full width
                    // of the quarter; anything else out here sits below.
                    let mut yy = y + 2;
                    let aw = dw.saturating_sub(2).min(AIRPORT_W).max(TW);
                    let ax = x + 1 + (dw.saturating_sub(2 + aw)) / 2;
                    let rest: Vec<u64> = groups[6].iter().filter(|p| p["role"] != "airport").map(|p| p["id"].as_u64().unwrap_or(0)).collect();
                    for p in groups[6].iter().filter(|p| p["role"] == "airport") {
                        out.tiles.push(MapTile { id: p["id"].as_u64().unwrap_or(0), r: Rect { x: ax, y: yy, width: aw, height: AIRPORT_H }, compact: false });
                        yy += AIRPORT_H + 1;
                    }
                    let per = (dw.saturating_sub(2) / cw).max(1);
                    for (i, id) in rest.iter().enumerate() {
                        let (c, r) = (i as u16 % per, i as u16 / per);
                        out.tiles.push(MapTile { id: *id, r: Rect { x: x + 1 + c * cw, y: yy + r * (ch + 1), width: cw, height: ch }, compact: false });
                    }
                    dh = yy - y + 1 + (rest.len() as u16).div_ceil(per) * (ch + 1);
                } else {
                    // Terraced: neighbours share walls; a lane between rows.
                    let rws = n.div_ceil(cols);
                    let used = cols.min(n) * cw;
                    let x0 = x + 1 + (dw.saturating_sub(2 + used)) / 2;
                    for (i, id) in ids.iter().enumerate() {
                        let (c, r) = (i as u16 % cols, i as u16 / cols);
                        out.tiles.push(MapTile { id: *id, r: Rect { x: x0 + c * cw, y: y + 2 + r * (ch + 1), width: cw, height: ch }, compact: is_works(*d) });
                    }
                    dh = 3 + rws * (ch + 1);
                }
                out.districts.push((*d, Rect { x, y, width: dw, height: dh }));
                row_h = row_h.max(dh);
                x += dw;
                if k < ds.len() - 1 {
                    out.vroads.push((x, y, 0));
                    x += VROAD;
                }
            }
            for v in out.vroads.iter_mut().filter(|v| v.1 == y) {
                v.2 = y + row_h;
            }
            for d in out.districts.iter_mut().filter(|d| d.1.y == y) {
                d.1.height = row_h;
            }
            y += row_h;
            if ri + 1 < nrows {
                out.roads.push(y);
                y += BAND;
            }
        }
        out.height = y;
        out
    }

    pub(super) fn draw_map(&mut self, f: &mut Frame, area: Rect) {
        if self.places.is_empty() {
            f.render_widget(Paragraph::new("Waiting for the town…").dark_gray(), area);
            return;
        }
        let side_w = if area.width >= 130 { 44 } else { 0 };
        let parts = Layout::horizontal([Constraint::Min(40), Constraint::Length(side_w)]).split(area);
        let (area, side) = (parts[0], parts[1]);
        let lay = self.map_layout(area.width);
        if let Some(t) = lay.tiles.iter().find(|t| t.id == self.sel_place) {
            let top = t.r.y.saturating_sub(2);
            if top < self.map_scroll {
                self.map_scroll = top;
            }
            if t.r.y + t.r.height + 1 > self.map_scroll + area.height {
                self.map_scroll = t.r.y + t.r.height + 1 - area.height;
            }
        }
        self.map_scroll = self.map_scroll.min(lay.height.saturating_sub(area.height));
        let sc = self.map_scroll;

        // World state.
        let tr = self.transit.clone();
        let cong = tr["roads"]["congestion"].as_f64().unwrap_or(0.3);
        let built = tr["roads"]["built"].as_bool() != Some(false);
        let buses = tr["bus"]["buses"].as_u64().unwrap_or(0) as usize;
        let cyclists = tr["commutes"]["cycles"].as_u64().unwrap_or(0) as usize;
        let metro = tr["metro"]["stage"].as_str() == Some("open");
        let tick = self.started.elapsed().as_millis() as u64 / 350;
        let year = self.status["year"].as_f64().unwrap_or(0.0);
        let hour = (year * 365.0 * 24.0) % 24.0;
        let night = !(6.5..20.0).contains(&hour);
        let dusk = (18.5..20.0).contains(&hour) || (6.5..7.5).contains(&hour);
        let weekend = self.status["weekend"].as_bool() == Some(true);
        let rush = if night { 0.25 } else if !weekend && ((7.0..9.5).contains(&hour) || (16.5..18.5).contains(&hour)) { 2.0 } else { 1.0 };
        let rainy = self.status["rainy"].as_bool() == Some(true);
        let snowy = rainy && self.status["season"].as_str() == Some("winter");
        let nt = |c: (u8, u8, u8)| rgbc(night_tint(if dusk { shade(c, 0.8) } else { c }, night));
        let ov = OVERLAYS[self.map_overlay % OVERLAYS.len()];
        let places = self.places.clone();
        let sel = self.sel_place;

        let buf = f.buffer_mut();
        let mut p = Painter { buf, clip: area, scroll: sc };
        let asphalt = nt((42, 42, 48));
        let pavement = nt((92, 92, 98));
        // Base: grass everywhere (edges), then roads, then blocks.
        p.fill(Rect { x: 0, y: sc, width: area.width, height: area.height }, ' ', Color::Reset, nt((30, 66, 38)));

        // Quarters: stone pavement with lamp posts, cobbled lanes, a sign.
        for (d, r) in &lay.districts {
            p.fill(*r, ' ', Color::Reset, pavement);
            for x in r.x..r.x + r.width {
                for yy in [r.y, r.y + r.height - 1] {
                    if (x + 3) % 12 == 0 {
                        if night {
                            p.put(x, yy, "¡", Color::Rgb(255, 225, 120), nt((120, 110, 70)), true);
                        } else {
                            p.glyph(x, yy, '¡', Color::Rgb(60, 60, 64));
                        }
                    } else if (x + yy) % 2 == 0 {
                        p.glyph(x, yy, '▫', nt((112, 112, 116)));
                    }
                }
            }
            let inner = Rect { x: r.x + 1, y: r.y + 1, width: r.width.saturating_sub(2), height: r.height.saturating_sub(2) };
            let g = GROUND[*d];
            p.fill(inner, ' ', Color::Reset, nt(g));
            // Cobbles (grass in the gardens).
            for yy in inner.y..inner.y + inner.height {
                for xx in inner.x..inner.x + inner.width {
                    if *d == 4 || *d == 10 {
                        if hsh(xx as u64, yy as u64) % 9 == 0 {
                            p.glyph(xx, yy, '"', nt(shade(g, 1.5)));
                        }
                    } else if (xx + (yy % 2) * 2) % 4 == 0 {
                        p.glyph(xx, yy, '◦', nt(shade(g, 1.35)));
                    }
                }
            }
            let (name, c) = DISTRICTS[*d];
            let ids: Vec<u64> = lay.tiles.iter().filter(|t| t.r.y > r.y && t.r.y < r.y + r.height && t.r.x >= r.x && t.r.x < r.x + r.width).map(|t| t.id).collect();
            let people: usize = places.iter().filter(|pl| pl["id"].as_u64().map(|i| ids.contains(&i)).unwrap_or(false)).map(|pl| pl["here"].as_array().map(|h| h.len()).unwrap_or(0)).sum();
            let label = format!(" {name} ");
            let cc = if let Color::Rgb(a, b, cc) = c { (a, b, cc) } else { (200, 200, 200) };
            p.put(inner.x + 1, inner.y, &label, Color::Rgb(20, 20, 24), nt(cc), true);
            p.put(inner.x + 1 + label.chars().count() as u16, inner.y, &format!(" {people} people · {} places ", ids.len()), nt((230, 230, 230)), nt(shade(g, 0.6)), false);
        }

        // Founders' Square: stone, a fountain, plane trees, benches.
        if let Some(pz) = lay.plaza {
            let stone = (156, 142, 118);
            p.fill(pz, ' ', Color::Reset, nt(stone));
            for yy in pz.y..pz.y + pz.height {
                for xx in pz.x..pz.x + pz.width {
                    let cx = xx as i32 - (pz.x + pz.width / 2) as i32;
                    let cy = yy as i32 - (pz.y + pz.height / 2) as i32;
                    // Concentric paving around the fountain.
                    let ring = ((cx * cx) as f32 / 9.0 + (cy * cy) as f32).sqrt() as i32;
                    if ring % 2 == 0 {
                        p.glyph(xx, yy, '·', nt(shade(stone, 0.75)));
                    }
                }
            }
            let (fx, fy) = (pz.x + pz.width / 2, pz.y + pz.height / 2);
            let wv = if tick % 2 == 0 { "≈∼≈∼≈" } else { "∼≈∼≈∼" };
            p.put(fx - 4, fy - 1, "╭───────╮", nt((210, 210, 215)), nt(stone), false);
            p.put(fx - 4, fy, "│", nt((210, 210, 215)), nt(stone), false);
            p.put(fx - 3, fy, &format!("{} ", &wv[..]), nt((170, 220, 255)), nt((50, 110, 190)), false);
            p.put(fx - 2, fy, &wv[..], nt((170, 220, 255)), nt((50, 110, 190)), false);
            p.put(fx - 3, fy, " ", Color::Reset, nt((50, 110, 190)), false);
            p.put(fx + 3, fy, " ", Color::Reset, nt((50, 110, 190)), false);
            p.put(fx, fy, if tick % 3 == 0 { "❉" } else { "✻" }, Color::White, nt((50, 110, 190)), true);
            p.put(fx + 4, fy, "│", nt((210, 210, 215)), nt(stone), false);
            p.put(fx - 4, fy + 1, "╰───────╯", nt((210, 210, 215)), nt(stone), false);
            for (tx, ty) in [(pz.x + 2, pz.y + 1), (pz.x + pz.width - 3, pz.y + 1), (pz.x + 2, pz.y + pz.height - 2), (pz.x + pz.width - 3, pz.y + pz.height - 2)] {
                p.put(tx, ty, "♣", nt((40, 120, 50)), nt((70, 90, 60)), true);
            }
            for bx in [fx.saturating_sub(16), fx + 13] {
                p.put(bx, fy, "▬▬", nt((120, 80, 45)), nt(stone), false);
            }
            let sign = " FOUNDERS' SQUARE ";
            p.centered(pz, pz.y + pz.height - 1, sign, Color::Rgb(60, 50, 40), nt(stone), true);
        }

        // Roads.
        let mut bus_marks: Vec<(u16, u16)> = vec![];
        let lane_cols = [(230, 80, 70), (90, 150, 240), (240, 220, 90), (235, 235, 235), (110, 210, 120), (200, 120, 220)];
        for (i, ry) in lay.roads.iter().enumerate() {
            let band = Rect { x: 0, y: *ry, width: area.width, height: BAND };
            p.fill(band, ' ', Color::Reset, asphalt);
            let w = area.width as u64;
            // Centre line.
            for x in 0..area.width {
                if built && (x / 2) % 2 == 0 {
                    p.glyph(x, ry + 1, '─', nt((220, 190, 70)));
                } else if !built && x % 3 == 0 {
                    p.glyph(x, ry + 1, '┄', nt((140, 110, 80)));
                }
            }
            // Real traffic only: Eden's actual buses, and the people who
            // actually cycle (most of them on the road at rush hour).
            let nroads = lay.roads.len().max(1);
            let running = tr["bus"]["running"].as_bool() != Some(false);
            for k in (0..if running { buses } else { 0 }).filter(|k| k % nroads == i) {
                let lane = if k % 2 == 0 { 0u16 } else { 2 };
                let off = hsh(k as u64, 99) % w;
                let pos = if lane == 0 { (off + tick / 2) % w } else { (off + w * 8 - (tick / 2) % w) % w };
                bus_marks.push(((pos % w.saturating_sub(5).max(1)) as u16, ry + lane));
            }
            let share = if night { 0.03 } else if rush > 1.5 { 0.5 } else { 0.12 };
            let bikes = (cyclists as f64 * share).round() as usize;
            for k in (0..bikes).filter(|k| k % nroads == i) {
                let lane = if k % 4 < 2 { 0u16 } else { 2 };
                let off = hsh(k as u64, 7 + i as u64) % w;
                let pos = if lane == 0 { (off + tick) % w } else { (off + w * 8 - tick % w) % w };
                if let Some(c) = p.cell(pos as u16, ry + lane) {
                    if c.symbol() == " " {
                        c.set_char('⊶').set_fg(rgbc(lane_cols[k % 6]));
                    }
                }
            }
            // Street sign.
            let name = ROAD_NAMES.get(i).copied().unwrap_or("Road");
            let sign = format!(" {name} ");
            p.put(3, ry + 1, &sign, Color::White, Color::Rgb(30, 110, 60), true);
            if built {
                let info = format!(" {:.0}% busy{} ", cong * 100.0, if rush > 1.5 { " · rush hour" } else { "" });
                p.put(area.width.saturating_sub(info.chars().count() as u16 + 3), ry + 1, &info, Color::Rgb(20, 20, 20), Color::Rgb(200, 200, 200), false);
            } else {
                p.put(4 + sign.chars().count() as u16, ry + 1, " dirt track ", Color::Rgb(20, 20, 20), Color::Rgb(160, 130, 90), false);
            }
        }
        for (x, y0, y1) in &lay.vroads {
            let r = Rect { x: *x, y: *y0, width: VROAD, height: y1 - y0 };
            p.fill(r, ' ', Color::Reset, asphalt);
            for yy in *y0..*y1 {
                if built && yy % 2 == 0 {
                    p.glyph(x + 1, yy, '╎', nt((220, 190, 70)));
                }
                let h = hsh(*x as u64, (yy as u64 + tick) / 2);
                if !night && cyclists > 0 && h % 37 == 0 {
                    p.glyph(*x + if h % 2 == 0 { 0 } else { 2 }, yy, '⊶', rgbc(lane_cols[(h % 6) as usize]));
                }
            }
            // Zebra crossings where the side road meets the main roads.
            for ry in &lay.roads {
                if *ry == *y1 || ry + BAND == *y0 {
                    for dx in 0..VROAD {
                        for lane in 0..BAND {
                            p.put(x + dx, ry + lane, if lane == 1 && metro { "M" } else { "▒" }, if lane == 1 && metro { Color::White } else { nt((210, 210, 210)) }, if lane == 1 && metro { Color::Rgb(40, 80, 200) } else { asphalt }, metro && lane == 1);
                        }
                    }
                }
            }
        }

        // Buildings.
        self.tile_rects.clear();
        for t in &lay.tiles {
            let Some(pl) = places.iter().find(|x| x["id"].as_u64() == Some(t.id)) else { continue };
            let role = pl["role"].as_str().unwrap_or("");
            let here = pl["here"].as_array().cloned().unwrap_or_default();
            let n = here.len();
            let is_sel = t.id == sel;
            let (mut wall, roof) = palette(role);
            match ov {
                "crowds" => wall = if n == 0 { (70, 70, 76) } else { heat(n as f64 / 12.0) },
                "mood" => wall = pl["mood"].as_f64().map(|m| heat(1.0 - m)).unwrap_or((70, 70, 76)),
                "money" => wall = pl["money"].as_f64().map(|v| heat(1.0 - v.max(1.0).log10() / 6.0)).unwrap_or((70, 70, 76)),
                _ => {}
            }
            let r = t.r;
            let name = pl["name"].as_str().unwrap_or("");
            let badge = pl["badge"].as_str().unwrap_or("").to_string();
            let trend = pl["trend"].as_i64().unwrap_or(0);
            let ground = lay.districts.iter().find(|(_, d)| r.x >= d.x && r.x < d.x + d.width && r.y >= d.y && r.y < d.y + d.height).map(|(d, _)| GROUND[*d]).unwrap_or((40, 40, 40));
            let gbg = nt(ground);
            let hi = Color::Rgb(255, 225, 90);
            let awake = here.iter().filter(|a| a["status"] != "asleep" && a["activity"] != "sleeping").count();
            if t.compact {
                // Brick works: sawtooth north-light roof, chimney, brick front.
                let brick = if ov == "normal" { shade((150, 74, 54), 0.85 + (hsh(t.id, 5) % 30) as f32 / 100.0) } else { wall };
                let wb = nt(brick);
                for dx in 0..r.width {
                    let ch = if dx >= r.width - 3 { ' ' } else if dx % 3 == 2 { '▕' } else if dx % 3 == 0 { '◢' } else { '█' };
                    p.glyph(r.x + dx, r.y, ch, if is_sel { hi } else { nt((96, 102, 112)) });
                }
                p.put(r.x + r.width - 3, r.y, "▐█", nt((110, 60, 45)), gbg, false);
                if awake > 0 && !night {
                    let puff = ["°", "∘", "·"][(tick as usize + t.id as usize) % 3];
                    p.put(r.x + r.width - 1, r.y, puff, Color::Rgb(200, 200, 200), gbg, false);
                }
                p.fill(Rect { x: r.x, y: r.y + 1, width: r.width, height: 2 }, ' ', Color::Reset, wb);
                for dx in (1..r.width).step_by(4) {
                    p.glyph(r.x + dx, r.y + 1, '╷', nt(shade(brick, 1.25)));
                }
                p.glyph(r.x, r.y + 1, '▏', nt((60, 40, 30)));
                p.put(r.x + 1, r.y + 1, &name.chars().take(r.width as usize - 2).collect::<String>(), Color::Rgb(250, 240, 225), wb, true);
                let tr_s = match trend { 1 => "▲", -1 => "▼", _ => "" };
                let line2 = format!("{}{}", badge.chars().take(r.width as usize - 6).collect::<String>(), tr_s);
                p.put(r.x + 1, r.y + 2, &line2, Color::Rgb(235, 215, 200), wb, false);
                if trend != 0 {
                    p.put(r.x + 1 + line2.chars().count() as u16 - 1, r.y + 2, tr_s, if trend > 0 { Color::Rgb(120, 230, 120) } else { Color::Rgb(255, 120, 110) }, wb, true);
                }
                if n > 0 {
                    let s = format!("●{n}");
                    p.put(r.x + r.width - s.chars().count() as u16 - 1, r.y + 2, &s, Color::Rgb(255, 230, 120), wb, true);
                }
                if is_sel {
                    p.put(r.x.saturating_sub(1), r.y + 1, "▶", hi, gbg, true);
                    p.put(r.x + r.width, r.y + 1, "◀", hi, gbg, true);
                }
            } else {
                match role {
                    "airport" if r.height >= AIRPORT_H => paint_airport(&mut p, r, name, &badge, n, tick, night, is_sel, &nt),
                    "park" | "sports" | "cemetery" => {
                        let base = match role {
                            "park" => (52, 128, 62),
                            "sports" => (60, 150, 70),
                            _ => (82, 98, 82),
                        };
                        p.fill(r, ' ', Color::Reset, nt(base));
                        for yy in r.y..r.y + r.height {
                            for xx in r.x..r.x + r.width {
                                let h = hsh(xx as u64 * 7 + t.id, yy as u64);
                                match role {
                                    "park" if h % 5 == 0 => p.glyph(xx, yy, if h % 3 == 0 { '♠' } else { '♣' }, nt((24, 80, 32))),
                                    "park" if h % 17 == 0 => p.glyph(xx, yy, '✿', nt((240, 160, 200))),
                                    "cemetery" if (xx - r.x) % 3 == 1 && (yy - r.y) % 2 == 1 => p.glyph(xx, yy, '✝', nt((200, 200, 200))),
                                    _ => {}
                                }
                            }
                        }
                        if name.contains("Lake") {
                            p.fill(Rect { x: r.x + r.width - 8, y: r.y + 2, width: 7, height: 2 }, '≈', nt((150, 200, 255)), nt((40, 90, 170)));
                        }
                        if role == "sports" {
                            p.fill(Rect { x: r.x + 2, y: r.y + 1, width: r.width - 4, height: r.height - 2 }, ' ', Color::Reset, nt((70, 165, 80)));
                            for yy in r.y + 1..r.y + r.height - 1 {
                                p.glyph(r.x + r.width / 2, yy, '│', nt((235, 235, 235)));
                            }
                            p.glyph(r.x + r.width / 2, r.y + 2, '◯', nt((235, 235, 235)));
                            p.glyph(r.x + 2, r.y + 2, '[', nt((235, 235, 235)));
                            p.glyph(r.x + r.width - 3, r.y + 2, ']', nt((235, 235, 235)));
                        }
                        // Sign + people dots.
                        let label = format!(" {name} ");
                        p.centered(r, r.y, &label, Color::Rgb(250, 240, 220), if is_sel { Color::Rgb(160, 120, 20) } else { nt((110, 80, 50)) }, true);
                        let info = if role == "cemetery" { format!(" ✝ {} ", pl["graves"]) } else if n > 0 { format!(" {} {} ", "●".repeat(n.min(r.width as usize - 6)), n) } else { String::new() };
                        if !info.is_empty() {
                            p.centered(r, r.y + r.height - 1, &info, Color::Rgb(255, 235, 140), nt(shade(base, 0.6)), false);
                        }
                    }
                    _ => {
                        if ov == "normal" && matches!(role, "home" | "shop" | "cafe" | "pub" | "restaurant" | "office" | "school") {
                            wall = PASTELS[(hsh(t.id, 11) % PASTELS.len() as u64) as usize];
                        }
                        let wb = nt(wall);
                        let rf = if is_sel { hi } else { nt(roof) };
                        let w = r.width;
                        p.fill(Rect { x: r.x, y: r.y + 1, width: w, height: r.height - 1 }, ' ', Color::Reset, wb);
                        // Roofline, in the style of the building.
                        let style = match role {
                            "town_hall" => 5,
                            "metro" => 6,
                            "construction" => 7,
                            "chapel" => 4,
                            "bank" | "exchange" | "estate" => 3,
                            "court" | "university" | "police" | "hospital" | "jail" | "rehab" | "lab" | "tech_lab" | "tech_works" | "airport" => 2,
                            "school" => 1,
                            _ => (hsh(t.id, 3) % 3) as u8, // gable, stepped, or slate mansard
                        };
                        let slate = if is_sel { hi } else { nt((78, 86, 104)) };
                        let stone_c = if is_sel { hi } else { nt(shade(wall, 0.8)) };
                        for dx in 0..w {
                            let edge = dx.min(w - 1 - dx);
                            let (ch, c) = match style {
                                0 => (if dx == 0 { '◢' } else if dx == w - 1 { '◣' } else if dx % 6 == 3 { '▙' } else { '█' }, rf),
                                1 => (['▁', '▃', '▅', '▇'].get(edge as usize).copied().unwrap_or(if edge % 2 == 0 { '█' } else { '▇' }), rf),
                                2 => (if dx == 0 { '◢' } else if dx == w - 1 { '◣' } else if dx % 4 == 2 { '◘' } else { '█' }, slate),
                                // Hazard tape: yellow and black stripes.
                                7 => ('▞', if (dx / 2) % 2 == 0 { nt((240, 190, 20)) } else { nt((30, 30, 30)) }),
                                _ => ('▄', stone_c),
                            };
                            p.glyph(r.x + dx, r.y, ch, c);
                        }
                        let mid = r.x + w / 2;
                        match style {
                            3 => p.put(mid - 4, r.y, "▁▄▆██▆▄▁", if is_sel { hi } else { nt((96, 168, 146)) }, gbg, false),
                            4 => {
                                p.put(mid - 2, r.y, "◢█✝█◣", if is_sel { hi } else { nt(roof) }, gbg, true);
                            }
                            7 => {
                                // A crane over the site, with how far along it is.
                                let pct = pl["site"]["built_pct"].as_f64().unwrap_or(0.0);
                                p.put(mid - 3, r.y, &format!(" {:>3.0}% ", pct * 100.0), Color::Black, Color::Rgb(240, 190, 20), true);
                            }
                            6 => {
                                // A big Ⓜ sign over the entrance.
                                p.put(mid - 2, r.y, " (M) ", Color::White, Color::Rgb(220, 40, 40), true);
                            }
                            5 => {
                                p.put(r.x + 1, r.y, "▲", nt((200, 170, 70)), gbg, false);
                                p.put(r.x + w - 2, r.y, "▲", nt((200, 170, 70)), gbg, false);
                                p.put(mid - 2, r.y, "▐█◷█▌", if is_sel { hi } else { nt(roof) }, gbg, true);
                            }
                            _ => {}
                        }
                        if style <= 2 && w > 10 {
                            p.glyph(r.x + 3, r.y, '▌', nt((110, 60, 45))); // chimney
                        }
                        // Row 1: a striped awning for shops and cafés, a cornice otherwise.
                        let tag = format!(" {} ", role_tag(role));
                        if matches!(role, "shop" | "cafe" | "pub" | "restaurant") {
                            for dx in 0..w {
                                let bg = if (dx / 2) % 2 == 0 { rgbc(shade(roof, 1.25)) } else { nt((240, 232, 214)) };
                                p.put(r.x + dx, r.y + 1, "▀", if (dx / 2) % 2 == 0 { rgbc(shade(roof, 1.25)) } else { nt((240, 232, 214)) }, bg, false);
                            }
                            p.centered(Rect { x: r.x, y: r.y + 1, width: w, height: 1 }, r.y + 1, &tag, Color::Rgb(250, 250, 250), if is_sel { Color::Rgb(160, 120, 20) } else { rgbc(shade(roof, 0.8)) }, true);
                        } else {
                            for dx in 0..w {
                                p.glyph(r.x + dx, r.y + 1, '▔', nt(shade(wall, 0.65)));
                            }
                            p.centered(Rect { x: r.x, y: r.y + 1, width: w, height: 1 }, r.y + 1, &tag, Color::Rgb(250, 250, 250), if is_sel { Color::Rgb(160, 120, 20) } else { rf }, true);
                        }
                        // Upper floor: arched windows either side of the name plate.
                        let nm: String = name.chars().take(w as usize - 2).collect();
                        let nl = nm.chars().count() as u16;
                        let nx = r.x + (w - nl) / 2;
                        let lit_n = if n == 0 { 0 } else { ((awake.max(if night { n } else { 0 }) as f64 / 5.0).min(1.0) * 8.0).ceil() as usize };
                        let win = |k: u64| -> Color {
                            let lit = (hsh(t.id, k) as usize % 8) < lit_n;
                            rgbc(if lit { if night { (255, 215, 100) } else { (250, 245, 210) } } else if night { shade(wall, 0.3) } else { shade(wall, 0.5) })
                        };
                        let mut k = 0u64;
                        for xw in (r.x + 1..nx.saturating_sub(1)).step_by(2) {
                            p.glyph(xw, r.y + 2, '∩', win(k));
                            k += 1;
                        }
                        for xw in (nx + nl + 1..r.x + w - 1).step_by(2) {
                            p.glyph(xw, r.y + 2, '∩', win(k));
                            k += 1;
                        }
                        p.put(nx, r.y + 2, &nm, readable(wall), wb, true);
                        // Sign: what's going on here.
                        p.centered(r, r.y + 3, &badge, if readable(wall) == Color::Rgb(25, 25, 30) { Color::Rgb(70, 60, 60) } else { Color::Rgb(230, 230, 235) }, wb, false);
                        if trend != 0 {
                            let bl = badge.chars().count().min(w as usize) as u16;
                            let bx = r.x + (w.saturating_sub(bl)) / 2 + bl;
                            p.put(bx.min(r.x + w - 1), r.y + 3, if trend > 0 { "▲" } else { "▼" }, if trend > 0 { Color::Rgb(30, 150, 50) } else { Color::Rgb(200, 40, 40) }, wb, true);
                        }
                        // Ground floor: shop windows / arched windows, a door, window boxes.
                        let door = r.x + w / 2 - 1;
                        let mut xw = r.x + 2;
                        while xw + 1 < r.x + w - 4 {
                            if xw + 1 >= door && xw <= door + 2 {
                                xw += 1;
                                continue;
                            }
                            p.glyph(xw, r.y + 4, if matches!(role, "shop" | "cafe" | "pub" | "restaurant") { '▆' } else { '▮' }, win(k));
                            if hsh(t.id, k + 50) % 3 == 0 && !night {
                                p.glyph(xw + 1, r.y + 4, '✿', nt((220, 80, 100)));
                            }
                            xw += 2;
                            k += 1;
                        }
                        p.put(door, r.y + 4, "╓╖", nt(shade(roof, 0.7)), nt(shade(wall, 0.55)), false);
                        // A party wall line between neighbours.
                        for yy in r.y + 1..r.y + r.height {
                            p.glyph(r.x, yy, '▏', nt(shade(wall, 0.55)));
                        }
                        let cnt = if role == "home" && n == 0 { format!("{}⌂", pl["residents"]) } else if n > 0 { format!("●{n}") } else { String::new() };
                        p.put(r.x + w - cnt.chars().count() as u16 - 1, r.y + 4, &cnt, if night && n > 0 { Color::Rgb(255, 220, 110) } else { readable(wall) }, wb, true);
                    }
                }
                if is_sel {
                    for dx in 0..r.width {
                        p.glyph(r.x + dx, r.y + r.height, '▀', hi);
                    }
                    p.put(r.x.saturating_sub(1), r.y + 2, "▶", hi, gbg, true);
                    p.put(r.x + r.width, r.y + 2, "◀", hi, gbg, true);
                }
            }
            if r.y >= sc && r.y + r.height <= sc + area.height {
                self.tile_rects.push((Rect { x: area.x + r.x, y: area.y + r.y - sc, width: r.width, height: r.height }, t.id));
            }
        }

        for (x, y) in &bus_marks {
            p.put(*x, *y, "▐BUS▌", Color::Rgb(20, 20, 20), Color::Rgb(240, 200, 50), true);
        }
        self.paint_people(&mut p, &lay);

        // Weather over everything outdoors.
        if rainy {
            let buf = f.buffer_mut();
            for yy in area.y..area.y + area.height {
                for xx in area.x..area.x + area.width {
                    let h = hsh(xx as u64 * 31 + tick, yy as u64 * 17 + tick / 2);
                    if h % 29 == 0 {
                        if let Some(c) = buf.cell_mut((xx, yy)) {
                            if c.symbol() == " " {
                                c.set_char(if snowy { '❄' } else { '╱' }).set_fg(if snowy { Color::White } else { Color::Rgb(120, 160, 240) });
                            }
                        }
                    }
                }
            }
        }
        if lay.height > area.height {
            let hint = format!(" ↕ {}/{} ", sc + area.height, lay.height);
            let w = hint.chars().count() as u16;
            f.render_widget(Paragraph::new(hint).style(Style::new().fg(Color::Black).bg(Color::Gray)), Rect { x: area.x + area.width - w, y: area.y, width: w, height: 1 });
        }
        self.map_tiles = lay.tiles;
        if side.width > 0 {
            self.draw_inspector(f, side);
        }
    }

    fn draw_inspector(&self, f: &mut Frame, r: Rect) {
        let Some(p) = self.places.iter().find(|p| p["id"].as_u64() == Some(self.sel_place)) else { return };
        let role = p["role"].as_str().unwrap_or("");
        let (wall, roof) = palette(role);
        let here = p["here"].as_array().cloned().unwrap_or_default();
        let ov = OVERLAYS[self.map_overlay % OVERLAYS.len()];
        let block = Block::default().borders(Borders::LEFT).border_style(Style::new().fg(rgbc(roof)));
        let inner = block.inner(r);
        f.render_widget(block, r);
        let mut lines: Vec<Line> = vec![
            Line::from(Span::styled(format!(" {:<w$}", role_tag(role), w = inner.width as usize - 1), Style::new().fg(Color::White).bg(rgbc(roof)).bold())),
            Line::from(Span::styled(format!(" {:<w$}", p["name"].as_str().unwrap_or(""), w = inner.width as usize - 1), Style::new().fg(readable(wall)).bg(rgbc(wall)).bold())),
            Line::from(""),
        ];
        if let Some(b) = p["badge"].as_str().filter(|b| !b.is_empty()) {
            let t = match p["trend"].as_i64() { Some(1) => (" ▲ growing", Color::LightGreen), Some(-1) => (" ▼ slipping", Color::LightRed), _ => ("", Color::Gray) };
            lines.push(Line::from(vec![Span::raw(" "), Span::styled(b.to_string(), Style::new().fg(Color::LightCyan).bold()), Span::styled(t.0, Style::new().fg(t.1))]));
        }
        if let Some(b) = p["business"].as_object() {
            lines.push(Line::from(format!(" {}", b["pitch"].as_str().unwrap_or("").chars().take(inner.width as usize * 2).collect::<String>())).gray().italic());
            lines.push(Line::from(format!(" bank {}", inside::money(b["funds"].as_f64().unwrap_or(0.0)))).light_green());
        }
        if role == "home" {
            lines.push(Line::from(format!(" {} residents · {} home now", p["residents"], here.len())).gray());
        }
        if role == "cemetery" {
            lines.push(Line::from(format!(" {} graves", p["graves"])).gray());
        }
        if let Some(m) = p["mood"].as_f64() {
            lines.push(Line::from(format!(" mood inside {} {:.0}%", bar(m), m * 100.0)).gray());
        }
        lines.push(Line::from(""));
        lines.push(Line::from(format!(" Inside now ({})", here.len())).bold().underlined());
        if here.is_empty() {
            lines.push(Line::from("  nobody — the lights are off").dark_gray());
        }
        let room = inner.height.saturating_sub(lines.len() as u16 + 4) as usize;
        for a in here.iter().take(room) {
            let doing = if a["busy"].as_bool() == Some(true) { "talking".to_string() } else if a["status"] == "asleep" { "asleep".into() } else { a["activity"].as_str().unwrap_or("").to_string() };
            lines.push(Line::from(vec![
                Span::raw(" "),
                face(a),
                Span::styled(format!(" {:<17}", a["name"].as_str().unwrap_or("").chars().take(17).collect::<String>()), Style::new().fg(tier_color(a["tier"].as_str().unwrap_or("")))),
                Span::styled(doing, Style::new().gray()),
            ]));
        }
        if here.len() > room {
            lines.push(Line::from(format!("  … and {} more", here.len() - room)).dark_gray());
        }
        let used = lines.len() as u16;
        f.render_widget(Paragraph::new(lines), Rect { x: inner.x, y: inner.y, width: inner.width, height: inner.height.saturating_sub(3) });
        let _ = used;
        let foot = vec![
            Line::from(vec![Span::styled(" ⏎ ", Style::new().fg(Color::Black).bg(Color::Yellow).bold()), Span::raw(" walk inside, unseen")]),
            Line::from(vec![Span::styled(" v ", Style::new().fg(Color::Black).bg(Color::LightCyan).bold()), Span::raw(format!(" overlay: {ov}"))]),
            Line::from(Span::styled(
                match ov {
                    "crowds" => "  blue quiet · green some · yellow busy · red packed",
                    "mood" => "  green happy · yellow so-so · red unhappy",
                    "money" => "  green rich · yellow ok · red thin",
                    _ => "  ▲▼ sales trend · ● people inside",
                },
                Style::new().dark_gray(),
            )),
        ];
        f.render_widget(Paragraph::new(foot), Rect { x: inner.x, y: inner.y + inner.height.saturating_sub(3), width: inner.width, height: 3 });
    }

    /// Move the map selection to the nearest building in a direction.
    pub(super) fn map_move(&mut self, dx: i32, dy: i32) {
        let tiles = &self.map_tiles;
        let Some(cur) = tiles.iter().find(|t| t.id == self.sel_place).copied().or_else(|| tiles.first().copied()) else { return };
        let c = |t: &MapTile| (t.r.x as i32 + t.r.width as i32 / 2, t.r.y as i32 + t.r.height as i32 / 2);
        let (cx, cy) = c(&cur);
        let overlaps = |t: &MapTile| {
            if dx != 0 {
                t.r.y < cur.r.y + cur.r.height && cur.r.y < t.r.y + t.r.height
            } else {
                t.r.x < cur.r.x + cur.r.width && cur.r.x < t.r.x + t.r.width
            }
        };
        let score = |t: &MapTile| {
            let (x, y) = c(t);
            let (ddx, ddy) = (x - cx, y - cy);
            let along = ddx * dx + ddy * dy;
            if along <= 0 {
                return None;
            }
            let across = if dx != 0 { ddy.abs() * 8 } else { ddx.abs() };
            Some((along + across, t.id))
        };
        let best = tiles
            .iter()
            .filter(|t| t.id != cur.id && overlaps(t))
            .filter_map(score)
            .min_by_key(|x| x.0)
            .or_else(|| tiles.iter().filter(|t| t.id != cur.id).filter_map(score).min_by_key(|x| x.0));
        if let Some((_, id)) = best {
            self.sel_place = id;
        }
    }
}


/// Eden Airport as a whole complex, top to bottom: the sign and fence; the
/// terminal with its gates, the control tower, a hangar and the car park;
/// the apron with planes at the gates; the taxiway; and the runway, with a
/// plane taking off or landing now and then and lights along its edges.
fn paint_airport(p: &mut Painter, r: Rect, name: &str, badge: &str, n: usize, tick: u64, night: bool, is_sel: bool, nt: &dyn Fn((u8, u8, u8)) -> Color) {
    let (x0, y0, w) = (r.x, r.y, r.width);
    let grass = nt((58, 112, 62));
    let apron = nt((128, 130, 136));
    let tarmac = nt((46, 46, 52));
    let white = nt((236, 236, 240));
    let yellow = nt((240, 200, 60));
    p.fill(r, ' ', Color::Reset, grass);
    for yy in r.y..r.y + r.height {
        for xx in r.x..r.x + r.width {
            if hsh(xx as u64 * 5, yy as u64 * 3) % 23 == 0 {
                p.glyph(xx, yy, '"', nt((80, 140, 80)));
            }
        }
    }
    // Row 0: perimeter fence and the sign.
    for dx in 0..w {
        p.glyph(x0 + dx, y0, if dx % 2 == 0 { '┼' } else { '─' }, nt((170, 170, 176)));
    }
    let sign = format!(" ✈ {} · {} {}", name.to_uppercase(), badge, if n > 0 { format!("· ●{n} ") } else { String::new() });
    p.centered(r, y0, &sign, Color::White, if is_sel { Color::Rgb(160, 120, 20) } else { Color::Rgb(40, 90, 170) }, true);

    // Rows 1-3: terminal (left half), tower, hangar, car park.
    let tw = (w * 45 / 100).max(16);
    let glass = nt((60, 120, 190));
    for dx in 0..tw {
        p.glyph(x0 + 1 + dx, y0 + 1, if dx == 0 { '◢' } else if dx == tw - 1 { '◣' } else { '▀' }, if is_sel { Color::Rgb(255, 225, 90) } else { nt((200, 205, 215)) });
    }
    p.fill(Rect { x: x0 + 1, y: y0 + 2, width: tw, height: 2 }, ' ', Color::Reset, glass);
    p.centered(Rect { x: x0 + 1, y: y0 + 2, width: tw, height: 1 }, y0 + 2, " TERMINAL ", Color::White, glass, true);
    // Lit windows, more at night when someone's inside.
    for dx in (1..tw - 1).step_by(2) {
        let lit = n > 0 && (hsh(dx as u64, 41) as usize % 6) < n.min(6);
        p.glyph(x0 + 1 + dx, y0 + 3, '▮', if lit { if night { Color::Rgb(255, 215, 100) } else { Color::Rgb(220, 240, 255) } } else { nt((40, 80, 130)) });
    }
    // Gates along the front, with jet bridges reaching to the apron.
    let gates = ((tw - 2) / 8).clamp(1, 6);
    for g in 0..gates {
        let gx = x0 + 2 + g * 8;
        p.put(gx, y0 + 4, &format!("G{}", g + 1), Color::Black, yellow, true);
        p.glyph(gx + 2, y0 + 4, '╤', nt((150, 150, 156)));
    }
    // Control tower.
    let cx = x0 + 2 + tw;
    let beacon = if tick % 2 == 0 || !night { Color::Rgb(255, 80, 70) } else { nt((120, 40, 40)) };
    p.put(cx, y0 + 1, "▄█▄", nt((60, 140, 200)), grass, false);
    p.glyph(cx + 1, y0 + 1, '◙', beacon);
    p.put(cx + 1, y0 + 2, "█", nt((210, 210, 214)), grass, false);
    p.put(cx + 1, y0 + 3, "█", nt((210, 210, 214)), grass, false);
    p.put(cx - 1, y0 + 4, "TOWER", white, grass, false);
    // Hangar (right side).
    let hw = (w / 5).max(10).min(w.saturating_sub(tw + 18));
    let hx = x0 + w - hw - 1;
    if hw >= 8 {
        for dx in 0..hw {
            p.glyph(hx + dx, y0 + 1, if dx == 0 { '◢' } else if dx == hw - 1 { '◣' } else { '▆' }, nt((150, 156, 166)));
        }
        p.fill(Rect { x: hx, y: y0 + 2, width: hw, height: 2 }, ' ', Color::Reset, nt((112, 118, 130)));
        for dx in (1..hw - 1).step_by(2) {
            p.glyph(hx + dx, y0 + 3, '┃', nt((86, 90, 100)));
        }
        p.centered(Rect { x: hx, y: y0 + 2, width: hw, height: 1 }, y0 + 2, " HANGAR ", Color::White, nt((112, 118, 130)), true);
    }
    // Car park between tower and hangar.
    let px = cx + 5;
    let pw = hx.saturating_sub(px + 1);
    if pw >= 6 {
        p.fill(Rect { x: px, y: y0 + 2, width: pw, height: 2 }, ' ', Color::Reset, tarmac);
        p.put(px, y0 + 1, " P ", Color::White, Color::Rgb(40, 90, 200), true);
        let cars = [(220, 70, 60), (70, 130, 220), (240, 240, 240), (60, 60, 64), (230, 190, 60)];
        for dx in (0..pw).step_by(2) {
            for row in 0..2u16 {
                let h = hsh(dx as u64 + 7, row as u64);
                if h % 3 != 0 {
                    p.glyph(px + dx, y0 + 2 + row, '▬', nt(cars[(h % 5) as usize]));
                } else {
                    p.glyph(px + dx, y0 + 2 + row, '┊', nt((200, 200, 200)));
                }
            }
        }
    }

    // Rows 5-6: the apron, planes parked at the gates.
    p.fill(Rect { x: x0, y: y0 + 5, width: w, height: 2 }, ' ', Color::Reset, apron);
    for g in 0..gates {
        let gx = x0 + 2 + g * 8;
        if (g as u64 + tick / 40) % 4 != 0 {
            p.put(gx, y0 + 5, "═╦═", white, apron, true);
            p.put(gx + 1, y0 + 6, "✈", white, apron, true);
        } else {
            p.put(gx, y0 + 6, "▫ ▫", nt((90, 92, 98)), apron, false);
        }
    }
    // A fuel truck and baggage carts doing the rounds.
    let span = w.saturating_sub(4).max(1) as u64;
    let tx = x0 + 2 + ((tick / 2) % span) as u16;
    p.put(tx, y0 + 6, "▰▰", yellow, apron, false);

    // Row 7: the taxiway, dashed yellow.
    p.fill(Rect { x: x0, y: y0 + 7, width: w, height: 1 }, ' ', Color::Reset, tarmac);
    for dx in (0..w).step_by(3) {
        p.glyph(x0 + dx, y0 + 7, '╌', yellow);
    }
    p.put(x0 + 1, y0 + 7, " TAXIWAY A ", Color::Black, yellow, true);

    // Rows 9-11: the runway.
    let ry = y0 + 9;
    p.fill(Rect { x: x0, y: ry, width: w, height: 3 }, ' ', Color::Reset, tarmac);
    for dx in 0..w {
        p.glyph(x0 + dx, ry, '▔', white);
        p.glyph(x0 + dx, ry + 2, '▁', white);
        if (dx / 3) % 2 == 0 && dx > 6 && dx + 6 < w {
            p.glyph(x0 + dx, ry + 1, '━', white);
        }
    }
    p.put(x0 + 1, ry + 1, "║║09", white, tarmac, true);
    p.put(x0 + w - 5, ry + 1, "27║║", white, tarmac, true);
    // Runway lights on the grass either side.
    for dx in (0..w).step_by(4) {
        let c = if night { if (dx / 4 + (tick as u16)) % 2 == 0 { Color::Rgb(255, 230, 120) } else { Color::Rgb(120, 220, 255) } } else { nt((180, 180, 120)) };
        p.glyph(x0 + dx, ry - 1, '•', c);
        p.glyph(x0 + dx, ry + 3, '•', c);
    }
    // A plane rolling down the runway, every so often lifting off.
    let cycle = (w as u64 + 24).max(1);
    let pos = (tick % (cycle * 2)) as u16;
    if pos < cycle as u16 {
        let px = x0 + pos.min(w.saturating_sub(3));
        let airborne = pos > w * 2 / 3;
        let py = if airborne { ry - 1 - ((pos - w * 2 / 3) / 6).min(1) } else { ry + 1 };
        let bg = if airborne { grass } else { tarmac };
        p.put(px, py, "✈", Color::White, bg, true);
        if !airborne && px > x0 + 2 {
            p.put(px - 2, py, "≈≈", nt((150, 150, 160)), tarmac, false);
        }
    }
}
