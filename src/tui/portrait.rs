//! Little terminal portraits. Everything is derived from a person's id,
//! gender and age (plus mood for the mouth), so a face never changes
//! between refreshes, only grows up and greys.

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use serde_json::Value;

fn h(id: u64, salt: u64) -> u64 {
    let mut x = id.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ salt.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 31;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 29)
}

const SKIN: [(u8, u8, u8); 6] = [(255, 224, 189), (241, 194, 125), (224, 172, 105), (198, 134, 66), (141, 85, 36), (110, 70, 40)];
const HAIR: [(u8, u8, u8); 6] = [(40, 30, 25), (90, 60, 35), (160, 110, 60), (220, 190, 120), (170, 60, 30), (25, 25, 30)];
const SHIRT: [(u8, u8, u8); 8] = [(80, 140, 220), (200, 80, 80), (90, 170, 110), (230, 180, 70), (150, 100, 200), (60, 170, 170), (220, 120, 170), (120, 120, 130)];

pub struct Look {
    pub skin: Color,
    pub hair: Color,
    pub shirt: Color,
    pub female: bool,
    pub stage: u8, // 0 baby, 1 child, 2 teen, 3 adult, 4 elder
    pub beard: bool,
    pub glasses: bool,
    pub style: u8,
}

pub fn look(a: &Value) -> Look {
    let id = a["id"].as_u64().unwrap_or(0);
    let age = a["age"].as_f64().or(a["age_years"].as_f64()).unwrap_or(30.0);
    let female = a["gender"].as_str() == Some("female");
    let rgb = |c: (u8, u8, u8)| Color::Rgb(c.0, c.1, c.2);
    let stage = if age < 3.0 { 0 } else if age < 12.0 { 1 } else if age < 18.0 { 2 } else if age < 55.0 { 3 } else { 4 };
    let mut hair = rgb(HAIR[(h(id, 2) % 6) as usize]);
    if stage == 4 {
        hair = if h(id, 9) % 3 == 0 { Color::Rgb(235, 235, 235) } else { Color::Rgb(170, 170, 175) };
    } else if age > 45.0 && h(id, 10) % 2 == 0 {
        hair = Color::Rgb(140, 135, 130);
    }
    Look {
        skin: rgb(SKIN[(h(id, 1) % 6) as usize]),
        hair,
        shirt: rgb(SHIRT[(h(id, 3) % 8) as usize]),
        female,
        stage,
        beard: !female && stage >= 3 && h(id, 4) % 3 == 0,
        glasses: stage >= 2 && h(id, 5) % 4 == 0,
        style: (h(id, 6) % 3) as u8,
    }
}

/// 5 lines × 9 columns.
pub fn portrait(a: &Value) -> Vec<Line<'static>> {
    let l = look(a);
    let dead = a["status"].as_str() == Some("dead");
    let asleep = a["status"].as_str() == Some("asleep") || a["activity"].as_str() == Some("sleeping");
    let mood = a["mood"].as_f64().unwrap_or(0.5);
    let (skin, hair, shirt) = if dead { (Color::Gray, Color::DarkGray, Color::DarkGray) } else { (l.skin, l.hair, l.shirt) };
    let s = |t: &str, c: Color| Span::styled(t.to_string(), Style::new().fg(c));
    let eyes = if dead {
        "x x"
    } else if asleep {
        "- -"
    } else if l.glasses {
        "◘-◘"
    } else if mood > 0.75 {
        "^ ^"
    } else {
        "• •"
    };
    let mouth = if dead || asleep {
        "‿"
    } else if mood > 0.6 {
        "◡"
    } else if mood < 0.3 {
        "⌒"
    } else {
        "─"
    };
    let face_bg = Style::new().fg(Color::Black).bg(skin);
    let hair_top = match (l.female, l.style, l.stage) {
        (_, _, 0) => "   ▂▂▂   ",
        (true, 0, _) => "  ▄███▄  ",
        (true, 1, _) => " ▗█▀▀▀█▖ ",
        (true, _, _) => "  ▟███▙  ",
        (false, _, 4) if l.style == 0 => "         ",
        (false, 0, _) => "  ▄▄▄▄▄  ",
        (false, 1, _) => "  ▗▄▄▄▖  ",
        (false, _, _) => "  ▄▀▀▀▄  ",
    };
    let side = if l.female && l.stage >= 1 { "█" } else { " " };
    let line1 = Line::from(vec![s(" ", hair), s(side, hair), Span::styled(format!(" {eyes} "), face_bg), s(side, hair), s("  ", hair)]);
    let jaw = if l.beard { Span::styled(format!("▒{mouth}▒"), Style::new().fg(hair).bg(skin)) } else { Span::styled(format!(" {mouth} "), face_bg) };
    let line2 = Line::from(vec![s("  ", hair), s(if l.female && l.stage >= 2 { "▀" } else { " " }, hair), jaw, s(if l.female && l.stage >= 2 { "▀" } else { " " }, hair), s("  ", hair)]);
    let body = if l.stage <= 1 { "  ▗█▖  " } else { " ▟███▙ " };
    let line3 = Line::from(vec![s(" ", shirt), s(body, shirt), s(" ", shirt)]);
    let legs = match (l.female, l.stage) {
        (_, 0) => "   ▘▝   ",
        (true, s) if s >= 2 && l.style != 2 => "  ▟▀▀▀▙ ",
        _ => "   ▌ ▐  ",
    };
    let leg_c = if dead { Color::DarkGray } else if l.female && l.stage >= 2 && l.style != 2 { shirt } else { Color::Rgb(70, 80, 110) };
    let line4 = Line::from(vec![s(" ", leg_c), s(legs, leg_c)]);
    vec![Line::from(Span::styled(hair_top.to_string(), Style::new().fg(hair))), line1, line2, line3, line4]
}

/// One-line face for lists: "(•◡•)" coloured by skin.
pub fn face(a: &Value) -> Span<'static> {
    let l = look(a);
    let mood = a["mood"].as_f64().unwrap_or(0.5);
    let asleep = a["status"].as_str() == Some("asleep") || a["activity"].as_str() == Some("sleeping");
    let m = if asleep { "‿" } else if mood > 0.6 { "◡" } else if mood < 0.3 { "⌒" } else { "─" };
    let e = if asleep { "-" } else { "•" };
    Span::styled(format!("{e}{m}{e}"), Style::new().fg(Color::Black).bg(l.skin).add_modifier(Modifier::BOLD))
}
