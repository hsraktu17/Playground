//! People you can watch: commuters walking between buildings on the map
//! (tracked here from place changes) and the live floor plan of a room,
//! with people seated at tables, desks and beds or wandering about.

use super::portrait::look;
use super::*;

/// One piece of furniture and the seats that belong to it.
struct Station {
    x: u16,
    y: u16,
    art: &'static str,
    color: Color,
    seats: Vec<(u16, u16)>,
}

fn sits(a: &Value) -> bool {
    a["status"] == "asleep"
        || a["busy"].as_bool() == Some(true)
        || matches!(a["activity"].as_str().unwrap_or(""), "working" | "eating" | "socializing" | "studying" | "resting" | "researching" | "sleeping" | "recovering")
}

fn h2(a: u64, b: u64) -> u64 {
    let mut x = a.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
    x ^= x >> 31;
    x.wrapping_mul(0x94D0_49BB_1331_11EB) ^ (x >> 29)
}

impl App {
    /// Notice who changed building since the last fetch and start a walk.
    pub(super) fn track_moves(&mut self) {
        let id_of: std::collections::HashMap<String, u64> = self.places.iter().filter_map(|p| Some((p["name"].as_str()?.to_string(), p["id"].as_u64()?))).collect();
        let now = Instant::now();
        let first = self.last_place.is_empty();
        for a in &self.agents {
            let (Some(id), Some(place)) = (a["id"].as_u64(), a["place"].as_str()) else { continue };
            if let Some(old) = self.last_place.get(&id) {
                if !first && old != place {
                    if let (Some(f), Some(t)) = (id_of.get(old), id_of.get(place)) {
                        self.walkers.retain(|w| w.id != id);
                        self.walkers.push(map::Walker { id, from: *f, to: *t, start: now });
                    }
                }
            }
            self.last_place.insert(id, place.to_string());
        }
        self.walkers.retain(|w| now.duration_since(w.start).as_secs_f32() < 15.0);
        if self.walkers.len() > 60 {
            let n = self.walkers.len() - 60;
            self.walkers.drain(0..n);
        }
    }

