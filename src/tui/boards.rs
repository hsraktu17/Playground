//! The topic boards (Love, Town Hall, Economy, Family, Calendar, Bank,
//! Politics, Stocks, Transit), each with a row of headline figures, the
//! board's own panel, a chart, and its live feed.

use super::inside::money;
use super::*;

pub(super) struct Kpi {
    pub label: &'static str,
    pub value: String,
    pub note: String,
    pub color: Color,
}

fn kpi(label: &'static str, value: impl Into<String>, note: impl Into<String>, color: Color) -> Kpi {
    Kpi { label, value: value.into(), note: note.into(), color }
}

/// Horizontal bar chart lines.
pub(super) fn bars(rows: &[(String, f64, Color)], w: usize, fmt: &dyn Fn(f64) -> String) -> Vec<Line<'static>> {
    let max = rows.iter().map(|r| r.1).fold(0.0, f64::max).max(1e-9);
    let lw = rows.iter().map(|r| r.0.chars().count()).max().unwrap_or(4).min(18);
    let vw = rows.iter().map(|r| fmt(r.1).chars().count()).max().unwrap_or(4);
    let bw = w.saturating_sub(lw + vw + 4).max(4);
    rows.iter()
        .map(|(l, v, c)| {
            let n = ((v / max) * bw as f64).round() as usize;
            Line::from(vec![
                Span::styled(format!(" {:<lw$} ", l.chars().take(lw).collect::<String>()), Style::new().fg(Color::Gray)),
                Span::styled("█".repeat(n), Style::new().fg(*c)),
                Span::styled("░".repeat(bw.saturating_sub(n)), Style::new().fg(Color::Rgb(50, 50, 58))),
                Span::styled(format!(" {}", fmt(*v)), Style::new().fg(Color::White).bold()),
            ])
        })
        .collect()
}

pub(super) const ACCENTS: [Color; 6] = [Color::Rgb(255, 140, 180), Color::Rgb(120, 190, 255), Color::Rgb(130, 220, 140), Color::Rgb(255, 210, 110), Color::Rgb(200, 150, 255), Color::Rgb(255, 150, 100)];

impl App {
    fn kpi_row(&self, f: &mut Frame, r: Rect, ks: &[Kpi]) {
        if ks.is_empty() {
            return;
        }
        let cs: Vec<Constraint> = ks.iter().map(|_| Constraint::Ratio(1, ks.len() as u32)).collect();
        let cells = Layout::horizontal(cs).split(r);
        for (k, c) in ks.iter().zip(cells.iter()) {
            let b = Block::bordered().border_type(ratatui::widgets::BorderType::Rounded).border_style(Style::new().fg(Color::Rgb(70, 70, 82))).title(Span::styled(format!(" {} ", k.label), Style::new().fg(Color::Gray)));
            let inner = b.inner(*c);
            f.render_widget(Clear, *c);
            f.render_widget(b, *c);
            f.render_widget(
                Paragraph::new(Line::from(vec![Span::styled(k.value.clone(), Style::new().fg(k.color).bold()), Span::styled(format!("  {}", k.note), Style::new().fg(Color::DarkGray))])),
                inner,
            );
        }
    }

