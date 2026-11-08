//! The Wealth board ($): everyone in Eden, richest first, live — what they're
//! worth, what they earned and spent lately, and for the selected person
//! where every dollar comes from and goes.

use super::boards::{bars, ACCENTS};
use super::inside::money;
use super::*;

const SORTS: [&str; 4] = ["worth", "earned 30d", "spent 30d", "change 30d"];

fn n(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

fn sum(v: &Value) -> f64 {
    v.as_object().map(|o| o.values().map(n).sum()).unwrap_or(0.0)
}

fn signed(v: f64) -> String {
    if v >= 0.0 { format!("+{}", money(v)) } else { format!("-{}", money(-v)) }
}

/// A map of amounts, biggest first.
fn ranked(v: &Value) -> Vec<(String, f64)> {
    let mut r: Vec<(String, f64)> = v.as_object().map(|o| o.iter().map(|(k, x)| (k.clone(), n(x))).filter(|x| x.1 > 0.5).collect()).unwrap_or_default();
    r.sort_by(|a, b| b.1.total_cmp(&a.1));
    r
}

impl App {
    fn wealth_people(&self) -> Vec<Value> {
        let mut ps = self.wealth["people"].as_array().cloned().unwrap_or_default();
        let key = |p: &Value| -> f64 {
            match self.wealth_sort {
                1 => sum(&p["income_30"]),
                2 => sum(&p["spending_30"]),
                3 => p["worth_then"].as_f64().map(|t| n(&p["worth"]) - t).unwrap_or(0.0),
                _ => n(&p["worth"]),
            }
        };
        ps.sort_by(|a, b| key(b).total_cmp(&key(a)));
        ps
    }

    /// Keys on the Wealth board. True if handled.
    pub(super) fn wealth_key(&mut self, code: KeyCode) -> bool {
        let len = self.wealth["people"].as_array().map(|a| a.len()).unwrap_or(0);
        match code {
            KeyCode::Down | KeyCode::Char('j') => self.wealth_sel = (self.wealth_sel + 1).min(len.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => self.wealth_sel = self.wealth_sel.saturating_sub(1),
            KeyCode::PageDown => self.wealth_sel = (self.wealth_sel + 15).min(len.saturating_sub(1)),
            KeyCode::PageUp => self.wealth_sel = self.wealth_sel.saturating_sub(15),
            KeyCode::Home => self.wealth_sel = 0,
            KeyCode::Char('o') => {
                self.wealth_sort = (self.wealth_sort + 1) % SORTS.len() as u8;
                self.wealth_sel = 0;
            }
            KeyCode::Enter => {
                if let Some(id) = self.wealth_people().get(self.wealth_sel).and_then(|p| p["id"].as_u64()) {
                    self.open_person(id);
                }
            }
            _ => return false,
        }
        true
    }

    pub(super) fn draw_wealth(&mut self, f: &mut Frame, area: Rect) {
        let cols = Layout::horizontal([Constraint::Percentage(56), Constraint::Percentage(44)]).split(area);
        let ps = self.wealth_people();
        let days = n(&self.wealth["span_days"]);
        let sel = self.wealth_sel.min(ps.len().saturating_sub(1));

        // Left: the table.
        let h = cols[0].height.saturating_sub(3) as usize;
        let start = sel.saturating_sub(h.saturating_sub(1) / 2).min(ps.len().saturating_sub(h));
        let head = Line::from(Span::styled(format!(" {:>3} {:<20} {:>3} {:>10} {:>10} {:>9} {:>9}  {}", "#", "name", "age", "worth", "change", "earned", "spent", "main income"), Style::new().fg(Color::Gray).bold()));
        let mut lines = vec![head];
        for (i, p) in ps.iter().enumerate().skip(start).take(h) {
            let worth = n(&p["worth"]);
            let ch = p["worth_then"].as_f64().map(|t| worth - t);
            let earned = sum(&p["income_30"]);
            let spent = sum(&p["spending_30"]);
            let top = ranked(&p["income_30"]).first().map(|x| x.0.clone()).unwrap_or_else(|| "—".into());
            let name: String = p["name"].as_str().unwrap_or("").chars().take(20).collect();
            let row = vec![
                Span::raw(format!(" {:>3} ", i + 1)),
                Span::styled(format!("{name:<20} "), Style::new().bold()),
                Span::raw(format!("{:>3} ", n(&p["age"]).floor())),
                Span::styled(format!("{:>10} ", money(worth)), Style::new().fg(if worth < 0.0 { Color::LightRed } else { Color::Rgb(255, 210, 110) })),
                Span::styled(format!("{:>10} ", ch.map(signed).unwrap_or_else(|| "—".into())), Style::new().fg(if ch.unwrap_or(0.0) >= 0.0 { Color::LightGreen } else { Color::LightRed })),
                Span::styled(format!("{:>9} ", money(earned)), Style::new().fg(Color::LightGreen)),
                Span::styled(format!("{:>9}  ", money(spent)), Style::new().fg(Color::Rgb(255, 150, 60))),
                Span::styled(top, Style::new().fg(Color::Gray)),
            ];
            let mut l = Line::from(row);
            if i == sel {
                l = l.style(Style::new().bg(Color::Rgb(45, 45, 70)));
            }
            lines.push(l);
        }
        let title = format!(" 💰 Everyone's money · sorted by {} (o) · last {days:.0} days · ↑↓ wheel · Enter open ", SORTS[self.wealth_sort as usize % SORTS.len()]);
        f.render_widget(Paragraph::new(lines).block(Block::bordered().title(title)), cols[0]);

        // Right: the selected person's money story.
        let Some(p) = ps.get(sel) else {
            return f.render_widget(Paragraph::new("  Loading… (the first figures appear after one Eden day)").block(Block::bordered().title(" Money story ")), cols[1]);
        };
        let w = cols[1].width.saturating_sub(4) as usize;
        let fm = |v: f64| money(v);
        let mut r: Vec<Line> = Vec::new();
        let worth = n(&p["worth"]);
        r.push(Line::from(vec![Span::styled(format!(" {}", p["name"].as_str().unwrap_or("")), Style::new().bold().fg(Color::LightCyan)), Span::raw(format!("  age {:.0} · {}", n(&p["age"]).floor(), p["job"].as_str().filter(|j| !j.is_empty()).unwrap_or("no job")))]));
        let ch = p["worth_then"].as_f64().map(|t| worth - t);
        r.push(Line::from(vec![Span::raw(" Worth "), Span::styled(money(worth), Style::new().bold().fg(Color::Rgb(255, 210, 110))), Span::styled(ch.map(|c| format!("  ({} in {days:.0} days)", signed(c))).unwrap_or_default(), Style::new().fg(if ch.unwrap_or(0.0) >= 0.0 { Color::LightGreen } else { Color::LightRed }))]));
        r.push(Line::from(""));
        r.push(Line::from(" What they own").gray());
        let parts: Vec<(String, f64, Color)> = [("cash", "cash", ACCENTS[0]), ("savings", "savings", ACCENTS[1]), ("shares", "shares", ACCENTS[2]), ("businesses", "businesses", ACCENTS[3]), ("ventures", "ventures", ACCENTS[4])]
            .iter()
            .map(|(k, lab, c)| (lab.to_string(), n(&p[*k]).max(0.0), *c))
            .filter(|x| x.1 > 0.5)
            .collect();
        r.extend(bars(&parts, w, &fm));
        if n(&p["debt"]) > 0.5 {
            r.push(Line::from(Span::styled(format!(" owes the bank {}", money(n(&p["debt"]))), Style::new().fg(Color::LightRed))));
        }
        let block = |r: &mut Vec<Line>, title: String, v: &Value, color: Color| {
            r.push(Line::from(""));
            let items = ranked(v);
            r.push(Line::from(vec![Span::styled(format!(" {title}"), Style::new().gray()), Span::styled(format!("  {}", money(items.iter().map(|x| x.1).sum())), Style::new().fg(color).bold())]));
            if items.is_empty() {
                r.push(Line::from("   nothing yet").dark_gray());
            } else {
                let rows: Vec<(String, f64, Color)> = items.into_iter().take(8).map(|(k, x)| (k, x, color)).collect();
                r.extend(bars(&rows, w, &fm));
            }
        };
        block(&mut r, format!("Earned, last {days:.0} days"), &p["income_30"], Color::LightGreen);
        block(&mut r, format!("Spent, last {days:.0} days"), &p["spending_30"], Color::Rgb(255, 150, 60));
        block(&mut r, "Earned, lifetime (since tracking began)".into(), &p["income_life"], Color::Rgb(120, 200, 140));
        block(&mut r, "Spent, lifetime".into(), &p["spending_life"], Color::Rgb(220, 140, 80));
        let sc = self.sc(r.len());
        f.render_widget(Paragraph::new(r).scroll((sc, 0)).block(Block::bordered().title(" Money story ")), cols[1]);
    }
}
