//! The mayoral race: who is running, on what, how the polls look, and the
//! campaign trail as it happens.

use super::portrait::portrait;
use super::*;

pub(super) const CAMPAIGN_KINDS: &[&str] = &["election_called", "candidate", "campaign", "election_result", "recall", "mayor_gone", "term_limit", "alliance", "acting_mayor", "no_confidence", "no_confidence_failed", "protest", "petition", "campaign_donation", "campaign_ad", "campaign_scandal", "bought_mayor"];

impl App {
    pub(super) fn election_lines(&self, e: &Value, lines: &mut Vec<Line<'static>>, w: usize) {
        if e.is_null() {
            lines.push(Line::from("  …").dark_gray());
            return;
        }
        let appr = e["approval"].as_f64().unwrap_or(0.0);
        lines.push(Line::from(vec![
            Span::styled(format!(" 🏛 Mayor {} ", e["mayor"].as_str().unwrap_or("— none")), Style::new().bold().fg(Color::Black).bg(Color::Rgb(255, 215, 120))),
            Span::raw(format!("  since y{:.1} · {} · approval ", e["mayor_since"].as_f64().unwrap_or(0.0), e["policy"].as_str().unwrap_or("no policy"))),
            Span::styled(format!("{} {:.0}%", bar(appr), appr * 100.0), Style::new().fg(if appr > 0.5 { Color::LightGreen } else if appr > 0.3 { Color::Yellow } else { Color::LightRed })),
        ]));
        let days = e["days_left"].as_f64().unwrap_or(0.0);
        if e["campaign_open"].as_bool() != Some(true) {
            lines.push(Line::from(format!("  Next election in {days:.0} days (y{:.2}). The campaign opens 30 days before polling day.", e["next_election"].as_f64().unwrap_or(0.0))).gray());
        } else {
            lines.push(Line::from(vec![Span::styled(format!("  🗳  CAMPAIGN UNDER WAY — polling day in {days:.0} days "), Style::new().bold().fg(Color::LightYellow)), Span::raw(format!(" · {} voters · {:.0}% undecided", e["voters"], e["undecided"].as_f64().unwrap_or(0.0) * 100.0))]));
            lines.push(Line::from(""));
            let mut cands = e["candidates"].as_array().cloned().unwrap_or_default();
            cands.sort_by(|a, b| b["poll"].as_f64().unwrap_or(0.0).total_cmp(&a["poll"].as_f64().unwrap_or(0.0)));
            let barw = w.saturating_sub(34).clamp(10, 50);
            for (i, c) in cands.iter().enumerate() {
                let poll = c["poll"].as_f64().unwrap_or(0.0);
                let col = [Color::LightYellow, Color::LightCyan, Color::LightMagenta, Color::LightGreen][i % 4];
                lines.push(Line::from(vec![
                    Span::styled(format!("  {} {:<20}", if i == 0 { "👑" } else { "  " }, c["name"].as_str().unwrap_or("")), Style::new().bold().fg(col)),
                    Span::styled("█".repeat((poll * barw as f64).round() as usize), Style::new().fg(col)),
                    Span::raw(format!(" {:.0}%", poll * 100.0)),
                    Span::styled(if c["incumbent"].as_bool() == Some(true) { "  (sitting mayor)" } else { "" }, Style::new().gray()),
                ]));
                lines.push(Line::from(format!("      {} · promises {} · age {:.0}", c["party"].as_str().unwrap_or("independent"), c["policy"].as_str().unwrap_or(""), c["age"].as_f64().unwrap_or(0.0))).gray());
                lines.push(Line::from(format!("      {}", c["slogan"].as_str().unwrap_or(""))).italic().fg(Color::Rgb(220, 210, 255)));
                let backers: Vec<String> = c["backers"].as_array().cloned().unwrap_or_default().iter().filter_map(|b| b.as_str().map(|s| s.split(' ').next().unwrap_or("").to_string())).collect();
                if !backers.is_empty() {
                    lines.push(Line::from(format!("      backed by {}…", backers.join(", "))).dark_gray());
                }
                money_lines(&c["money"], lines, barw);
            }
        }
        let last = e["last_money"].as_array().cloned().unwrap_or_default();
        if e["campaign_open"].as_bool() != Some(true) && !last.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from("  💰 Money in the last campaign").bold());
            for c in &last {
                lines.push(Line::from(vec![
                    Span::styled(format!("    {} {}", if c["won"].as_bool() == Some(true) { "👑" } else { "  " }, c["name"].as_str().unwrap_or("")), Style::new().bold()),
                ]));
                money_lines(c, lines, 30);
            }
        }
        let past = e["past_mayors"].as_array().cloned().unwrap_or_default();
        if !past.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from("  Past mayors: ".to_string() + &past.iter().map(|m| format!("{} (y{:.1}–{:.1})", m["name"].as_str().unwrap_or(""), m["from"].as_f64().unwrap_or(0.0), m["to"].as_f64().unwrap_or(0.0))).collect::<Vec<_>>().join(" · ")).gray());
        }
    }

    pub(super) fn draw_election(&mut self, f: &mut Frame, area: Rect) {
        let e = self.election.clone();
        let cols = Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)]).split(area);
        let left = Layout::vertical([Constraint::Min(10), Constraint::Length(8)]).split(cols[0]);
        let mut lines = Vec::new();
        self.election_lines(&e, &mut lines, left[0].width as usize);
        let sc = self.sc(lines.len());
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).scroll((sc, 0)).block(Block::bordered().title(" 🗳  Mayoral race ").border_style(Style::new().fg(Color::Rgb(255, 215, 120)))), left[0]);
        // Candidate portraits in a row.
        let block = Block::bordered().title(" On the ballot ").border_style(Style::new().dark_gray());
        let inner = block.inner(left[1]);
        f.render_widget(block, left[1]);
        let cands = e["candidates"].as_array().cloned().unwrap_or_default();
        let shown: Vec<Value> = if cands.is_empty() { e["mayor_id"].as_u64().and_then(|m| self.agents.iter().find(|a| a["id"].as_u64() == Some(m)).cloned()).into_iter().collect() } else { cands.iter().filter_map(|c| self.agents.iter().find(|a| a["id"] == c["id"]).cloned()).collect() };
        for (i, a) in shown.iter().enumerate() {
            let x = inner.x + i as u16 * 24;
            if x + 22 > inner.x + inner.width {
                break;
            }
            f.render_widget(Paragraph::new(portrait(a)), Rect { x, y: inner.y, width: 9, height: 5 });
            let nm = a["name"].as_str().unwrap_or("").to_string();
            f.render_widget(Paragraph::new(vec![Line::from(nm.split(' ').next().unwrap_or("").to_string()).bold(), Line::from(nm.split(' ').nth(1).unwrap_or("").to_string()).gray(), Line::from(format!("{:.0}y", a["age"].as_f64().unwrap_or(0.0))).dark_gray()]), Rect { x: x + 10, y: inner.y + 1, width: 13, height: 3 });
        }
        self.kind_feed(f, cols[1], CAMPAIGN_KINDS, " 📣 Campaign trail ");
    }
}

