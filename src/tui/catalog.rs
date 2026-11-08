//! The people of Eden as a card catalog (portrait, job, mood, money), with
//! search and sorting, and the full dossier page for one person.

use super::inside::money;
use super::portrait::portrait;
use super::*;

pub(super) const SORTS: [&str; 7] = ["number", "name", "age", "wealth", "mood", "newest", "job"];
const CARD_W: u16 = 36;
const CARD_H: u16 = 7;

impl App {
    pub(super) fn catalog_list(&self) -> Vec<usize> {
        let q = self.cat_filter.to_lowercase();
        let mut v: Vec<usize> = (0..self.agents.len())
            .filter(|i| {
                let a = &self.agents[*i];
                q.is_empty()
                    || a["name"].as_str().unwrap_or("").to_lowercase().contains(&q)
                    || a["title"].as_str().unwrap_or("").to_lowercase().contains(&q)
                    || a["temperament"].as_str().unwrap_or("").to_lowercase().contains(&q)
            })
            .collect();
        let num = |i: &usize, k: &str| self.agents[*i][k].as_f64().unwrap_or(0.0);
        match SORTS[self.cat_sort % SORTS.len()] {
            "age" => v.sort_by(|a, b| num(b, "age").total_cmp(&num(a, "age"))),
            "wealth" => v.sort_by(|a, b| (num(b, "money") + num(b, "savings")).total_cmp(&(num(a, "money") + num(a, "savings")))),
            "mood" => v.sort_by(|a, b| num(b, "mood").total_cmp(&num(a, "mood"))),
            "newest" => v.sort_by(|a, b| num(b, "id").total_cmp(&num(a, "id"))),
            "job" => v.sort_by_key(|i| self.agents[*i]["title"].as_str().unwrap_or("~").to_string()),
            "name" => v.sort_by_key(|i| self.agents[*i]["name"].as_str().unwrap_or("").to_string()),
            _ => v.sort_by_key(|i| self.agents[*i]["id"].as_u64().unwrap_or(0)),
        }
        v
    }

    pub(super) fn catalog_cols(&self) -> usize {
        (self.last_area.width / (CARD_W + 1)).max(1) as usize
    }

