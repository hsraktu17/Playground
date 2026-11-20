//! The Ventures board (V): every big venture in Eden — tech companies,
//! property, the airport, custom dreams — with what it earns, who works
//! there, and for the selected one its whole story; plus ideas waiting on a
//! decision, investors, land and the ventures feed.

use super::boards::{bars, ACCENTS};
use super::inside::money;
use super::*;

pub(super) const VENTURE_KINDS: &[&str] = &[
    "venture_opened", "venture_hired", "venture_progress", "venture_stalled", "venture_rescued", "venture_rescaled", "venture_revived", "venture_renamed", "venture_quit", "venture_abandoned", "ventures_regrouped",
    "dream", "idea_considered", "idea_accepted", "idea_declined", "whisper_refused", "land_bought", "land_opened", "land_granted", "land_short", "hire_policy", "perks_chosen", "perks_changed", "staff_bonus", "staff_perk", "staff_holiday",
    "tech_launch", "tech_sale", "tech_sales", "tech_support", "tech_hired", "investor_arrived", "investor_stake", "stake_petition", "stake_approved", "stake_refused", "growth_royalty", "young_grant", "tycoon_arrived",
    "tenants_moved_in", "airport_buyout", "airport_merged", "tech_takeover", "tech_takeover_blocked", "esop_grant", "esop_buyback", "esop_cashout", "share_buyback", "airport_bonds_issued", "airport_bond_bought", "airport_bond_interest", "airport_bond_missed", "airport_bonds_repaid", "airport_bond", "airport_bond_done", "police_resigned", "tech_plan", "tech_feature", "tech_fix", "tech_milestone",
];

fn n(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

fn names(v: &Value) -> Vec<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default()
}

fn stage_style(s: &str) -> (String, Color) {
    match s {
        "open" => ("open".into(), Color::LightGreen),
        "building" => ("building".into(), Color::Rgb(255, 210, 110)),
        "abandoned" => ("abandoned".into(), Color::DarkGray),
        "merged" => ("merged".into(), Color::Rgb(120, 150, 200)),
        o => (o.to_string(), Color::Gray),
    }
}

fn spark(vals: &[f64]) -> String {
    const B: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    let max = vals.iter().cloned().fold(0.0f64, f64::max);
    vals.iter().map(|v| if max <= 0.0 { '▁' } else { B[((v / max) * 7.0).round().clamp(0.0, 7.0) as usize] }).collect()
}

fn head(t: &str, note: String) -> Line<'static> {
    Line::from(vec![Span::styled(format!(" {t}"), Style::new().gray()), Span::styled(format!("  {note}"), Style::new().dark_gray())])
}