fn usd(n: f64) -> String {
    if n >= 1_000_000.0 { format!("${:.2}M", n / 1e6) } else if n >= 1000.0 { format!("${:.1}k", n / 1000.0) } else { format!("${n:.0}") }
}

/// War chest and donor list for one candidate.
fn money_lines(m: &Value, lines: &mut Vec<Line<'static>>, barw: usize) {
    if m.is_null() {
        return;
    }
    let raised = m["raised"].as_f64().unwrap_or(0.0);
    let spent = m["spent"].as_f64().unwrap_or(0.0);
    if raised <= 0.0 {
        lines.push(Line::from("      💰 no donations yet — campaigning on foot").dark_gray());
        return;
    }
    let chest = m["chest"].as_f64().unwrap_or(0.0);
    let used = ((spent / raised) * barw.min(30) as f64).round() as usize;
    lines.push(Line::from(vec![
        Span::styled(format!("      💰 raised {} from {} donors · ", usd(raised), m["donor_count"]), Style::new().fg(Color::Rgb(255, 215, 120))),
        Span::styled("▮".repeat(used), Style::new().fg(Color::Rgb(200, 140, 60))),
        Span::styled("▯".repeat(barw.min(30).saturating_sub(used)), Style::new().fg(Color::Rgb(255, 215, 120))),
        Span::raw(format!(" spent {} · {} left", usd(spent), usd(chest))),
    ]));
    let ds = m["donors"].as_array().cloned().unwrap_or_default();
    let list: Vec<String> = ds
        .iter()
        .map(|d| format!("{}{} {} ({:.0}%)", if d["company"].as_bool() == Some(true) { "🏢 " } else { "" }, d["name"].as_str().unwrap_or(""), usd(d["amount"].as_f64().unwrap_or(0.0)), d["share"].as_f64().unwrap_or(0.0) * 100.0))
        .collect();
    if !list.is_empty() {
        lines.push(Line::from(format!("        donors: {}", list.join(" · "))).fg(Color::Rgb(200, 190, 150)));
    }
    if m["scandal"].as_bool() == Some(true) {
        lines.push(Line::from(format!("        ⚠ SCANDAL — \"bought\": one donor paid {:.0}% of this campaign", m["top_share"].as_f64().unwrap_or(0.0) * 100.0)).bold().fg(Color::LightRed));
    } else if m["top_share"].as_f64().unwrap_or(0.0) > 0.5 && raised > 3000.0 {
        lines.push(Line::from(format!("        ⚠ one donor pays {:.0}% — scandal risk", m["top_share"].as_f64().unwrap_or(0.0) * 100.0)).fg(Color::Yellow));
    }
}