    fn count_kinds(&self, kinds: &[(&str, &'static str)]) -> Vec<(String, f64, Color)> {
        kinds
            .iter()
            .enumerate()
            .map(|(i, (k, label))| (label.to_string(), self.view_events.iter().filter(|e| e["kind"] == *k).count() as f64, ACCENTS[i % ACCENTS.len()]))
            .collect()
    }

    fn alive(&self) -> impl Iterator<Item = &Value> {
        self.agents.iter().filter(|a| a["status"] != "dead")
    }

    fn board_kpis(&self) -> Vec<Kpi> {
        let s = &self.status;
        let c = &self.civic;
        let n = |v: &Value| v.as_f64().unwrap_or(0.0);
        let adults = self.alive().filter(|a| n(&a["age"]) >= 18.0).count();
        match self.view {
            View::Love => {
                let singles = self.alive().filter(|a| a["spouse"].is_null() && a["partner"].is_null() && n(&a["age"]) >= 18.0).count();
                vec![
                    kpi("married", s["couples"]["married"].to_string(), "couples", ACCENTS[0]),
                    kpi("dating", s["couples"]["dating_or_engaged"].to_string(), "or engaged", ACCENTS[4]),
                    kpi("single adults", singles.to_string(), format!("of {adults}"), Color::Gray),
                    kpi("expecting", s["pregnant"].to_string(), "babies on the way", ACCENTS[3]),
                    kpi("under 1", self.alive().filter(|a| n(&a["age"]) < 1.0).count().to_string(), "newborns", ACCENTS[2]),
                ]
            }
            View::Civic => {
                let pend = c["court"]["pending"].as_array().map(|a| a.len()).unwrap_or(0);
                let jail = c["court"]["jailed"].as_array().map(|a| a.len()).unwrap_or(0);
                let sale = c["shops"].as_array().map(|a| a.iter().filter(|x| x["for_sale"].as_bool() == Some(true)).count()).unwrap_or(0);
                vec![
                    kpi("mayor", c["mayor"].as_str().unwrap_or("—").to_string(), "", Color::Rgb(255, 215, 120)),
                    kpi("approval", format!("{:.0}%", n(&c["approval"]) * 100.0), bar(n(&c["approval"])), if n(&c["approval"]) > 0.5 { Color::LightGreen } else { Color::LightRed }),
                    kpi("treasury", money(n(&c["treasury"])), "", Color::LightGreen),
                    kpi("court", pend.to_string(), "cases waiting", Color::LightMagenta),
                    kpi("in jail", jail.to_string(), "", Color::LightRed),
                    kpi("shops for sale", sale.to_string(), "", Color::Rgb(255, 150, 100)),
                ]
            }
            View::Economy => {
                let e = &self.market["economy"];
                let jobless = self.alive().filter(|a| (18.0..65.0).contains(&n(&a["age"])) && a["title"].is_null()).count();
                let wealth: f64 = self.alive().map(|a| n(&a["money"]) + n(&a["savings"])).sum();
                vec![
                    kpi("GDP / year", money(n(&e["gdp"])), format!("{} each", money(n(&e["per_person"]))), Color::LightGreen),
                    kpi("companies", s["businesses_open"].to_string(), "open", Color::LightCyan),
                    kpi("products", self.products.len().to_string(), "Eden-made", Color::Rgb(200, 150, 255)),
                    kpi("no job", jobless.to_string(), format!("of {adults} adults"), if jobless * 5 > adults { Color::LightRed } else { Color::Gray }),
                    kpi("people's wealth", money(wealth), format!("avg {}", money(wealth / self.alive().count().max(1) as f64)), Color::Rgb(255, 210, 110)),
                ]
            }
            View::Family => {
                let kids = self.alive().filter(|a| n(&a["age"]) < 18.0).count();
                let elders = self.alive().filter(|a| n(&a["age"]) >= 55.0).count();
                let gens = self.agents.iter().map(|a| a["generation"].as_u64().unwrap_or(0)).max().unwrap_or(0);
                vec![
                    kpi("population", s["population"]["alive"].to_string(), format!("{} died", s["population"]["dead"]), Color::LightCyan),
                    kpi("children", kids.to_string(), "under 18", ACCENTS[2]),
                    kpi("elders", elders.to_string(), "55 and over", Color::Gray),
                    kpi("generations", (gens + 1).to_string(), "so far", ACCENTS[4]),
                    kpi("family lines", self.families.len().to_string(), "", ACCENTS[0]),
                ]
            }
            View::Calendar => {
                let year = n(&s["year"]);
                let fest = s["next_festival"]["name"].as_str().unwrap_or("—").to_string();
                let fd = ((n(&s["next_festival"]["year"]) - year) * 365.0).max(0.0);
                let el = ((n(&c["next_election"]) - year) * 365.0).max(0.0);
                let week = self.alive().filter(|a| (1.0 - n(&a["age"]).fract()) * 365.0 < 7.0).count();
                vec![
                    kpi("today", s["weekday"].as_str().unwrap_or("").to_string(), format!("y{year:.2}"), Color::Rgb(255, 215, 120)),
                    kpi("weather", if s["rainy"].as_bool() == Some(true) { "wet" } else { "dry" }, s["season"].as_str().unwrap_or("").to_string(), Color::LightBlue),
                    kpi("next festival", fest, format!("in {fd:.0} days"), ACCENTS[0]),
                    kpi("election", format!("{el:.0} days"), "", Color::Rgb(255, 215, 120)),
                    kpi("birthdays", week.to_string(), "this week", ACCENTS[3]),
                ]
            }
            View::Bank => {
                let b = &self.bank;
                vec![
                    kpi("deposits", money(n(&b["deposits"])), "", Color::LightGreen),
                    kpi("on loan", money(n(&b["lent"])), format!("{} loans", b["loans"].as_array().map(|a| a.len()).unwrap_or(0)), Color::Rgb(255, 210, 110)),
                    kpi("reserves", money(n(&b["reserves"])), "", Color::LightCyan),
                    kpi("capital", money(n(&b["equity"])), "", if n(&b["equity"]) >= 0.0 { Color::LightGreen } else { Color::LightRed }),
                    kpi("defaults", b["defaulters"].as_array().map(|a| a.len()).unwrap_or(0).to_string(), "bad credit", Color::LightRed),
                ]
            }
            View::Politics => {
                let p = &c["politics"];
                let tr = n(&p["budget"]["trend_30d"]);
                vec![
                    kpi("approval", format!("{:.0}%", n(&p["approval"]) * 100.0), bar(n(&p["approval"])), Color::Rgb(255, 215, 120)),
                    kpi("treasury 30d", format!("{}{}", if tr >= 0.0 { "+" } else { "" }, money(tr)), money(n(&p["budget"]["treasury"])), if tr >= 0.0 { Color::LightGreen } else { Color::LightRed }),
                    kpi("parties", p["parties"].as_array().map(|a| a.len()).unwrap_or(0).to_string(), format!("{} independents", p["independents"]), Color::LightBlue),
                    kpi("laws", p["laws"].as_array().map(|a| a.len()).unwrap_or(0).to_string(), "in force", Color::LightGreen),
                    kpi("protests", p["protests"].as_array().map(|a| a.len()).unwrap_or(0).to_string(), format!("{} fed up", p["unhappy"]), Color::Rgb(255, 150, 60)),
                ]
            }
            View::Stocks => {
                let m = &self.market;
                let idx = n(&m["index"]);
                let ch = m["index_30d_ago"].as_f64().map(|a| idx / a - 1.0).unwrap_or(0.0);
                let cap: f64 = m["listings"].as_array().map(|a| a.iter().map(|l| n(&l["market_cap"])).sum()).unwrap_or(0.0);
                vec![
                    kpi("Eden Index", format!("{idx:.1}"), format!("{:+.1}% 30d", ch * 100.0), if ch >= 0.0 { Color::LightGreen } else { Color::LightRed }),
                    kpi("listed", m["listings"].as_array().map(|a| a.len()).unwrap_or(0).to_string(), "companies", Color::LightCyan),
                    kpi("market cap", money(cap), "", Color::Rgb(255, 210, 110)),
                    kpi("top investor", m["top_investors"][0][0].as_str().unwrap_or("—").to_string(), money(n(&m["top_investors"][0][1])), Color::Rgb(200, 150, 255)),
                    kpi("exchange cash", money(n(&m["exchange_cash"])), "", Color::Gray),
                ]
            }
            View::Wealth => {
                let ps = self.wealth["people"].as_array().cloned().unwrap_or_default();
                let total: f64 = ps.iter().map(|p| n(&p["worth"])).sum();
                let mut ws: Vec<f64> = ps.iter().map(|p| n(&p["worth"])).collect();
                ws.sort_by(|a, b| a.total_cmp(b));
                let median = ws.get(ws.len() / 2).copied().unwrap_or(0.0);
                let top10: f64 = ws.iter().rev().take(10).sum();
                let sum30 = |k: &str| -> f64 { ps.iter().map(|p| p[k].as_object().map(|o| o.values().map(n).sum::<f64>()).unwrap_or(0.0)).sum() };
                let days = n(&self.wealth["span_days"]);
                let debt = ps.iter().filter(|p| n(&p["worth"]) < 0.0).count();
                vec![
                    kpi("town wealth", money(total), format!("{} people", ps.len()), Color::Rgb(255, 210, 110)),
                    kpi("median person", money(median), format!("top 10 own {:.0}%", if total > 0.0 { top10 / total * 100.0 } else { 0.0 }), Color::LightCyan),
                    kpi("earned", money(sum30("income_30")), format!("last {days:.0} days"), Color::LightGreen),
                    kpi("spent", money(sum30("spending_30")), format!("last {days:.0} days"), Color::Rgb(255, 150, 60)),
                    kpi("in debt", debt.to_string(), "worth below $0", Color::LightRed),
                ]
            }
            View::Ventures => self.ventures_kpis(),
            View::Transit => {
                let t = &self.transit;
                let q = n(&t["roads"]["condition"]);
                let cg = n(&t["roads"]["congestion"]);
                vec![
                    kpi("roads", format!("{:.0}%", q * 100.0), format!("{:.0} km", n(&t["roads"]["km"])), if q > 0.6 { Color::LightGreen } else { Color::LightRed }),
                    kpi("traffic", format!("{:.0}%", cg * 100.0), if cg > 1.0 { "jammed" } else { "flowing" }, if cg > 1.0 { Color::LightRed } else { Color::LightGreen }),
                    kpi("buses", t["bus"]["buses"].to_string(), format!("{} riders today", t["bus"]["riders_today"]), Color::Rgb(240, 200, 50)),
                    kpi("metro", t["metro"]["stage"].as_str().unwrap_or("not yet").to_string(), format!("{} riders", t["metro"]["riders_today"]), Color::LightBlue),
                    kpi("fares 30d", money(n(&t["fares_last_30_days"])), "", Color::LightGreen),
                ]
            }
            _ => vec![],
        }
    }

    fn draw_insight(&self, f: &mut Frame, r: Rect) {
        let w = r.width.saturating_sub(2) as usize;
        let n = |v: &Value| v.as_f64().unwrap_or(0.0);
        let whole = |v: f64| format!("{v:.0}");
        let (title, lines): (&str, Vec<Line>) = match self.view {
            View::Love => (" 📊 Love by the numbers (recent) ", bars(&self.count_kinds(&[("wedding", "weddings"), ("engagement", "engagements"), ("birth", "births"), ("breakup", "breakups"), ("divorce", "divorces"), ("cheating_discovered", "affairs found")]), w, &whole)),
            View::Civic => (" 📊 Crime & justice (recent) ", bars(&self.count_kinds(&[("bar_fight", "bar fights"), ("theft", "thefts"), ("case_filed", "cases filed"), ("verdict", "verdicts"), ("jailed", "jailed"), ("police_solved", "solved")]), w, &whole)),
            View::Economy => {
                let mut rows: Vec<(String, f64, Color)> = self.growth["businesses"].as_array().cloned().unwrap_or_default().iter().map(|b| (b["name"].as_str().unwrap_or("").to_string(), n(&b["last_12_months"]), Color::Rgb(130, 220, 140))).collect();
                rows.sort_by(|a, b| b.1.total_cmp(&a.1));
                rows.truncate(r.height.saturating_sub(2) as usize);
                (" 📊 Top companies · sales last 12 months ", bars(&rows, w, &|v| money(v)))
            }
            View::Family => {
                let bands = [(0.0, 6.0, "0–5"), (6.0, 18.0, "6–17"), (18.0, 30.0, "18–29"), (30.0, 45.0, "30–44"), (45.0, 55.0, "45–54"), (55.0, 120.0, "55+")];
                let half = w.saturating_sub(10) / 2;
                let mx = bands.iter().map(|(lo, hi, _)| self.alive().filter(|a| (*lo..*hi).contains(&n(&a["age"]))).count()).max().unwrap_or(1).max(1);
                let mut l = vec![Line::from(format!("{:>h$}  age  {}", "men ♂", "♀ women", h = half)).gray()];
                for (lo, hi, lab) in bands.iter().rev() {
                    let m = self.alive().filter(|a| (*lo..*hi).contains(&n(&a["age"])) && a["gender"] == "male").count();
                    let fm = self.alive().filter(|a| (*lo..*hi).contains(&n(&a["age"])) && a["gender"] == "female").count();
                    let (bm, bf) = (m * half / (mx), fm * half / (mx));
                    l.push(Line::from(vec![
                        Span::styled(format!("{:>h$}", format!("{m} {}", "█".repeat(bm)), h = half), Style::new().fg(Color::Rgb(120, 170, 255))),
                        Span::styled(format!(" {lab:^5} "), Style::new().fg(Color::White).bold()),
                        Span::styled(format!("{} {fm}", "█".repeat(bf)), Style::new().fg(Color::Rgb(255, 140, 190))),
                    ]));
                }
                (" 📊 Population pyramid ", l)
            }
            View::Calendar => {
                let mut up: Vec<(f64, String, f64)> = self.alive().map(|a| ((1.0 - n(&a["age"]).fract()) * 365.0, a["name"].as_str().unwrap_or("").to_string(), n(&a["age"]).floor() + 1.0)).collect();
                up.sort_by(|a, b| a.0.total_cmp(&b.0));
                let l = up.iter().take(r.height.saturating_sub(2) as usize).map(|(d, nm, age)| Line::from(vec![Span::styled(format!(" 🎂 in {d:>3.0}d  "), Style::new().fg(ACCENTS[3])), Span::styled(format!("{nm:<20}"), Style::new().bold()), Span::styled(format!(" turns {age:.0}"), Style::new().gray())])).collect();
                (" 🎂 Birthdays coming up ", l)
            }
            View::Bank => {
                let buckets = [(0.0, 1e3, "under $1k"), (1e3, 1e4, "$1k–10k"), (1e4, 5e4, "$10k–50k"), (5e4, 2e5, "$50k–200k"), (2e5, 1e12, "$200k+")];
                let rows: Vec<(String, f64, Color)> = buckets.iter().enumerate().map(|(i, (lo, hi, lab))| (lab.to_string(), self.alive().filter(|a| n(&a["age"]) >= 18.0).filter(|a| (*lo..*hi).contains(&(n(&a["money"]) + n(&a["savings"])))).count() as f64, ACCENTS[i])).collect();
                (" 📊 How rich are Edenites? (adults) ", bars(&rows, w, &whole))
            }
            View::Politics => {
                let rows: Vec<(String, f64, Color)> = self.civic["politics"]["parties"].as_array().cloned().unwrap_or_default().iter().enumerate().map(|(i, p)| (p["name"].as_str().unwrap_or("").to_string(), n(&p["members"]), ACCENTS[i % 6])).collect();
                let mut l = vec![Line::from(" Members").gray()];
                l.extend(bars(&rows, w, &whole));
                l.push(Line::from(""));
                l.push(Line::from(" Council seats").gray());
                let seats: Vec<(String, f64, Color)> = self.civic["politics"]["parties"].as_array().cloned().unwrap_or_default().iter().enumerate().map(|(i, p)| (p["name"].as_str().unwrap_or("").to_string(), n(&p["seats"]), ACCENTS[i % 6])).collect();
                l.extend(bars(&seats, w, &whole));
                (" 📊 Party strength ", l)
            }
            View::Stocks => {
                let mut rows: Vec<(String, f64, Color)> = self.market["listings"].as_array().cloned().unwrap_or_default().iter().map(|l| {
                    let c = n(&l["change_30d"]);
                    (l["company"].as_str().unwrap_or("").to_string(), c.abs() * 100.0, if c >= 0.0 { Color::LightGreen } else { Color::LightRed })
                }).collect();
                rows.sort_by(|a, b| b.1.total_cmp(&a.1));
                // Competition: companies per market (red = saturated), then takeovers.
                let comp = &self.market["competition"];
                let mut l: Vec<Line> = vec![Line::from(" Companies per market (red: crowded — the leader buys out the weakest)").bold()];
                let mk: Vec<(String, f64, Color)> = comp["markets"].as_array().cloned().unwrap_or_default().iter().map(|m| {
                    (format!("{} · {}", m["market"].as_str().unwrap_or(""), m["leader"].as_str().unwrap_or("")), n(&m["companies"]), if m["saturated"].as_bool().unwrap_or(false) { Color::LightRed } else { Color::LightGreen })
                }).collect();
                l.extend(bars(&mk, w, &whole));
                let tk = comp["takeovers"].as_array().cloned().unwrap_or_default();
                if !tk.is_empty() {
                    l.push(Line::from(" Recent takeovers").bold());
                    for t in tk.iter().take(4) {
                        l.push(Line::from(format!(" y{:.1} {} ← {} (${:.0})", n(&t["year"]), t["buyer"].as_str().unwrap_or(""), t["target"].as_str().unwrap_or(""), n(&t["price"]))).yellow());
                    }
                }
                l.push(Line::from(" Biggest movers · 30 days").bold());
                let room = (r.height as usize).saturating_sub(l.len() + 2);
                rows.truncate(room);
                l.extend(bars(&rows, w, &|v| format!("{v:.1}%")));
                (" 📊 Competition & movers ", l)
            }
            View::Transit => {
                let rows: Vec<(String, f64, Color)> = self.transit["commutes"].as_object().map(|o| o.iter().enumerate().map(|(i, (k, v))| (k.clone(), n(v), ACCENTS[i % 6])).collect()).unwrap_or_default();
                (" 📊 How Eden gets to work ", bars(&rows, w, &whole))
            }
            _ => (" ", vec![]),
        };
        let lines = if lines.is_empty() { vec![Line::from("  nothing to chart yet").dark_gray()] } else { lines };
        f.render_widget(Paragraph::new(lines).block(Block::bordered().border_type(ratatui::widgets::BorderType::Rounded).title(Span::styled(title, Style::new().bold().fg(Color::LightCyan))).border_style(Style::new().fg(Color::Rgb(70, 70, 82)))), r);
    }

    pub(super) fn draw_board_screen(&mut self, f: &mut Frame, area: Rect) {
        let rows = Layout::vertical([Constraint::Length(3), Constraint::Min(8)]).split(area);
        let ks = self.board_kpis();
        self.kpi_row(f, rows[0], &ks);
        let body = rows[1];
        let wide = body.width >= 140;
        let cols = Layout::horizontal(if wide { [Constraint::Percentage(42), Constraint::Percentage(58)] } else { [Constraint::Percentage(55), Constraint::Percentage(45)] }).split(body);
        let right = Layout::vertical([Constraint::Percentage(45), Constraint::Percentage(55)]).split(cols[1]);
        if self.view == View::Wealth {
            return self.draw_wealth(f, body);
        }
        if self.view == View::Ventures {
            return self.draw_ventures(f, body);
        }
        if self.view == View::Family {
            // Tree of the selected person, all family lines, and the pyramid.
            let rr = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).split(cols[1]);
            self.draw_family(f, cols[0], rr[0]);
            self.draw_insight(f, rr[1]);
            return;
        }
        self.draw_insight(f, right[0]);
        match self.view {
            View::Love => self.draw_love(f, cols[0], right[1]),
            View::Civic => self.draw_civic(f, cols[0], right[1]),
            View::Economy => self.draw_economy(f, cols[0], right[1]),
            View::Bank => self.draw_bank(f, cols[0], right[1]),
            View::Stocks => self.draw_stocks(f, cols[0], right[1]),
            View::Transit => self.draw_transit(f, cols[0], right[1]),
            View::Politics => self.draw_politics(f, cols[0], right[1]),
            _ => self.draw_calendar(f, cols[0], right[1]),
        }
    }
}