    /// Furniture for each kind of building (and, for companies, by what they make).
    fn stations(role: &str, name: &str, w: u16, h: u16) -> (Vec<Station>, Option<&'static str>) {
        let wood = Color::Rgb(120, 80, 45);
        let desk = Color::Rgb(150, 150, 165);
        let steel = Color::Rgb(140, 145, 155);
        let mut v = vec![];
        let grid = |v: &mut Vec<Station>, x0: u16, y0: u16, sx: u16, sy: u16, art: &'static str, color: Color, seats: &[(i16, i16)]| {
            let len = art.chars().count() as u16;
            let mut y = y0;
            while y + 1 < h {
                let mut x = x0;
                while x + len + 1 < w {
                    let s = seats.iter().map(|(dx, dy)| ((x as i16 + dx) as u16, (y as i16 + dy) as u16)).filter(|(sx, sy)| *sx < w && *sy < h).collect();
                    v.push(Station { x, y, art, color, seats: s });
                    x += sx;
                }
                y += sy;
            }
        };
        // One fixed piece along the right wall.
        let side = |v: &mut Vec<Station>, art: &'static str, color: Color| {
            let len = art.chars().count() as u16;
            for y in (2..h.saturating_sub(1)).step_by(2) {
                v.push(Station { x: w.saturating_sub(len + 1), y, art, color, seats: vec![] });
            }
        };
        let n = name.to_lowercase();
        let top = match role {
            "cafe" => {
                grid(&mut v, 2, 3, 8, 3, "▐█▌", wood, &[(-1, 0), (3, 0)]);
                Some("☕ COUNTER")
            }
            "restaurant" => {
                grid(&mut v, 2, 3, 10, 4, "▐██▌", Color::Rgb(150, 60, 50), &[(-1, 0), (4, 0), (1, -1), (2, 1)]);
                Some("🍽 KITCHEN · PASS")
            }
            "pub" => {
                grid(&mut v, 2, 3, 8, 3, "▐█▌", wood, &[(-1, 0), (3, 0)]);
                side(&mut v, "◎", Color::Rgb(200, 60, 60));
                Some("🍺 BAR")
            }
            "school" => {
                grid(&mut v, 3, 3, 5, 3, "▭▭", desk, &[(0, 1), (1, 1)]);
                Some("BOARD")
            }
            "university" => {
                grid(&mut v, 2, 3, 14, 2, "▬▬▬▬▬▬▬▬▬▬", wood, &[(1, 0), (3, 0), (5, 0), (7, 0), (9, 0)]);
                Some("🎓 LECTERN")
            }
            "court" | "chapel" => {
                grid(&mut v, 3, 4, 10, 2, "▬▬▬▬▬▬", wood, &[(0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0)]);
                Some(if role == "court" { "⚖ BENCH" } else { "✝ ALTAR" })
            }
            "hospital" => {
                grid(&mut v, 2, 2, 7, 3, "▤▤▤", Color::Rgb(220, 220, 235), &[(1, 0)]);
                Some("✚ WARD")
            }
            "rehab" => {
                grid(&mut v, 4, 3, 12, 4, "( ◯ )", Color::Rgb(170, 140, 200), &[(0, 0), (4, 0), (2, -1), (2, 1)]);
                Some("🫶 CIRCLE")
            }
            "jail" => {
                grid(&mut v, 2, 2, 7, 4, "║ ║ ║", Color::Rgb(140, 140, 150), &[(1, 0), (3, 0)]);
                Some("🔒 CELL BLOCK")
            }
            "police" => {
                grid(&mut v, 2, 3, 8, 3, "▭▣", desk, &[(0, 1), (1, 1)]);
                side(&mut v, "║║", Color::Rgb(140, 140, 150));
                Some("🚓 FRONT DESK")
            }
            "town_hall" | "office" => {
                grid(&mut v, 4, 3, 30, 5, "▄▄▄▄▄▄▄▄▄▄▄▄", wood, &[(0, -1), (3, -1), (6, -1), (9, -1), (0, 1), (3, 1), (6, 1), (9, 1)]);
                Some(if role == "town_hall" { "🏛 COUNCIL CHAMBER" } else { "📁 OFFICE" })
            }
            "bank" => {
                for x in (2..w.saturating_sub(5)).step_by(7) {
                    v.push(Station { x, y: 2, art: "╞══╡", color: Color::Rgb(200, 180, 90), seats: vec![(x + 1, 3), (x + 2, 3)] });
                }
                grid(&mut v, 3, 6, 9, 3, "▬▬", wood, &[(0, 0), (1, 0)]);
                side(&mut v, "▓▓", Color::Rgb(110, 110, 120));
                Some("🏦 TELLERS · VAULT")
            }
            "exchange" => {
                grid(&mut v, 2, 3, 7, 2, "▣▣▣", Color::Rgb(90, 200, 140), &[(1, 1)]);
                Some("📈 ▲ TICKER BOARD ▼")
            }
            "lab" | "tech_lab" => {
                grid(&mut v, 2, 3, 9, 3, "╤══╤∆", steel, &[(1, 1), (3, 1)]);
                Some("🔬 LAB BENCHES")
            }
            "tech_works" | "venture" => {
                grid(&mut v, 2, 2, 8, 4, "┌▣▣┐", Color::Rgb(110, 160, 230), &[(0, 1), (3, 1), (1, -1), (2, -1)]);
                Some("💻 OPEN PLAN")
            }
            "airport" => {
                for x in (2..w.saturating_sub(6)).step_by(9) {
                    v.push(Station { x, y: 2, art: "▕▔▔▔▏", color: Color::Rgb(220, 220, 230), seats: vec![(x + 2, 3)] });
                }
                grid(&mut v, 2, 6, 10, 2, "▪▪▪▪▪▪", Color::Rgb(70, 130, 200), &[(0, 0), (1, 0), (2, 0), (3, 0), (4, 0), (5, 0)]);
                Some("✈ CHECK-IN · GATES")
            }
            "depot" | "metro" | "transit" => {
                grid(&mut v, 2, 2, 12, 4, "▐▀▀▀▀▀▀▌", Color::Rgb(240, 200, 50), &[(2, 1), (5, 1)]);
                Some("🚌 PLATFORM")
            }
            "mill" | "workshop" | "factory" => {
                grid(&mut v, 2, 3, 9, 4, "▟██▙", Color::Rgb(170, 110, 60), &[(-1, 0), (4, 0)]);
                side(&mut v, "▦", Color::Rgb(150, 120, 80));
                Some(if role == "factory" { "🏭 ASSEMBLY LINE" } else { "🔨 WORKBENCHES" })
            }
            "hotel" => {
                for x in (2..w.saturating_sub(8)).step_by(10) {
                    v.push(Station { x, y: 2, art: "▐▀▀▀▌", color: Color::Rgb(200, 160, 90), seats: vec![(x + 2, 3)] });
                }
                grid(&mut v, 2, 6, 6, 3, "▤▤", Color::Rgb(230, 210, 230), &[(0, 0), (1, 0)]);
                Some("🛎 RECEPTION · ROOMS")
            }
            "attraction" => {
                for y in 3..(h.saturating_sub(3)).max(4) {
                    v.push(Station { x: 4, y, art: if y % 2 == 0 { "≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈≈" } else { "~≈~≈~≈~≈~≈~≈~≈~≈~≈~≈~≈~≈~≈~≈~≈~≈~≈~≈~≈" }, color: Color::Rgb(90, 170, 240), seats: vec![] });
                }
                grid(&mut v, 2, h.saturating_sub(2), 6, 4, "▬▬", Color::Rgb(240, 180, 90), &[(0, 0), (1, 0)]);
                Some("🌊 POOL & SLIDES")
            }
            "store" => {
                grid(&mut v, 2, 3, 14, 3, "▥▥▥▥▥▥▥▥▥▥", Color::Rgb(220, 120, 160), &[]);
                side(&mut v, "▣", Color::Rgb(200, 200, 90));
                Some("🛍 BOUTIQUES · TILLS")
            }
            "construction" => {
                grid(&mut v, 2, 2, 10, 4, "╬═╬═╬", Color::Rgb(230, 170, 40), &[(1, 1), (3, 1)]);
                side(&mut v, "▦▦", Color::Rgb(170, 80, 60));
                Some("🚧 BUILDING SITE")
            }
            "home" => {
                v.push(Station { x: 2, y: 2, art: "▄▄▄▄", color: Color::Rgb(160, 70, 80), seats: vec![(2, 2), (3, 2), (4, 2), (5, 2)] });
                v.push(Station { x: w.saturating_sub(8), y: 2, art: "▤▤▤▤", color: Color::Rgb(200, 200, 230), seats: vec![(w.saturating_sub(7), 2), (w.saturating_sub(6), 2)] });
                v.push(Station { x: 3, y: h.saturating_sub(3), art: "▐█▌", color: wood, seats: vec![(2, h.saturating_sub(3)), (6, h.saturating_sub(3))] });
                v.push(Station { x: w.saturating_sub(8), y: h.saturating_sub(3), art: "▤▤▤▤", color: Color::Rgb(200, 200, 230), seats: vec![(w.saturating_sub(7), h.saturating_sub(3)), (w.saturating_sub(6), h.saturating_sub(3))] });
                None
            }
            "sports" => {
                let mid = w / 2;
                for y in 1..h.saturating_sub(1) {
                    v.push(Station { x: mid, y, art: "┊", color: Color::Rgb(230, 230, 230), seats: vec![] });
                }
                v.push(Station { x: 1, y: h / 2, art: "[", color: Color::White, seats: vec![] });
                v.push(Station { x: w.saturating_sub(2), y: h / 2, art: "]", color: Color::White, seats: vec![] });
                grid(&mut v, 3, h.saturating_sub(2), 8, 4, "▬▬▬", wood, &[(0, 0), (1, 0), (2, 0)]);
                None
            }
            "park" | "cemetery" => {
                grid(&mut v, 3, 2, 12, 4, "▬▬", wood, &[(0, 0), (1, 0)]);
                None
            }
            "shop" => {
                grid(&mut v, 2, 3, 10, 3, "▥▥▥▥▥▥", Color::Rgb(200, 140, 60), &[]);
                Some("🛒 TILL")
            }
            "company" if n.contains("apothecary") => {
                grid(&mut v, 2, 3, 9, 3, "╤∆╤∆", Color::Rgb(120, 200, 160), &[(1, 1), (3, 1)]);
                side(&mut v, "▤", Color::Rgb(180, 140, 90));
                Some("⚗ MIXING ROOM")
            }
            "company" if n.contains("press") => {
                grid(&mut v, 2, 3, 10, 4, "▣▀▀▀▣", Color::Rgb(90, 90, 100), &[(-1, 0), (5, 0)]);
                side(&mut v, "▤▤", Color::Rgb(230, 230, 220));
                Some("📰 PRINTING PRESSES")
            }
            "company" if n.contains("games") => {
                grid(&mut v, 2, 2, 7, 3, "▭▣▭", Color::Rgb(200, 120, 255), &[(1, 1)]);
                Some("🎮 STUDIO · PLAYTEST")
            }
            "company" if n.contains("pantry") || n.contains("spice") => {
                grid(&mut v, 2, 3, 9, 3, "▐▄▄▄▌", Color::Rgb(210, 170, 90), &[(-1, 0), (5, 0)]);
                side(&mut v, "◍", Color::Rgb(200, 150, 80));
                Some("🥫 KITCHEN · PACKING")
            }
            "company" if n.contains("wheel") => {
                grid(&mut v, 2, 3, 9, 4, "◯━◯", Color::Rgb(180, 180, 190), &[(-1, 0), (3, 0)]);
                Some("🚲 ASSEMBLY BAYS")
            }
            "company" if n.contains("light") || n.contains("candle") => {
                grid(&mut v, 2, 3, 8, 3, "╤✦╤", Color::Rgb(255, 220, 120), &[(1, 1)]);
                Some(if n.contains("candle") { "🕯 DIPPING VATS" } else { "💡 LAMP BENCHES" })
            }
            _ => {
                grid(&mut v, 2, 3, 6, 3, "▭▣", desk, &[(0, 1), (1, 1)]);
                Some("🏢 WORKFLOOR")
            }
        };
        (v, top)
    }

    pub(super) fn draw_floor(&mut self, f: &mut Frame, r: Rect, d: &Value) {
        let role = d["role"].as_str().unwrap_or("");
        let people = self.room_people();
        let block = Block::bordered()
            .border_type(ratatui::widgets::BorderType::Thick)
            .title(Span::styled(format!(" 🪑 Floor plan · {} here ", people.len()), Style::new().bold().fg(Color::Rgb(255, 210, 140))))
            .title_bottom(Line::from(" ▔▔ door ▔▔ ").centered().dark_gray())
            .border_style(Style::new().fg(Color::Rgb(150, 120, 90)));
        let inner = block.inner(r);
        f.render_widget(block, r);
        if inner.width < 10 || inner.height < 4 {
            return;
        }
        let (w, h) = (inner.width, inner.height);
        let outdoor = matches!(role, "park" | "sports" | "cemetery");
        let floor = match role {
            "cafe" | "pub" | "home" | "chapel" => (62, 44, 30),
            "restaurant" => (70, 36, 34),
            "park" | "cemetery" => (34, 78, 42),
            "sports" => (40, 110, 50),
            "hospital" | "rehab" => (60, 70, 76),
            "jail" | "police" => (48, 48, 52),
            "town_hall" | "court" | "bank" => (72, 66, 56),
            "exchange" => (26, 40, 34),
            "lab" | "tech_lab" => (44, 60, 64),
            "tech_works" | "venture" => (34, 38, 58),
            "airport" => (66, 68, 76),
            "depot" | "metro" | "transit" => (52, 52, 46),
            "mill" | "workshop" | "factory" => (64, 54, 44),
            "hotel" => (78, 48, 60),
            "attraction" => (40, 80, 90),
            "store" => (70, 52, 70),
            "construction" => (92, 70, 40),
            "school" | "university" => (58, 64, 52),
            "company" => (50, 50, 64),
            _ => (54, 56, 66),
        };
        let fl = Color::Rgb(floor.0, floor.1, floor.2);
        let secs = self.started.elapsed().as_secs_f32();
        let sel_id = people.get(self.inside_sel).and_then(|a| a["id"].as_u64());
        let (st, top) = Self::stations(role, d["name"].as_str().unwrap_or(""), w, h);
        let buf = f.buffer_mut();
        let mut put = |x: u16, y: u16, s: &str, fg: Color, bg: Option<Color>, bold: bool| {
            for (i, ch) in s.chars().enumerate() {
                let (cx, cy) = (inner.x + x + i as u16, inner.y + y);
                if cx >= inner.x + w || cy >= inner.y + h {
                    break;
                }
                if let Some(c) = buf.cell_mut((cx, cy)) {
                    c.set_char(ch).set_fg(fg);
                    if let Some(b) = bg {
                        c.set_bg(b);
                    }
                    if bold {
                        c.modifier.insert(Modifier::BOLD);
                    }
                }
            }
        };
        // Floor with a little texture.
        for y in 0..h {
            for x in 0..w {
                let t = h2(x as u64, y as u64) % 23;
                let ch = if outdoor && t == 0 { if role == "cemetery" && (x + y) % 5 == 0 { '✝' } else { '"' } } else if !outdoor && (x + y * 3) % 11 == 0 { '·' } else { ' ' };
                put(x, y, &ch.to_string(), Color::Rgb(floor.0.saturating_add(30), floor.1.saturating_add(30), floor.2.saturating_add(30)), Some(fl), false);
            }
        }
        if outdoor {
            for k in 0..(w as u64 * h as u64 / 40) {
                let (x, y) = ((h2(k, 1) % w as u64) as u16, (h2(k, 2) % h as u64) as u16);
                put(x, y, if k % 3 == 0 { "♠" } else { "♣" }, Color::Rgb(70, 160, 70), None, true);
            }
        }
        if let Some(t) = top {
            let bar: String = "▀".repeat(w.saturating_sub(4) as usize);
            put(2, 0, &bar, Color::Rgb(90, 70, 50), None, false);
            put((w.saturating_sub(t.chars().count() as u16)) / 2, 0, t, Color::Rgb(255, 220, 160), Some(Color::Rgb(90, 70, 50)), true);
        }
        for s in &st {
            put(s.x, s.y, s.art, s.color, None, false);
        }
        // Seat the sitters, table by table, so friends end up together.
        let seats: Vec<(u16, u16)> = st.iter().flat_map(|s| s.seats.clone()).collect();
        let mut used = 0usize;
        let mut rects = vec![];
        for a in &people {
            let id = a["id"].as_u64().unwrap_or(0);
            let l = look(a);
            let me = Some(id) == sel_id;
            let (x, y, sitting) = if sits(a) && used < seats.len() {
                used += 1;
                let (x, y) = seats[used - 1];
                (x, y, true)
            } else {
                // Wander between waypoints, taking an L-shaped path.
                let period = 3.0 + (h2(id, 3) % 30) as f32 / 10.0;
                let t = secs / period + (h2(id, 4) % 100) as f32 / 100.0;
                let e = t.floor() as u64;
                let k = t.fract();
                let wp = |e: u64| (1 + (h2(id, e * 2 + 11) % (w.saturating_sub(2).max(1)) as u64) as u16, 1 + (h2(id, e * 2 + 12) % (h.saturating_sub(3).max(1)) as u64) as u16);
                let (a0, b0) = (wp(e), wp(e + 1));
                let dx = b0.0 as f32 - a0.0 as f32;
                let dy = b0.1 as f32 - a0.1 as f32;
                let tot = dx.abs() + dy.abs();
                let mv = (k * 1.6).min(1.0) * tot; // walk, then pause
                let (x, y) = if mv <= dx.abs() { (a0.0 as f32 + dx.signum() * mv, a0.1 as f32) } else { (b0.0 as f32, a0.1 as f32 + dy.signum() * (mv - dx.abs())) };
                (x.round() as u16, y.round() as u16, false)
            };
            let x = x.min(w - 1);
            let y = y.min(h.saturating_sub(2));
            let bg = if me { Some(Color::Yellow) } else { None };
            let head_fg = if me { Color::Black } else { l.skin };
            if sitting {
                put(x, y, "●", head_fg, bg.or(Some(Color::Rgb(70, 50, 40))), true);
            } else {
                let step = ((secs * 4.0) as u64 + id) % 2 == 0;
                put(x, y, "●", head_fg, bg, true);
                put(x, y + 1, if step { "▙" } else { "▟" }, l.shirt, None, false);
            }
            // Little signs over heads.
            if y > 0 {
                if a["status"] == "asleep" {
                    put(x, y - 1, if (secs as u64) % 2 == 0 { "z" } else { "Z" }, Color::LightBlue, None, false);
                } else if a["busy"].as_bool() == Some(true) {
                    put(x, y - 1, if (secs * 2.0) as u64 % 2 == 0 { "…" } else { "‥" }, Color::White, None, true);
                }
            }
            if me {
                let n = a["name"].as_str().unwrap_or("").split(' ').next().unwrap_or("").to_string();
                let nl = n.chars().count() as u16;
                let nx = x.saturating_sub(nl / 2).min(w.saturating_sub(nl));
                let ny = if y > 0 { y - 1 } else { y + 2 };
                put(nx, ny, &n, Color::Black, Some(Color::Yellow), true);
            }
            rects.push((Rect { x: inner.x + x, y: inner.y + y, width: 1, height: if sitting { 1 } else { 2 } }, id));
        }
        self.place_agent_rects.extend(rects);
    }
}