    pub(super) fn draw_catalog(&mut self, f: &mut Frame, area: Rect) {
        let list = self.catalog_list();
        let top = Layout::vertical([Constraint::Length(1), Constraint::Min(3)]).split(area);
        let sort = SORTS[self.cat_sort % SORTS.len()];
        let search = if self.cat_typing { format!("🔎 {}█", self.cat_filter) } else if self.cat_filter.is_empty() { "/ to search".into() } else { format!("🔎 \"{}\"", self.cat_filter) };
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(format!(" 👥 {} people ", list.len()), Style::new().bold().fg(Color::Black).bg(Color::LightCyan)),
                Span::raw(format!("  sort: {sort} (o)  ")),
                Span::styled(search, Style::new().fg(if self.cat_typing { Color::Yellow } else { Color::Gray })),
                Span::styled(format!("   {}", if self.show_dead { "showing the dead too (d)" } else { "d: include the dead" }), Style::new().dark_gray()),
            ])),
            top[0],
        );
        let r = top[1];
        let cols = (r.width / (CARD_W + 1)).max(1) as usize;
        let rows_vis = (r.height / CARD_H).max(1) as usize;
        if list.is_empty() {
            f.render_widget(Paragraph::new("  Nobody matches.").dark_gray(), r);
            return;
        }
        self.cat_sel = self.cat_sel.min(list.len() - 1);
        let sel_row = self.cat_sel / cols;
        let first_row = sel_row.saturating_sub(rows_vis - 1);
        self.place_agent_rects.clear();
        for (k, idx) in list.iter().enumerate().skip(first_row * cols).take(rows_vis * cols) {
            let a = self.agents[*idx].clone();
            let (c, rr) = ((k % cols) as u16, (k / cols - first_row) as u16);
            let rect = Rect { x: r.x + c * (CARD_W + 1), y: r.y + rr * CARD_H, width: CARD_W, height: CARD_H };
            let sel = k == self.cat_sel;
            self.place_agent_rects.push((rect, a["id"].as_u64().unwrap_or(0)));
            let dead = a["status"].as_str() == Some("dead");
            let border = if sel { Style::new().fg(Color::Yellow).bold() } else if dead { Style::new().fg(Color::DarkGray) } else { Style::new().fg(tier_color(a["tier"].as_str().unwrap_or(""))) };
            let block = Block::bordered().border_type(if sel { ratatui::widgets::BorderType::Double } else { ratatui::widgets::BorderType::Rounded }).border_style(border);
            let inner = block.inner(rect);
            f.render_widget(block, rect);
            let pr = Rect { x: inner.x, y: inner.y, width: 9, height: inner.height };
            f.render_widget(Paragraph::new(portrait(&a)), pr);
            let ir = Rect { x: inner.x + 10, y: inner.y, width: inner.width.saturating_sub(10), height: inner.height };
            let w = ir.width as usize;
            let cut = |s: String| s.chars().take(w).collect::<String>();
            let sex = if a["gender"] == "female" { "♀" } else { "♂" };
            let partner = a["spouse"].as_str().or(a["partner"].as_str()).map(|n| format!(" ♥ {}", n.split(' ').next().unwrap_or("")));
            let lines = vec![
                Line::from(vec![Span::styled(format!("#{} ", a["id"]), Style::new().fg(Color::Yellow)), Span::styled(cut(a["name"].as_str().unwrap_or("").to_string()), Style::new().bold().fg(if dead { Color::Gray } else { Color::White }))]),
                Line::from(cut(format!("{sex} {:.0}y · {}{}", a["age"].as_f64().unwrap_or(0.0), a["tier"].as_str().unwrap_or(""), if dead { " · ✝".to_string() } else { partner.unwrap_or_default() }))).fg(Color::Gray),
                Line::from(cut(a["title"].as_str().map(String::from).unwrap_or_else(|| if a["age"].as_f64().unwrap_or(30.0) < 3.0 { "toddler".into() } else if a["age"].as_f64().unwrap_or(30.0) < 6.0 { "at nursery".into() } else if a["age"].as_f64().unwrap_or(30.0) < 18.0 { "at school".into() } else { "no job".into() }))).fg(Color::Rgb(180, 200, 255)),
                Line::from(cut(format!("{} {} {}", bar(a["mood"].as_f64().unwrap_or(0.0)), crate::world::emoji(a["emotion"].as_str().unwrap_or("")), a["emotion"].as_str().unwrap_or("")))),
                Line::from(cut(format!("{} · ❤ {}", money(a["money"].as_f64().unwrap_or(0.0) + a["savings"].as_f64().unwrap_or(0.0)), bar(a["health"].as_f64().unwrap_or(0.0))))).fg(Color::LightGreen),
            ];
            f.render_widget(Paragraph::new(lines), ir);
        }
    }

    pub(super) fn draw_person(&mut self, f: &mut Frame, area: Rect, id: u64) {
        let cols = Layout::horizontal([Constraint::Length(34), Constraint::Min(30)]).split(area);
        let a = self.agents.iter().find(|x| x["id"].as_u64() == Some(id)).cloned().unwrap_or(Value::Null);
        let d = self.detail.clone();
        let block = Block::bordered().title(" Portrait ").border_style(Style::new().fg(tier_color(a["tier"].as_str().unwrap_or(""))));
        let inner = block.inner(cols[0]);
        f.render_widget(block, cols[0]);
        if a.is_null() {
            f.render_widget(Paragraph::new("  …"), inner);
            return;
        }
        // Portrait scaled up: each cell drawn twice wide.
        let big: Vec<Line> = portrait(&a)
            .into_iter()
            .map(|l| Line::from(l.spans.into_iter().flat_map(|s| s.content.chars().map(|c| Span::styled(format!("{c}{c}"), s.style)).collect::<Vec<_>>()).collect::<Vec<_>>()))
            .collect();
        let pr = Rect { x: inner.x + inner.width.saturating_sub(18) / 2, y: inner.y, width: 18.min(inner.width), height: 5 };
        f.render_widget(Paragraph::new(big), pr);
        let l = super::portrait::look(&a);
        let ag = &d["agent"];
        let t = &ag["traits"];
        let trait_bar = |k: &str| bar(t[k].as_f64().unwrap_or(0.0));
        let mut lines = vec![
            Line::from(""),
            Line::from(Span::styled(a["name"].as_str().unwrap_or("").to_string(), Style::new().bold())).centered(),
            Line::from(format!("{} · {:.1} years · gen {}", a["gender"].as_str().unwrap_or(""), a["age"].as_f64().unwrap_or(0.0), a["generation"])).centered().gray(),
            Line::from(a["title"].as_str().unwrap_or("no job").to_string()).centered().fg(Color::Rgb(180, 200, 255)),
            Line::from(""),
            Line::from(vec![Span::raw(" Looks: "), Span::styled(format!("{}{}{}", if l.beard { "bearded, " } else { "" }, if l.glasses { "glasses, " } else { "" }, match l.stage { 0 => "a baby", 1 => "a child", 2 => "a teenager", 4 => "silver-haired", _ => "grown up" }), Style::new().gray())]),
            Line::from(format!(" Temperament: {}", {
                let t = if d["temperament"].is_null() { &a["temperament"] } else { &d["temperament"] };
                t.as_str().map(String::from).unwrap_or_else(|| t.as_array().map(|v| v.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")).unwrap_or_default())
            })),
            Line::from(""),
            Line::from(" Personality").bold(),
            Line::from(format!("  open       {}", trait_bar("openness"))),
            Line::from(format!("  diligent   {}", trait_bar("conscientiousness"))),
            Line::from(format!("  outgoing   {}", trait_bar("extraversion"))),
            Line::from(format!("  kind       {}", trait_bar("agreeableness"))),
            Line::from(format!("  anxious    {}", trait_bar("neuroticism"))),
            Line::from(""),
            Line::from(format!(" Wallet {}  ·  Savings {}", money(a["money"].as_f64().unwrap_or(0.0)), money(a["savings"].as_f64().unwrap_or(0.0)))).light_green(),
            Line::from(format!(" Earns {}/day at {}", money(d["daily_pay"].as_f64().unwrap_or(0.0)), d["job"].as_str().unwrap_or("—"))).gray(),
        ];
        if let Some(e) = d["education"].as_object() {
            let s = if let Some(dg) = e.get("degree").filter(|x| !x.is_null()) {
                format!(" 🎓 degree in {}", dg["field"].as_str().unwrap_or(""))
            } else if let Some(st) = e.get("studying").filter(|x| !x.is_null()) {
                format!(" 📚 studying {}", st["field"].as_str().unwrap_or(""))
            } else if e.get("diploma").map(|x| !x.is_null()).unwrap_or(false) {
                " 📜 school diploma".into()
            } else {
                String::new()
            };
            if !s.is_empty() {
                lines.push(Line::from(s));
            }
        }
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }), Rect { x: inner.x, y: inner.y + 5, width: inner.width, height: inner.height.saturating_sub(5) });
        self.draw_detail(f, cols[1]);
    }
}