/// Books, the kind-specific story, staff, competition and diary for any venture.
fn ops_lines(v: &Value, w: usize, tech: bool) -> Vec<Line<'static>> {
    let o = &v["ops"];
    let mut r: Vec<Line<'static>> = Vec::new();
    if !o.is_object() || v["stage"] != "open" {
        return r;
    }
    let months = o["months"].as_array().cloned().unwrap_or_default();
    let this = months.last().cloned().unwrap_or(Value::Null);
    let last = if months.len() >= 2 { months[months.len() - 2].clone() } else { Value::Null };
    let sort = o["sort"].as_str().unwrap_or("").to_string();
    let is_home = sort == "Property" || sort == "home";
    let is_air = sort == "airport";
    // ---- The books: this month against last. ----
    r.push(Line::from(""));
    let takings: Vec<f64> = months.iter().map(|m| n(&m["takings"])).collect();
    r.push(Line::from(vec![
        Span::styled(" Books", Style::new().gray()),
        Span::styled(format!("  last {} months ", months.len()), Style::new().dark_gray()),
        Span::styled(spark(&takings), Style::new().fg(Color::LightGreen)),
        Span::styled(if n(&o["best_day"]) > 0.0 { format!("  best day {} (y{:.2})", money(n(&o["best_day"])), n(&o["best_day_at"])) } else { String::new() }, Style::new().dark_gray()),
    ]));
    r.push(Line::from(format!("   {:<18}{:>12}{:>12}", "", "this month", "last month")).fg(Color::Gray));
    let row = |lab: &str, k: &str, c: Color| -> Line<'static> {
        Line::from(vec![Span::raw(format!("   {lab:<18}")), Span::styled(format!("{:>12}", money(n(&this[k]))), Style::new().fg(c)), Span::styled(format!("{:>12}", if last.is_null() { "—".into() } else { money(n(&last[k])) }), Style::new().fg(Color::Gray))])
    };
    r.push(row("money in", "takings", Color::LightGreen));
    if !is_home || sort == "home" {
        r.push(row("staff pay", "staff_pay", Color::Rgb(255, 150, 150)));
    }
    if months.iter().any(|m| n(&m["costs"]) > 0.5) {
        r.push(row("running costs", "costs", Color::Rgb(255, 150, 150)));
    }
    if months.iter().any(|m| n(&m["taxes"]) > 0.5) {
        r.push(row(if is_air { "tourist taxes" } else { "taxes" }, "taxes", Color::Rgb(255, 210, 110)));
    }
    r.push(row("to the owners", "owner", Color::Rgb(200, 150, 255)));
    if let Some(p) = o["partner"].as_object() {
        r.push(Line::from(format!("   partner {} owns {:.0}%", p["name"].as_str().unwrap_or(""), n(&p["share"]) * 100.0)).dark_gray());
    }
    // ---- What kind of place it is. ----
    if is_home {
        let ts = o["tenants"].as_array().cloned().unwrap_or_default();
        let adults = ts.iter().filter(|t| t["adult"] == true).count();
        let behind = ts.iter().filter(|t| t["adult"] == true && t["can_pay"] == false).count();
        r.push(Line::from(""));
        if sort == "home" {
            r.push(head(&format!("Household ({})", ts.len()), "a private home — it earns nothing, the owner pays the staff and upkeep".into()));
        } else {
            r.push(head(&format!("Tenants ({} adults, {} children)", adults, ts.len() - adults), format!("rent $9 a day per adult · {}/month if all pay", money(adults as f64 * 9.0 * 30.0))));
            r.extend(bars(&[("rent paid".into(), n(&this["takings"]), Color::LightGreen), ("rent missed".into(), n(&this["rent_short"]), Color::Rgb(255, 120, 120))], w, &|x| money(x)));
            if behind > 0 {
                r.push(Line::from(format!("   ⚠ {behind} tenant(s) can't make today's rent")).fg(Color::Rgb(255, 150, 150)));
            }
        }
        for t in ts.iter().take(10) {
            let job = t["job"].as_str().map(|j| format!(" · {j}")).unwrap_or_default();
            let warn = if t["adult"] == true && t["can_pay"] == false { "  ⚠ behind" } else { "" };
            r.push(Line::from(vec![Span::raw(format!("   {:<20}", t["name"].as_str().unwrap_or(""))), Span::styled(format!("{:>3.0}y{job}", n(&t["age"])), Style::new().dark_gray()), Span::styled(warn.to_string(), Style::new().fg(Color::Rgb(255, 150, 150)))]));
        }
        if ts.len() > 10 {
            r.push(Line::from(format!("   +{} more", ts.len() - 10)).dark_gray());
        }
    } else if is_air {
        r.push(Line::from(""));
        let today = if n(&o["visitors_today"]) > 0.0 { format!("{} visitors in town today", n(&o["visitors_today"])) } else { String::new() };
        let size = if v["runways"].is_number() { format!("{} runways · {} terminals · ", n(&v["runways"]), n(&v["terminals"])) } else { String::new() };
        r.push(head("Flights this month", format!("{size}{today}")));
        let out = n(&this["travellers"]) + n(&this["locals"]);
        r.extend(bars(&[("visitors in".into(), n(&this["visitors"]), ACCENTS[1]), ("Edeners out".into(), out, ACCENTS[2])], w, &|x| format!("{x:.0}")));
        let flights = ((n(&this["customers"])) / 40.0).ceil();
        let per = if n(&this["customers"]) > 0.0 { format!(" · {} a passenger", money(n(&this["takings"]) / n(&this["customers"]))) } else { String::new() };
        let mut extra = String::new();
        if v["kind"] == "airport" {
            extra = format!(" · {} spent by visitors in Eden's cafés and shops · {} stayed for good", money(n(&this["town_spend"])), n(&this["newcomers"]));
        }
        r.push(Line::from(format!("   about {flights:.0} flights{per}{extra}")).gray());
        r.push(Line::from(format!("   all time: {} passengers · {} newcomers", n(&v["passengers"]).max(n(&v["visitors"])), n(&v["newcomers"]))).dark_gray());
        // Investor bonds: residents lending Town Hall money for the airport.
        let b = &v["investor_bonds"];
        if b.is_object() {
            r.push(Line::from(""));
            let state = if b["done"] == true { format!("repaid {} in year {:.1}", money(n(&b["repaid"])), n(&b["matures"])) } else if b["on_sale"] == true { format!("on sale at Town Hall until y{:.1}", n(&b["issue_year"]) + 1.0) } else { format!("sale closed · repaid in y{:.1}", n(&b["matures"])) };
            r.push(head("Investor bonds", format!("$1,000 each · {:.0}% a year, paid monthly · {state}", n(&b["rate"]) * 100.0)));
            r.extend(bars(&[("sold".into(), n(&b["sold"]), ACCENTS[4]), ("still on offer".into(), (n(&b["issued"]) - n(&b["sold"])).max(0.0), Color::Rgb(90, 90, 100))], w, &|x| money(x)));
            r.push(Line::from(format!("   {} bondholders · {} interest a month · {} paid so far{}", n(&b["holders_count"]), money(n(&b["monthly_interest"])), money(n(&b["interest_paid"])), if n(&b["missed"]) > 0.0 { format!(" · ⚠ {} missed", n(&b["missed"])) } else { String::new() })).gray());
            let hs = b["holders"].as_array().cloned().unwrap_or_default();
            if !hs.is_empty() {
                let list: Vec<String> = hs.iter().map(|h| format!("{} {}", h["name"].as_str().unwrap_or(""), money(n(&h["face"])))).collect();
                r.push(Line::from(vec![Span::styled("   biggest: ", Style::new().gray()), Span::raw(list.join(", "))]));
            }
        }
        // Staff bonds: five years at the airport for the bonus and perks.
        let sb = v["bonds"].as_array().cloned().unwrap_or_default();
        if !sb.is_empty() {
            r.push(Line::from(""));
            r.push(head(&format!("Staff bonds ({})", sb.len()), "5 years: joining bonus, better pay, meals, clinic, free flights — but they must stay".into()));
            let mut sb2 = sb.clone();
            sb2.sort_by(|a, b2| n(&a["until"]).total_cmp(&n(&b2["until"])));
            for x in sb2.iter().take(10) {
                r.push(Line::from(vec![Span::raw(format!("   {:<22}", x["name"].as_str().unwrap_or(""))), Span::styled(match x["until"].as_f64() { Some(u) => format!("bonded until y{u:.1}"), None => "no bond".into() }, Style::new().dark_gray())]));
            }
            if sb2.len() > 10 {
                r.push(Line::from(format!("   +{} more", sb2.len() - 10)).dark_gray());
            }
        }
    } else if !tech {
        r.push(Line::from(""));
        let cust = n(&this["customers"]);
        let per = if cust > 0.0 { n(&this["takings"]) / cust } else { 0.0 };
        let price = o["price"].as_f64().map(|p| if p > 0.0 { format!(" · list price {}", money(p)) } else { String::new() }).unwrap_or_default();
        r.push(head(&format!("Customers this month ({cust:.0})"), format!("{} each on average{price} · {sort}", money(per))));
        r.extend(bars(&[("visitors".into(), n(&this["visitors"]), ACCENTS[1]), ("locals".into(), n(&this["locals"]), ACCENTS[3])], w, &|x| format!("{x:.0}")));
        if n(&this["output"]) > 0.5 {
            r.push(Line::from(format!("   {} from goods, contracts and investing this month", money(n(&this["output"])))).gray());
        }
        let regs = o["regulars"].as_array().cloned().unwrap_or_default();
        if !regs.is_empty() {
            let list: Vec<String> = regs.iter().map(|x| format!("{} ×{}", x["name"].as_str().unwrap_or(""), x["visits"])).collect();
            r.push(Line::from(vec![Span::styled("   regulars: ", Style::new().gray()), Span::raw(list.join(", "))]));
        }
    }
    // ---- Staff with titles (tech companies list their teams elsewhere). ----
    let roster = o["roster"].as_array().cloned().unwrap_or_default();
    if !tech && (!roster.is_empty() || n(&o["staff_wanted"]) > 0.0) {
        let policy = match v["hire_policy"].as_str().unwrap_or("") { "local" => "hires from Eden only", "outside" => "hires from outside too", _ => "hasn't decided how to hire" };
        r.push(Line::from(""));
        r.push(head(&format!("Staff ({}/{})", roster.len(), n(&o["staff_wanted"])), format!("{policy} · {} from outside{}", v["outside_hires"], if n(&v["team_skill"]) > 0.0 { format!(" · team skill {:.1}", n(&v["team_skill"])) } else { String::new() })));
        for s in roster.iter().take(12) {
            let since = s["since"].as_f64().map(|y| format!(" · since y{y:.1}")).unwrap_or_default();
            r.push(Line::from(vec![
                Span::raw(format!("   {:<20}", s["name"].as_str().unwrap_or(""))),
                Span::styled(format!("{:<24}", s["title"].as_str().unwrap_or("")), Style::new().fg(Color::LightCyan)),
                Span::styled(format!("{}{since}", s["talent"].as_str().unwrap_or("")), Style::new().dark_gray()),
            ]));
        }
        if roster.len() > 12 {
            r.push(Line::from(format!("   +{} more", roster.len() - 12)).dark_gray());
        }
    }
    // ---- Employee share plan. ----
    let e = &v["esop"];
    if e["eligible"] == true {
        let members = e["members"].as_array().cloned().unwrap_or_default();
        r.push(Line::from(""));
        r.push(head(
            &format!("Employee shares ({} staff)", members.len()),
            format!("{:.0} of {:.0} set aside · worth {} at {} a share · profit share paid {} · bought back {}", n(&e["used"]), n(&e["pool"]), money(n(&e["value"])), money(n(&e["share_price"])), money(n(&e["profit_share_paid"])), money(n(&e["bought_back"]))),
        ));
        if members.is_empty() {
            r.push(Line::from(format!("   nobody yet — staff earn shares after a year{}", if n(&e["waiting"]) > 0.0 { format!(" ({} on the way)", n(&e["waiting"])) } else { String::new() })).dark_gray());
        }
        for m in members.iter().take(8) {
            r.push(Line::from(vec![
                Span::raw(format!("   {:<20}", m["name"].as_str().unwrap_or(""))),
                Span::styled(format!("{:>6.1} shares  {:>9}", n(&m["units"]), money(n(&m["value"]))), Style::new().fg(Color::Rgb(255, 210, 120))),
                Span::styled(format!("  earned {} · cashed {}", money(n(&m["earned"])), money(n(&m["cashed"]))), Style::new().dark_gray()),
            ]));
        }
        if members.len() > 8 {
            r.push(Line::from(format!("   +{} more", members.len() - 8)).dark_gray());
        }
    }
    // ---- What it bought or was made from. ----
    let parts = v["merged_from"].as_array().cloned().unwrap_or_default();
    if !parts.is_empty() {
        r.push(Line::from(""));
        let paid: f64 = parts.iter().map(|p| n(&p["paid"])).sum();
        let title = if is_air { format!("Made from {} airfields", parts.len()) } else { format!("Acquired ({})", parts.len()) };
        let note = if is_air { if paid > 0.0 { format!("Town Hall bought them for {} (3× their worth)", money(paid)) } else { "bought by Town Hall at 3× their worth".into() } } else { format!("bought for {} in all — their products, projects and staff came too", money(paid)) };
        r.push(head(&title, note));
        for p in &parts {
            let paid = if n(&p["paid"]) > 0.0 { format!(" · {}", money(n(&p["paid"]))) } else { String::new() };
            r.push(Line::from(vec![Span::raw(format!("   {:<26}", p["name"].as_str().unwrap_or(""))), Span::styled(format!("{} · was {}{paid}", p["what"].as_str().unwrap_or(""), p["owner"].as_str().unwrap_or("")), Style::new().dark_gray())]));
        }
    }
    // ---- Competition. ----
    let rivals = o["rivals"].as_array().cloned().unwrap_or_default();
    r.push(Line::from(""));
    if rivals.is_empty() {
        r.push(head("Competition", "none — the only one of its kind in Eden".into()));
    } else {
        r.push(head(&format!("Competition ({})", rivals.len()), "same kind of venture, last 30 days".into()));
        for x in rivals.iter().take(5) {
            r.push(Line::from(vec![Span::raw(format!("   {:<25}", x["name"].as_str().unwrap_or("").chars().take(24).collect::<String>())), Span::styled(format!("{:<16}", x["owner"].as_str().unwrap_or("")), Style::new().dark_gray()), Span::styled(money(n(&x["income_30d"])), Style::new().fg(Color::LightGreen))]));
        }
    }
    // ---- Its story. ----
    let diary = o["diary"].as_array().cloned().unwrap_or_default();
    if !diary.is_empty() {
        r.push(Line::from(""));
        r.push(head("Story", "from the building site on".into()));
        for d in diary.iter().take(5) {
            r.push(Line::from(vec![Span::styled(format!("   y{:.2} ", n(&d["year"])), Style::new().dark_gray()), Span::raw(d["text"].as_str().unwrap_or("").to_string())]));
        }
    }
    r
}

