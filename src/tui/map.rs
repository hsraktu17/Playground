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

mod city3d;
pub(super) use city3d::Cam;

pub(super) const DISTRICTS: [(&str, Color); 19] = [
    ("PEST · FOUNDERS' SQUARE", Color::Rgb(255, 215, 120)),
    ("PEST TENEMENTS", Color::Rgb(255, 160, 110)),
    ("BUDA · UNIVERSITY QUARTER", Color::Rgb(140, 200, 255)),
    ("BUDA VILLAS", Color::Rgb(170, 200, 140)),
    ("CITY PARK", Color::Rgb(140, 220, 140)),
    ("PEST · CIVIC QUARTER", Color::Rgb(200, 190, 230)),
    ("AIRPORT FIELDS · EDGE OF TOWN", Color::Rgb(160, 220, 230)),
    ("ÓBUDA WORKS", Color::Rgb(220, 150, 120)),
    ("PEST RIVERSIDE WORKS", Color::Rgb(150, 190, 220)),
    ("CANAL YARDS", Color::Rgb(200, 180, 140)),
    ("BUDA HILLS", Color::Rgb(230, 200, 140)),
    ("CASTLE HILL", Color::Rgb(240, 210, 150)),
    ("MARGARET ISLAND", Color::Rgb(150, 230, 160)),
    ("PEST · TECH PARK", Color::Rgb(110, 230, 210)),
    ("PUBLIC WORKS · OUT OF TOWN", Color::Rgb(240, 200, 90)),
    ("MARKET HALLS", Color::Rgb(240, 180, 90)),
    ("CSEPEL WORKS", Color::Rgb(250, 220, 110)),
    ("PRINTERS' ROW", Color::Rgb(190, 160, 220)),
    ("BUSINESS PARK · BY THE M0", Color::Rgb(170, 200, 160)),
];
/// Cobbled lanes inside each quarter.
const GROUND: [(u8, u8, u8); 19] = [
    (88, 80, 70),
    (84, 72, 64),
    (68, 80, 76),
    (74, 86, 64),
    (40, 86, 46),
    (80, 78, 90),
    (66, 74, 70),
    (74, 64, 60),
    (64, 70, 78),
    (72, 68, 60),
    (46, 92, 50),
    (92, 86, 66),
    (46, 104, 52),
    (62, 84, 88),
    (70, 78, 60),
    (84, 70, 56),
    (78, 74, 58),
    (72, 66, 80),
    (66, 76, 62),
];
/// For each band crossing town, west to east: the Buda street, the bridge
/// over the Danube, and the Pest street.
const BUDA_ROADS: [&str; 16] = ["Hill Road", "Castle Steps", "Vineyard Lane", "Gellért Rise", "Rose Hill Way", "Óbuda Road", "Quarry Lane", "Fő Street", "Ridge Road", "Sas Hill Lane", "Pasarét Road", "Szilágyi Walk", "Budakeszi Road", "Tabán Steps", "Kelenföld Road", "Mill Brook Way"];
const BRIDGES: [&str; 16] = ["Margaret Bridge", "Chain Bridge", "Elisabeth Bridge", "Liberty Bridge", "Petőfi Bridge", "Rákóczi Bridge", "Galvani Bridge", "Megyeri Bridge", "Árpád Bridge", "Rail Bridge", "Csepel Bridge", "Harbour Bridge", "Lock Bridge", "Ferry Bridge", "Weir Bridge", "Southern Bridge"];
const PEST_ROADS: [&str; 16] = ["Grand Boulevard", "Via Mercato", "Canal Promenade", "Rákóczi Road", "Üllői Road", "Soroksári Road", "Dock Street", "Mill Road", "Ferihegy Road", "Kerepesi Road", "Thököly Road", "Hungária Ring", "Market Hall Row", "Csepel Quay", "Gyáli Road", "Airport Road"];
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

/// An airport complex's height: the terminals, apron and taxiway, then
/// four rows per runway.
fn airport_h(p: &Value) -> u16 {
    let runways = p["airport"]["runways"].as_u64().unwrap_or(1).clamp(1, 6) as u16;
    9 + 4 * runways
}

fn is_works(d: usize) -> bool {
    (7..=9).contains(&d) || (15..=18).contains(&d)
}

pub(super) fn role_icon(role: &str, kind: &str) -> &'static str {
    match role {
        "town_hall" => "🏛",
        "palace" => "♛",
        "cruise" => "⚓",
        "court" => "⚖",
        "police" => "🚓",
        "jail" => "🔒",
        "rehab" => "🌱",
        "exchange" => "📈",
        "school" => "🏫",
        "university" => "🎓",
        "tech_lab" => "⚙",
        "depot" => "🚌",
        "power" => "⚡",
        "water" => "💧",
        "sewer" => "♻",
        "waste" => "🗑",
        "fire" => "🚒",
        "metro" => "🚇",
        "airport" => "✈",
        "construction" => "🚧",
        "tech_works" => "💻",
        "hotel" => "🏨",
        "attraction" => "🎡",
        "factory" => "🏭",
        "carworks" => "🚗",
        "showroom" => "🚘",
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
        "palace" => "ROYAL PALACE",
        "cruise" => "RIVER CRUISE",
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
        "carworks" => "CAR WORKS",
        "showroom" => "SHOWROOM",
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
        "palace" => ((226, 212, 180), (86, 150, 120)),
        "cruise" => ((235, 240, 245), (40, 110, 190)),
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
        "carworks" => ((170, 70, 60), (90, 40, 35)),
        "showroom" => ((90, 150, 210), (40, 70, 110)),
        "store" => ((240, 200, 210), (170, 60, 110)),
        "transit" => ((200, 200, 160), (90, 90, 60)),
        "venture" => ((210, 200, 240), (110, 80, 170)),
        "estate" => ((242, 232, 208), (120, 50, 40)),
        "mill" => ((156, 116, 76), (92, 62, 40)),
        "company" => ((136, 142, 152), (82, 88, 100)),
        _ => ((180, 180, 190), (100, 100, 110)),
    }
}

