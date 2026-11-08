//! Inside a building. You walk in unseen: the room shows who is here and
//! what they are doing, with what's being said; the panel shows what that
//! place keeps — a company's books and payroll, the school's teachers and
//! report cards, the campaign at Town Hall, the jail's cells…

use super::portrait::face;
use super::*;

pub(super) fn money(v: f64) -> String {
    let neg = v < 0.0;
    let n = v.abs().round() as u64;
    let s = n.to_string();
    let mut out = String::new();
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    format!("{}${out}", if neg { "-" } else { "" })
}

fn sparkline(v: &[f64], w: usize) -> String {
    const B: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let v: Vec<f64> = v.iter().rev().take(w).rev().copied().collect();
    let (lo, hi) = v.iter().fold((f64::MAX, f64::MIN), |a, x| (a.0.min(*x), a.1.max(*x)));
    v.iter().map(|x| if hi - lo < 1e-9 { B[3] } else { B[(((x - lo) / (hi - lo)) * 7.0).round() as usize] }).collect()
}

fn grade_color(g: &str) -> Color {
    match g {
        "A*" | "A" => Color::LightGreen,
        "B" => Color::Green,
        "C" => Color::Yellow,
        "D" => Color::Rgb(230, 150, 70),
        _ => Color::LightRed,
    }
}

/// Render any JSON as readable lines (for buildings without a custom panel).
pub(super) fn pretty(v: &Value, out: &mut Vec<Line<'static>>, indent: usize, depth: usize) {
    let pad = " ".repeat(indent);
    let scalar = |x: &Value| -> Option<String> {
        match x {
            Value::Null => None,
            Value::Bool(b) => Some(if *b { "yes".into() } else { "no".into() }),
            Value::Number(n) => {
                let f = n.as_f64().unwrap_or(0.0);
                Some(if f.fract() == 0.0 { format!("{f:.0}") } else if f.abs() < 1.0 { format!("{f:.2}") } else { format!("{f:.1}") })
            }
            Value::String(s) => Some(s.clone()),
            _ => None,
        }
    };
    let Value::Object(m) = v else {
        if let Some(s) = scalar(v) {
            out.push(Line::from(format!("{pad}{s}")));
        }
        return;
    };
    for (k, x) in m {
        if matches!(k.as_str(), "ok" | "history" | "index_history" | "id") {
            continue;
        }
        let key = k.replace('_', " ");
        match x {
            Value::Array(a) if a.is_empty() => {}
            Value::Array(a) if a.iter().all(|e| !e.is_object() && !e.is_array()) => {
                let s: Vec<String> = a.iter().filter_map(scalar).collect();
                out.push(Line::from(vec![Span::styled(format!("{pad}{key}: "), Style::new().fg(Color::LightBlue)), Span::raw(s.join(", "))]));
            }
            Value::Array(a) => {
                out.push(Line::from(Span::styled(format!("{pad}{key} ({})", a.len()), Style::new().bold().fg(Color::LightBlue))));
                for e in a.iter().take(14) {
                    if let Value::Object(o) = e {
                        let name = o.get("name").and_then(|n| n.as_str()).map(String::from);
                        let rest: Vec<String> = o.iter().filter(|(k, _)| *k != "name" && *k != "id").filter_map(|(k, v)| scalar(v).map(|s| format!("{}: {s}", k.replace('_', " ")))).collect();
                        out.push(Line::from(vec![Span::styled(format!("{pad}  • {} ", name.unwrap_or_default()), Style::new().bold()), Span::styled(rest.join(" · "), Style::new().gray())]));
                    } else if let Value::Array(t) = e {
                        let s: Vec<String> = t.iter().filter_map(scalar).collect();
                        out.push(Line::from(format!("{pad}  • {}", s.join(" · "))));
                    }
                }
            }
            Value::Object(_) if depth < 2 => {
                out.push(Line::from(Span::styled(format!("{pad}{key}"), Style::new().bold().fg(Color::LightBlue))));
                pretty(x, out, indent + 2, depth + 1);
            }
            _ => {
                if let Some(s) = scalar(x) {
                    out.push(Line::from(vec![Span::styled(format!("{pad}{key}: "), Style::new().fg(Color::LightBlue)), Span::raw(s)]));
                }
            }
        }
    }
}