impl App {
    fn venture_list(&self) -> Vec<Value> {
        let mut vs = self.ventures["ventures"].as_array().cloned().unwrap_or_default();
        // Ventures merged into another (the airfields in Eden Airport) are
        // shown inside it, not as rows of their own.
        vs.retain(|v| v["stage"] != "merged");
        // Open first, then building, then abandoned; within each, biggest earner first.
        let rank = |v: &Value| match v["stage"].as_str().unwrap_or("") { "open" => 0, "building" => 1, _ => 2 };
        vs.sort_by(|a, b| rank(a).cmp(&rank(b)).then(n(&b["income_30d"]).total_cmp(&n(&a["income_30d"]))));
        vs
    }

    /// Keys on the Ventures board. True if handled.
    pub(super) fn ventures_key(&mut self, code: KeyCode) -> bool {
        let len = self.venture_list().len();
        if matches!(code, KeyCode::Down | KeyCode::Up | KeyCode::Char('j') | KeyCode::Char('k') | KeyCode::Home) {
            self.page_scroll = 0;
        }
        match code {
            KeyCode::Down | KeyCode::Char('j') => self.venture_sel = (self.venture_sel + 1).min(len.saturating_sub(1)),
            KeyCode::Up | KeyCode::Char('k') => self.venture_sel = self.venture_sel.saturating_sub(1),
            KeyCode::Home => self.venture_sel = 0,
            // Scroll the detail panel (for keyboards without PgUp/PgDn).
            KeyCode::Char(']') | KeyCode::Char(' ') | KeyCode::Char('J') => self.page_scroll = self.page_scroll.saturating_add(8),
            KeyCode::Char('[') | KeyCode::Char('K') => self.page_scroll = self.page_scroll.saturating_sub(8),
            KeyCode::Enter => {
                if let Some(p) = self.venture_list().get(self.venture_sel).and_then(|v| v["place"].as_u64()) {
                    self.sel_place = p;
                    self.enter_place(p);
                }
            }
            _ => return false,
        }
        true
    }