/// How tall a building stands, for the pseudo-3D look: 0 flat (parks,
/// runways), 1 an ordinary building, 2 a landmark that rises above the
/// roofline and throws a longer shadow.
fn storeys(role: &str) -> u16 {
    match role {
        "park" | "sports" | "cemetery" | "airport" | "construction" => 0,
        "palace" | "town_hall" | "exchange" | "bank" | "chapel" | "university" | "hospital" | "court" | "hotel" | "tech_works" => 2,
        _ => 1,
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
    /// Darkens a cell's background (shadows, side walls).
    fn dim(&mut self, x: u16, y: u16, k: f32) {
        if let Some(c) = self.cell(x, y) {
            if let Color::Rgb(r, g, b) = c.bg {
                let (r, g, b) = shade((r, g, b), k);
                c.set_bg(Color::Rgb(r, g, b));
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
        let py = match lay.roads.iter().min_by_key(|r| (r.y as i32 - ay).abs()) {
            Some(r) if (r.y as i32) >= ay => r.y as i32 - 1,
            Some(r) => (r.y + r.h) as i32,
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

/// A road band running right across town: a Buda street, a bridge over
/// the river, a Pest street.
#[derive(Clone, Copy)]
pub(super) struct Road {
    pub y: u16,
    pub h: u16,
    pub n: usize,
}

/// A side road between two quarters (or, `avenue`, the tree-lined avenue).
#[derive(Clone, Copy)]
pub(super) struct VRoad {
    pub x: u16,
    pub y0: u16,
    pub y1: u16,
    pub w: u16,
    pub avenue: bool,
}

/// A stretch of the river: rows y0..y1 are water from x0 to x1 (a bridge
/// deck where `bridge`).
#[derive(Clone, Copy)]
pub(super) struct Water {
    pub y0: u16,
    pub y1: u16,
    pub x0: u16,
    pub x1: u16,
    pub bridge: bool,
}

pub(super) struct MapLayout {
    pub tiles: Vec<MapTile>,
    pub districts: Vec<(usize, Rect)>,
    pub roads: Vec<Road>,
    pub vroads: Vec<VRoad>,
    pub plaza: Option<Rect>,
    pub height: u16,
    pub river: Vec<Water>,
    /// The Grand Ring round the square: its north arm, east arm and south arm.
    pub ring: Option<Rect>,
    pub castle: Option<Rect>,
}

impl MapLayout {
    /// The river's banks on map row `y`: (Buda quay, Pest quay).
    fn river_at(&self, y: u16) -> Option<(u16, u16)> {
        self.river.iter().find(|s| y >= s.y0 && y < s.y1).map(|s| (s.x0, s.x1))
    }
}

/// The Grand Ring's width, round the square.
const RING: u16 = 3;
/// The avenue's width (trees, three lanes, trees).
const AVW: u16 = 5;
/// The royal palace on Castle Hill.
const PAL_H: u16 = 6;
/// The university is a campus, not a house: a block this deep and up to
/// this wide at the head of its quarter.
const UNI_H: u16 = 2 * TH + 1;
const UNI_W: u16 = 3 * TW;
const UNI_MIN: u16 = 2 * TW;

/// Lays quarters out along one bank.
struct Packer<'a> {
    blocks: &'a [(usize, Vec<&'a Value>)],
    per_row: u16,
    square_h: u16,
}

impl Packer<'_> {
    fn size(d: usize) -> (u16, u16) {
        if is_works(d) { (CW, CH) } else { (TW, TH) }
    }
    fn d(&self, b: usize) -> usize {
        self.blocks[b].0
    }
    fn n(&self, b: usize) -> u16 {
        self.blocks[b].1.len() as u16
    }
    fn airports(&self, b: usize) -> Vec<&Value> {
        if self.d(b) != 6 {
            return vec![];
        }
        self.blocks[b].1.iter().filter(|p| p["role"] == "airport").copied().collect()
    }
    /// The road before quarter `b` when it is not the first in its row:
    /// City Park sits at the end of the avenue.
    fn gap(&self, b: usize) -> u16 {
        if self.d(b) == 4 { AVW } else { VROAD }
    }
    /// The university, when this is its quarter: it gets a campus.
    fn campus(&self, b: usize) -> Option<&Value> {
        if self.d(b) != 2 {
            return None;
        }
        self.blocks[b].1.iter().find(|p| p["role"] == "university").copied()
    }
    fn min_w(&self, b: usize) -> u16 {
        let d = self.d(b);
        if d == 0 {
            self.per_row * TW + 2 + RING
        } else if self.campus(b).is_some() {
            UNI_MIN + 2
        } else {
            Self::size(d).0 + 2
        }
    }
    fn width_of(&self, b: usize, c: u16) -> u16 {
        if self.d(b) == 0 { self.min_w(b) } else { (c * Self::size(self.d(b)).0 + 2).max(self.min_w(b)) }
    }
    fn height_of(&self, b: usize, c: u16) -> u16 {
        let (d, n) = (self.d(b), self.n(b));
        let ch = Self::size(d).1;
        let ap = self.airports(b);
        if d == 0 {
            self.square_h
        } else if !ap.is_empty() {
            3 + ap.iter().map(|p| airport_h(p) + 1).sum::<u16>() + (n - ap.len() as u16) * (ch + 1)
        } else if d == 11 {
            3 + PAL_H + 1 + n.div_ceil(c.max(1)) * (ch + 1)
        } else if self.campus(b).is_some() {
            3 + UNI_H + 1 + (n - 1).div_ceil(c.max(1)) * (ch + 1)
        } else {
            3 + n.div_ceil(c.max(1)) * (ch + 1)
        }
    }

    /// Lays the quarters `ds` out from (x0, y0), `bw` wide, in rows stacked
    /// down the bank. Returns the height used and where the last row's
    /// quarters and side roads start (so they can be stretched).
    fn pack(&self, out: &mut MapLayout, ds: &[usize], x0: u16, bw: u16, y0: u16) -> (u16, usize, usize) {
        let mut chunks: Vec<Vec<usize>> = vec![];
        let mut cur: Vec<usize> = vec![];
        let mut used = 0u16;
        for b in ds.iter().copied().filter(|b| self.n(*b) > 0) {
            let need = self.min_w(b) + if cur.is_empty() { 0 } else { self.gap(b) };
            if !cur.is_empty() && used + need > bw {
                chunks.push(std::mem::take(&mut cur));
                used = 0;
            }
            used += self.min_w(b) + if cur.is_empty() { 0 } else { self.gap(b) };
            cur.push(b);
        }
        if !cur.is_empty() {
            chunks.push(cur);
        }
        let mut y = y0;
        let (mut last_d, mut last_v) = (out.districts.len(), out.vroads.len());
        for ds in &chunks {
            last_d = out.districts.len();
            last_v = out.vroads.len();
            let gaps: u16 = ds.iter().skip(1).map(|b| self.gap(*b)).sum();
            // Give columns, one at a time, to whichever quarter is tallest,
            // so the quarters in a row come out about the same height.
            let mut cols: Vec<u16> = ds.iter().map(|b| if self.d(*b) == 0 { self.per_row } else { 1 }).collect();
            loop {
                let used: u16 = ds.iter().zip(&cols).map(|(b, c)| self.width_of(*b, *c)).sum::<u16>() + gaps;
                let Some(k) = (0..ds.len())
                    .filter(|k| self.d(ds[*k]) != 0 && self.airports(ds[*k]).is_empty() && cols[*k] < self.n(ds[*k]) && used + Self::size(self.d(ds[*k])).0 <= bw)
                    .max_by_key(|k| self.height_of(ds[*k], cols[*k]))
                else {
                    break;
                };
                cols[k] += 1;
            }
            let used: u16 = ds.iter().zip(&cols).map(|(b, c)| self.width_of(*b, *c)).sum::<u16>() + gaps;
            let spare = bw.saturating_sub(used);
            let mut x = x0;
            let mut row_h = 0u16;
            for (k, b) in ds.iter().enumerate() {
                let d = self.d(*b);
                let (cw, ch) = Self::size(d);
                let dw = if k == ds.len() - 1 { (x0 + bw).saturating_sub(x) } else { self.width_of(*b, cols[k]) + spare / ds.len() as u16 };
                let n = self.n(*b);
                let cols = if d == 0 { (dw.saturating_sub(2 + RING) / cw).max(1) } else { cols[k] };
                let ids: Vec<u64> = self.blocks[*b].1.iter().map(|p| p["id"].as_u64().unwrap_or(0)).collect();
                let ap = self.airports(*b);
                let dh;
                if d == 0 && cols >= self.per_row {
                    // The square, on the Pest riverbank: civic buildings face
                    // each other across it (the town hall nearest the river),
                    // terraces of shops and cafés behind them, and the Grand
                    // Ring round the outside, both ends meeting the quay.
                    let sides = (n.div_ceil(self.per_row).div_ceil(2)).max(1);
                    let top = y + 2 + RING;
                    let inner_top = top + (sides - 1) * (TH + 1);
                    let plaza_y = inner_top + TH;
                    let inner_bot = plaza_y + PLAZA;
                    let mut slots = vec![];
                    for s in 0..sides {
                        slots.push(inner_top - s * (TH + 1));
                        slots.push(inner_bot + s * (TH + 1));
                    }
                    let area_w = dw.saturating_sub(2 + RING);
                    let tx0 = x + 1 + area_w.saturating_sub(self.per_row * cw) / 2;
                    for (i, id) in ids.iter().enumerate() {
                        let (slot, c) = (i as u16 / self.per_row, i as u16 % self.per_row);
                        let Some(ty) = slots.get(slot as usize) else { break };
                        out.tiles.push(MapTile { id: *id, r: Rect { x: tx0 + c * cw, y: *ty, width: cw, height: ch }, compact: false });
                    }
                    out.plaza = Some(Rect { x: x + 1, y: plaza_y, width: area_w, height: PLAZA });
                    dh = self.square_h;
                    out.ring = Some(Rect { x, y: y + 2, width: dw.saturating_sub(1), height: dh.saturating_sub(3) });
                } else if !ap.is_empty() {
                    // The airport fields: each airport is a whole complex
                    // (terminal, tower, apron, hangar, runways), the full width
                    // of the quarter; anything else out here sits below.
                    let mut yy = y + 2;
                    let aw = dw.saturating_sub(2).min(AIRPORT_W).max(TW);
                    let ax = x + 1 + (dw.saturating_sub(2 + aw)) / 2;
                    for p in &ap {
                        let h = airport_h(p);
                        out.tiles.push(MapTile { id: p["id"].as_u64().unwrap_or(0), r: Rect { x: ax, y: yy, width: aw, height: h }, compact: false });
                        yy += h + 1;
                    }
                    let rest: Vec<u64> = self.blocks[*b].1.iter().filter(|p| p["role"] != "airport").map(|p| p["id"].as_u64().unwrap_or(0)).collect();
                    let per = (dw.saturating_sub(2) / cw).max(1);
                    for (i, id) in rest.iter().enumerate() {
                        let (c, r) = (i as u16 % per, i as u16 / per);
                        out.tiles.push(MapTile { id: *id, r: Rect { x: x + 1 + c * cw, y: yy + r * (ch + 1), width: cw, height: ch }, compact: false });
                    }
                    dh = yy - y + 1 + (rest.len() as u16).div_ceil(per) * (ch + 1);
                } else {
                    // Terraced: neighbours share walls; a lane between rows.
                    // Castle Hill has the royal palace on top; the villas
                    // step along the hillside.
                    // The university quarter is headed by the campus.
                    let uni = self.campus(*b).map(|p| p["id"].as_u64().unwrap_or(0));
                    let ids: Vec<u64> = ids.into_iter().filter(|id| Some(*id) != uni).collect();
                    let n = ids.len() as u16;
                    let top = if d == 11 {
                        y + 3 + PAL_H
                    } else if uni.is_some() {
                        y + 3 + UNI_H
                    } else {
                        y + 2
                    };
                    if let Some(id) = uni {
                        let uw = dw.saturating_sub(2).min(UNI_W);
                        out.tiles.push(MapTile { id, r: Rect { x: x + 1 + dw.saturating_sub(2 + uw) / 2, y: y + 2, width: uw, height: UNI_H }, compact: false });
                    }
                    let rws = n.div_ceil(cols);
                    let used = cols.min(n.max(1)) * cw;
                    let slack = dw.saturating_sub(2 + used);
                    let x0t = x + 1 + slack / 2;
                    for (i, id) in ids.iter().enumerate() {
                        let (c, r) = (i as u16 % cols, i as u16 / cols);
                        let step = if d == 3 && slack >= 4 && r % 2 == 1 { 2 } else { 0 };
                        out.tiles.push(MapTile { id: *id, r: Rect { x: x0t + c * cw + step, y: top + r * (ch + 1), width: cw, height: ch }, compact: is_works(d) });
                    }
                    if d == 11 {
                        out.castle = Some(Rect { x: x + 1, y: y + 2, width: dw.saturating_sub(2), height: PAL_H });
                    }
                    dh = top - y + 1 + rws * (ch + 1);
                }
                out.districts.push((d, Rect { x, y, width: dw, height: dh }));
                row_h = row_h.max(dh);
                x += dw;
                if k < ds.len() - 1 {
                    let g = self.gap(ds[k + 1]);
                    out.vroads.push(VRoad { x, y0: y, y1: 0, w: g, avenue: g == AVW });
                    x += g;
                }
            }
            for v in out.vroads[last_v..].iter_mut() {
                v.y1 = y + row_h;
            }
            for d in out.districts[last_d..].iter_mut() {
                d.1.height = row_h;
            }
            y += row_h;
        }
        (y - y0, last_d, last_v)
    }
}

impl App {
    pub(super) fn map_layout(&self, w: u16) -> MapLayout {
        let mut groups: Vec<Vec<&Value>> = vec![vec![]; DISTRICTS.len()];
        // The server says which quarter each place stands in (the same answer
        // the web city gets); an older server leaves it to us.
        let own = crate::quarters::assign(self.places.iter().map(|p| (p["role"].as_str().unwrap_or(""), p["site"]["site_for"].as_str().unwrap_or(""), p["name"].as_str().unwrap_or(""))));
        for (p, mine) in self.places.iter().zip(own) {
            let d = p["quarter"].as_u64().map(|q| q as usize).filter(|q| *q < DISTRICTS.len()).unwrap_or(mine);
            groups[d].push(p);
        }
        // The town hall nearest the river, then the other civic buildings
        // facing the square, then shops and cafés behind.
        // The palace heads Castle Hill, right under its drawing.
        groups[11].sort_by_key(|p| p["role"] != "palace");
        groups[0].sort_by_key(|p| match p["role"].as_str().unwrap_or("") {
            "town_hall" => 0,
            "exchange" | "bank" | "metro" | "court" => 1,
            _ => 2,
        });

        // West to east: Buda, the Danube, Pest. Pest is sized to hold the
        // square (with as many terraces as it takes to fit), Buda gets the rest.
        // Too narrow for two banks: everything on the Pest side of a
        // thin river.
        let narrow = w < 64;
        // The 3D city gives the Danube its real breadth.
        let rw = if narrow { 3 } else { (w / 16).clamp(6, if self.cam.on { 16 } else { 10 }) };
        let n0 = groups[0].len() as u16;
        let buda_min = if narrow { 0 } else { TW + 4 };
        let pest_max = w.saturating_sub(rw + buda_min);
        let sq_w = |s: u16| n0.div_ceil(2 * s).max(1) * TW + 2 + RING;
        let mut sides: u16 = if n0 > 6 { 2 } else { 1 };
        while sq_w(sides) > pest_max && sides < 8 {
            sides += 1;
        }
        let per_row = n0.div_ceil(2 * sides).max(1);
        let pest_w = if narrow { pest_max } else { sq_w(sides).max(w * 55 / 100).min(pest_max) };
        let buda_w = w.saturating_sub(rw + pest_w);
        let square_h = 4 + 2 * sides * (TH + 1) - 2 + PLAZA + 2 * RING;

        // Companies stand in the works quarter of their trade: Óbuda (wheels
        // and metal) across from the Pest works (medicine), then Csepel (light
        // and power) across from the market halls and Printers' Row.
        let mut blocks: Vec<(usize, Vec<&Value>)> = groups.into_iter().enumerate().collect();

        // North to south. Each row: Buda quarters, an island, Pest quarters.
        let mut rows: Vec<(Vec<usize>, Option<usize>, Vec<usize>)> = vec![(vec![10, 2], Some(12), vec![5, 1]), (vec![3, 11], None, vec![0])];
        rows.push((vec![7], None, vec![8, 13, 4]));
        rows.push((vec![16], None, vec![15, 17]));
        // Beyond the last houses: the airport fields, and the public works out of town.
        rows.push((vec![9], None, vec![6, 18, 14]));
        if narrow {
            for r in rows.iter_mut() {
                let b = std::mem::take(&mut r.0);
                r.2.splice(0..0, b);
            }
        }

        let mut pk = Packer { blocks: &blocks, per_row, square_h };
        // Margaret Island: the river widens round it. If there is no room,
        // its parks go to City Park instead.
        let chan = 3u16;
        let isl_w = TW + 2;
        let rwi = isl_w + 2 * chan;
        let mut island_bx = None;
        if pk.n(12) > 0 {
            let bmin = rows[0].0.iter().filter(|b| pk.n(**b) > 0).map(|b| pk.min_w(*b)).max().unwrap_or(10);
            let pmin = rows[0].2.iter().filter(|b| pk.n(**b) > 0).map(|b| pk.min_w(*b)).max().unwrap_or(10);
            let bx = buda_w.min(w.saturating_sub(rwi + pmin));
            if !narrow && bx >= bmin {
                island_bx = Some(bx);
            }
        }
        if island_bx.is_none() {
            let isl = std::mem::take(&mut blocks[12].1);
            blocks[4].1.extend(isl);
            pk = Packer { blocks: &blocks, per_row, square_h };
        }

        let mut out = MapLayout { tiles: vec![], districts: vec![], roads: vec![], vroads: vec![], plaza: None, height: 0, river: vec![], ring: None, castle: None };
        let rows: Vec<_> = rows.into_iter().filter(|(b, i, p)| b.iter().chain(i.iter()).chain(p.iter()).any(|k| pk.n(*k) > 0)).collect();
        let mut y = 0u16;
        for (ri, (bd, isl, pd)) in rows.iter().enumerate() {
            let island = isl.filter(|b| pk.n(*b) > 0).and(island_bx);
            let (bx, rwr) = match island {
                Some(bx) => (bx, rwi),
                None => (buda_w, rw),
            };
            let px0 = bx + rwr;
            let mut stretch: Vec<(u16, usize, usize, usize, usize)> = vec![];
            let mut bank = |out: &mut MapLayout, ds: &[usize], x0: u16, bw: u16| {
                let (h, ld, lv) = pk.pack(out, ds, x0, bw, y);
                stretch.push((h, ld, out.districts.len(), lv, out.vroads.len()));
                h
            };
            let hb = bank(&mut out, bd, 0, bx);
            let hi = if island.is_some() { bank(&mut out, &[12], bx + chan, isl_w) } else { 0 };
            let hp = bank(&mut out, pd, px0, w.saturating_sub(px0));
            let row_h = hb.max(hi).max(hp).max(6);
            // Quarters at the bottom of a shorter bank reach down to the road.
            for (h, d0, d1, v0, v1) in stretch {
                if h == 0 || h == row_h {
                    continue;
                }
                for d in out.districts[d0..d1].iter_mut() {
                    d.1.height = y + row_h - d.1.y;
                }
                for v in out.vroads[v0..v1].iter_mut() {
                    v.y1 = y + row_h;
                }
            }
            out.river.push(Water { y0: y, y1: y + row_h, x0: bx, x1: px0, bridge: false });
            y += row_h;
            if ri + 1 < rows.len() {
                out.roads.push(Road { y, h: BAND, n: ri });
                y += BAND;
            }
        }
        // Each road crosses the river on a bridge as wide as the water either side.
        for r in out.roads.clone() {
            let up = out.river.iter().find(|s| s.y1 == r.y).copied();
            let dn = out.river.iter().find(|s| s.y0 == r.y + r.h).copied();
            if let (Some(a), Some(b)) = (up, dn) {
                out.river.push(Water { y0: r.y, y1: r.y + r.h, x0: a.x0.min(b.x0), x1: a.x1.max(b.x1), bridge: true });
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
        if self.cam.on {
            return self.draw_map3d(f, area);
        }
        let side_w = if area.width >= 130 { 44 } else { 0 };
        let parts = Layout::horizontal([Constraint::Min(40), Constraint::Length(side_w)]).split(area);
        let (area, side) = (parts[0], parts[1]);
        let lay = self.map_layout(area.width);
        if let Some(t) = lay.tiles.iter().find(|t| t.id == self.sel_place) {
            let top = t.r.y.saturating_sub(2);
            if self.map_tiles.is_empty() && t.r.y + t.r.height / 2 >= self.map_scroll + area.height {
                // First look at the map: bring the selection up a quarter of
                // the way down, with its surroundings round it.
                self.map_scroll = t.r.y.saturating_sub(area.height / 4);
            }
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
        let hour = if std::env::var("EDEN_SNAP_DAY").is_ok() { 12.0 } else { (year * 365.0 * 24.0) % 24.0 };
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
        // Base: flat grass in Pest; the Buda hills to the west, with
        // contours and woods.
        p.fill(Rect { x: 0, y: sc, width: area.width, height: area.height }, ' ', Color::Reset, nt((30, 66, 38)));
        let hill = (34, 74, 40);
        for yy in sc..sc + area.height {
            let Some((bx, _)) = lay.river_at(yy) else { continue };
            for xx in 0..bx.min(area.width) {
                let h = hsh(xx as u64 * 3 + 1, yy as u64);
                let (ch, fg) = if h % 11 == 0 { ('⌒', shade(hill, 1.5)) } else if h % 17 == 0 { ('♣', (24, 58, 30)) } else { (' ', hill) };
                p.put(xx, yy, &ch.to_string(), nt(fg), nt(hill), false);
            }
        }
        // The Danube, flowing south between stone quays.
        let water = (36, 84, 150);
        for s in lay.river.iter().filter(|s| !s.bridge) {
            p.fill(Rect { x: s.x0, y: s.y0, width: s.x1 - s.x0, height: s.y1 - s.y0 }, ' ', Color::Reset, nt(water));
            for yy in s.y0..s.y1 {
                for xx in s.x0..s.x1 {
                    let h = hsh(xx as u64, (yy as u64).wrapping_sub(tick / 3));
                    if h % 5 == 0 {
                        p.glyph(xx, yy, if h % 2 == 0 { '≈' } else { '∼' }, nt((120, 170, 230)));
                    }
                }
                p.put(s.x0, yy, "▐", nt((150, 144, 130)), nt(hill), false);
                // The river runs below its banks: the west quay wall shades the water.
                p.dim(s.x0 + 1, yy, 0.6);
                p.put(s.x1 - 1, yy, "▌", nt((150, 144, 130)), nt((30, 66, 38)), false);
            }
            // Its name, across the water where it is wide, else down it.
            let (len, mid) = (s.x1 - s.x0, s.x0 + (s.x1 - s.x0) / 2);
            let mut yy = s.y0 + 4;
            while yy + 8 < s.y1 {
                if len >= 10 {
                    p.put(mid - 4, yy, " DANUBE ", nt((200, 225, 255)), nt(shade(water, 0.8)), true);
                    yy += 22;
                } else {
                    for (k, ch) in "DANUBE".chars().enumerate() {
                        p.put(mid, yy + k as u16, &ch.to_string(), nt((200, 225, 255)), nt(water), true);
                    }
                    yy += 26;
                }
            }
        }

        // Quarters: stone pavement with lamp posts, cobbled lanes, a sign.
        for (d, r) in &lay.districts {
            let buda = lay.river_at(r.y).map(|(bx, _)| r.x < bx).unwrap_or(false);
            if *d == 12 {
                // Margaret Island: sandy shores tapering to points, lawns.
                for yy in r.y..r.y + r.height {
                    let from_end = (yy - r.y).min(r.y + r.height - 1 - yy);
                    let inset = match from_end { 0 => 4, 1 => 2, 2 => 1, _ => 0 };
                    for xx in r.x + inset..(r.x + r.width).saturating_sub(inset) {
                        let shore = from_end == 0 || xx == r.x + inset || xx + 1 == r.x + r.width - inset;
                        let h = hsh(xx as u64 * 5, yy as u64);
                        let (ch, fg) = if shore { ('░', (230, 214, 160)) } else if h % 7 == 0 { ('♣', (30, 96, 40)) } else if h % 13 == 0 { ('"', (90, 160, 90)) } else { (' ', (0, 0, 0)) };
                        p.put(xx, yy, &ch.to_string(), nt(fg), nt(if shore { (190, 172, 120) } else { GROUND[12] }), false);
                    }
                }
                p.centered(*r, r.y + 1, " MARGARET ISLAND ", Color::Rgb(20, 40, 20), nt((150, 230, 160)), true);
                continue;
            }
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
            // Cobbles (grass in the gardens; winding lanes up the Buda hills).
            for yy in inner.y..inner.y + inner.height {
                for xx in inner.x..inner.x + inner.width {
                    if *d == 4 || *d == 10 {
                        if hsh(xx as u64, yy as u64) % 9 == 0 {
                            p.glyph(xx, yy, '"', nt(shade(g, 1.5)));
                        }
                    } else if buda {
                        if (xx + yy * 3) % 7 < 2 {
                            p.glyph(xx, yy, '∼', nt(shade(g, 1.4)));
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

        // Roads: each band winds over the Buda hills, crosses the Danube on
        // a bridge, and runs straight through flat Pest.
        let mut bus_marks: Vec<(u16, u16)> = vec![];
        let lane_cols = [(230, 80, 70), (90, 150, 240), (240, 220, 90), (235, 235, 235), (110, 210, 120), (200, 120, 220)];
        let stone = (196, 188, 170);
        for (i, road) in lay.roads.iter().enumerate() {
            let ry = road.y;
            let (bx0, bx1) = lay.river_at(ry + 1).unwrap_or((0, 0));
            p.fill(Rect { x: bx0, y: ry, width: area.width.saturating_sub(bx0), height: BAND }, ' ', Color::Reset, asphalt);
            // Buda: a road that winds up and down the hillside.
            for x in 0..bx0.min(area.width) {
                let up = (x / 8) % 2 == 1;
                for lane in 0..BAND {
                    let off = if up { lane == BAND - 1 } else { lane == 0 };
                    if off {
                        let h = hsh(x as u64, ry as u64 + lane as u64);
                        p.put(x, ry + lane, if h % 6 == 0 { "♣" } else { " " }, nt((24, 58, 30)), nt(hill), false);
                    } else {
                        p.put(x, ry + lane, if lane == 1 && built && x % 4 == 1 { "╌" } else { " " }, nt((200, 180, 90)), asphalt, false);
                    }
                }
                // Smooth the bends.
                if x % 8 == 7 && x + 1 < bx0 {
                    if up {
                        p.put(x, ry + BAND - 1, "◥", asphalt, nt(hill), false);
                    } else {
                        p.put(x, ry, "◢", asphalt, nt(hill), false);
                    }
                } else if x % 8 == 0 && x > 0 {
                    if up {
                        p.put(x, ry + BAND - 1, "◤", asphalt, nt(hill), false);
                    } else {
                        p.put(x, ry, "◣", asphalt, nt(hill), false);
                    }
                }
            }
            // Centre line, Pest side and over the bridge.
            for x in bx0..area.width {
                if built && (x / 2) % 2 == 0 {
                    p.glyph(x, ry + 1, '─', nt((220, 190, 70)));
                } else if !built && x % 3 == 0 {
                    p.glyph(x, ry + 1, '┄', nt((140, 110, 80)));
                }
            }
            // The bridge: railings over the water, piers, towers at the ends.
            // Each railing only over its own stretch of water, clear of the island.
            let isle = lay.districts.iter().find(|(d, _)| *d == 12).map(|(_, r)| *r);
            for (yy, top) in [(ry.saturating_sub(1), true), (ry + BAND, false)] {
                let Some((x0, x1)) = lay.river_at(yy) else { continue };
                for x in x0 + 1..x1.saturating_sub(1) {
                    if isle.is_some_and(|r| x >= r.x && x < r.x + r.width && yy >= r.y && yy < r.y + r.height) {
                        continue;
                    }
                    let pier = (x - bx0) % 4 == 2;
                    p.glyph(x, yy, match (top, pier) { (true, true) => '╥', (true, false) => '▁', (false, true) => '╨', _ => '▔' }, nt(stone));
                }
                if x1 > x0 + 3 {
                    for x in [x0 + 1, x1 - 2] {
                        if top {
                            p.put(x, yy, "▲", nt((230, 220, 190)), nt(water), true);
                        } else {
                            p.put(x, yy, "█", nt(stone), nt(water), false);
                        }
                    }
                }
            }
            // The deck's shadow on the water below.
            if let Some((x0, x1)) = lay.river_at(ry + BAND + 1) {
                for x in x0 + 2..x1.saturating_sub(1) {
                    p.dim(x, ry + BAND + 1, 0.65);
                }
            }
            // Real traffic only: Eden's actual buses, and the people who
            // actually cycle (most of them on the road at rush hour), on the
            // bridges and the Pest side.
            let w = area.width.saturating_sub(bx0).max(6) as u64;
            let nroads = lay.roads.len().max(1);
            let running = tr["bus"]["running"].as_bool() != Some(false);
            for k in (0..if running { buses } else { 0 }).filter(|k| k % nroads == i) {
                let lane = if k % 2 == 0 { 0u16 } else { 2 };
                let off = hsh(k as u64, 99) % w;
                let pos = if lane == 0 { (off + tick / 2) % w } else { (off + w * 8 - (tick / 2) % w) % w };
                bus_marks.push((bx0 + (pos % w.saturating_sub(5).max(1)) as u16, ry + lane));
            }
            let share = if night { 0.03 } else if rush > 1.5 { 0.5 } else { 0.12 };
            let bikes = (cyclists as f64 * share).round() as usize;
            for k in (0..bikes).filter(|k| k % nroads == i) {
                let lane = if k % 4 < 2 { 0u16 } else { 2 };
                let off = hsh(k as u64, 7 + i as u64) % w;
                let pos = bx0 as u64 + if lane == 0 { (off + tick) % w } else { (off + w * 8 - tick % w) % w };
                if let Some(c) = p.cell(pos as u16, ry + lane) {
                    if c.symbol() == " " {
                        c.set_char('⊶').set_fg(rgbc(lane_cols[k % 6]));
                    }
                }
            }
            // Street signs: the Buda street, the bridge, the Pest street.
            let bridge = format!(" ═ {} ═ ", BRIDGES.get(road.n).copied().unwrap_or("Footbridge"));
            let bl = bridge.chars().count() as u16;
            let bxs = (bx0 + (bx1 - bx0) / 2).saturating_sub(bl / 2);
            let buda = format!(" {} ", BUDA_ROADS.get(road.n).copied().unwrap_or("Hill Road"));
            if 2 + buda.chars().count() as u16 + 1 < bxs {
                p.put(2, ry + 1, &buda, Color::White, Color::Rgb(70, 110, 50), true);
            }
            p.put(bxs, ry + 1, &bridge, Color::White, Color::Rgb(30, 60, 120), true);
            let pest = format!(" {} ", PEST_ROADS.get(road.n).copied().unwrap_or("Side Street"));
            // Clear of the crossings, so the metro "M" stays in view.
            let crossings: Vec<(u16, u16)> = lay.vroads.iter().filter(|v| v.y1 == ry || v.y0 == ry + road.h).map(|v| (v.x, v.x + v.w)).collect();
            let mut px = (bxs + bl + 2).max(bx1 + 2);
            let pl = pest.chars().count() as u16;
            while let Some((_, e)) = crossings.iter().find(|(a, e)| *a < px + pl && px < *e) {
                px = e + 1;
            }
            p.put(px, ry + 1, &pest, Color::White, Color::Rgb(30, 110, 60), true);
            let after = px + pest.chars().count() as u16 + 1;
            if built {
                let info = format!(" {:.0}% busy{} ", cong * 100.0, if rush > 1.5 { " · rush hour" } else { "" });
                let ix = area.width.saturating_sub(info.chars().count() as u16 + 3);
                let ie = ix + info.chars().count() as u16;
                let crossing = crossings.iter().any(|(a, e)| *a < ie && ix < *e);
                if ix > after && !crossing {
                    p.put(ix, ry + 1, &info, Color::Rgb(20, 20, 20), Color::Rgb(200, 200, 200), false);
                }
            } else {
                p.put(after, ry + 1, " dirt track ", Color::Rgb(20, 20, 20), Color::Rgb(160, 130, 90), false);
            }
        }
        for v in &lay.vroads {
            let r = Rect { x: v.x, y: v.y0, width: v.w, height: v.y1 - v.y0 };
            p.fill(r, ' ', Color::Reset, asphalt);
            for yy in v.y0..v.y1 {
                if v.avenue {
                    // Andrássy-style: a straight, tree-lined avenue out to City Park.
                    for x in [v.x, v.x + v.w - 1] {
                        p.put(x, yy, if yy % 2 == 0 { "♣" } else { " " }, nt((40, 130, 50)), nt((52, 96, 50)), true);
                    }
                }
                let mid = v.x + v.w / 2;
                if built && yy % 2 == 0 {
                    p.glyph(mid, yy, '╎', nt((220, 190, 70)));
                }
                let h = hsh(v.x as u64, (yy as u64 + tick) / 2);
                if !night && cyclists > 0 && h % 37 == 0 {
                    p.glyph(if h % 2 == 0 { mid - 1 } else { mid + 1 }, yy, '⊶', rgbc(lane_cols[(h % 6) as usize]));
                }
            }
            // Zebra crossings where the side road meets the main roads.
            for road in &lay.roads {
                if road.y == v.y1 || road.y + road.h == v.y0 {
                    for dx in 0..v.w {
                        for lane in 0..road.h {
                            let m = lane == 1 && metro;
                            p.put(v.x + dx, road.y + lane, if m { "M" } else { "▒" }, if m { Color::White } else { nt((210, 210, 210)) }, if m { Color::Rgb(40, 80, 200) } else { asphalt }, m);
                        }
                    }
                }
            }
        }
        // The avenue's signs: where it leaves the centre, and Heroes' Square
        // at its far end by City Park.
        for v in lay.vroads.iter().filter(|v| v.avenue) {
            let mid = v.x + v.w / 2;
            if let Some(r) = lay.roads.iter().find(|r| r.y + r.h == v.y0) {
                let s = " ▼ ANDRÁSSY AVENUE ▼ ";
                p.put(mid.saturating_sub(s.chars().count() as u16 / 2), r.y + 2, s, Color::White, Color::Rgb(40, 110, 50), true);
            }
            let s = " ✦ HEROES' SQUARE ✦ ";
            let sx = mid.saturating_sub(s.chars().count() as u16 / 2);
            if let Some(r) = lay.roads.iter().find(|r| r.y == v.y1) {
                p.put(sx, r.y, s, Color::Rgb(40, 30, 10), Color::Rgb(230, 200, 120), true);
            } else {
                p.put(sx, v.y1.saturating_sub(1), s, Color::Rgb(40, 30, 10), Color::Rgb(230, 200, 120), true);
            }
        }
        // The Grand Ring round the square, its trams (yellow, of course)
        // running from quay to quay.
        if let Some(rr) = lay.ring {
            let (top, bot, east) = (rr.y, rr.y + rr.height - RING, rr.x + rr.width - RING);
            for a in [Rect { x: rr.x, y: top, width: rr.width, height: RING }, Rect { x: rr.x, y: bot, width: rr.width, height: RING }, Rect { x: east, y: top, width: RING, height: rr.height }] {
                p.fill(a, ' ', Color::Reset, asphalt);
            }
            let (ty, by, ex) = (top + 1, bot + 1, east + 1);
            let rail = nt((150, 150, 158));
            for x in rr.x..ex {
                p.glyph(x, ty, '═', rail);
                p.glyph(x, by, '═', rail);
            }
            for yy in ty + 1..by {
                p.glyph(ex, yy, '║', rail);
            }
            p.glyph(ex, ty, '╗', rail);
            p.glyph(ex, by, '╝', rail);
            let corner = |p: &mut Painter, x: u16, y: u16, s: &str| p.put(x, y, s, asphalt, pavement, false);
            corner(&mut p, rr.x + rr.width - 1, top, "◣");
            corner(&mut p, rr.x + rr.width - 1, rr.y + rr.height - 1, "◤");
            let pts = vec![(rr.x as i32, ty as i32), (ex as i32, ty as i32), (ex as i32, by as i32), (rr.x as i32, by as i32)];
            let len = poly_len(&pts);
            for k in 0..2 {
                let d0 = ((tick as f32 * 0.7) + k as f32 * len / 2.0) % len;
                for j in 0..4 {
                    let (x, y) = polyline_at(&pts, (d0 + j as f32).min(len));
                    p.put(x as u16, y as u16, "█", Color::Rgb(250, 205, 30), asphalt, false);
                }
            }
            let s = " GRAND RING · NAGYKÖRÚT ";
            for y in [ty, by] {
                p.put(rr.x + 6, y, s, Color::Rgb(30, 30, 30), Color::Rgb(250, 205, 30), true);
            }
        }
        // The royal palace on Castle Hill, with its green dome and the white
        // turrets of the bastion below.
        if let Some(c) = lay.castle {
            let w = c.width;
            let mid = c.x + w / 2;
            let wall = nt((222, 208, 176));
            let dome = nt((86, 150, 120));
            let g = nt(GROUND[11]);
            p.put(mid.saturating_sub(1), c.y, "▁▲▁", dome, g, true);
            p.put(mid.saturating_sub(3), c.y + 1, "▄█████▄", dome, g, false);
            for dx in 1..w.saturating_sub(1) {
                p.glyph(c.x + dx, c.y + 2, if dx == 1 || dx == w - 2 { '▲' } else { '▄' }, if dx == 1 || dx == w - 2 { dome } else { wall });
            }
            p.glyph(mid, c.y + 1, '█', dome);
            let body = Rect { x: c.x + 1, y: c.y + 3, width: w.saturating_sub(2), height: 1 };
            p.fill(body, ' ', Color::Reset, wall);
            for dx in (1..body.width).step_by(2) {
                p.glyph(body.x + dx, body.y, '∩', nt((120, 100, 70)));
            }
            p.centered(body, body.y, " ROYAL PALACE ", Color::Rgb(60, 40, 20), wall, true);
            for dx in 0..w {
                p.glyph(c.x + dx, c.y + 4, if dx % 4 == 1 { '♜' } else { '▀' }, nt((240, 238, 230)));
            }
            for dx in 0..w {
                let slope = if dx < w / 2 { '◢' } else { '◣' };
                p.glyph(c.x + dx, c.y + 5, if dx % 3 == 0 { slope } else { '▀' }, nt((70, 120, 60)));
            }
        }

        // Transit lines, underground under the buildings: solid where open,
        // dashed while being dug, a faint dotted plan where only planned.
        let lines: Vec<Value> = tr["lines"].as_array().cloned().unwrap_or_default();
        let offs: [i32; 6] = [0, 1, -1, 2, -2, 3];
        let mut stops: Vec<(u16, u16, (u8, u8, u8), String, String, bool)> = vec![];
        for (li, line) in lines.iter().enumerate() {
            let stage = line["stage"].as_str().unwrap_or("planned");
            let col = line_rgb(line["color"].as_str().unwrap_or(""));
            let col = if stage == "planned" { shade(col, 0.6) } else { col };
            let o = if line["kind"] == "tram" || line["kind"] == "ferry" { 0 } else { offs[li % offs.len()] };
            let pts: Vec<(String, (u16, u16))> = line_points(&lay, &places, line).into_iter().map(|(n, (x, y))| (n, ((x as i32 + o).max(0) as u16, (y as i32 + o).max(0) as u16))).collect();
            let (hz, vt) = match (stage, line["kind"].as_str()) {
                ("open", Some("suburban")) => ('┅', '┇'),
                ("open", Some("ferry")) => ('≀', '≀'),
                ("open", _) => ('━', '┃'),
                ("building", _) => ('╍', '╏'),
                _ => ('┈', '┊'),
            };
            let c = nt(col);
            for w2 in pts.windows(2) {
                let ((x0, y0), (x1, y1)) = (w2[0].1, w2[1].1);
                for x in x0.min(x1)..=x0.max(x1) {
                    p.glyph(x, y0, hz, c);
                }
                for y in y0.min(y1)..=y0.max(y1) {
                    p.glyph(x1, y, vt, c);
                }
                if x0 != x1 && y0 != y1 {
                    let corner = match (x1 > x0, y1 > y0) {
                        (true, true) => '┓',
                        (true, false) => '┛',
                        (false, true) => '┏',
                        (false, false) => '┗',
                    };
                    p.glyph(x1, y0, if stage == "planned" { '·' } else { corner }, c);
                }
            }
            let id = line["id"].as_str().unwrap_or("").to_string();
            // The ferry boat itself shuttles up and down the river.
            if line["kind"] == "ferry" && stage == "open" && pts.len() >= 2 {
                let (ya, yb) = (pts[0].1 .1, pts[pts.len() - 1].1 .1);
                let span = (yb - ya).max(1) as u64;
                let k = (tick / 3) % (2 * span);
                let by = ya + if k < span { k } else { 2 * span - k } as u16;
                let bx = pts[0].1 .0;
                p.put(bx.saturating_sub(1), by, if k < span { "◖▼◗" } else { "◖▲◗" }, nt((250, 250, 250)), nt((30, 120, 150)), true);
            }
            for (n, (x, y)) in pts {
                stops.push((x, y, col, n, id.clone(), stage != "planned"));
            }
        }

        // Pseudo-3D: the sun stands in the north-west, so every building
        // throws a shadow to the south-east (longer for landmarks), the
        // castle hill's palace too.
        let shadow_k = if night { 0.8 } else { 0.62 };
        let mut shaded: std::collections::HashSet<(u16, u16)> = std::collections::HashSet::new();
        let mut casts: Vec<(Rect, u16)> = lay.tiles.iter().filter_map(|t| {
            let role = places.iter().find(|x| x["id"].as_u64() == Some(t.id)).and_then(|x| x["role"].as_str()).unwrap_or("");
            let h = storeys(role);
            (h > 0).then_some((t.r, h))
        }).collect();
        if let Some(c) = lay.castle {
            casts.push((Rect { x: c.x, y: c.y, width: c.width, height: 5 }, 2));
        }
        for (r, h) in casts {
            for dy in 0..h {
                for x in r.x + 1 + dy..r.x + r.width + 1 + dy {
                    shaded.insert((x, r.y + r.height + dy));
                }
            }
            for dx in 0..h {
                for y in r.y + 1 + dx..r.y + r.height + dx {
                    shaded.insert((r.x + r.width + dx, y));
                }
            }
        }
        for (x, y) in shaded {
            if x < area.width {
                p.dim(x, y, shadow_k);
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
                    "airport" if r.height >= AIRPORT_H => {
                        let runways = pl["airport"]["runways"].as_u64().unwrap_or(1).clamp(1, 6) as u16;
                        let terminals = pl["airport"]["terminals"].as_u64().unwrap_or(1).clamp(1, 8) as u16;
                        paint_airport(&mut p, r, name, &badge, n, tick, night, is_sel, &nt, runways, terminals)
                    }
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
                            "bank" | "exchange" | "estate" | "palace" => 3,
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
            // The shaded east wall, and landmarks rising above the roofline.
            let h3 = storeys(role);
            if h3 > 0 && ov == "normal" {
                for yy in r.y + 1..r.y + r.height {
                    p.dim(r.x + r.width - 1, yy, 0.72);
                }
                for dx in 0..r.width {
                    p.dim(r.x + dx, r.y + r.height - 1, 0.9);
                }
            }
            if h3 == 2 && !t.compact && r.y > 0 {
                let mid = r.x + r.width / 2;
                let top: &[(i32, char)] = match role {
                    "palace" => &[(-1, '▁'), (0, '▲'), (1, '▁')],
                    "town_hall" => &[(-1, '▗'), (0, '█'), (1, '▖')],
                    "chapel" => &[(0, '✝')],
                    "exchange" | "bank" => &[(-2, '▗'), (-1, '▄'), (0, '▄'), (1, '▄'), (2, '▖')],
                    "university" => &[(-1, '▗'), (0, '▲'), (1, '▖')],
                    "hospital" => &[(0, '+')],
                    _ => &[(-1, '▄'), (0, '▄')],
                };
                let rc = if is_sel { hi } else { nt(roof) };
                for (dx, ch) in top {
                    let x = (mid as i32 + dx) as u16;
                    let free = p.cell(x, r.y - 1).map(|c| matches!(c.symbol(), " " | "◦" | "∼" | "\"" | "·" | "▫" | "¡")).unwrap_or(false);
                    if free {
                        p.glyph(x, r.y - 1, *ch, rc);
                    }
                }
            }
            if r.y >= sc && r.y + r.height <= sc + area.height {
                self.tile_rects.push((Rect { x: area.x + r.x, y: area.y + r.y - sc, width: r.width, height: r.height }, t.id));
            }
        }

        for (x, y) in &bus_marks {
            p.put(*x, *y, "▐BUS▌", Color::Rgb(20, 20, 20), Color::Rgb(240, 200, 50), true);
        }
        // Stations over everything (a station is a door in the street), and
        // the line legend pinned to the corner of the view.
        let in_tile = |x: u16, y: u16| lay.tiles.iter().any(|t| x >= t.r.x && x < t.r.x + t.r.width && y >= t.r.y && y < t.r.y + t.r.height);
        let mut labelled: Vec<(u16, u16, u16)> = vec![];
        let mut named: Vec<&str> = vec![];
        for (x, y, col, n, _, live) in &stops {
            let bg = Color::Rgb(col.0, col.1, col.2);
            p.put(*x, *y, if *live { "◉" } else { "○" }, if *live { Color::White } else { bg }, if *live { bg } else { Color::Rgb(30, 30, 36) }, true);
            if !*live || named.contains(&n.as_str()) {
                continue;
            }
            let label = format!(" {n} ");
            let lw = label.chars().count() as u16;
            let fits = |x0: u16| (x0..x0 + lw).all(|xx| xx < area.width && !in_tile(xx, *y)) && !labelled.iter().any(|(lx, ly, lw2)| ly == y && x0 < lx + lw2 && *lx < x0 + lw);
            let lx = if fits(x + 1) { Some(x + 1) } else if *x > lw && fits(x - lw) { Some(x - lw) } else { None };
            if let Some(lx) = lx {
                p.put(lx, *y, &label, Color::White, Color::Rgb(28, 30, 40), false);
                labelled.push((lx, *y, lw));
                named.push(n.as_str());
            }
        }
        if !lines.is_empty() && !self.show_transit {
            p.put(1, sc + 1, " T transit ", Color::Rgb(250, 250, 250), Color::Rgb(90, 40, 140), true);
        }
        if !lines.is_empty() && self.show_transit && area.width >= 60 {
            let rows: Vec<(String, (u8, u8, u8))> = lines
                .iter()
                .map(|l| {
                    let stage = l["stage"].as_str().unwrap_or("planned");
                    let what = match stage {
                        "open" => format!("open · {} riders", l["riders_today"].as_u64().unwrap_or(0)),
                        "building" => format!("digging {:.0}%", l["built_pct"].as_f64().unwrap_or(0.0) * 100.0),
                        _ => format!("planned · at {} people", l["needs_population"].as_u64().unwrap_or(0)),
                    };
                    let col = line_rgb(l["color"].as_str().unwrap_or(""));
                    if area.width < 140 {
                        let short = match stage {
                            "open" => format!("open {}", l["riders_today"].as_u64().unwrap_or(0)),
                            "building" => format!("dig {:.0}%", l["built_pct"].as_f64().unwrap_or(0.0) * 100.0),
                            _ => format!("@{}", l["needs_population"].as_u64().unwrap_or(0)),
                        };
                        return (format!(" {:<4}{short}", l["id"].as_str().unwrap_or("")), if stage == "planned" { shade(col, 0.6) } else { col });
                    }
                    (format!(" {:<4}{:<22} {what}", l["id"].as_str().unwrap_or(""), l["name"].as_str().unwrap_or("").chars().take(21).collect::<String>()), if stage == "planned" { shade(col, 0.6) } else { col })
                })
                .collect();
            let lw = rows.iter().map(|(s, _)| s.chars().count() as u16).max().unwrap_or(20) + 4;
            let (lx, ly) = (1u16, sc + 1);
            let panel = Color::Rgb(22, 24, 32);
            p.fill(Rect { x: lx, y: ly, width: lw, height: rows.len() as u16 + 1 }, ' ', Color::Reset, panel);
            p.put(lx, ly, " EDEN TRANSIT ", Color::Rgb(250, 250, 250), Color::Rgb(90, 40, 140), true);
            for (k, (s, col)) in rows.iter().enumerate() {
                let yy = ly + 1 + k as u16;
                p.put(lx + 1, yy, "██", Color::Rgb(col.0, col.1, col.2), panel, false);
                p.put(lx + 3, yy, s, Color::Rgb(230, 230, 236), panel, false);
            }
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
            Line::from(vec![Span::styled(" v ", Style::new().fg(Color::Black).bg(Color::LightCyan).bold()), Span::raw(format!(" overlay: {ov}  ")), Span::styled(" g ", Style::new().fg(Color::Black).bg(Color::LightCyan).bold()), Span::raw(format!(" {} (g: next view)", self.cam.mode_name()))]),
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


/// A transit line's colour on the map.
fn line_rgb(c: &str) -> (u8, u8, u8) {
    match c {
        "cyan" => (60, 215, 230),
        "yellow" => (245, 200, 40),
        "red" => (225, 55, 55),
        "blue" => (50, 120, 235),
        "green" => (60, 175, 85),
        _ => (200, 200, 200),
    }
}

/// Where a station sits on the map. Station names are Budapest squares,
/// districts or real places; each is pinned to the matching spot in Eden's
/// layout (the square, the ring, the avenue, a bridge, a quarter). The
/// tram's stops sit on the Grand Ring itself.
fn station_at(lay: &MapLayout, places: &[Value], kind: &str, name: &str) -> Option<(u16, u16)> {
    let centre = |d: usize| lay.districts.iter().find(|(k, _)| *k == d).map(|(_, r)| (r.x + r.width / 2, r.y + r.height / 2));
    let plaza = lay.plaza.map(|p| (p.x + p.width / 2, p.y + p.height / 2)).or_else(|| centre(0));
    let ring = lay.ring.map(|r| (r.x, r.x + r.width / 2, r.x + r.width - RING + 1, r.y + 1, r.y + r.height - RING + 1));
    let ave = lay.vroads.iter().find(|v| v.avenue).map(|v| (v.x + v.w / 2, v.y0, v.y1.saturating_sub(1)));
    let road = |bridge: &str| lay.roads.iter().find(|r| BRIDGES.get(r.n) == Some(&bridge)).copied();
    let tram = kind == "tram";
    let p = match name {
        "Founders' Square" => plaza,
        "Castle Hill" => lay.castle.map(|c| (c.x + c.width / 2, c.y + 3)).or_else(|| centre(11)),
        "Buda Villas" => centre(3),
        "City Park" => centre(4),
        "Keleti" => centre(1).or_else(|| centre(5)),
        "Újpest" => lay.districts.iter().find(|(k, _)| *k == 5).map(|(_, r)| (r.x + r.width / 2, r.y + 2)),
        "Lehel Market" => lay.districts.iter().find(|(k, _)| *k == 5).map(|(_, r)| (r.x + r.width / 2, r.y + r.height - 2)),
        "Óbuda" => centre(7),
        "Kőbánya" => centre(8),
        "Gellért Hill" => lay.districts.iter().find(|(k, _)| *k == 11).map(|(_, r)| (r.x + r.width / 2, r.y + r.height - 2)),
        "Andrássy Avenue" => ave.zip(ring).map(|((x, _, _), (_, _, _, _, by))| (x, by)),
        "Opera" => ave.map(|(x, y0, _)| (x, y0.saturating_sub(2))),
        "Oktogon" if tram => ring.map(|(_, _, ex, ty, _)| (ex, ty)),
        "Oktogon" => ave.map(|(x, y0, y1)| (x, (y0 + y1) / 2)),
        "Heroes' Square" => ave.map(|(x, _, y1)| (x, y1)),
        "Margaret Bridge" if tram => ring.map(|(x, _, _, ty, _)| (x + 1, ty)),
        "Petőfi Bridge" if tram => ring.map(|(x, _, _, _, by)| (x + 1, by)),
        "Jászai Mari Square" => ring.map(|(_, mid, _, ty, _)| (mid, ty)),
        "Blaha Lujza Square" => ring.map(|(_, _, ex, ty, by)| (ex, (ty + by) / 2)),
        "Corvin" => ring.map(|(_, _, ex, _, by)| (ex, by)),
        "Kálvin Square" => plaza.zip(ring).map(|((x, _), (_, _, _, _, by))| (x, by)),
        "Astoria" => plaza.zip(ring).map(|((_, y), (_, _, ex, _, _))| (ex, y)),
        "Kossuth Square" => plaza.zip(ring).map(|((_, y), (x, _, _, _, _))| (x, y)),
        "Batthyány Square" => plaza.and_then(|(_, y)| lay.river_at(y).map(|(x0, _)| (x0.saturating_sub(3), y))),
        "Fővám Square" => road("Liberty Bridge").and_then(|r| lay.river_at(r.y + 1).map(|(_, x1)| (x1 + 2, r.y + 1))),
        _ => None,
    };
    p.or_else(|| road(name).and_then(|r| lay.river_at(r.y + 1).map(|(x0, x1)| ((x0 + x1) / 2, r.y + 1)))).or_else(|| {
        let id = places.iter().find(|p| p["name"] == name)?["id"].as_u64()?;
        let t = lay.tiles.iter().find(|t| t.id == id)?;
        Some((t.r.x + t.r.width / 2, t.r.y + t.r.height))
    })
}

/// The ferry's lane: a column of open water down the whole river, and the
/// rows it runs between.
fn ferry_lane(lay: &MapLayout) -> Option<(u16, u16, u16)> {
    let x = lay.river.iter().map(|w| w.x0).max()? + 2;
    let y0 = lay.river.iter().map(|w| w.y0).min()? + 1;
    let y1 = lay.river.iter().map(|w| w.y1).max()?.saturating_sub(2);
    (y1 > y0).then_some((x, y0, y1))
}

/// A line's stations on the map; any that can't be pinned sit between
/// their neighbours.
fn line_points(lay: &MapLayout, places: &[Value], line: &Value) -> Vec<(String, (u16, u16))> {
    let kind = line["kind"].as_str().unwrap_or("");
    let names: Vec<String> = line["stations"].as_array().map(|a| a.iter().filter_map(|s| s.as_str().map(String::from)).collect()).unwrap_or_default();
    if kind == "ferry" {
        // Piers spaced down the Danube's west channel (clear of the island).
        let Some((fx, y0, y1)) = ferry_lane(lay) else { return vec![] };
        // Piers that name a landmark sit beside it; the rest are spread
        // evenly between their neighbours, ends at the river's ends.
        let dy = |d: usize| lay.districts.iter().find(|(k, _)| *k == d).map(|(_, r)| r.y + r.height / 2);
        let n = names.len();
        let mut ys: Vec<Option<u16>> = names
            .iter()
            .enumerate()
            .map(|(i, nm)| match nm.as_str() {
                _ if i == 0 => Some(y0),
                _ if i + 1 == n => Some(y1),
                "Margaret Island" => dy(12),
                "Batthyány Square" => lay.plaza.map(|p| p.y + p.height / 2).or_else(|| dy(0)),
                "Fővám Square" => lay.roads.iter().find(|r| BRIDGES.get(r.n) == Some(&"Liberty Bridge")).map(|r| r.y.saturating_sub(3)),
                _ => None,
            })
            .collect();
        // Keep the piers in order down the river; drop any pin out of order.
        let mut last = 0u16;
        for y in ys.iter_mut() {
            if let Some(v) = *y {
                if v < last || v < y0 || v > y1 { *y = None } else { last = v }
            }
        }
        let known: Vec<(usize, u16)> = ys.iter().enumerate().filter_map(|(i, y)| y.map(|y| (i, y))).collect();
        return names
            .into_iter()
            .enumerate()
            .map(|(i, nm)| {
                let y = ys[i].unwrap_or_else(|| {
                    let (a, ya) = *known.iter().rev().find(|(k, _)| *k < i).unwrap_or(&(0, y0));
                    let (b, yb) = *known.iter().find(|(k, _)| *k > i).unwrap_or(&(n - 1, y1));
                    ya + (yb.saturating_sub(ya)) * (i - a) as u16 / (b - a).max(1) as u16
                });
                (nm, (fx, y))
            })
            .collect();
    }
    let found: Vec<Option<(u16, u16)>> = names.iter().map(|n| station_at(lay, places, kind, n)).collect();
    let known: Vec<(usize, (u16, u16))> = found.iter().enumerate().filter_map(|(i, p)| p.map(|p| (i, p))).collect();
    if known.is_empty() {
        return vec![];
    }
    names
        .into_iter()
        .enumerate()
        .map(|(i, n)| {
            let p = found[i].unwrap_or_else(|| {
                let before = known.iter().rev().find(|(k, _)| *k < i).copied();
                let after = known.iter().find(|(k, _)| *k > i).copied();
                match (before, after) {
                    (Some((a, pa)), Some((b, pb))) => {
                        let t = (i - a) as f32 / (b - a) as f32;
                        ((pa.0 as f32 + (pb.0 as f32 - pa.0 as f32) * t) as u16, (pa.1 as f32 + (pb.1 as f32 - pa.1 as f32) * t) as u16)
                    }
                    (Some((_, p)), None) | (None, Some((_, p))) => p,
                    _ => (0, 0),
                }
            });
            (n, p)
        })
        .collect()
}

/// Eden Airport as a whole complex, top to bottom: the sign and fence; the
/// terminal with its gates, the control tower, a hangar and the car park;
/// the apron with planes at the gates; the taxiway; and the runway, with a
/// plane taking off or landing now and then and lights along its edges.
fn paint_airport(p: &mut Painter, r: Rect, name: &str, badge: &str, n: usize, tick: u64, night: bool, is_sel: bool, nt: &dyn Fn((u8, u8, u8)) -> Color, runways: u16, terminals: u16) {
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
    let size = if runways > 1 || terminals > 1 { format!("{runways} runways · {terminals} terminals · ") } else { String::new() };
    let sign = format!(" ✈ {} · {size}{} {}", name.to_uppercase(), badge, if n > 0 { format!("· ●{n} ") } else { String::new() });
    p.centered(r, y0, &sign, Color::White, if is_sel { Color::Rgb(160, 120, 20) } else { Color::Rgb(40, 90, 170) }, true);

    // Rows 1-3: the terminals side by side (left part), tower, hangar, car park.
    let tw_all = if terminals > 1 { (w * 62 / 100).max(16) } else { (w * 45 / 100).max(16) };
    let glass = nt((60, 120, 190));
    let each = (tw_all / terminals.max(1)).max(6);
    let mut gate_xs: Vec<u16> = vec![];
    for t in 0..terminals {
        let tx = x0 + 1 + t * each;
        let tw = if t + 1 == terminals { tw_all.saturating_sub(each * t) } else { each.saturating_sub(1) };
        if tw < 4 || tx + tw > x0 + w {
            break;
        }
        for dx in 0..tw {
            p.glyph(tx + dx, y0 + 1, if dx == 0 { '◢' } else if dx == tw - 1 { '◣' } else { '▀' }, if is_sel { Color::Rgb(255, 225, 90) } else { nt((200, 205, 215)) });
        }
        p.fill(Rect { x: tx, y: y0 + 2, width: tw, height: 2 }, ' ', Color::Reset, glass);
        let label = if terminals > 1 { format!(" T{} ", t + 1) } else { " TERMINAL ".to_string() };
        p.centered(Rect { x: tx, y: y0 + 2, width: tw, height: 1 }, y0 + 2, &label, Color::White, glass, true);
        for dx in (1..tw.saturating_sub(1)).step_by(2) {
            let lit = n > 0 && (hsh(dx as u64 + t as u64 * 13, 41) as usize % 6) < n.min(6);
            p.glyph(tx + dx, y0 + 3, '▮', if lit { if night { Color::Rgb(255, 215, 100) } else { Color::Rgb(220, 240, 255) } } else { nt((40, 80, 130)) });
        }
        // Gates in front of each terminal.
        let g_here = ((tw.saturating_sub(2)) / 8).clamp(1, 6);
        for g in 0..g_here {
            gate_xs.push(tx + 1 + g * 8);
        }
    }
    for (k, gx) in gate_xs.iter().enumerate() {
        let lab = format!("G{}", k + 1);
        p.put(*gx, y0 + 4, &lab, Color::Black, yellow, true);
        p.glyph(*gx + lab.chars().count() as u16, y0 + 4, '╤', nt((150, 150, 156)));
    }
    // Control tower.
    let tw = tw_all;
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
    for (g, gx) in gate_xs.iter().enumerate() {
        if (g as u64 + tick / 40) % 4 != 0 {
            p.put(*gx, y0 + 5, "═╦═", white, apron, true);
            p.put(*gx + 1, y0 + 6, "✈", white, apron, true);
        } else {
            p.put(*gx, y0 + 6, "▫ ▫", nt((90, 92, 98)), apron, false);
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

    // The runways, four rows each: lights, edge, centre line, edge.
    let sides = ["L", "C", "R", "L2", "C2", "R2"];
    for k in 0..runways {
        let ry = y0 + 9 + 4 * k;
        if ry + 2 >= r.y + r.height {
            break;
        }
        p.fill(Rect { x: x0, y: ry, width: w, height: 3 }, ' ', Color::Reset, tarmac);
        for dx in 0..w {
            p.glyph(x0 + dx, ry, '▔', white);
            p.glyph(x0 + dx, ry + 2, '▁', white);
            if (dx / 3) % 2 == 0 && dx > 8 && dx + 8 < w {
                p.glyph(x0 + dx, ry + 1, '━', white);
            }
        }
        let side = if runways > 1 { sides[k as usize % sides.len()] } else { "" };
        p.put(x0 + 1, ry + 1, &format!("║║09{side}"), white, tarmac, true);
        let right = format!("27{side}║║");
        p.put(x0 + w - right.chars().count() as u16 - 1, ry + 1, &right, white, tarmac, true);
        // Runway lights on the grass either side.
        for dx in (0..w).step_by(4) {
            let c = if night { if (dx / 4 + (tick as u16) + k) % 2 == 0 { Color::Rgb(255, 230, 120) } else { Color::Rgb(120, 220, 255) } } else { nt((180, 180, 120)) };
            p.glyph(x0 + dx, ry - 1, '•', c);
            if ry + 3 < r.y + r.height {
                p.glyph(x0 + dx, ry + 3, '•', c);
            }
        }
        // A plane rolling down each runway, now and then lifting off.
        let cycle = (w as u64 + 24).max(1);
        let pos = ((tick + k as u64 * 37) % (cycle * 2)) as u16;
        if pos < cycle as u16 {
            let px = x0 + pos.min(w.saturating_sub(3));
            let airborne = pos > w * 2 / 3;
            let py = if airborne { ry - 1 } else { ry + 1 };
            let bg = if airborne { grass } else { tarmac };
            p.put(px, py, "✈", Color::White, bg, true);
            if !airborne && px > x0 + 2 {
                p.put(px - 2, py, "≈≈", nt((150, 150, 160)), tarmac, false);
            }
        }
    }
}