impl App {
    pub(super) fn inside_sections(&self) -> Vec<&'static str> {
        match self.inside["role"].as_str().unwrap_or("") {
            "company" => vec!["Books", "People & pay", "Shares"],
            "school" => vec!["Teachers", "Report cards", "Houses & contests", "Nursery"],
            "town_hall" => vec!["Campaign", "Council & laws"],
            "home" => vec!["Residents"],
            "jail" => vec!["Cells"],
            "hospital" => vec!["Patients", "Staff"],
            "cemetery" => vec!["Graves"],
            "construction" => vec!["Site", "Staff"],
            "court" | "police" | "rehab" | "exchange" | "depot" | "metro" | "airport" | "tech_works" | "hotel" | "attraction" | "factory" | "store" | "transit" | "venture" | "mill" | "university" | "tech_lab" => vec!["Records", "Staff"],
            _ => vec!["Staff"],
        }
    }

    pub(super) fn room_people(&self) -> Vec<Value> {
        self.inside["here"].as_array().cloned().unwrap_or_default()
    }

    pub(super) fn draw_inside(&mut self, f: &mut Frame, area: Rect) {
        let d = self.inside.clone();
        if d.is_null() || d["id"].as_u64() != Some(self.sel_place as u64) {
            f.render_widget(Paragraph::new("  Opening the door…").dark_gray(), area);
            return;
        }
        let cols = Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)]).split(area);
        let left = Layout::vertical([Constraint::Percentage(46), Constraint::Percentage(30), Constraint::Percentage(24)]).split(cols[0]);
        self.draw_room(f, left[1], &d);
        self.draw_floor(f, left[0], &d);
        self.draw_overheard(f, left[2], &d);
        self.draw_panel(f, cols[1], &d);
    }

    fn draw_room(&mut self, f: &mut Frame, r: Rect, d: &Value) {
        let people = self.room_people();
        let focus = self.inside_focus == 0;
        let kind = d["kind"].as_str().unwrap_or("");
        let role = d["role"].as_str().unwrap_or("");
        let title = format!(" {} {} — {} inside ", map::role_icon(role, kind), d["name"].as_str().unwrap_or(""), people.len());
        let block = Block::bordered()
            .title(Span::styled(title, Style::new().bold().fg(kind_color(kind))))
            .title_bottom(Line::from(" 👻 you are here, unseen ").right_aligned().dark_gray())
            .border_style(if focus { Style::new().fg(Color::Yellow) } else { Style::new().fg(kind_color(kind)) });
        let inner = block.inner(r);
        f.render_widget(block, r);
        self.place_agent_rects.clear();
        if people.is_empty() {
            f.render_widget(Paragraph::new(vec![Line::from(""), Line::from("  The room is empty. Footsteps echo.").dark_gray()]), inner);
            return;
        }
        self.inside_sel = self.inside_sel.min(people.len() - 1);
        let h = inner.height as usize;
        let first = self.inside_sel.saturating_sub(h.saturating_sub(1));
        for (i, a) in people.iter().enumerate().skip(first).take(h) {
            let y = inner.y + (i - first) as u16;
            let sel = i == self.inside_sel;
            let row = Rect { x: inner.x, y, width: inner.width, height: 1 };
            let name_st = Style::new().fg(tier_color(a["tier"].as_str().unwrap_or(""))).bold();
            let mut spans = vec![
                Span::raw(if sel && focus { "▶ " } else { "  " }),
                face(a),
                Span::raw(" "),
                Span::styled(format!("{:<18}", a["name"].as_str().unwrap_or("")), name_st),
                Span::raw(format!("{} ", activity_icon(a["activity"].as_str().unwrap_or(""), a["status"].as_str().unwrap_or(""), a["busy"].as_bool() == Some(true)))),
                Span::styled(a["doing"].as_str().unwrap_or("").to_string(), Style::new().fg(Color::Gray)),
                Span::raw(format!("  {} {}", crate::world::emoji(a["emotion"].as_str().unwrap_or("")), a["emotion"].as_str().unwrap_or(""))),
            ];
            if a["works_here"].as_bool() == Some(true) {
                spans.push(Span::styled("  ★ works here", Style::new().fg(Color::Rgb(255, 200, 120))));
            }
            let mut p = Paragraph::new(Line::from(spans));
            if sel {
                p = p.style(Style::new().bg(Color::Rgb(45, 45, 60)));
            }
            f.render_widget(p, row);
            self.place_agent_rects.push((row, a["id"].as_u64().unwrap_or(0)));
        }
    }

    fn draw_overheard(&self, f: &mut Frame, r: Rect, d: &Value) {
        let evs = d["events"].as_array().cloned().unwrap_or_default();
        let h = r.height.saturating_sub(2) as usize;
        let lines: Vec<Line> = evs
            .iter()
            .rev()
            .take(h * 2)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|e| {
                let k = e["kind"].as_str().unwrap_or("");
                Line::from(vec![
                    Span::styled(format!("y{:.2} ", e["world_year"].as_f64().unwrap_or(0.0)), Style::new().dark_gray()),
                    Span::styled(e["text"].as_str().unwrap_or("").to_string(), Style::new().fg(if k == "speech" { Color::White } else { ev_color(k) })),
                ])
            })
            .collect();
        let lines = if lines.is_empty() { vec![Line::from("  silence…").dark_gray()] } else { lines };
        // Keep the newest lines in view (wrapping can push them below the fold).
        let w = r.width.saturating_sub(2).max(1) as usize;
        let lc: usize = lines.iter().map(|l| l.width().div_ceil(w).max(1)).sum();
        let p = Paragraph::new(lines).wrap(Wrap { trim: true }).block(Block::bordered().title(" 👂 Overheard here ").border_style(Style::new().dark_gray()));
        f.render_widget(p.scroll(((lc as u16).saturating_sub(r.height.saturating_sub(2)), 0)), r);
    }

    fn draw_panel(&mut self, f: &mut Frame, r: Rect, d: &Value) {
        let secs = self.inside_sections();
        self.inside_tab %= secs.len().max(1);
        let tab = secs[self.inside_tab];
        let mut tabs: Vec<Span> = vec![Span::raw(" ")];
        for (i, s) in secs.iter().enumerate() {
            tabs.push(Span::styled(format!(" {s} "), if i == self.inside_tab { Style::new().fg(Color::Black).bg(Color::Yellow).bold() } else { Style::new().fg(Color::Gray) }));
            tabs.push(Span::raw(" "));
        }
        let focus = self.inside_focus == 1;
        let block = Block::bordered().title(Line::from(tabs)).title_bottom(Line::from(" Tab: section · ←→ room/panel ").right_aligned().dark_gray()).border_style(if focus { Style::new().fg(Color::Yellow) } else { Style::new().fg(Color::DarkGray) });
        let inner = block.inner(r);
        f.render_widget(block, r);
        self.panel_ids.clear();
        let x = &d["extra"];
        let mut lines: Vec<Line> = Vec::new();
        match (d["role"].as_str().unwrap_or(""), tab) {
            ("company", "Books") => self.panel_books(&x["business"], &mut lines, inner.width as usize),
            ("company", "People & pay") => self.panel_people(&x["business"], &mut lines),
            ("company", "Shares") => self.panel_shares(&x["business"], &mut lines, inner.width as usize),
            ("school", "Teachers") => self.panel_teachers(&x["school"], &mut lines),
            ("school", "Report cards") => return self.panel_reports(f, inner, &x["school"]),
            ("school", "Houses & contests") => self.panel_houses(&x["school"]["life"], &mut lines),
            ("school", "Nursery") => {
                lines.push(Line::from("Little ones (3–5) at nursery on weekday mornings").bold());
                for n in x["school"]["nursery"].as_array().cloned().unwrap_or_default() {
                    lines.push(Line::from(format!("  🧸 {:<20} {:.1}y", n["name"].as_str().unwrap_or(""), n["age"].as_f64().unwrap_or(0.0))));
                }
            }
            ("town_hall", "Campaign") => {
                let e = x["election"].clone();
                self.election_lines(&e, &mut lines, inner.width as usize);
            }
            ("town_hall", "Council & laws") => {
                let p = &x["politics"];
                lines.push(Line::from("Council").bold().underlined());
                for c in p["council"].as_array().cloned().unwrap_or_default() {
                    lines.push(Line::from(format!("  {} {}  — {}", if c["speaker"].as_bool() == Some(true) { "🔨" } else { "🪑" }, c["name"].as_str().unwrap_or(""), c["party"].as_str().unwrap_or("independent"))));
                }
                lines.push(Line::from(""));
                lines.push(Line::from("Laws in force").bold().underlined());
                for l in p["laws"].as_array().cloned().unwrap_or_default() {
                    lines.push(Line::from(vec![Span::styled(format!("  📜 {} ", l["law"].as_str().unwrap_or("")), Style::new().fg(Color::LightBlue)), Span::styled(l["effect"].as_str().unwrap_or("").to_string(), Style::new().gray())]));
                }
                lines.push(Line::from(""));
                lines.push(Line::from("Latest motions").bold().underlined());
                for m in p["motions"].as_array().cloned().unwrap_or_default().iter().rev().take(6) {
                    let ok = m["passed"].as_bool() == Some(true);
                    lines.push(Line::from(vec![
                        Span::styled(if ok { "  ✔ " } else { "  ✘ " }, Style::new().fg(if ok { Color::LightGreen } else { Color::LightRed })),
                        Span::raw(format!("{} ({}–{}) by {}", m["title"].as_str().unwrap_or(""), m["yes"], m["no"], m["proposer"].as_str().unwrap_or(""))),
                    ]));
                }
            }
            ("home", _) => {
                lines.push(Line::from("Who lives here").bold().underlined());
                for a in x["residents"].as_array().cloned().unwrap_or_default() {
                    self.panel_ids.push(a["id"].as_u64().unwrap_or(0));
                    let sel = focus && self.panel_ids.len() - 1 == self.panel_sel;
                    lines.push(Line::from(vec![
                        Span::raw(if sel { "▶ " } else { "  " }),
                        Span::styled(format!("{:<20}", a["name"].as_str().unwrap_or("")), Style::new().bold()),
                        Span::raw(format!("{:>5.1}y  ", a["age"].as_f64().unwrap_or(0.0))),
                        Span::styled(a["title"].as_str().unwrap_or("—").to_string(), Style::new().gray()),
                        Span::raw(a["partner"].as_str().map(|p| format!("  ♥ {p}")).unwrap_or_default()),
                        Span::styled(if a["home_now"].as_bool() == Some(true) { "  🏠 home" } else { "" }, Style::new().fg(Color::LightBlue)),
                    ]));
                }
                lines.push(Line::from(""));
                lines.push(Line::from("  (private life stays behind closed doors)").dark_gray());
            }
            ("jail", _) => {
                lines.push(Line::from("Cells").bold().underlined());
                let inm = x["inmates"].as_array().cloned().unwrap_or_default();
                if inm.is_empty() {
                    lines.push(Line::from("  every cell is empty").dark_gray());
                }
                for a in inm {
                    self.panel_ids.push(a["id"].as_u64().unwrap_or(0));
                    lines.push(Line::from(format!("  🔒 {:<20} out in {:.0} days", a["name"].as_str().unwrap_or(""), a["days_left"].as_f64().unwrap_or(0.0))));
                }
            }
            ("hospital", "Patients") => {
                lines.push(Line::from("Patients and the unwell").bold().underlined());
                for a in x["patients"].as_array().cloned().unwrap_or_default() {
                    self.panel_ids.push(a["id"].as_u64().unwrap_or(0));
                    lines.push(Line::from(format!("  {} {:<20} {:>4.0}y  health {}", if a["here"].as_bool() == Some(true) { "🛏" } else { "🏠" }, a["name"].as_str().unwrap_or(""), a["age"].as_f64().unwrap_or(0.0), bar(a["health"].as_f64().unwrap_or(0.0)))));
                }
            }
            ("construction", "Site") => {
                let s = &x["site"];
                let pct = s["built_pct"].as_f64().unwrap_or(0.0);
                lines.push(Line::from(format!("🚧 {} — {}", s["what"].as_str().unwrap_or("project"), if s["stalled"].as_bool() == Some(true) { "STALLED" } else { "under construction" })).bold());
                let bw = (inner.width as usize).saturating_sub(12).min(40);
                let fill = ((pct * bw as f64).round() as usize).min(bw);
                lines.push(Line::from(vec![
                    Span::raw("  "),
                    Span::styled("█".repeat(fill), Style::new().fg(Color::Rgb(240, 190, 20))),
                    Span::styled("░".repeat(bw - fill), Style::new().dark_gray()),
                    Span::raw(format!(" {:.0}%", pct * 100.0)),
                ]));
                lines.push(Line::from(format!("  Spent {} of {}", money(s["spent"].as_f64().unwrap_or(0.0)), money(s["cost"].as_f64().unwrap_or(0.0)))));
                lines.push(Line::from(format!("  About {:.0} days left · started year {:.1}", s["days_left"].as_f64().unwrap_or(0.0), s["started"].as_f64().unwrap_or(0.0))));
                lines.push(Line::from(format!("  Owner: {}{}", s["owner"].as_str().unwrap_or("?"), s["partner"].as_str().map(|p| format!(" with {p}")).unwrap_or_default())));
                lines.push(Line::from(""));
                let b = s["builders"].as_array().cloned().unwrap_or_default();
                lines.push(Line::from(format!("Builders ({})", b.len())).bold().underlined());
                if b.is_empty() {
                    lines.push(Line::from("  nobody on site").dark_gray());
                }
                for n in b {
                    lines.push(Line::from(format!("  👷 {}", n.as_str().unwrap_or(""))));
                }
                lines.push(Line::from(""));
                lines.push(Line::from("Site diary").bold().underlined());
                for e in s["diary"].as_array().cloned().unwrap_or_default() {
                    lines.push(Line::from(vec![Span::styled(format!("  y{:.1} ", e["year"].as_f64().unwrap_or(0.0)), Style::new().dark_gray()), Span::raw(e["note"].as_str().unwrap_or("").to_string())]));
                }
            }
            ("cemetery", _) => {
                lines.push(Line::from("Here lie").bold().underlined());
                for g in x["graves"].as_array().cloned().unwrap_or_default() {
                    lines.push(Line::from(vec![Span::styled(format!("  ✝ {:<20}", g["name"].as_str().unwrap_or("")), Style::new().fg(Color::Gray)), Span::raw(format!(" aged {:.0} — {}", g["age"].as_f64().unwrap_or(0.0), g["cause"].as_str().unwrap_or("unknown")))]));
                }
            }
            (_, "Records") => {
                if let Some((_, v)) = x.as_object().and_then(|o| o.iter().next()) {
                    pretty(v, &mut lines, 0, 0);
                }
            }
            _ => self.panel_staff(d, &mut lines),
        }
        if focus && !self.panel_ids.is_empty() {
            self.panel_sel = self.panel_sel.min(self.panel_ids.len() - 1);
        }
        let h = inner.height as usize;
        let scroll = self.panel_scroll.min(lines.len().saturating_sub(h)) as u16;
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).scroll((scroll, 0)), inner);
    }

    fn panel_staff(&mut self, d: &Value, lines: &mut Vec<Line<'static>>) {
        let x = &d["extra"];
        if let Some(o) = x["owner"].as_str() {
            lines.push(Line::from(vec![Span::raw("Owner: "), Span::styled(o.to_string(), Style::new().bold().light_yellow())]));
        }
        if let Some(p) = x["price"].as_f64() {
            lines.push(Line::from(format!("Town valuation: {}  (S to put it up for sale)", money(p))).gray());
        }
        let staff = d["staff"].as_array().cloned().unwrap_or_default();
        lines.push(Line::from(""));
        lines.push(Line::from(format!("Who works here ({})", staff.len())).bold().underlined());
        if staff.is_empty() {
            lines.push(Line::from("  nobody works here").dark_gray());
        }
        for s in staff {
            self.panel_ids.push(s["id"].as_u64().unwrap_or(0));
            let sel = self.inside_focus == 1 && self.panel_ids.len() - 1 == self.panel_sel;
            lines.push(Line::from(vec![
                Span::raw(if sel { "▶ " } else { "  " }),
                Span::styled(format!("{:<20}", s["name"].as_str().unwrap_or("")), Style::new().bold()),
                Span::styled(format!("{:<34}", s["title"].as_str().unwrap_or("")), Style::new().gray()),
                Span::styled(format!("{}/day", money(s["pay"].as_f64().unwrap_or(0.0))), Style::new().light_green()),
                Span::raw(format!("  mood {}", bar(s["mood"].as_f64().unwrap_or(0.0)))),
                Span::styled(if s["here"].as_bool() == Some(true) { "  on shift" } else { "" }, Style::new().fg(Color::LightBlue)),
            ]));
        }
        // Supermarket takings.
        let pid = d["id"].as_u64();
        if let Some(st) = self.shops["stores"].as_array().and_then(|s| s.iter().find(|x| x["id"].as_u64() == pid)).cloned() {
            lines.push(Line::from(""));
            lines.push(Line::from(format!("Takings {} · {} regulars", money(st["revenue"].as_f64().unwrap_or(0.0)), st["regulars"])).bold().underlined());
            for i in st["top_items"].as_array().cloned().unwrap_or_default().iter().take(8) {
                lines.push(Line::from(format!("  {:<24} ×{:<4} {}", i["item"].as_str().unwrap_or(""), i["qty"], money(i["spent"].as_f64().unwrap_or(0.0)))).gray());
            }
        }
    }

    fn panel_books(&self, b: &Value, lines: &mut Vec<Line<'static>>, w: usize) {
        if b.is_null() {
            lines.push(Line::from("  no books").dark_gray());
            return;
        }
        lines.push(Line::from(vec![Span::styled(b["name"].as_str().unwrap_or("").to_string(), Style::new().bold().light_green()), Span::styled(format!("  — {}", b["pitch"].as_str().unwrap_or("")), Style::new().gray())]));
        let up = &b["upgrades"];
        lines.push(Line::from(format!(
            "Founded y{:.1} · bank {} · capacity {} · brand {} · export {}{}",
            b["founded"].as_f64().unwrap_or(0.0), money(b["funds"].as_f64().unwrap_or(0.0)), up["capacity"], up["brand"], up["export"], if up["annex"].as_bool() == Some(true) { " · Old Mill annex" } else { "" }
        )));
        let probs = b["problems"].as_array().cloned().unwrap_or_default();
        lines.push(Line::from(""));
        if probs.is_empty() {
            lines.push(Line::from("✔ No problems spotted: healthy business.").light_green());
        } else {
            lines.push(Line::from("What's wrong").bold().fg(Color::LightRed));
            for p in probs {
                lines.push(Line::from(format!("  ⚠ {}", p.as_str().unwrap_or(""))).fg(Color::Rgb(255, 170, 120)));
            }
        }
        lines.push(Line::from(""));
        let pl = |v: f64| Span::styled(format!("{:>12}", money(v)), Style::new().fg(if v >= 0.0 { Color::LightGreen } else { Color::LightRed }));
        lines.push(Line::from(vec![Span::raw("Profit (operating)   "), Span::raw("this month"), pl(b["profit_this_month"].as_f64().unwrap_or(0.0)), Span::raw("   last month"), pl(b["profit_last_month"].as_f64().unwrap_or(0.0)), Span::raw("   12 months"), pl(b["profit_12"].as_f64().unwrap_or(0.0))]).bold());
        // Line items.
        lines.push(Line::from(format!("{:<22}{:>14}{:>14}{:>14}", "line", "this month", "last month", "12 months")).underlined().fg(Color::LightBlue));
        let mut keys: Vec<String> = Vec::new();
        for k in ["this_month", "last_month", "last_12"] {
            for kk in b[k].as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()).unwrap_or_default() {
                if !keys.contains(&kk) {
                    keys.push(kk);
                }
            }
        }
        keys.sort_by(|a, c| b["last_12"][c].as_f64().unwrap_or(0.0).total_cmp(&b["last_12"][a].as_f64().unwrap_or(0.0)));
        for k in keys {
            let v = |m: &str| b[m][&k].as_f64().unwrap_or(0.0);
            let c = if v("last_12") >= 0.0 { Color::Rgb(170, 230, 170) } else { Color::Rgb(240, 160, 150) };
            lines.push(Line::from(format!("{:<22}{:>14}{:>14}{:>14}", k, money(v("this_month")), money(v("last_month")), money(v("last_12")))).fg(c));
        }
        lines.push(Line::from(format!("Paid to owners/shareholders in 12 months: {} · reinvested: {}", money(b["dividends_12"].as_f64().unwrap_or(0.0)), money(b["invested_12"].as_f64().unwrap_or(0.0)))).gray());
        let rev: Vec<f64> = b["monthly_revenue"].as_array().map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default();
        if !rev.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from(vec![Span::raw("Monthly sales  "), Span::styled(sparkline(&rev, w.saturating_sub(40).max(6)), Style::new().fg(Color::LightCyan)), Span::raw(format!("  latest {}", money(*rev.last().unwrap())))]));
        }
        let prods = b["products"].as_array().cloned().unwrap_or_default();
        if !prods.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from("Products").bold().underlined());
            for p in prods {
                lines.push(Line::from(format!(
                    "  🧪 {:<24} {} (costs {}) · {} sold · sales {}{}",
                    p["name"].as_str().unwrap_or(""), money(p["price"].as_f64().unwrap_or(0.0)), money(p["unit_cost"].as_f64().unwrap_or(0.0)), p["units_sold"],
                    money(p["revenue"].as_f64().unwrap_or(0.0) + p["contract_income"].as_f64().unwrap_or(0.0)),
                    p["contract"].as_str().map(|c| format!(" · supplies {c}")).unwrap_or_default()
                )).light_cyan());
            }
        }
    }

    fn panel_people(&mut self, b: &Value, lines: &mut Vec<Line<'static>>) {
        lines.push(Line::from(format!("{:<3}{:<20}{:<8}{:<34}{:>12}{:>12}", "", "name", "role", "job", "this month", "last month")).underlined().fg(Color::LightBlue));
        for p in b["people"].as_array().cloned().unwrap_or_default() {
            self.panel_ids.push(p["id"].as_u64().unwrap_or(0));
            let sel = self.inside_focus == 1 && self.panel_ids.len() - 1 == self.panel_sel;
            let owner = p["role"].as_str() == Some("owner");
            lines.push(Line::from(vec![
                Span::raw(if sel { "▶  " } else { "   " }),
                Span::styled(format!("{:<20}", p["name"].as_str().unwrap_or("")), Style::new().bold().fg(if owner { Color::LightYellow } else { Color::White })),
                Span::raw(format!("{:<8}", p["role"].as_str().unwrap_or(""))),
                Span::styled(format!("{:<34}", p["title"].as_str().unwrap_or("").chars().take(33).collect::<String>()), Style::new().gray()),
                Span::styled(format!("{:>12}{:>12}", money(p["this_month"].as_f64().unwrap_or(0.0)), money(p["last_month"].as_f64().unwrap_or(0.0))), Style::new().light_green()),
                Span::styled(if p["at_annex"].as_bool() == Some(true) { "  @ Old Mill" } else { "" }, Style::new().gray()),
            ]));
        }
        let sh = b["shareholders_paid"].as_array().cloned().unwrap_or_default();
        if !sh.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from("Outside shareholders paid dividends").bold().underlined());
            for s in sh {
                lines.push(Line::from(format!("   {:<20} {}", s["name"].as_str().unwrap_or(""), money(s["amount"].as_f64().unwrap_or(0.0)))).gray());
            }
        }
        lines.push(Line::from(""));
        lines.push(Line::from("Staff earn a fixed daily wage; owners earn dividends from profit.").dark_gray());
    }

    fn panel_shares(&self, b: &Value, lines: &mut Vec<Line<'static>>, w: usize) {
        let l = &b["listing"];
        if l.is_null() {
            lines.push(Line::from("Not listed on the Eden Stock Exchange.").gray());
            lines.push(Line::from("Companies a year old with $15k+ a year in sales may float (about 3% chance a day).").dark_gray());
            return;
        }
        let ch = l["change"].as_f64().unwrap_or(0.0);
        lines.push(Line::from(vec![
            Span::styled(format!("📈 {:.2} a share ", l["price"].as_f64().unwrap_or(0.0)), Style::new().bold().light_yellow()),
            Span::styled(format!("{:+.1}% since IPO", ch * 100.0), Style::new().fg(if ch >= 0.0 { Color::LightGreen } else { Color::LightRed })),
            Span::raw(format!("  · IPO y{:.1} at {:.2} · fair value {:.2}", l["ipo_year"].as_f64().unwrap_or(0.0), l["ipo_price"].as_f64().unwrap_or(0.0), l["fair"].as_f64().unwrap_or(0.0))),
        ]));
        lines.push(Line::from(format!("Market cap {} · raised {} · {} shares still unsold · {} shareholders", money(l["market_cap"].as_f64().unwrap_or(0.0)), money(l["raised"].as_f64().unwrap_or(0.0)), l["unsold"], l["holders_count"])));
        let hist: Vec<f64> = l["history"].as_array().map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default();
        lines.push(Line::from(vec![Span::raw("Price (90 days) "), Span::styled(sparkline(&hist, w.saturating_sub(20).max(6)), Style::new().fg(if ch >= 0.0 { Color::LightGreen } else { Color::LightRed }))]));
        lines.push(Line::from(""));
        lines.push(Line::from("Who owns it").bold().underlined());
        for h in l["holders"].as_array().cloned().unwrap_or_default() {
            let pct = h["pct"].as_f64().unwrap_or(0.0);
            lines.push(Line::from(vec![
                Span::styled(format!("  {:<20}", h["name"].as_str().unwrap_or("")), Style::new().bold().fg(if h["founder"].as_bool() == Some(true) { Color::LightYellow } else { Color::White })),
                Span::raw(format!("{:>5} shares {:>5.1}% ", h["shares"], pct)),
                Span::styled("█".repeat((pct / 3.0).round() as usize), Style::new().fg(Color::LightCyan)),
            ]));
        }
    }

    fn panel_teachers(&mut self, s: &Value, lines: &mut Vec<Line<'static>>) {
        let avg = s["average"].as_f64();
        let nt = s["teachers"].as_array().map(|a| a.len()).unwrap_or(0);
        let need = s["needed"].as_u64().unwrap_or(1) as usize;
        lines.push(Line::from(vec![
            Span::styled(format!("Term {} · {} pupils · {} teacher{} ", s["term"], s["pupils"], nt, if nt == 1 { "" } else { "s" }), Style::new().bold()),
            Span::styled(format!("(needs {need} for classes of {})", s["class_target"]), Style::new().fg(if nt < need { Color::LightRed } else { Color::Gray })),
            Span::raw("   school average "),
            Span::styled(avg.map(|a| format!("{} {:.0}", super::grade_of(a), a)).unwrap_or("—".into()), Style::new().bold().fg(avg.map(|a| grade_color(super::grade_of(a))).unwrap_or(Color::Gray))),
        ]));
        lines.push(Line::from(""));
        let ts = s["teachers"].as_array().cloned().unwrap_or_default();
        if ts.is_empty() {
            lines.push(Line::from("  ⚠ No teachers! Pupils are teaching themselves and marks are sinking.").fg(Color::LightRed));
        }
        for t in ts {
            self.panel_ids.push(t["id"].as_u64().unwrap_or(0));
            let sel = self.inside_focus == 1 && self.panel_ids.len() - 1 == self.panel_sel;
            let skill = t["skill"].as_f64().unwrap_or(0.0);
            let eff = t["effective"].as_f64().unwrap_or(0.0);
            let ca = t["class_average"].as_f64();
            lines.push(Line::from(vec![
                Span::raw(if sel { "▶ " } else { "  " }),
                Span::styled(format!("👩‍🏫 {:<18}", t["name"].as_str().unwrap_or("")), Style::new().bold()),
                Span::styled(format!("{:<28}", t["title"].as_str().unwrap_or("").split(" at ").next().unwrap_or("")), Style::new().gray()),
                Span::raw("skill "),
                Span::styled(format!("{:.0}/10", skill * 10.0), Style::new().fg(if skill > 0.6 { Color::LightGreen } else if skill > 0.4 { Color::Yellow } else { Color::LightRed }).bold()),
                Span::raw(format!(" (reaches {:.0}/10)", eff * 10.0)),
            ]));
            lines.push(Line::from(vec![
                Span::raw("     "),
                Span::raw(format!("class of {} aged {:.0}–{:.0} · class average ", t["class_size"], t["ages"][0].as_f64().unwrap_or(0.0), t["ages"][1].as_f64().unwrap_or(0.0))),
                Span::styled(ca.map(|a| format!("{} ({a:.0})", super::grade_of(a))).unwrap_or("—".into()), Style::new().fg(ca.map(|a| grade_color(super::grade_of(a))).unwrap_or(Color::Gray))),
            ]));
            lines.push(Line::from(vec![Span::raw("     style: "), Span::styled(t["style"].as_str().unwrap_or("").to_string(), Style::new().italic().fg(Color::Rgb(200, 190, 255)))]));
            lines.push(Line::from(vec![Span::raw("     now:   "), Span::styled(t["doing"].as_str().unwrap_or("").to_string(), Style::new().fg(Color::LightCyan))]));
        }
        lines.push(Line::from(""));
        let c = s["candidates"].as_array().cloned().unwrap_or_default();
        if let Some(best) = c.first() {
            lines.push(Line::from(vec![
                Span::styled(" H ", Style::new().fg(Color::Black).bg(Color::Yellow).bold()),
                Span::raw(format!(" hire a teacher — best free candidate: {} ({}), teaching {:.0}/10", best["name"].as_str().unwrap_or(""), best["job"].as_str().unwrap_or("no job"), best["skill"].as_f64().unwrap_or(0.0) * 10.0)),
            ]));
        } else {
            lines.push(Line::from("  Nobody in Eden is free to teach right now.").dark_gray());
        }
        lines.push(Line::from("  Teaching = storytelling, diligence, patience, curiosity, experience; big classes dilute it.").dark_gray());
    }

    fn panel_houses(&mut self, life: &Value, lines: &mut Vec<Line<'static>>) {
        let houses = life["houses"].as_array().cloned().unwrap_or_default();
        let max = houses.iter().map(|h| h["points"].as_i64().unwrap_or(0)).max().unwrap_or(1).max(1);
        lines.push(Line::from(" 🏰 HOUSE CUP — this school year").bold().fg(Color::Rgb(255, 215, 120)));
        let mut sorted = houses.clone();
        sorted.sort_by_key(|h| -h["points"].as_i64().unwrap_or(0));
        for (i, h) in sorted.iter().enumerate() {
            let name = h["name"].as_str().unwrap_or("").to_string();
            let pts = h["points"].as_i64().unwrap_or(0);
            let n = (pts.max(0) * 30 / max) as usize;
            lines.push(Line::from(vec![
                Span::raw(format!("  {} ", ["🥇", "🥈", "🥉", "  "][i.min(3)])),
                Span::styled(format!(" {name:<8}"), Style::new().fg(Color::Black).bg(house_color(&name)).bold()),
                Span::styled(format!(" {}", "█".repeat(n)), Style::new().fg(house_color(&name))),
                Span::raw(format!(" {pts} pts · {} pupils{}", h["members"].as_array().map(|m| m.len()).unwrap_or(0), if h["cups"].as_u64().unwrap_or(0) > 0 { format!(" · {}× cup", h["cups"]) } else { String::new() })),
            ]));
        }
        lines.push(Line::from(""));
        lines.push(Line::from(" 📅 Coming up this term").bold());
        let up = life["upcoming"].as_array().cloned().unwrap_or_default();
        if up.is_empty() {
            lines.push(Line::from("   nothing more this term").dark_gray());
        }
        for u in up {
            let d = u["in_days"].as_f64().unwrap_or(0.0);
            lines.push(Line::from(format!("   {} in {d:.0} days{}", u["name"].as_str().unwrap_or(""), if d < 14.0 { " — everyone's practising!" } else { "" })));
        }
        lines.push(Line::from(""));
        lines.push(Line::from(" 🏅 Recent contests").bold());
        let cs = life["contests"].as_array().cloned().unwrap_or_default();
        if cs.is_empty() {
            lines.push(Line::from("   none yet").dark_gray());
        }
        for c in cs.iter().take(6) {
            let res: Vec<String> = c["results"].as_array().cloned().unwrap_or_default().iter().map(|r| format!("{}: {}{}", r["band"].as_str().unwrap_or(""), r["winner"].as_str().unwrap_or(""), r["runner_up"].as_str().map(|x| format!(" (2nd {x})")).unwrap_or_default())).collect();
            lines.push(Line::from(vec![Span::styled(format!("   y{:.2} {:<15}", c["year"].as_f64().unwrap_or(0.0), c["name"].as_str().unwrap_or("")), Style::new().fg(Color::Yellow)), Span::raw(res.join(" · "))]));
        }
        lines.push(Line::from(""));
        let tr = life["trophies"].as_array().cloned().unwrap_or_default();
        if !tr.is_empty() {
            lines.push(Line::from(" 🏆 Trophy cabinet").bold());
            for t in tr.iter().take(5) {
                lines.push(Line::from(format!("   {:<18} {}", t[0].as_str().unwrap_or(""), "🏆".repeat(t[1].as_u64().unwrap_or(0).min(10) as usize))));
            }
            lines.push(Line::from(""));
        }
        lines.push(Line::from(" 🎒 After-school clubs").bold());
        if let Some(cl) = life["clubs"].as_object() {
            for (k, v) in cl {
                let names: Vec<String> = v.as_array().cloned().unwrap_or_default().iter().filter_map(|x| x.as_str().map(|s| s.split(' ').next().unwrap_or("").to_string())).collect();
                lines.push(Line::from(vec![Span::styled(format!("   {k:<15}"), Style::new().fg(Color::LightCyan)), Span::raw(names.join(", "))]));
            }
        }
        if let Some(e) = life["engagement"].as_f64() {
            lines.push(Line::from(""));
            lines.push(Line::from(format!(" Keenness across the school {} {:.0}%", bar(e), e * 100.0)));
        }
        let cups = life["cups"].as_array().cloned().unwrap_or_default();
        if !cups.is_empty() {
            lines.push(Line::from(format!(" Past House Cups: {}", cups.iter().rev().take(5).map(|c| format!("{} ({})", c["house"].as_str().unwrap_or(""), c["points"])).collect::<Vec<_>>().join(", "))).gray());
        }
    }

    fn panel_reports(&mut self, f: &mut Frame, r: Rect, s: &Value) {
        let cards = s["report_cards"].as_array().cloned().unwrap_or_default();
        if cards.is_empty() {
            f.render_widget(Paragraph::new("  No report cards yet — the first term is under way.").dark_gray(), r);
            return;
        }
        for c in &cards {
            self.panel_ids.push(c["id"].as_u64().unwrap_or(0));
        }
        self.panel_sel = self.panel_sel.min(cards.len() - 1);
        let parts = Layout::vertical([Constraint::Percentage(55), Constraint::Percentage(45)]).split(r);
        let subj = ["Maths", "Reading", "Science", "Art", "Music", "Sport"];
        let h = parts[0].height.saturating_sub(1) as usize;
        let first = self.panel_sel.saturating_sub(h.saturating_sub(1));
        let mut lines = vec![Line::from(format!("  {:<18}{:>5} {:<14}{}  avg  att", "pupil", "age", "teacher", subj.iter().map(|s| format!("{:<4}", &s[..2])).collect::<String>())).underlined().fg(Color::LightBlue)];
        for (i, c) in cards.iter().enumerate().skip(first).take(h) {
            let sel = i == self.panel_sel;
            let mut sp = vec![
                Span::raw(if sel { "▶ " } else { "  " }),
                Span::styled(format!("{:<18}", c["name"].as_str().unwrap_or("")), Style::new().bold()),
                Span::raw(format!("{:>5.1} ", c["age"].as_f64().unwrap_or(0.0))),
                Span::styled(format!("{:<14}", c["teacher"].as_str().unwrap_or("— none").split(' ').next().unwrap_or("")), Style::new().gray()),
            ];
            for sj in subj {
                let g = c["scores"].as_array().and_then(|a| a.iter().find(|x| x["subject"] == sj)).and_then(|x| x["grade"].as_str()).unwrap_or("-").to_string();
                sp.push(Span::styled(format!("{g:<4}"), Style::new().fg(grade_color(&g))));
            }
            let g = c["grade"].as_str().unwrap_or("-").to_string();
            sp.push(Span::styled(format!(" {g:<3}"), Style::new().bold().fg(grade_color(&g))));
            sp.push(Span::raw(format!(" {:>3.0}%", c["attendance"].as_f64().unwrap_or(0.0) * 100.0)));
            let mut l = Line::from(sp);
            if sel {
                l = l.style(Style::new().bg(Color::Rgb(45, 45, 60)));
            }
            lines.push(l);
        }
        f.render_widget(Paragraph::new(lines), parts[0]);
        // The selected pupil's full report card.
        let c = &cards[self.panel_sel];
        let mut l: Vec<Line> = vec![Line::from(vec![
            Span::styled(format!(" 📄 REPORT CARD — {} ", c["name"].as_str().unwrap_or("")), Style::new().fg(Color::Black).bg(Color::Rgb(240, 230, 200)).bold()),
            Span::raw(format!("  age {:.1} · class teacher {} · behaviour {}", c["age"].as_f64().unwrap_or(0.0), c["teacher"].as_str().unwrap_or("none"), bar(c["behaviour"].as_f64().unwrap_or(0.0)))),
        ])];
        for sc in c["scores"].as_array().cloned().unwrap_or_default() {
            let v = sc["score"].as_f64().unwrap_or(0.0);
            let g = sc["grade"].as_str().unwrap_or("").to_string();
            let trend = match sc["last"].as_f64() {
                Some(p) if v > p + 2.0 => "▲",
                Some(p) if v < p - 2.0 => "▼",
                Some(_) => "=",
                None => " ",
            };
            l.push(Line::from(vec![
                Span::raw(format!("  {:<8}", sc["subject"].as_str().unwrap_or(""))),
                Span::styled(format!("{:<3}", g), Style::new().bold().fg(grade_color(&g))),
                Span::styled("█".repeat((v / 5.0) as usize), Style::new().fg(grade_color(&g))),
                Span::styled("░".repeat(20 - (v / 5.0).min(20.0) as usize), Style::new().dark_gray()),
                Span::raw(format!(" {v:>3.0} {trend}")),
            ]));
        }
        let lf = &c["life"];
        l.push(Line::from(vec![
            Span::raw("  "),
            Span::styled(format!(" {} house ", lf["house"].as_str().unwrap_or("—")), Style::new().fg(Color::Black).bg(house_color(lf["house"].as_str().unwrap_or(""))).bold()),
            Span::raw(format!("  rank {} of {}", lf["rank"].as_u64().map(|r| r.to_string()).unwrap_or("-".into()), lf["of"])),
            Span::raw(format!("  · {}", lf["club"].as_str().unwrap_or("no club"))),
            Span::raw(format!("  · keenness {}", bar(lf["engagement"].as_f64().unwrap_or(0.4)))),
            Span::styled(if lf["trophies"].as_u64().unwrap_or(0) > 0 { format!("  · {}", "🏆".repeat(lf["trophies"].as_u64().unwrap_or(0).min(8) as usize)) } else { String::new() }, Style::new().fg(Color::Yellow)),
        ]));
        if let Some(cm) = c["comment"].as_str() {
            l.push(Line::from(vec![Span::raw("  Teacher's comment: "), Span::styled(format!("“{cm}”"), Style::new().italic().fg(Color::Rgb(220, 210, 255)))]));
        }
        let hist: Vec<String> = c["history"].as_array().cloned().unwrap_or_default().iter().rev().map(|h| format!("y{:.1} {}", h["year"].as_f64().unwrap_or(0.0), h["grade"].as_str().unwrap_or(""))).collect();
        if !hist.is_empty() {
            l.push(Line::from(format!("  Past terms: {}", hist.join(" → "))).gray());
        }
        f.render_widget(Paragraph::new(l).wrap(Wrap { trim: true }).block(Block::default().borders(Borders::TOP).border_style(Style::new().dark_gray())), parts[1]);
    }
}

pub(super) fn house_color(h: &str) -> Color {
    match h {
        "Oak" => Color::Rgb(120, 200, 110),
        "River" => Color::Rgb(110, 170, 250),
        "Lantern" => Color::Rgb(250, 200, 80),
        "Falcon" => Color::Rgb(240, 110, 100),
        _ => Color::Gray,
    }
}