    pub(super) fn ventures_kpis(&self) -> Vec<super::boards::Kpi> {
        use super::boards::Kpi;
        let vs = self.ventures["ventures"].as_array().cloned().unwrap_or_default();
        let open = vs.iter().filter(|v| v["stage"] == "open").count();
        let building = vs.iter().filter(|v| v["stage"] == "building").count();
        let staff: usize = vs.iter().filter(|v| v["stage"] == "open").map(|v| v["staff"].as_array().map(|a| a.len()).unwrap_or(0)).sum();
        let earned: f64 = vs.iter().map(|v| n(&v["income_30d"])).sum();
        let ideas = self.ventures["ideas"].as_array().map(|a| a.len()).unwrap_or(0);
        let land = &self.ventures["land"];
        vec![
            Kpi { label: "ventures", value: open.to_string(), note: format!("open · {building} building"), color: Color::LightGreen },
            Kpi { label: "jobs", value: staff.to_string(), note: "staff at open ventures".into(), color: Color::LightCyan },
            Kpi { label: "earned", value: money(earned), note: "last 30 days".into(), color: Color::Rgb(255, 210, 110) },
            Kpi { label: "ideas", value: ideas.to_string(), note: "waiting on a decision".into(), color: Color::Rgb(200, 150, 255) },
            Kpi { label: "land", value: format!("{} free", n(&land["free"])), note: format!("{}/plot", money(n(&land["price_per_plot"]))), color: Color::Gray },
        ]
    }

    pub(super) fn draw_ventures(&mut self, f: &mut Frame, area: Rect) {
        let cols = Layout::horizontal([Constraint::Percentage(55), Constraint::Percentage(45)]).split(area);
        let vs = self.venture_list();
        let sel = self.venture_sel.min(vs.len().saturating_sub(1));
        let left = Layout::vertical([Constraint::Min(6), Constraint::Length(12)]).split(cols[0]);
        let right = Layout::vertical([Constraint::Percentage(62), Constraint::Percentage(38)]).split(cols[1]);
        self.venture_detail_x = cols[1].x;

        // Left top: every venture.
        let head = Line::from(Span::styled(format!(" {:<22} {:<10} {:>9} {:>10} {:>9} {:>5}  {:<14} {:<10}", "venture", "stage", "30 days", "all time", "worth", "staff", "owner", "kind"), Style::new().fg(Color::Gray).bold()));
        let mut lines = vec![head];
        let h = left[0].height.saturating_sub(3) as usize;
        let start = sel.saturating_sub(h.saturating_sub(1) / 2).min(vs.len().saturating_sub(h));
        for (i, v) in vs.iter().enumerate().skip(start).take(h) {
            let (st, sc) = stage_style(v["stage"].as_str().unwrap_or(""));
            let st = if v["stage"] == "building" { format!("{st} {:.0}%", n(&v["built_pct"]) * 100.0) } else { st };
            let cut = |s: &str, k: usize| s.chars().take(k).collect::<String>();
            // Short kind for the built-in ones; a custom dream shows what it is.
            let what = match v["kind"].as_str().unwrap_or("") {
                "custom" => v["category"].as_str().or(v["what"].as_str()).unwrap_or("custom"),
                k => k,
            };
            let mut l = Line::from(vec![
                Span::styled(format!(" {:<22} ", cut(v["name"].as_str().unwrap_or(""), 22)), Style::new().bold()),
                Span::styled(format!("{:<10} ", cut(&st, 10)), Style::new().fg(sc)),
                Span::styled(format!("{:>9} ", money(n(&v["income_30d"]))), Style::new().fg(Color::LightGreen)),
                Span::styled(format!("{:>10} ", money(n(&v["income_total"]))), Style::new().fg(Color::Rgb(255, 210, 110))),
                Span::styled(format!("{:>9} ", if v["stage"] == "open" { money(n(&v["ipo"]["worth"])) } else { "—".into() }), Style::new().fg(if v["stock"].is_object() || v["ipo"]["eligible"] == true { Color::Rgb(200, 150, 255) } else { Color::White })),
                Span::raw(format!("{:>5}  ", v["staff"].as_array().map(|a| a.len()).unwrap_or(0))),
                Span::raw(format!("{:<14} ", cut(v["owner"].as_str().unwrap_or(""), 14))),
                Span::styled(cut(what, 10), Style::new().fg(Color::Gray)),
            ]);
            if i == sel {
                l = l.style(Style::new().bg(Color::Rgb(45, 45, 70)));
            }
            lines.push(l);
        }
        if vs.is_empty() {
            lines.push(Line::from("  No ventures yet. Someone well-off has to dream one up (or whisper an idea to them).").dark_gray());
        }
        f.render_widget(Paragraph::new(lines).block(Block::bordered().title(" 🏗️  Ventures · ↑↓ select · Enter go inside · ] or space scrolls details down, [ up (or wheel over them) ")), left[0]);

        // Left bottom: ideas, decisions, investors.
        let mut l: Vec<Line> = Vec::new();
        let ideas = self.ventures["ideas"].as_array().cloned().unwrap_or_default();
        l.push(Line::from(" Ideas on the table").gray());
        if ideas.is_empty() {
            l.push(Line::from("   none right now").dark_gray());
        }
        for i in &ideas {
            l.push(Line::from(vec![
                Span::styled(format!("   {} ", i["who"].as_str().unwrap_or("")), Style::new().bold()),
                Span::raw(format!("is weighing {}", i["idea"].as_str().unwrap_or("an idea"))),
                Span::styled(format!(" · decides in {:.0} days{}", n(&i["decides_in_days"]), if i["own"] == true { " · their own idea" } else { " · your whisper" }), Style::new().dark_gray()),
            ]));
        }
        l.push(Line::from(" Past decisions").gray());
        let ds = self.ventures["decisions"].as_array().cloned().unwrap_or_default();
        if ds.is_empty() {
            l.push(Line::from("   none yet").dark_gray());
        }
        for d in ds.iter().take(4) {
            let yes = d["yes"] == true;
            l.push(Line::from(vec![
                Span::styled(if yes { "   ✔ " } else { "   ✘ " }, Style::new().fg(if yes { Color::LightGreen } else { Color::LightRed })),
                Span::styled(format!("{} ", d["who"].as_str().unwrap_or("")), Style::new().bold()),
                Span::raw(format!("{}: ", d["idea"].as_str().unwrap_or(""))),
                Span::styled(d["why"].as_str().unwrap_or("").to_string(), Style::new().dark_gray()),
            ]));
        }
        let inv = self.ventures["investors"].as_array().cloned().unwrap_or_default();
        if !inv.is_empty() {
            l.push(Line::from(" Investors").gray());
            for i in inv.iter().take(3) {
                l.push(Line::from(vec![
                    Span::styled(format!("   {} ", i["name"].as_str().unwrap_or("")), Style::new().bold()),
                    Span::raw(format!("brought {} · worth {} now", money(n(&i["brought"])), money(n(&i["worth_now"])))),
                ]));
            }
        }
        f.render_widget(Paragraph::new(l).wrap(Wrap { trim: false }).block(Block::bordered().title(" 💡 Ideas & investors ")), left[1]);

        // Right top: the selected venture's story.
        let Some(v) = vs.get(sel) else {
            f.render_widget(Paragraph::new("  Nothing to show yet.").block(Block::bordered().title(" Venture ")), right[0]);
            return self.kind_feed(f, right[1], VENTURE_KINDS, " Ventures feed ");
        };
        let w = right[0].width.saturating_sub(4) as usize;
        let fm = |x: f64| money(x);
        let mut r: Vec<Line> = Vec::new();
        let (st, sc) = stage_style(v["stage"].as_str().unwrap_or(""));
        r.push(Line::from(vec![Span::styled(format!(" {}", v["name"].as_str().unwrap_or("")), Style::new().bold().fg(Color::LightCyan)), Span::styled(format!("  {st}"), Style::new().fg(sc).bold())]));
        let mut who = format!(" {} · owner {}", v["what"].as_str().unwrap_or(""), v["owner"].as_str().unwrap_or("?"));
        if let Some(p) = v["partner"].as_str() {
            who += &format!(" · partner {p} ({:.0}%)", n(&v["partner_share"]) * 100.0);
        }
        r.push(Line::from(who).gray());
        let opened = v["opened"].as_f64().map(|y| format!(" · opened year {y:.2}")).unwrap_or_default();
        r.push(Line::from(format!(" cost {} · {} plot(s) · started year {:.2}{opened}", money(n(&v["cost"])), n(&v["plots"]), n(&v["started"]))).dark_gray());
        if v["stage"] == "building" {
            r.push(Line::from(""));
            r.push(Line::from(" Construction").gray());
            r.extend(bars(&[("built".into(), n(&v["built_pct"]) * 100.0, ACCENTS[3])], w, &|x| format!("{x:.0}%")));
            let b = names(&v["builders"]);
            if !b.is_empty() {
                r.push(Line::from(format!("   builders: {}", b.join(", "))).dark_gray());
            }
        }
        r.push(Line::from(""));
        r.push(Line::from(" Money").gray());
        let mut m: Vec<(String, f64, Color)> = vec![("30 days".into(), n(&v["income_30d"]), Color::LightGreen), ("all time".into(), n(&v["income_total"]), ACCENTS[3])];
        if n(&v["royalty_total"]) > 0.5 {
            m.push(("town royalty".into(), n(&v["royalty_total"]), ACCENTS[4]));
        }
        if n(&v["town_paid"]) > 0.5 {
            m.push((format!("town stake {:.0}%", n(&v["town_share"]) * 100.0), n(&v["town_income"]), ACCENTS[1]));
        }
        r.extend(bars(&m, w, &fm));
        let ipo = &v["ipo"];
        if v["stage"] == "open" && v["stock"].is_null() && ipo.is_object() {
            let (worth, need) = (n(&ipo["worth"]), n(&ipo["needed"]));
            let pct = (worth / need.max(1.0)).min(1.0);
            let cells = 12usize;
            let fill = (pct * cells as f64).round() as usize;
            let bar = format!("{}{}", "▰".repeat(fill), "▱".repeat(cells - fill));
            let status = if ipo["eligible"] == true {
                match ipo["can_reconsider_at"].as_f64() {
                    Some(t) => format!("qualifies · owner said no, can reconsider at year {t:.2}"),
                    None => "qualifies · the owner may list it any day (1% a day)".into(),
                }
            } else if !(ipo["open_long_enough"] == true) {
                "needs 90 days open".into()
            } else if n(&ipo["days_of_income"]) < 30.0 {
                format!("needs 30 days of income ({:.0} so far)", n(&ipo["days_of_income"]))
            } else {
                format!("needs {} more a month", money(((need - worth) / 4.0 / 12.0).max(0.0)))
            };
            let col = if ipo["eligible"] == true { Color::Rgb(200, 150, 255) } else { Color::DarkGray };
            r.push(Line::from(vec![
                Span::styled(format!("   worth {} ", money(worth)), Style::new().fg(Color::White).bold()),
                Span::styled(bar, Style::new().fg(col)),
                Span::styled(format!(" IPO at {} · {status}", money(need)), Style::new().fg(col)),
            ]));
        }
        if let Some(s) = v["stock"].as_object() {
            r.push(Line::from(format!("   listed: {} a share · cap {} · public owns {:.1}% · dividends {}", money(n(&s["price"])), money(n(&s["market_cap"])), n(&s["public_share"]) * 100.0, money(n(&s["dividends_paid"])))).fg(Color::Rgb(200, 150, 255)));
            let bb = &v["esop"]["buyback"];
            if n(&bb["shares"]) > 0.0 {
                r.push(Line::from(format!("   buybacks: {:.0} shares retired · {} spent", n(&bb["shares"]), money(n(&bb["spent"])))).fg(Color::Rgb(200, 150, 255)));
            }
        }
        let t = &v["tech"];
        r.extend(ops_lines(v, w, t.is_object()));
        let staff = names(&v["staff"]);
        let policy = match v["hire_policy"].as_str().unwrap_or("") { "local" => "hires from Eden only", "outside" => "hires from outside too", _ => "hasn't decided how to hire" };
        if t.is_object() {
            // Teams: business -> product -> engineering, with sales and support.
            r.push(Line::from(""));
            r.push(Line::from(vec![
                Span::styled(format!(" Teams ({} people)", staff.len()), Style::new().gray()),
                Span::styled(format!("  growing toward {} · {policy} · {} from outside", n(&t["target"]), v["outside_hires"]), Style::new().dark_gray()),
            ]));
            let teams = [("business", "business", ACCENTS[4]), ("product", "product", ACCENTS[1]), ("engineering", "engineering", ACCENTS[2]), ("sales", "sales", ACCENTS[3]), ("support", "support", ACCENTS[0])];
            let rows: Vec<(String, f64, Color)> = teams.iter().map(|(k, lab, c)| (lab.to_string(), t["teams"][*k].as_array().map(|a| a.len()).unwrap_or(0) as f64, *c)).collect();
            r.extend(bars(&rows, w, &|x| format!("{x:.0}")));
            if let Some(ex) = t["execs"].as_object().filter(|e| !e.is_empty()) {
                let order = ["CTO", "CPO", "Chief Business Officer", "COO", "CFO", "VP of Engineering", "Director of Engineering"];
                let list: Vec<String> = order.iter().filter_map(|k| ex.get(*k).and_then(|x| x.as_str()).map(|x| format!("{k} {x}"))).collect();
                r.push(Line::from(format!("   {}", list.join(" · "))).fg(Color::LightCyan));
            }
            // Products.
            let ps = t["products"].as_array().cloned().unwrap_or_default();
            let live = ps.iter().filter(|p| p["status"] == "on_sale").count();
            r.push(Line::from(""));
            r.push(Line::from(vec![Span::styled(format!(" Products ({live} on sale"), Style::new().gray()), Span::styled(format!("{})", if ps.len() > live { format!(", {} in development", ps.len() - live) } else { String::new() }), Style::new().gray()), Span::styled(format!("  reputation {:.0}%", n(&t["reputation"]) * 100.0), Style::new().dark_gray())]));
            let mut ps2 = ps.clone();
            ps2.sort_by(|a, b| (a["status"] != "on_sale").cmp(&(b["status"] != "on_sale")).then(n(&b["revenue"]).total_cmp(&n(&a["revenue"]))));
            for p in &ps2 {
                let sort = p["sort"].as_str().unwrap_or("device");
                let model: String = p["model"].as_str().unwrap_or("").chars().take(20).collect();
                let squad = p["squad"].as_array().map(|a| a.len()).unwrap_or(0);
                let mut l = vec![Span::styled(format!("   {model:<20} "), Style::new().bold()), Span::styled(format!("{:<6} ", match sort { "app" => "app", "b2b" => "b2b", _ => "device" }), Style::new().fg(match sort { "app" => ACCENTS[1], "b2b" => ACCENTS[4], _ => ACCENTS[3] }))];
                if p["status"] != "on_sale" {
                    l.push(Span::styled(format!("in development · squad of {squad}"), Style::new().fg(Color::Rgb(255, 210, 110))));
                } else {
                    let (price, reach) = if sort == "device" {
                        (money(n(&p["price"])), format!("{} sold · {} abroad", p["sold_in_eden"], p["exported"]))
                    } else {
                        (format!("{}/mo", money(n(&p["price"]))), format!("{} subs · {} abroad", p["subscribers"], p["exported"]))
                    };
                    l.push(Span::raw(format!("{price:>7}  {reach:<22} ")));
                    l.push(Span::styled(format!("{:>8}", money(n(&p["revenue"]))), Style::new().fg(Color::LightGreen)));
                    l.push(Span::styled(format!("  squad {squad}"), Style::new().dark_gray()));
                }
                r.push(Line::from(l));
            }
            // The pipeline: business asks, product specs, engineering builds.
            let pipe = t["pipeline"].as_array().cloned().unwrap_or_default();
            r.push(Line::from(""));
            r.push(Line::from(vec![Span::styled(" Pipeline", Style::new().gray()), Span::styled("  business asks → product specs → engineering builds → ships", Style::new().dark_gray())]));
            if pipe.is_empty() {
                r.push(Line::from("   nothing in the works — the business team is studying the market").dark_gray());
            }
            for q in &pipe {
                let building = q["stage"] == "build";
                let (tag, pct, c) = if building { ("ENG", n(&q["build_pct"]), ACCENTS[2]) } else { ("PRODUCT", n(&q["spec_pct"]), ACCENTS[1]) };
                let filled = (pct * 10.0).round() as usize;
                r.push(Line::from(vec![
                    Span::styled(format!("   {tag:<7} "), Style::new().fg(c).bold()),
                    Span::styled("▰".repeat(filled), Style::new().fg(c)),
                    Span::styled("▱".repeat(10 - filled.min(10)), Style::new().fg(Color::Rgb(70, 70, 82))),
                    Span::raw(format!(" {:>3.0}%  {}", pct * 100.0, q["title"].as_str().unwrap_or(""))),
                ]));
                r.push(Line::from(format!("              why: {}", q["why"].as_str().unwrap_or(""))).dark_gray());
            }
            let shipped = t["shipped"].as_array().cloned().unwrap_or_default();
            for q in shipped.iter().take(4) {
                r.push(Line::from(vec![Span::styled("   ✔ ", Style::new().fg(Color::LightGreen)), Span::styled(format!("y{:.2} ", n(&q["year"])), Style::new().dark_gray()), Span::raw(q["title"].as_str().unwrap_or("").to_string())]));
            }
            // Who's on each team (long teams cut short).
            r.push(Line::from(""));
            for (k, lab) in [("business", "business"), ("product", "product"), ("engineering", "engineering"), ("sales", "sales"), ("support", "support")] {
                let ns: Vec<String> = t["teams"][k].as_array().map(|a| a.iter().filter_map(|x| x["name"].as_str().map(String::from)).collect()).unwrap_or_default();
                if ns.is_empty() {
                    continue;
                }
                let more = if ns.len() > 6 { format!(" +{} more", ns.len() - 6) } else { String::new() };
                r.push(Line::from(vec![Span::styled(format!("   {lab}: "), Style::new().gray()), Span::raw(format!("{}{more}", ns.iter().take(6).cloned().collect::<Vec<_>>().join(", ")))]));
            }
        } else if !v["ops"].is_object() || v["stage"] != "open" {
            r.push(Line::from(""));
            r.push(Line::from(vec![Span::styled(format!(" Staff ({})", staff.len()), Style::new().gray()), Span::styled(format!("  {policy} · {} from outside · team skill {:.1}", v["outside_hires"], n(&v["team_skill"])), Style::new().dark_gray())]));
            if !staff.is_empty() {
                r.push(Line::from(format!("   {}", staff.join(", "))));
            }
        }
        let perks = v["perks"].as_array().cloned().unwrap_or_default();
        if !perks.is_empty() {
            r.push(Line::from(vec![Span::styled(" Perks", Style::new().gray()), Span::styled(format!("  {}/staff/day", money(n(&v["perk_cost_per_staff_day"]))), Style::new().dark_gray())]));
            for p in perks {
                r.push(Line::from(vec![Span::styled(format!("   {} ", p["name"].as_str().unwrap_or("")), Style::new().fg(Color::LightCyan)), Span::styled(p["what"].as_str().unwrap_or("").to_string(), Style::new().dark_gray())]));
            }
        }
        let extra: Vec<String> = [("residents", "residents"), ("visitors", "visitors"), ("passengers", "passengers"), ("newcomers", "newcomers brought")]
            .iter()
            .filter(|(k, _)| n(&v[*k]) > 0.0)
            .map(|(k, lab)| format!("{} {lab}", n(&v[*k])))
            .collect();
        if !extra.is_empty() {
            r.push(Line::from(format!(" {}", extra.join(" · "))).gray());
        }
        let scroll = self.sc(r.len());
        f.render_widget(Paragraph::new(r).wrap(Wrap { trim: false }).scroll((scroll, 0)).block(Block::bordered().title(" Venture ")), right[0]);
        self.kind_feed(f, right[1], VENTURE_KINDS, " Ventures feed ");
    }
}
