//! God's-eye terminal UI. Pure client of the HTTP API, so it can be opened and
//! closed freely while the world keeps living.

use crate::Client;
use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind};
use ratatui::crossterm::execute;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style, Stylize};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Cell, Clear, Paragraph, Row, Table, TableState, Wrap};
use ratatui::{DefaultTerminal, Frame};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

mod boards;
mod catalog;
mod election;
mod inside;
mod map;
mod people;
mod portrait;
mod wealth;
mod ventures;

/// What fills the screen. The stack lets Esc walk back out: Map → building → person.
#[derive(PartialEq, Clone, Copy, Debug)]
enum Screen {
    Map,
    Inside(u64),
    Person(u64),
    Catalog,
    Election,
    Board,
}

fn grade_of(s: f64) -> &'static str {
    crate::world::school_letter(s as f32)
}

#[derive(PartialEq)]
enum Mode {
    Normal,
    Whisper(String),
    ConfirmSmite,
    Help,
}

#[derive(PartialEq, Clone, Copy)]
enum View {
    Town,
    Beings,
    Love,
    Civic,
    Economy,
    Family,
    Calendar,
    Bank,
    Politics,
    Stocks,
    Transit,
    Wealth,
    Ventures,
}

const VIEWS: [(View, &str); 13] = [
    (View::Town, "Map"),
    (View::Beings, "People"),
    (View::Love, "Love"),
    (View::Civic, "Town Hall"),
    (View::Economy, "Economy"),
    (View::Family, "Family"),
    (View::Calendar, "Calendar"),
    (View::Bank, "Bank"),
    (View::Politics, "Politics"),
    (View::Stocks, "Stocks"),
    (View::Transit, "Transit"),
    (View::Wealth, "Wealth"),
    (View::Ventures, "Ventures"),
];

const LOVE_KINDS: &[&str] = &["love", "kiss", "first_night", "one_night_stand", "declined", "waited", "baby_plans", "pregnancy", "birth", "unwed_parents", "wedding", "engagement", "proposal_declined", "breakup", "divorce", "alimony_ordered", "alimony_none", "alimony_missed", "alimony_ended", "custody", "custody_change", "custody_ended", "support_missed", "weekend_visit", "heartbreak", "affair", "affair_ended", "cheating_discovered", "forgiven", "drunk_flirt", "anniversary", "anniversary_forgotten", "party_kiss", "cared_for", "miscarriage", "craving", "morning_sickness", "maternity_leave", "flirt"];
const CIVIC_KINDS: &[&str] = &["court_opened", "judge_appointed", "judge_retired", "case_filed", "lawyer_hired", "settled", "verdict", "jailed", "released", "lease_signed", "evicted", "business_sold", "alimony_ordered", "alimony_none", "alimony_missed", "alimony_ended", "term_limit", "alliance", "election_called", "candidate", "campaign", "election_result", "recall", "mayor_gone", "for_sale", "acquisition", "takeover", "hired", "festival", "talent_show", "revenge", "let_go", "theft", "theft_caught", "police_founded", "police_hired", "police_cut", "police_dismissed", "police_solved", "police_patrol", "fight_stopped", "pub_arrest", "cold_case", "biz_hired", "biz_invest", "annex_leased", "annex_closed", "mill_reopened", "mill_hired", "ipo", "delisted", "stock_trade", "stock_surge", "stock_crash", "exchange_opened", "price_change", "business_closed", "rehab_admitted", "garnish_done", "rehab_completed", "rehab_left", "relapse", "sober_year", "university_opened", "tech_lab_opened", "tech_hired", "teacher_hired", "school_report", "enrolled", "graduated", "dropped_out", "school_graduated", "good_deed", "donation", "helped", "comfort", "sympathy", "jealousy", "jealous_row", "jealous_sabotage", "jealous_fight", "attempted_murder", "murder", "murder_arrest", "murder_solved"];
const POL_KINDS: &[&str] = &["budget_report", "town_loan", "plan_loan", "plan_loan_repaid", "plan_loan_missed", "town_loan_repaid", "town_loan_missed", "town_loan_refused", "budget_warning", "budget_easing", "budget_recovered", "budget_cut", "parties_formed", "party_joined", "party_founded", "party_failed", "party_dissolved", "party_switch", "party_defection", "council_elected", "law_passed", "law_repealed", "motion_failed", "veto", "veto_overridden", "no_confidence", "no_confidence_failed", "party_rebellion", "acting_mayor", "protest", "protest_scuffle", "petition", "petition_failed", "election_called", "candidate", "campaign", "election_result", "recall", "mayor_gone", "campaign_donation", "campaign_ad", "campaign_scandal", "bought_mayor"];
const STOCK_KINDS: &[&str] = &["takeover", "ipo", "delisted", "stock_trade", "stock_sales", "stock_surge", "stock_crash", "dividend", "share_buyback", "esop_cashout"];
const TRANSIT_KINDS: &[&str] = &["farm_founded", "harvest", "farm_drought", "farm_hired", "port_approved", "port_progress", "port_stalled", "port_opened", "port_hired", "port_storm", "ship_arrived", "cruise_ship", "port_exports", "hiking_day", "hiking_injury", "mountain_rescue", "trail_hut", "tourism_idea", "tourism_approved", "tourism_rejected", "tourism_progress", "tourism_opened", "tourism_hired", "tourism_milestone", "tourism_record", "traffic_lights", "signal_fault", "signals_dark", "junction_crash", "railway_approved", "railway_progress", "railway_stalled", "railway_opened", "rail_hired", "train_delayed", "day_trip", "level_crossing", "road_built", "road_widened", "road_repaved", "potholes", "traffic_jam", "bus_launched", "bus_added", "bus_crowded", "metro_approved", "metro_progress", "metro_stalled", "metro_opened", "line_approved", "line_progress", "line_stalled", "line_opened", "mill_reopened", "mill_hired", "mill_report", "annex_leased", "annex_closed"];
const BANK_KINDS: &[&str] = &["bank_opened", "bank_account", "loan_approved", "loan_rejected", "loan_repaid", "loan_overdue", "loan_default"];
const ECON_KINDS: &[&str] = &["dream", "lab_hired", "lab_rotation", "hobby_research", "perks_chosen", "perks_changed", "tech_launch", "tech_sale", "tech_sales", "tech_support", "inheritance", "estate_unclaimed", "estate_corrected", "manager_appointed", "manager_stepped_down", "trust_loan", "trust_sale", "trust_sale_paused", "bank_switch", "bank_bad_loan", "bank_run", "bank_rescue", "bank_failed", "venture_rescued", "venture_rescaled", "estate_moved_in", "estate_party", "car_bought", "fleet_bought", "car_exports", "car_yard_full", "tycoon_arrived", "young_newcomer", "young_grant", "venture_revived", "land_opened", "land_granted", "land_short", "hire_policy", "venture_renamed", "investor_arrived", "investor_stake", "staff_bonus", "staff_perk", "stake_petition", "stake_approved", "stake_refused", "growth_royalty", "whisper_refused", "venture_abandoned", "idea_considered", "idea_accepted", "idea_declined", "land_bought", "venture_progress", "venture_stalled", "venture_opened", "venture_hired", "tenants_moved_in", "newcomer", "business_founded", "business_closed", "product_created", "product_launched", "product_rival", "takeover_blocked", "contract_retendered", "contract", "advert", "restaurant_opened", "dined", "job_change", "job_offer", "job_rejected", "promotion", "mind_growth", "ascension", "acquisition", "hired", "for_sale", "business_for_sale", "business_sold", "business_unsold", "lease_signed", "lease_renewed", "lease_ended", "evicted", "rent_missed", "gig", "windfall", "dividend", "royalty"];
const CAL_KINDS: &[&str] = &["festival", "talent_show", "day_out", "match", "birthday", "anniversary", "party", "gig", "pub", "midlife_start", "midlife", "midlife_over", "mood_swing", "period", "period_late", "negative_test", "diagnosis", "taught"];

#[derive(PartialEq, Clone, Copy)]
enum Focus {
    Agent,
    Place,
}

#[derive(PartialEq, Clone, Copy)]
enum Feed {
    Raw,
    All,
    Talk,
    Life,
}

struct App {
    c: Client,
    status: Value,
    agents: Vec<Value>,
    detail: Value,
    events: Vec<Value>,
    last_event: u64,
    table: TableState,
    mode: Mode,
    feed: Feed,
    flash: Option<(String, Instant)>,
    error: Option<String>,
    show_dead: bool,
    places: Vec<Value>,
    research: Value,
    shops: Value,
    talk: Vec<Value>,
    last_talk: u64,
    products: Vec<Value>,
    view: View,
    civic: Value,
    families: Vec<Value>,
    businesses: Vec<Value>,
    view_events: Vec<Value>,
    bank: Value,
    market: Value,
    wealth: Value,
    wealth_sel: usize,
    wealth_sort: u8,
    ventures: Value,
    venture_sel: usize,
    /// Where the selected venture's detail panel starts on screen (for the wheel).
    venture_detail_x: u16,
    page_scroll: u16,
    growth: Value,
    transit: Value,
    focus: Focus,
    sel_place: u64,
    /// Hit-test areas recorded during draw, for mouse clicks.
    tile_rects: Vec<(Rect, u64)>,
    place_agent_rects: Vec<(Rect, u64)>,
    beings_area: Rect,
    stack: Vec<Screen>,
    inside: Value,
    election: Value,
    inside_sel: usize,
    inside_tab: usize,
    inside_focus: u8,
    panel_sel: usize,
    panel_ids: Vec<u64>,
    panel_scroll: usize,
    map_scroll: u16,
    show_transit: bool,
    map_tiles: Vec<map::MapTile>,
    cat_sel: usize,
    cat_filter: String,
    cat_typing: bool,
    cat_sort: usize,
    started: Instant,
    walkers: Vec<map::Walker>,
    last_place: std::collections::HashMap<u64, String>,
    last_area: Rect,
    map_overlay: usize,
    /// The 3D map's camera (and whether the map is in 3D at all).
    cam: map::Cam,
}

pub fn run(c: Client, snapshot: Option<(u16, u16, String)>) -> anyhow::Result<()> {
    let mut app = App {
        c,
        status: Value::Null,
        agents: vec![],
        detail: Value::Null,
        events: vec![],
        last_event: 0,
        table: TableState::default().with_selected(0),
        mode: Mode::Normal,
        feed: Feed::All,
        flash: None,
        error: None,
        show_dead: false,
        places: vec![],
        research: Value::Null,
        shops: Value::Null,
        talk: Vec::new(),
        last_talk: 0,
        products: Vec::new(),
        view: View::Town,
        civic: Value::Null,
        families: vec![],
        businesses: vec![],
        view_events: vec![],
        bank: Value::Null,
        market: Value::Null,
        wealth: Value::Null,
        wealth_sel: 0,
        wealth_sort: 0,
        ventures: Value::Null,
        venture_sel: 0,
        venture_detail_x: u16::MAX,
        page_scroll: 0,
        growth: Value::Null,
        transit: Value::Null,
        focus: Focus::Place,
        sel_place: 0,
        tile_rects: vec![],
        place_agent_rects: vec![],
        beings_area: Rect::default(),
        stack: vec![Screen::Map],
        inside: Value::Null,
        election: Value::Null,
        inside_sel: 0,
        inside_tab: 0,
        inside_focus: 0,
        panel_sel: 0,
        panel_ids: vec![],
        panel_scroll: 0,
        map_scroll: 0,
        show_transit: false,
        map_tiles: vec![],
        cat_sel: 0,
        cat_filter: String::new(),
        cat_typing: false,
        cat_sort: 0,
        started: Instant::now(),
        walkers: vec![],
        last_place: std::collections::HashMap::new(),
        last_area: Rect::default(),
        map_overlay: 0,
        cam: map::Cam::new(snapshot.is_some()),
    };
    if let Some((wd, ht, keys)) = snapshot {
        // Headless render for debugging: optional keys then print one frame.
        app.refresh();
        let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(wd, ht))?;
        t.draw(|f| app.draw(f))?;
        if let Some(id) = std::env::var("EDEN_SNAP_PLACE").ok().and_then(|s| s.parse().ok()) {
            app.sel_place = id;
            app.enter_place(id);
            app.refresh();
        }
        for ch in keys.chars() {
            if ch == '~' {
                std::thread::sleep(Duration::from_millis(1500));
                app.refresh();
                t.draw(|f| app.draw(f))?;
                continue;
            }
            let code = match ch { '}' => KeyCode::PageDown, '{' => KeyCode::PageUp, '>' => KeyCode::Right, '<' => KeyCode::Left, 'E' => KeyCode::Enter, 'X' => KeyCode::Esc, 'D' => KeyCode::Down, 'U' => KeyCode::Up, 'T' => KeyCode::Tab, '^' => KeyCode::Char('T'), c => KeyCode::Char(c) };
            app.key(code);
            app.refresh();
            t.draw(|f| app.draw(f))?;
        }
        if std::env::var("EDEN_SNAP_TIME").is_ok() {
            let t0 = Instant::now();
            let reps: usize = std::env::var("EDEN_SNAP_TIME").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
            for _ in 0..reps {
                t.draw(|f| app.draw(f))?;
            }
            let t1 = Instant::now();
            let mut fetch_ms = 0.0;
            let mut apply_ms = 0.0;
            for _ in 0..5 {
                let a = Instant::now();
                let fx = fetch(&app.c, &app.params(true));
                fetch_ms += a.elapsed().as_secs_f64() * 200.0;
                let b = Instant::now();
                app.apply(fx);
                apply_ms += b.elapsed().as_secs_f64() * 200.0;
            }
            eprintln!("fetch {fetch_ms:.1} ms · apply {apply_ms:.1} ms");
            eprintln!("draw {:.1} ms/frame · refresh {:.1} ms", t0.elapsed().as_secs_f64() * 1000.0 / reps as f64, t1.elapsed().as_secs_f64() * 200.0);
        }
        if std::env::var("EDEN_SNAP_CLEAN").is_ok() {
            t.clear()?;
            t.draw(|f| app.draw(f))?;
        }
        let buf = t.backend().buffer().clone();
        // Debug: the frame with its colours, as an HTML page.
        if let Ok(path) = std::env::var("EDEN_SNAP_HTML") {
            let hex = |c: Color, d: &str| match c {
                Color::Rgb(r, g, b) => format!("#{r:02x}{g:02x}{b:02x}"),
                Color::Black => "#000".into(),
                Color::White => "#fff".into(),
                Color::Yellow => "#ee0".into(),
                Color::Gray => "#aaa".into(),
                Color::DarkGray => "#666".into(),
                _ => d.into(),
            };
            let mut h = String::from("<!doctype html><meta charset=utf-8><body style='background:#111;margin:0'><pre style='font:13px/1.15 Menlo,monospace;margin:0'>");
            for y in 0..ht {
                for x in 0..wd {
                    let c = &buf[(x, y)];
                    let sym = match c.symbol() { "<" => "&lt;", ">" => "&gt;", "&" => "&amp;", s => s };
                    h += &format!("<span style='color:{};background:{}'>{}</span>", hex(c.fg, "#ddd"), hex(c.bg, "#111"), sym);
                }
                h += "\n";
            }
            h += "</pre>";
            std::fs::write(path, h)?;
        }
        for y in 0..ht {
            let line: String = (0..wd).map(|x| buf[(x, y)].symbol().to_string()).collect();
            println!("{}", line.trim_end());
        }
        return Ok(());
    }
    let mut term = ratatui::init();
    let _ = execute!(std::io::stdout(), EnableMouseCapture);
    let r = app.run(&mut term);
    let _ = execute!(std::io::stdout(), DisableMouseCapture);
    ratatui::restore();
    r
}

impl App {
    fn run(&mut self, term: &mut DefaultTerminal) -> anyhow::Result<()> {
        // All HTTP happens on a worker thread so keys and drawing never wait on the server.
        let (req_tx, req_rx) = std::sync::mpsc::channel::<Params>();
        let (res_tx, res_rx) = std::sync::mpsc::channel::<Fetched>();
        let c = self.c.clone();
        std::thread::spawn(move || {
            while let Ok(mut p) = req_rx.recv() {
                // Collapse a backlog of requests into the latest one.
                while let Ok(q) = req_rx.try_recv() {
                    p = Params { slow: p.slow || q.slow, ..q };
                }
                if res_tx.send(fetch(&c, &p)).is_err() {
                    break;
                }
            }
        });
        let mut last = Instant::now() - Duration::from_secs(5);
        let mut last_slow = Instant::now() - Duration::from_secs(60);
        let mut last_draw = Instant::now();
        let mut in_flight = false;
        let mut dirty = true;
        loop {
            while let Ok(f) = res_rx.try_recv() {
                in_flight = false;
                self.apply(f);
                dirty = true;
            }
            if !in_flight && last.elapsed() > Duration::from_millis(1000) {
                let slow = last_slow.elapsed() > Duration::from_secs(15);
                if slow {
                    last_slow = Instant::now();
                }
                let _ = req_tx.send(self.params(slow));
                in_flight = true;
                last = Instant::now();
            }
            // The 3D map is alive: redraw steadily, faster while the camera moves.
            let idle = if self.screen() == Screen::Map && self.cam.on { if self.cam.moving { 45 } else { 100 } } else { 120 };
            if !dirty && matches!(self.screen(), Screen::Map | Screen::Inside(_)) && last_draw.elapsed() > Duration::from_millis(idle) {
                dirty = true;
            }
            // At most ~30 frames a second, however many events arrive.
            if dirty && last_draw.elapsed() >= Duration::from_millis(33) {
                term.draw(|f| self.draw(f))?;
                dirty = false;
                last_draw = Instant::now();
            }
            if event::poll(Duration::from_millis(if dirty { 10 } else { 50 }))? {
                let ev = event::read()?;
                // On the 3D map a drag turns the camera and a click picks a building.
                if let Event::Mouse(m) = &ev {
                    if self.mouse3d(m) {
                        dirty = true;
                        continue;
                    }
                }
                // Plain mouse movement changes nothing on screen: don't redraw for it.
                if let Event::Mouse(m) = &ev {
                    if matches!(m.kind, MouseEventKind::Moved | MouseEventKind::Drag(_)) {
                        continue;
                    }
                }
                dirty = true;
                if let Event::Mouse(m) = &ev {
                    if m.kind == MouseEventKind::Down(MouseButton::Left) {
                        self.click(m.column, m.row);
                        last = Instant::now() - Duration::from_secs(5);
                    }
                    if m.kind == MouseEventKind::ScrollDown {
                        self.wheel(true, m.column);
                    }
                    if m.kind == MouseEventKind::ScrollUp {
                        self.wheel(false, m.column);
                    }
                    continue;
                }
                if let Event::Resize(..) = ev {
                    continue;
                }
                if let Event::Key(k) = ev {
                    if k.kind != KeyEventKind::Press {
                        continue;
                    }
                    if k.code == KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL) {
                        return Ok(());
                    }
                    if self.key(k.code) {
                        return Ok(());
                    }
                    last = Instant::now() - Duration::from_secs(5);
                }
            }
        }
    }

    fn params(&self, slow: bool) -> Params {
        Params { show_dead: self.show_dead, last_event: self.last_event, last_talk: self.last_talk, view: self.view, selected: self.selected_id(), slow, screen: self.screen() }
    }

    /// Synchronous refresh (headless snapshots only).
    fn refresh(&mut self) {
        let f = fetch(&self.c, &self.params(true));
        self.apply(f);
    }

    fn apply(&mut self, f: Fetched) {
        match f.status {
            Some(Ok(s)) => {
                self.status = s;
                self.error = None;
            }
            Some(Err(e)) => {
                self.error = Some(e);
                return;
            }
            None => {}
        }
        if let Some(a) = f.agents {
            self.agents = a["agents"].as_array().cloned().unwrap_or_default();
            self.track_moves();
        }
        if let Some(e) = f.events {
            for ev in e["events"].as_array().cloned().unwrap_or_default() {
                let id = ev["id"].as_u64().unwrap_or(0);
                if id > self.last_event {
                    self.last_event = id;
                    self.events.push(ev);
                }
            }
            if self.events.len() > 500 {
                self.events.drain(..self.events.len() - 500);
            }
        }
        if let Some(e) = f.talk {
            for ev in e["events"].as_array().cloned().unwrap_or_default() {
                let id = ev["id"].as_u64().unwrap_or(0);
                if id > self.last_talk {
                    self.last_talk = id;
                    self.talk.push(ev);
                }
            }
            if self.talk.len() > 3000 {
                self.talk.drain(..self.talk.len() - 3000);
            }
        }
        if let Some(r) = f.products {
            self.products = r["products"].as_array().cloned().unwrap_or_default();
        }
        if let Some(r) = f.shops {
            self.shops = r;
        }
        if let Some(r) = f.research {
            self.research = r;
        }
        if let Some(r) = f.civic {
            self.civic = r;
        }
        if let Some(r) = f.families {
            self.families = r["families"].as_array().cloned().unwrap_or_default();
        }
        // View-specific data only if the user is still on that view.
        if let Some((id, v)) = f.inside {
            if self.screen() == Screen::Inside(id) {
                self.inside = v;
            }
        }
        if let Some(e) = f.election {
            self.election = e;
        }
        if f.view == Some(self.view) && f.screen == Some(self.screen()) {
            if let Some(r) = f.view_events {
                self.view_events = r["events"].as_array().cloned().unwrap_or_default();
            }
        }
        if let Some(r) = f.market {
            self.market = r;
        }
        if let Some(r) = f.wealth {
            self.wealth = r;
        }
        if let Some(r) = f.ventures {
            self.ventures = r;
        }
        if let Some(r) = f.growth {
            self.growth = r;
        }
        if let Some(r) = f.transit {
            self.transit = r;
        }
        if let Some(r) = f.bank {
            self.bank = r;
        }
        if let Some(r) = f.businesses {
            self.businesses = r["businesses"].as_array().cloned().unwrap_or_default();
        }
        if let Some(p) = f.places {
            self.places = p["places"].as_array().cloned().unwrap_or_default();
        }
        if let Some((id, d)) = f.detail {
            if self.selected_id() == Some(id) {
                self.detail = d;
            }
        }
    }

    fn selected_id(&self) -> Option<u64> {
        let i = self.table.selected()?;
        self.agents.get(i)?["id"].as_u64()
    }

    fn select_agent(&mut self, id: u64) {
        if let Some(i) = self.agents.iter().position(|a| a["id"].as_u64() == Some(id)) {
            self.table.select(Some(i));
            self.focus = Focus::Agent;
        }
    }

    fn click(&mut self, x: u16, y: u16) {
        if self.mode != Mode::Normal {
            return;
        }
        let hit = |r: &Rect| x >= r.x && x < r.x + r.width && y >= r.y && y < r.y + r.height;
        match self.screen() {
            Screen::Map => {
                if let Some((_, id)) = self.tile_rects.iter().find(|(r, _)| hit(r)) {
                    let id = *id;
                    if id == u64::MAX {
                        return;
                    }
                    if id == self.sel_place {
                        self.enter_place(id);
                    } else {
                        self.sel_place = id;
                    }
                }
                return;
            }
            Screen::Inside(_) => {
                if let Some((_, id)) = self.place_agent_rects.iter().find(|(r, _)| hit(r)) {
                    let id = *id;
                    let people = self.room_people();
                    if let Some(i) = people.iter().position(|a| a["id"].as_u64() == Some(id)) {
                        if self.inside_sel == i && self.inside_focus == 0 {
                            self.open_person(id);
                        } else {
                            self.inside_sel = i;
                            self.inside_focus = 0;
                            self.select_agent(id);
                        }
                    }
                }
                return;
            }
            Screen::Catalog => {
                if let Some((_, id)) = self.place_agent_rects.iter().find(|(r, _)| hit(r)) {
                    let id = *id;
                    let list = self.catalog_list();
                    if let Some(i) = list.iter().position(|k| self.agents[*k]["id"].as_u64() == Some(id)) {
                        if i == self.cat_sel {
                            self.open_person(id);
                        } else {
                            self.cat_sel = i;
                            self.select_agent(id);
                        }
                    }
                }
                return;
            }
            Screen::Board => {}
            _ => return,
        }
        if let Some((_, id)) = self.place_agent_rects.iter().find(|(r, _)| hit(r)) {
            let id = *id;
            self.select_agent(id);
            return;
        }
        let b = self.beings_area;
        if self.view == View::Beings && hit(&b) && y >= b.y + 2 {
            let i = (y - b.y - 2) as usize + self.table.offset();
            if i < self.agents.len() {
                self.table.select(Some(i));
                self.focus = Focus::Agent;
            }
        }
    }

    fn act(&mut self, path: &str, body: Value, ok_msg: &str) {
        let msg = match self.c.post(path, body) {
            Ok(r) if r["ok"].as_bool() == Some(true) => ok_msg.to_string(),
            Ok(r) => format!("✗ {}", r["error"].as_str().unwrap_or("failed")),
            Err(e) => format!("✗ {e}"),
        };
        self.flash = Some((msg, Instant::now()));
    }

    /// Returns true to quit.
    fn key(&mut self, code: KeyCode) -> bool {
        match &mut self.mode {
            Mode::Whisper(buf) => {
                match code {
                    KeyCode::Esc => self.mode = Mode::Normal,
                    KeyCode::Enter => {
                        let msg = buf.clone();
                        self.mode = Mode::Normal;
                        if !msg.trim().is_empty() {
                            let id = self.selected_id();
                            self.act("/whisper", json!({"agent_id": id, "message": msg}), "🗣  Your voice echoes in their mind…");
                        }
                    }
                    KeyCode::Backspace => {
                        buf.pop();
                    }
                    KeyCode::Char(ch) => buf.push(ch),
                    _ => {}
                }
                return false;
            }
            Mode::ConfirmSmite => {
                if code == KeyCode::Char('y') {
                    if let Some(id) = self.selected_id() {
                        self.act(&format!("/smite/{id}"), json!({}), "⚡ Struck down.");
                    }
                }
                self.mode = Mode::Normal;
                return false;
            }
            Mode::Help => {
                self.mode = Mode::Normal;
                return false;
            }
            Mode::Normal => {}
        }
        if self.cat_typing {
            match code {
                KeyCode::Esc | KeyCode::Enter => self.cat_typing = false,
                KeyCode::Backspace => {
                    self.cat_filter.pop();
                }
                KeyCode::Char(c) => {
                    self.cat_filter.push(c);
                    self.cat_sel = 0;
                }
                _ => {}
            }
            return false;
        }
        if self.screen_key(code) {
            return false;
        }
        if self.screen() == Screen::Board && self.view == View::Ventures && self.ventures_key(code) {
            return false;
        }
        if self.screen() == Screen::Board && self.view == View::Wealth && self.wealth_key(code) {
            return false;
        }
        match code {
            KeyCode::PageDown => {
                self.page_scroll = self.page_scroll.saturating_add(15);
                return false;
            }
            KeyCode::PageUp => {
                self.page_scroll = self.page_scroll.saturating_sub(15);
                return false;
            }
            KeyCode::Home => {
                self.page_scroll = 0;
                return false;
            }
            _ => {}
        }
        let n = self.agents.len();
        match code {
            KeyCode::Char('q') => return true,
            KeyCode::Esc | KeyCode::Backspace => self.back(),
            KeyCode::Char('1') => self.goto(Screen::Map),
            KeyCode::Char('2') | KeyCode::Char('c') => self.goto(Screen::Catalog),
            KeyCode::Char('e') => self.goto(Screen::Election),
            KeyCode::Char(c @ '3'..='9') => self.board(VIEWS[(c as u8 - b'1') as usize].0),
            KeyCode::Char('0') => self.board(View::Stocks),
            KeyCode::Char('t') => self.board(View::Transit),
            KeyCode::Char('$') => self.board(View::Wealth),
            KeyCode::Char('V') => self.board(View::Ventures),
            KeyCode::Char('v') => {
                let i = VIEWS.iter().position(|v| v.0 == self.view).unwrap_or(1).max(1);
                let next = if i + 1 >= VIEWS.len() { 2 } else { i + 1 }.max(2);
                self.board(VIEWS[next].0);
            }
            KeyCode::Char('S') if self.view == View::Civic => self.sell_selected(),
            KeyCode::Down | KeyCode::Char('j') if n > 0 && self.screen() == Screen::Board => {
                self.table.select(Some((self.table.selected().unwrap_or(0) + 1) % n));
                self.focus = Focus::Agent;
            }
            KeyCode::Up | KeyCode::Char('k') if n > 0 && self.screen() == Screen::Board => {
                self.table.select(Some((self.table.selected().unwrap_or(0) + n - 1) % n));
                self.focus = Focus::Agent;
            }
            KeyCode::Char('s') => self.act("/spawn", json!({}), "✨ A new soul is born (fate chose its mind)."),
            KeyCode::Char('m') => self.act("/spawn", json!({"gender": "male"}), "✨ A man is created."),
            KeyCode::Char('f') => self.act("/spawn", json!({"gender": "female"}), "✨ A woman is created."),
            KeyCode::Char('O') => self.act("/spawn", json!({"tier": "opus", "capability": "high"}), "🌟 You forged a rare Opus mind."),
            KeyCode::Char('w') => self.mode = Mode::Whisper(String::new()),
            KeyCode::Char('x') => self.mode = Mode::ConfirmSmite,
            KeyCode::Char('b') => {
                if let Some(id) = self.selected_id() {
                    self.act(&format!("/bless/{id}"), json!({}), "🙏 Blessed.");
                }
            }
            KeyCode::Char('p') => {
                if self.status["paused"].as_bool() == Some(true) {
                    self.act("/resume", json!({}), "☀  Time flows again.");
                } else {
                    self.act("/pause", json!({}), "🌙 Eden sleeps. No tokens are used.");
                }
            }
            KeyCode::Char('d') => self.show_dead = !self.show_dead,
            KeyCode::Tab => {
                self.feed = match self.feed {
                    Feed::All => Feed::Talk,
                    Feed::Talk => Feed::Life,
                    Feed::Life => Feed::Raw,
                    Feed::Raw => Feed::All,
                }
            }
            KeyCode::Char('?') => self.mode = Mode::Help,
            _ => {}
        }
        false
    }

    /// Keys that mean something on the current screen. True if handled.
    fn screen_key(&mut self, code: KeyCode) -> bool {
        match self.screen() {
            Screen::Map => match code {
                KeyCode::Right | KeyCode::Char('l') => self.map_nav(1, 0),
                KeyCode::Left | KeyCode::Char('h') => self.map_nav(-1, 0),
                KeyCode::Down | KeyCode::Char('j') => self.map_nav(0, 1),
                KeyCode::Up | KeyCode::Char('k') => self.map_nav(0, -1),
                KeyCode::Char('g') => self.cam.cycle(),
                KeyCode::Char(',') if self.cam.on => self.cam.rotate(-std::f32::consts::FRAC_PI_8),
                KeyCode::Char('.') if self.cam.on => self.cam.rotate(std::f32::consts::FRAC_PI_8),
                KeyCode::Char('+') | KeyCode::Char('=') if self.cam.on => self.cam.zoom(0.8),
                KeyCode::Char('-') if self.cam.on => self.cam.zoom(1.25),
                KeyCode::PageUp if self.cam.on => self.cam.tilt(0.12),
                KeyCode::PageDown if self.cam.on => self.cam.tilt(-0.12),
                KeyCode::Char('o') if self.cam.on => self.cam.orbit = !self.cam.orbit,
                KeyCode::Char('r') if self.cam.on => self.cam.reset(),
                KeyCode::Char('n') if self.cam.on => self.cam.mini = !self.cam.mini,
                KeyCode::Enter => self.enter_place(self.sel_place),
                KeyCode::Char('S') => self.sell_selected(),
                KeyCode::Char('v') => self.map_overlay += 1,
                KeyCode::Char('T') => self.show_transit = !self.show_transit,
                _ => return false,
            },
            Screen::Inside(_) => {
                let people = self.room_people();
                match code {
                    KeyCode::Tab => {
                        self.inside_tab += 1;
                        self.panel_sel = 0;
                        self.panel_scroll = 0;
                        self.inside_focus = 1;
                    }
                    KeyCode::Left | KeyCode::Char('h') => self.inside_focus = 0,
                    KeyCode::Right | KeyCode::Char('l') => self.inside_focus = 1,
                    KeyCode::Down | KeyCode::Char('j') | KeyCode::Up | KeyCode::Char('k') => {
                        let down = matches!(code, KeyCode::Down | KeyCode::Char('j'));
                        if self.inside_focus == 0 {
                            if !people.is_empty() {
                                self.inside_sel = if down { (self.inside_sel + 1).min(people.len() - 1) } else { self.inside_sel.saturating_sub(1) };
                                if let Some(id) = people[self.inside_sel]["id"].as_u64() {
                                    self.select_agent(id);
                                }
                            }
                        } else if !self.panel_ids.is_empty() {
                            self.panel_sel = if down { (self.panel_sel + 1).min(self.panel_ids.len() - 1) } else { self.panel_sel.saturating_sub(1) };
                            // Keep the selected row of long panels in view.
                            self.panel_scroll = self.panel_sel.saturating_sub(8);
                        } else {
                            self.panel_scroll = if down { self.panel_scroll + 1 } else { self.panel_scroll.saturating_sub(1) };
                        }
                    }
                    KeyCode::PageDown => self.panel_scroll += 10,
                    KeyCode::PageUp => self.panel_scroll = self.panel_scroll.saturating_sub(10),
                    KeyCode::Enter => {
                        let id = if self.inside_focus == 0 { people.get(self.inside_sel).and_then(|a| a["id"].as_u64()) } else { self.panel_ids.get(self.panel_sel).copied() };
                        if let Some(id) = id {
                            self.open_person(id);
                        }
                    }
                    KeyCode::Char('H') if self.inside["role"] == "school" => {
                        let msg = match self.c.post("/school/hire", json!({})) {
                            Ok(r) if r["ok"].as_bool() == Some(true) => format!("👩‍🏫 {}", r["result"].as_str().unwrap_or("")),
                            Ok(r) => format!("✗ {}", r["error"].as_str().unwrap_or("failed")),
                            Err(e) => format!("✗ {e}"),
                        };
                        self.flash = Some((msg, Instant::now()));
                    }
                    KeyCode::Char('S') => self.sell_selected(),
                    _ => return false,
                }
            }
            Screen::Catalog => {
                let list = self.catalog_list();
                let cols = self.catalog_cols();
                let mv = |i: usize, d: i64| -> usize { (i as i64 + d).clamp(0, list.len().saturating_sub(1) as i64) as usize };
                match code {
                    KeyCode::Char('/') => self.cat_typing = true,
                    KeyCode::Char('o') => self.cat_sort += 1,
                    KeyCode::Right | KeyCode::Char('l') => self.cat_sel = mv(self.cat_sel, 1),
                    KeyCode::Left | KeyCode::Char('h') => self.cat_sel = mv(self.cat_sel, -1),
                    KeyCode::Down | KeyCode::Char('j') => self.cat_sel = mv(self.cat_sel, cols as i64),
                    KeyCode::Up | KeyCode::Char('k') => self.cat_sel = mv(self.cat_sel, -(cols as i64)),
                    KeyCode::Enter => {
                        if let Some(id) = list.get(self.cat_sel).and_then(|i| self.agents[*i]["id"].as_u64()) {
                            self.open_person(id);
                        }
                        return true;
                    }
                    KeyCode::Esc if !self.cat_filter.is_empty() => self.cat_filter.clear(),
                    _ => return false,
                }
                if let Some(id) = list.get(self.cat_sel).and_then(|i| self.agents[*i]["id"].as_u64()) {
                    self.select_agent(id);
                }
            }
            _ => return false,
        }
        true
    }

    /// Arrow keys on the map: in 3D they follow the screen, however the view is turned.
    fn map_nav(&mut self, dx: i32, dy: i32) {
        let (dx, dy) = if self.cam.on { self.cam.screen_dir(dx, dy) } else { (dx, dy) };
        self.map_move(dx, dy);
    }

    fn screen(&self) -> Screen {
        *self.stack.last().unwrap_or(&Screen::Map)
    }

    /// Mouse wheel: scroll whatever is on screen.
    fn wheel(&mut self, down: bool, col: u16) {
        match self.screen() {
            Screen::Inside(_) => self.panel_scroll = if down { self.panel_scroll + 3 } else { self.panel_scroll.saturating_sub(3) },
            Screen::Map if self.cam.on => self.cam.zoom(if down { 1.12 } else { 0.89 }),
            Screen::Map => self.map_scroll = if down { self.map_scroll.saturating_add(2) } else { self.map_scroll.saturating_sub(2) },
            // Over the detail panel the wheel scrolls it; over the list it picks a venture.
            Screen::Board if self.view == View::Ventures && col >= self.venture_detail_x => {
                self.page_scroll = if down { self.page_scroll.saturating_add(3) } else { self.page_scroll.saturating_sub(3) };
            }
            Screen::Board if self.view == View::Ventures => {
                let n = self.ventures["ventures"].as_array().map(|a| a.len()).unwrap_or(0);
                let old = self.venture_sel;
                self.venture_sel = if down { (self.venture_sel + 1).min(n.saturating_sub(1)) } else { self.venture_sel.saturating_sub(1) };
                if self.venture_sel != old {
                    self.page_scroll = 0;
                }
            }
            Screen::Board if self.view == View::Wealth => {
                let n = self.wealth["people"].as_array().map(|a| a.len()).unwrap_or(0);
                self.wealth_sel = if down { (self.wealth_sel + 3).min(n.saturating_sub(1)) } else { self.wealth_sel.saturating_sub(3) };
            }
            _ => self.page_scroll = if down { self.page_scroll.saturating_add(3) } else { self.page_scroll.saturating_sub(3) },
        }
    }

    /// How far down to scroll a panel of `n` lines.
    fn sc(&self, n: usize) -> u16 {
        self.page_scroll.min(n.saturating_sub(1) as u16)
    }

    fn goto(&mut self, s: Screen) {
        self.page_scroll = 0;
        self.stack = vec![Screen::Map];
        if s != Screen::Map {
            self.stack.push(s);
        }
        if s != Screen::Board {
            self.view = View::Town;
        }
    }

    fn board(&mut self, v: View) {
        self.page_scroll = 0;
        self.view = v;
        self.goto(Screen::Board);
        self.view = v;
        self.focus = Focus::Agent;
    }

    fn back(&mut self) {
        if self.stack.len() > 1 {
            self.stack.pop();
        }
    }

    fn open_person(&mut self, id: u64) {
        self.select_agent(id);
        self.page_scroll = 0;
        if !matches!(self.screen(), Screen::Person(_)) {
            self.stack.push(Screen::Person(id));
        } else {
            *self.stack.last_mut().unwrap() = Screen::Person(id);
        }
    }

    fn enter_place(&mut self, id: u64) {
        self.sel_place = id;
        self.inside = Value::Null;
        self.inside_sel = 0;
        self.inside_tab = 0;
        self.inside_focus = 0;
        self.panel_sel = 0;
        self.panel_scroll = 0;
        self.stack.retain(|s| *s == Screen::Map);
        self.stack.push(Screen::Inside(id));
    }

    fn sell_selected(&mut self) {
        let id = self.sel_place;
        let name = self.places.iter().find(|p| p["id"].as_u64() == Some(id)).and_then(|p| p["name"].as_str()).unwrap_or("").to_string();
        let msg = match self.c.post(&format!("/sell/{id}"), json!({})) {
            Ok(r) if r["ok"].as_bool() == Some(true) => format!("🏷  {name}: {}", r["result"].as_str().unwrap_or("")),
            Ok(r) => format!("✗ {}", r["error"].as_str().unwrap_or("failed")),
            Err(e) => format!("✗ {e}"),
        };
        self.flash = Some((msg, Instant::now()));
    }

    fn draw(&mut self, f: &mut Frame) {
        self.last_area = f.area();
        let scr = self.screen();
        if scr == Screen::Board {
            return self.draw_board(f);
        }
        let outer = Layout::vertical([Constraint::Length(1), Constraint::Length(1), Constraint::Min(5), Constraint::Length(1)]).split(f.area());
        self.draw_topbar(f, outer[0]);
        self.draw_crumbs(f, outer[1]);
        self.tile_rects.clear();
        self.place_agent_rects.clear();
        match scr {
            Screen::Map => self.draw_map(f, outer[2]),
            Screen::Inside(_) => self.draw_inside(f, outer[2]),
            Screen::Catalog => self.draw_catalog(f, outer[2]),
            Screen::Person(id) => self.draw_person(f, outer[2], id),
            _ => self.draw_election(f, outer[2]),
        }
        self.draw_hint(f, outer[3]);
        self.draw_modal(f);
    }

    fn draw_topbar(&self, f: &mut Frame, r: Rect) {
        if let Some(e) = &self.error {
            return f.render_widget(Paragraph::new(Span::styled(format!(" ✗ {e}"), Style::new().red())), r);
        }
        let s = &self.status;
        let c = &self.civic;
        let year = s["year"].as_f64().unwrap_or(0.0);
        let hour = (year * 365.0 * 24.0) % 24.0;
        let wet = s["rainy"].as_bool() == Some(true);
        let season = s["season"].as_str().unwrap_or("");
        let sky = match (wet, season, (6.5..20.0).contains(&hour)) {
            (true, "winter", _) => "❄ snow",
            (true, _, _) => "🌧 rain",
            (false, _, true) => "☀ clear",
            _ => "🌙 night",
        };
        let sky = format!("{sky} · {season}");
        let paused = s["paused"].as_bool() == Some(true);
        let fest = s["next_festival"]["name"].as_str().map(|n| format!("  🎉 {n} in {:.0}d", ((s["next_festival"]["year"].as_f64().unwrap_or(0.0) - year) * 365.0).max(0.0))).unwrap_or_default();
        f.render_widget(
            Paragraph::new(Line::from(vec![
                Span::styled(" EDEN ", Style::new().bold().black().on_yellow()),
                Span::raw(format!(" y{year:.2} {} {:02}:{:02} {sky} ", s["weekday"].as_str().unwrap_or(""), hour as u32, ((hour.fract()) * 60.0) as u32)),
                if paused { Span::styled("ASLEEP ", Style::new().blue().bold()) } else { Span::styled("LIVING ", Style::new().green().bold()) },
                Span::raw(format!("· 👥 {} souls · ", s["population"]["alive"])),
                match s["river"]["state"].as_str() {
                    Some(_) if s["river"]["ice"]["frozen"].as_bool() == Some(true) => Span::styled(format!("🧊 Danube frozen{} · ", match s["river"]["ice"]["skaters"].as_u64().unwrap_or(0) { 0 => String::new(), k => format!(" ⛸ {k}") }), Style::default().fg(Color::Rgb(200, 230, 250))),
                    Some("foul") => Span::styled(format!("🌊 Danube foul {:.0}% · ", s["river"]["pollution"].as_f64().unwrap_or(0.0) * 100.0), Style::default().fg(Color::Rgb(200, 150, 70))),
                    Some("murky") => Span::styled("🌊 Danube murky · ", Style::default().fg(Color::Rgb(230, 200, 70))),
                    Some(_) => Span::styled("🌊 Danube clear · ", Style::default().fg(Color::Rgb(120, 180, 255))),
                    None => Span::raw(""),
                },
                {
                    let aqi = s["air"]["aqi"].as_f64().unwrap_or(0.0);
                    let col = if aqi <= 50.0 { Color::Rgb(120, 210, 120) } else if aqi <= 100.0 { Color::Rgb(230, 210, 80) } else if aqi <= 150.0 { Color::Rgb(255, 150, 60) } else { Color::Rgb(240, 80, 80) };
                    if aqi > 0.0 { Span::styled(format!("🌫 AQI {aqi:.0} · "), Style::default().fg(col)) } else { Span::raw("") }
                },
                Span::styled(format!("🏛 {} ({:.0}%) ", c["mayor"].as_str().unwrap_or("no mayor"), c["approval"].as_f64().unwrap_or(0.0) * 100.0), Style::new().light_yellow()),
                Span::styled(format!("· 💰 {} ", inside::money(s["treasury"].as_f64().unwrap_or(0.0))), Style::new().light_green()),
                Span::styled(fest, Style::new().fg(Color::Rgb(255, 170, 200))),
                Span::styled(format!("  · 🧠 {}/{} calls/h", s["llm"]["calls_last_hour"], s["llm"]["per_hour_cap"]), Style::new().dark_gray()),
            ])),
            r,
        );
    }

    fn draw_crumbs(&self, f: &mut Frame, r: Rect) {
        let scr = self.screen();
        let tab = |k: &str, n: &str, on: bool| Span::styled(format!(" {k} {n} "), if on { Style::new().black().on_yellow().bold() } else { Style::new().gray() });
        let mut sp = vec![
            tab("1", "🗺 Map", matches!(scr, Screen::Map | Screen::Inside(_))),
            tab("2", "👥 People", matches!(scr, Screen::Catalog | Screen::Person(_))),
            tab("e", "🗳 Election", scr == Screen::Election),
            Span::styled("  boards: 3-9 0 t", Style::new().dark_gray()),
            Span::raw("   "),
        ];
        let mut path: Vec<String> = Vec::new();
        for s in &self.stack {
            match s {
                Screen::Inside(id) => path.push(self.places.iter().find(|p| p["id"].as_u64() == Some(*id)).and_then(|p| p["name"].as_str()).unwrap_or("building").to_string()),
                Screen::Person(id) => path.push(self.agents.iter().find(|a| a["id"].as_u64() == Some(*id)).and_then(|a| a["name"].as_str()).unwrap_or("someone").to_string()),
                _ => {}
            }
        }
        if !path.is_empty() {
            sp.push(Span::styled(format!("📍 Eden › {}", path.join(" › ")), Style::new().fg(Color::LightCyan).bold()));
        }
        f.render_widget(Paragraph::new(Line::from(sp)), r);
    }

    fn draw_hint(&self, f: &mut Frame, r: Rect) {
        if let Some((m, t)) = &self.flash {
            if t.elapsed() < Duration::from_secs(5) {
                return f.render_widget(Paragraph::new(Line::from(m.clone()).yellow()), r);
            }
        }
        let help = match self.screen() {
            Screen::Map if self.cam.plan => " ←→↑↓/click select · Enter go inside · +/- or wheel zoom · n mini map · g 3D city · v overlay · T transit · S sell · c people · s/m/f spawn · ? help · q quit",
            Screen::Map if self.cam.on => " ←→↑↓/click select · Enter go inside · drag or , . turn · PgUp/PgDn tilt · +/- or wheel zoom · o orbit · r reset · n mini map · g classic map · v overlay · T transit · ? help · q quit",
            Screen::Map => " ←→↑↓/click move · Enter go inside · T transit lines · S sell · c people · e election · s/m/f spawn · p pause · ? help · q quit",
            Screen::Inside(_) => {
                if self.inside["role"] == "school" {
                    " ↑↓ select · ←→ room/panel · Tab section · Enter open person · H hire a teacher · Esc leave · q quit"
                } else {
                    " ↑↓ select · ←→ room/panel · Tab section · Enter open person · PgUp/PgDn scroll · S sell · w whisper · b bless · Esc leave"
                }
            }
            Screen::Catalog => " ←→↑↓ move · Enter open · / search · o sort · d dead · w whisper · b bless · Esc back",
            Screen::Person(_) => " w whisper · b bless · x smite · Esc back · q quit",
            _ => " Esc back · 1 map · 2 people · q quit",
        };
        f.render_widget(Paragraph::new(Line::from(help).dark_gray()), r);
    }

    fn draw_board(&mut self, f: &mut Frame) {
        let outer = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(4), Constraint::Length(1), Constraint::Min(10), Constraint::Length(1)])
            .split(f.area());
        self.draw_header(f, outer[0]);
        self.draw_tabs(f, outer[1]);
        let outer = [outer[0], outer[2], outer[3]];
        self.tile_rects.clear();
        self.place_agent_rects.clear();
        if !matches!(self.view, View::Town | View::Beings) {
            let o = Layout::vertical([Constraint::Length(1), Constraint::Length(1), Constraint::Min(10), Constraint::Length(1)]).split(f.area());
            self.draw_topbar(f, o[0]);
            self.draw_tabs(f, o[1]);
            self.draw_board_screen(f, o[2]);
            self.draw_hint(f, o[3]);
            self.draw_modal(f);
            return;
        }
        // Wide terminals: map+feed left, detail right. Narrow: map across the
        // top, detail and feed side by side underneath.
        let (main, feed, side) = if f.area().width >= 130 {
            let body = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
                .split(outer[1]);
            let left = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Percentage(62), Constraint::Percentage(38)])
                .split(body[0]);
            (left[0], left[1], body[1])
        } else {
            let rows = Layout::default()
                .direction(Direction::Vertical)
                .constraints([Constraint::Percentage(52), Constraint::Percentage(48)])
                .split(outer[1]);
            let bottom = Layout::default()
                .direction(Direction::Horizontal)
                .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
                .split(rows[1]);
            (rows[0], bottom[1], bottom[0])
        };
        match self.view {
            View::Town => self.draw_town(f, main),
            _ => self.draw_agents(f, main),
        }
        self.draw_feed(f, feed);
        match self.focus {
            Focus::Place => self.draw_place(f, side),
            Focus::Agent => self.draw_detail(f, side),
        }
        self.draw_footer(f, outer[2]);
        self.draw_modal(f);
    }

    fn draw_modal(&self, f: &mut Frame) {
        match &self.mode {
            Mode::Whisper(buf) => {
                let who = self.agents.get(self.table.selected().unwrap_or(0)).and_then(|a| a["name"].as_str()).unwrap_or("someone").to_string();
                let r = centered(f.area(), 70, 5);
                f.render_widget(Clear, r);
                f.render_widget(
                    Paragraph::new(format!("{buf}█")).block(Block::bordered().title(format!(" Speak to {who} (Enter send, Esc cancel) ")).border_style(Style::new().yellow())),
                    r,
                );
            }
            Mode::ConfirmSmite => {
                let r = centered(f.area(), 50, 3);
                f.render_widget(Clear, r);
                f.render_widget(Paragraph::new("Strike this being down? (y/N)").block(Block::bordered().border_style(Style::new().red())), r);
            }
            Mode::Help => {
                let r = centered(f.area(), 78, 34);
                f.render_widget(Clear, r);
                let t = "MAP (1)     arrows/click move between buildings · Enter / click again: go inside\n\
                         \x20           T: show / hide the transit lines legend on the map\n\
                         \x20           3D city: drag or , . turn · PgUp/PgDn tilt · +/- or wheel zoom\n\
                         \x20           o orbit · r reset · n mini map · g: 2D plan → 3D city → classic map\n\
                         INSIDE      you are invisible · ↑↓ people · ←→ room/panel · Tab panel section\n\
                         \x20           Enter open person · PgUp/PgDn scroll · Esc leave the building\n\
                         \x20           company: Books (profit & loss), People & pay, Shares\n\
                         \x20           school: Teachers, Report cards, Nursery · H hire a teacher\n\
                         \x20           Town Hall: the campaign, council and laws\n\
                         PEOPLE (2/c) catalog with portraits · / search · o sort · Enter dossier\n\
                         ELECTION (e) candidates, polls, campaign trail, past mayors\n\
                         BOARDS      3 Love · 4 Town Hall · 5 Economy · 6 Family · 7 Calendar\n\
                         \x20           8 Bank · 9 Politics · 0 Stocks · t Transit · $ Wealth\n\
                         \x20           V Ventures: every venture, its money, staff, product, ideas\n\
                         SCROLL      mouse wheel or PgUp/PgDn · Home back to the top\n\
                         Esc         go back one screen   ·   q  close the TUI\n\n\
                         S           sell the selected shop / company\n\
                         s / m / f   create a being / a man / a woman · O forge an Opus mind\n\
                         w           whisper to the selected being (uses tokens)\n\
                         b / x       bless (heal, joy, +$500) / smite\n\
                         p           pause / resume time (paused = asleep, 0 tokens)\n\
                         d           show / hide the dead\n\n\
                         The world keeps living when the TUI is closed.\n\
                         Stop it with `playground stop` or Ctrl-C on the server.";
                f.render_widget(Paragraph::new(t).block(Block::bordered().title(" God's controls ")), r);
            }
            Mode::Normal => {}
        }
    }

    fn draw_header(&self, f: &mut Frame, r: Rect) {
        let s = &self.status;
        let line = if let Some(e) = &self.error {
            Line::from(Span::styled(e.clone(), Style::new().red()))
        } else {
            let paused = s["paused"].as_bool() == Some(true);
            let top = Line::from(vec![
                Span::styled(" EDEN ", Style::new().bold().black().on_yellow()),
                Span::raw(format!("  year {:.2}  ", s["year"].as_f64().unwrap_or(0.0))),
                if paused { Span::styled("🌙 ASLEEP ", Style::new().blue().bold()) } else { Span::styled("☀ LIVING ", Style::new().green().bold()) },
                Span::raw(format!(
                    " souls {} (+{} asleep, {} dead)  ",
                    s["population"]["alive"], s["population"]["asleep"], s["population"]["dead"]
                )),
                Span::styled(format!("haiku {} ", s["tiers"]["haiku"]), Style::new().cyan()),
                Span::styled(format!("sonnet {} ", s["tiers"]["sonnet"]), Style::new().magenta()),
                Span::styled(format!("opus {}  ", s["tiers"]["opus"]), Style::new().yellow().bold()),
            ]);
            let second = Line::from(vec![Span::raw(format!(
 "♥ {} married {} dating  ⚙ {} biz  🔬 {} projects {} discoveries  🧠 {} brain · {} thinking · {}/{} calls/h · {} tok",
                    s["couples"]["married"], s["couples"]["dating_or_engaged"], s["businesses_open"], s["research"]["active"], s["research"]["discoveries"], s["brain"].as_str().unwrap_or(""),
                    s["llm"]["in_flight"], s["llm"]["calls_last_hour"], s["llm"]["per_hour_cap"], s["llm"]["tokens_used"]
                )).dark_gray()]);
            let c = &self.civic;
            let fest = s["next_festival"]["name"].as_str().map(|n| {
                let days = ((s["next_festival"]["year"].as_f64().unwrap_or(0.0) - s["year"].as_f64().unwrap_or(0.0)) * 365.0).max(0.0);
                format!("🎉 {n} in {days:.0}d")
            }).unwrap_or_default();
            let third = Line::from(vec![
                Span::styled(format!(" 📅 {} ", s["weekday"].as_str().unwrap_or("")), if s["weekend"].as_bool() == Some(true) { Style::new().black().on_light_green() } else { Style::new().black().on_gray() }),
                Span::raw("  "),
                Span::styled(format!("🏛 Mayor {} ", c["mayor"].as_str().unwrap_or("— none yet")), Style::new().light_yellow()),
                Span::raw(format!("({} · approval {:.0}%)  ", c["policy_label"].as_str().unwrap_or("no policy"), c["approval"].as_f64().unwrap_or(0.0) * 100.0)),
                Span::styled(format!("💰 treasury ${:.0}  ", s["treasury"].as_f64().unwrap_or(0.0)), Style::new().light_green()),
                Span::styled(format!("{fest}  "), Style::new().fg(Color::Rgb(255, 170, 200))),
                Span::raw(format!("🍽 {} restaurants  🤰 {}", s["restaurants"], s["pregnant"])),
            ]);
            return f.render_widget(Paragraph::new(vec![top, second, third]).block(Block::default().borders(Borders::BOTTOM)), r);
        };
        f.render_widget(Paragraph::new(line).block(Block::default().borders(Borders::BOTTOM)), r);
    }

    fn draw_town(&mut self, f: &mut Frame, r: Rect) {
        let title = if r.width >= 90 { " Eden — town map (click a place · ←→↑↓ move · Enter enter · v list view) " } else { " Town map (click · arrows · v list) " };
        let block = Block::bordered().title(title);
        let inner = block.inner(r);
        f.render_widget(block, r);
        if self.places.is_empty() {
            return;
        }
        let tw: u16 = if inner.width >= 96 { 24 } else { 19 };
        let cols = (inner.width / tw).max(1) as usize;
        let tw = inner.width / cols as u16;
        let rows = self.places.len().div_ceil(cols);
        let th = (inner.height / rows.max(1) as u16).clamp(3, 8);
        // Scroll so the selected place's row stays visible.
        let visible = (inner.height / th).max(1) as usize;
        let sel_i = self.places.iter().position(|p| p["id"].as_u64() == Some(self.sel_place)).unwrap_or(0);
        let first_row = (sel_i / cols).saturating_sub(visible - 1).min(rows.saturating_sub(visible));
        if rows > visible {
            let hint = format!(" rows {}-{} of {} ", first_row + 1, (first_row + visible).min(rows), rows);
            let hr = Rect { x: r.x + r.width.saturating_sub(hint.len() as u16 + 2), y: r.y + r.height - 1, width: hint.len() as u16, height: 1 };
            f.render_widget(Paragraph::new(hint).dark_gray(), hr);
        }
        for (i, p) in self.places.iter().enumerate() {
            let row = i / cols;
            if row < first_row {
                continue;
            }
            let (cx, cy) = ((i % cols) as u16, (row - first_row) as u16);
            let rect = Rect { x: inner.x + cx * tw, y: inner.y + cy * th, width: tw, height: th };
            if rect.y + rect.height > inner.y + inner.height {
                break;
            }
            let id = p["id"].as_u64().unwrap_or(0);
            let kind = p["kind"].as_str().unwrap_or("");
            let here = p["here"].as_array().cloned().unwrap_or_default();
            let selected = id == self.sel_place && self.focus == Focus::Place;
            let color = kind_color(kind);
            let border = if selected { Style::new().fg(Color::Yellow).bold() } else { Style::new().fg(color) };
            let title = format!("{} {}", kind_icon(kind), p["name"].as_str().unwrap_or(""));
            let count = if kind == "cemetery" { format!(" ✝{} ", p["graves"]) } else { format!(" {} ", here.len()) };
            let cap = th.saturating_sub(2) as usize;
            let mut lines: Vec<Line> = here
                .iter()
                .take(cap)
                .map(|a| {
                    let first = a["name"].as_str().unwrap_or("").split(' ').next().unwrap_or("").to_string();
                    Line::from(vec![
                        Span::raw(activity_icon(a["activity"].as_str().unwrap_or(""), a["status"].as_str().unwrap_or(""), a["busy"].as_bool() == Some(true))),
                        Span::styled(format!(" {first}"), Style::new().fg(tier_color(a["tier"].as_str().unwrap_or("")))),
                    ])
                })
                .collect();
            if cap == 1 && here.len() > 1 {
                // Compact tile: everyone on one line as icon+initial-ish names.
                let spans: Vec<Span> = here
                    .iter()
                    .flat_map(|a| {
                        let first = a["name"].as_str().unwrap_or("").split(' ').next().unwrap_or("").chars().take(5).collect::<String>();
                        [
                            Span::raw(activity_icon(a["activity"].as_str().unwrap_or(""), a["status"].as_str().unwrap_or(""), a["busy"].as_bool() == Some(true))),
                            Span::styled(format!("{first} "), Style::new().fg(tier_color(a["tier"].as_str().unwrap_or("")))),
                        ]
                    })
                    .collect();
                lines = vec![Line::from(spans)];
            } else if here.len() > cap && !lines.is_empty() {
                lines.pop();
                lines.push(Line::from(format!(" +{} more", here.len() - lines.len())).dark_gray());
            }
            if here.is_empty() && kind == "home" {
                lines.push(Line::from(format!(" {} live here", p["residents"])).dark_gray());
            }
            let tile = Paragraph::new(lines).block(
                Block::bordered()
                    .title(Span::styled(title, border))
                    .title_bottom(Line::from(count).right_aligned())
                    .border_style(border),
            );
            f.render_widget(tile, rect);
            self.tile_rects.push((rect, id));
        }
    }

    fn draw_place(&mut self, f: &mut Frame, r: Rect) {
        let Some(p) = self.places.iter().find(|p| p["id"].as_u64() == Some(self.sel_place)).cloned() else {
            f.render_widget(Paragraph::new("Click a place on the map.").block(Block::bordered().title(" Place ")), r);
            return;
        };
        let kind = p["kind"].as_str().unwrap_or("");
        let here = p["here"].as_array().cloned().unwrap_or_default();
        let block = Block::bordered().title(format!(" {} {} ", kind_icon(kind), p["name"].as_str().unwrap_or(""))).border_style(Style::new().fg(kind_color(kind)));
        let inner = block.inner(r);
        f.render_widget(block, r);
        let bottom = inner.y + inner.height;
        let mut y = inner.y;
        let put = |f: &mut Frame, line: Line, y: &mut u16| {
            if *y < bottom {
                f.render_widget(Paragraph::new(line), Rect { x: inner.x, y: *y, width: inner.width, height: 1 });
            }
            *y += 1;
        };
        put(f, Line::from(format!("{}  ·  {} here now  ·  {} residents", kind.replace('_', " "), here.len(), p["residents"])).dark_gray(), &mut y);
        if let Some(b) = p["business"].as_object() {
            put(f, Line::from(format!("Business: {} — {}  (funds ${:.0}{})", b["name"].as_str().unwrap_or(""), b["pitch"].as_str().unwrap_or(""), b["funds"].as_f64().unwrap_or(0.0), if b["closed"].as_bool() == Some(true) { ", closed" } else { "" })).light_green(), &mut y);
        }
        let pid_here = p["id"].as_u64();
        for pr in self.products.iter().filter(|x| x["business_place"].as_u64() == pid_here) {
            put(f, Line::from(format!(
                "  🧪 {} ${:.2} · {} sold · ${:.0} sales{} · royalties ${:.0} to {}",
                pr["name"].as_str().unwrap_or(""), pr["price"].as_f64().unwrap_or(0.0), pr["units_sold"], pr["revenue"].as_f64().unwrap_or(0.0) + pr["contract_income"].as_f64().unwrap_or(0.0),
                pr["contract"].as_str().map(|c| format!(" · supplies {c}")).unwrap_or_default(),
                pr["royalties"].as_f64().unwrap_or(0.0),
                pr["inventors"].as_array().map(|v| v.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" & ")).unwrap_or_default()
            )).light_cyan(), &mut y);
        }
        put(f, Line::from(""), &mut y);
        put(f, Line::from("Who is here and what they're doing (click a name)").bold().underlined(), &mut y);
        if here.is_empty() {
            put(f, Line::from("  nobody right now").dark_gray(), &mut y);
        }
        for a in &here {
            let id = a["id"].as_u64().unwrap_or(0);
            let line = Line::from(vec![
                Span::raw(format!("  {} ", activity_icon(a["activity"].as_str().unwrap_or(""), a["status"].as_str().unwrap_or(""), a["busy"].as_bool() == Some(true)))),
                Span::styled(format!("{:<20}", a["name"].as_str().unwrap_or("")), Style::new().fg(tier_color(a["tier"].as_str().unwrap_or(""))).bold()),
                Span::raw(format!(
                    " {:<11} age {:>4.1}  mood {} {} {}{}",
                    if a["status"] == "asleep" { "asleep".to_string() } else { a["activity"].as_str().unwrap_or("").to_string() },
                    a["age"].as_f64().unwrap_or(0.0),
                    bar(a["mood"].as_f64().unwrap_or(0.0)),
                    crate::world::emoji(a["emotion"].as_str().unwrap_or("")),
                    a["emotion"].as_str().unwrap_or(""),
                    if a["busy"].as_bool() == Some(true) { "  💬 talking…" } else { "" }
                )),
            ]);
            if y < bottom {
                self.place_agent_rects.push((Rect { x: inner.x, y, width: inner.width, height: 1 }, id));
            }
            put(f, line, &mut y);
        }
        if kind == "supermarket" {
            let pid = p["id"].as_u64();
            if let Some(st) = self.shops["stores"].as_array().and_then(|s| s.iter().find(|x| x["id"].as_u64() == pid)).cloned() {
                put(f, Line::from(""), &mut y);
                put(f, Line::from(format!("Takings ${:.0} · {} regulars", st["revenue"].as_f64().unwrap_or(0.0), st["regulars"])).bold().underlined(), &mut y);
                for i in st["top_items"].as_array().cloned().unwrap_or_default().iter().take(8) {
                    put(f, Line::from(format!("  {:<24} ×{:<4} ${:.0}", i["item"].as_str().unwrap_or(""), i["qty"], i["spent"].as_f64().unwrap_or(0.0))).gray(), &mut y);
                }
            }
        }
        if kind == "research_lab" {
            put(f, Line::from(""), &mut y);
            put(f, Line::from("Projects on the benches").bold().underlined(), &mut y);
            let projects = self.research["projects"].as_array().cloned().unwrap_or_default();
            let active: Vec<&Value> = projects.iter().filter(|p| p["status"] == "active").collect();
            if active.is_empty() {
                put(f, Line::from("  no projects yet").dark_gray(), &mut y);
            }
            for p in active {
                let helpers = p["collaborators"].as_array().map(|c| c.len()).unwrap_or(0);
                put(f, Line::from(vec![
                    Span::raw(format!("  {} ", bar(p["progress"].as_f64().unwrap_or(0.0)))),
                    Span::styled(format!("{} ", p["lead_name"].as_str().unwrap_or("").split(' ').next().unwrap_or("")), Style::new().bold()),
                    Span::styled(format!("\"{}\"", p["title"].as_str().unwrap_or("")), Style::new().fg(Color::LightCyan)),
                    Span::raw(format!(" {}{}{}", p["field"].as_str().unwrap_or(""), if helpers > 0 { format!(" +{helpers}") } else { String::new() }, if p["thinking"].as_bool() == Some(true) { " ✍" } else { "" })),
                ]), &mut y);
            }
            let done: Vec<String> = projects.iter().filter(|p| p["status"] == "succeeded").filter_map(|p| p["discovery"].as_str().map(String::from)).collect();
            if !done.is_empty() {
                put(f, Line::from(format!("  Discoveries: {}", done.join(" · "))).light_green(), &mut y);
            }
            for pr in &self.products {
                let status = match (pr["open"].as_bool() == Some(true), pr["maker"].as_str()) {
                    (true, Some(m)) => format!("sold by {m} ({}) · {} sold", pr["business"].as_str().unwrap_or(""), pr["units_sold"]),
                    _ => "waiting for someone to sell it".into(),
                };
                put(f, Line::from(format!("  🧪 {} — {status}", pr["name"].as_str().unwrap_or(""))).light_cyan(), &mut y);
            }
            let tech: Vec<String> = self.research["tech"].as_array().cloned().unwrap_or_default().iter()
                .filter(|t| t["level"].as_u64().unwrap_or(0) > 0)
                .map(|t| format!("{} {}", t["field"].as_str().unwrap_or(""), t["level"])).collect();
            if !tech.is_empty() {
                put(f, Line::from(format!("  Eden's tech: {}", tech.join(" · "))).green(), &mut y);
            }
        }
        put(f, Line::from(""), &mut y);
        put(f, Line::from("Recently heard here").bold().underlined(), &mut y);
        let pid = p["id"].as_u64();
        let recent: Vec<&Value> = self.events.iter().rev().filter(|e| e["place"].as_u64() == pid && e["kind"] != "activity").take(inner.height as usize).collect();
        if recent.is_empty() {
            put(f, Line::from("  silence…").dark_gray(), &mut y);
        }
        let y0 = y.min(bottom);
        let rest = Rect { x: inner.x, y: y0, width: inner.width, height: bottom - y0 };
        let lines: Vec<Line> = recent
            .iter()
            .map(|e| Line::from(vec![
                Span::styled(format!("  y{:.1} ", e["world_year"].as_f64().unwrap_or(0.0)), Style::new().dark_gray()),
                Span::styled(e["text"].as_str().unwrap_or("").to_string(), Style::new().fg(if e["kind"] == "speech" { Color::White } else { Color::Gray })),
            ]))
            .collect();
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }), rest);
    }

    fn draw_agents(&mut self, f: &mut Frame, r: Rect) {
        self.beings_area = r;
        let rows: Vec<Row> = self
            .agents
            .iter()
            .map(|a| {
                let tier = a["tier"].as_str().unwrap_or("");
                let tc = match tier {
                    "opus" => Color::Yellow,
                    "claude-fable-5-1" => Color::LightRed,
                    "sonnet" => Color::Magenta,
                    _ => Color::Cyan,
                };
                let status = a["status"].as_str().unwrap_or("");
                let mut style = Style::new();
                if status == "dead" {
                    style = style.dark_gray();
                }
                let heart = if !a["spouse"].is_null() { "💍" } else if !a["partner"].is_null() { "♥" } else { "" };
                Row::new(vec![
                    Cell::from(a["id"].to_string()),
                    Cell::from(format!("{}{}", if a["gender"] == "male" { "♂ " } else { "♀ " }, a["name"].as_str().unwrap_or(""))),
                    Cell::from(Span::styled(tier.to_string(), Style::new().fg(tc))),
                    Cell::from(a["capability"].as_str().unwrap_or("").to_string()),
                    Cell::from(format!("{:.1}", a["age"].as_f64().unwrap_or(0.0))),
                    Cell::from(format!("{} {}", bar(a["mood"].as_f64().unwrap_or(0.0)), crate::world::emoji(a["emotion"].as_str().unwrap_or("")))),
                    Cell::from(if status == "alive" { a["activity"].as_str().unwrap_or("").to_string() } else { status.to_string() }),
                    Cell::from(a["place"].as_str().unwrap_or("").to_string()),
                    Cell::from(heart),
                ])
                .style(style)
            })
            .collect();
        let t = Table::new(
            rows,
            [
                Constraint::Length(3),
                Constraint::Length(20),
                Constraint::Length(6),
                Constraint::Length(6),
                Constraint::Length(5),
                Constraint::Length(6),
                Constraint::Length(11),
                Constraint::Min(10),
                Constraint::Length(2),
            ],
        )
        .header(Row::new(vec!["id", "name", "mind", "cap", "age", "mood", "doing", "where", ""]).style(Style::new().bold().underlined()))
        .block(Block::bordered().title(format!(" Beings ({}) ", self.agents.len())))
        .row_highlight_style(Style::new().add_modifier(Modifier::REVERSED));
        f.render_stateful_widget(t, r, &mut self.table);
    }

    fn draw_feed(&self, f: &mut Frame, r: Rect) {
        let h = r.height.saturating_sub(2) as usize;
        let filt = |e: &&Value| {
            let k = e["kind"].as_str().unwrap_or("");
            match self.feed {
                Feed::Raw => true,
                Feed::All => !matches!(k, "activity" | "small_talk"),
                Feed::Talk => true,
                Feed::Life => !matches!(k, "speech" | "small_talk" | "activity"),
            }
        };
        let src = if self.feed == Feed::Talk { &self.talk } else { &self.events };
        let lines: Vec<Line> = src
            .iter()
            .filter(filt)
            .rev()
            .take(h)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|e| {
                let k = e["kind"].as_str().unwrap_or("");
                let c = ev_color(k);
                Line::from(vec![
                    Span::styled(format!("y{:.1} ", e["world_year"].as_f64().unwrap_or(0.0)), Style::new().dark_gray()),
                    Span::styled(e["text"].as_str().unwrap_or("").to_string(), Style::new().fg(c)),
                ])
            })
            .collect();
        let title = match self.feed {
            Feed::Raw => " Impressions (raw: everything) [Tab] ",
            Feed::All => " Impressions (highlights) [Tab] ",
            Feed::Talk => " Conversations (every one, from the db) [Tab] ",
            Feed::Life => " Impressions (life events) [Tab] ",
        };
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }).block(Block::bordered().title(title)), r);
    }

    fn draw_detail(&self, f: &mut Frame, r: Rect) {
        let d = &self.detail;
        let a = &d["agent"];
        if a.is_null() {
            f.render_widget(Paragraph::new("Select a being. Press ? for help.").block(Block::bordered().title(" Soul ")), r);
            return;
        }
        let num = |k: &str| a[k].as_f64().unwrap_or(0.0);
        let t = &a["traits"];
        let mut lines = vec![
            Line::from(vec![
                Span::styled(a["name"].as_str().unwrap_or("").to_string(), Style::new().bold()),
                Span::raw(format!(
                    "  #{}  {}  {} mind / {} capability  gen {}",
                    a["id"], a["gender"].as_str().unwrap_or(""), a["tier"].as_str().unwrap_or(""), a["capability"].as_str().unwrap_or(""), a["generation"]
                )),
            ]),
            Line::from(format!(
                "age {:.1} / fated {:.1}   {}   at {}",
                num("age_years"), num("lifespan_years"), a["status"].as_str().unwrap_or(""), d["place"].as_str().unwrap_or("")
            )),
            Line::from(format!("“{}”", a["backstory"].as_str().unwrap_or(""))).italic(),
            Line::from(format!(
                "mood {}  health {}  energy {}  hunger {}  social {}",
                bar(num("mood")), bar(num("health")), bar(num("energy")), bar(num("hunger")), bar(num("social"))
            )),
            Line::from(format!(
                "karma {} {:+.2}   merit {:.0}   promotions {}{}",
                if num("karma") > 0.3 { "😇" } else if num("karma") < -0.3 { "😈" } else { "⚖" },
                num("karma"), num("merit"), a["promotions"],
                a["pet"].as_str().map(|p| format!("   🐾 {p}")).unwrap_or_default()
            )),
            Line::from(format!(
                "feeling {} {}{}",
                crate::world::emoji(a["emotion"].as_str().unwrap_or("")),
                a["emotion"].as_str().unwrap_or("calm"),
                if a["affair"].is_null() { "" } else { "   🤫 hiding an affair" }
            )),
            Line::from(format!(
                "money ${:.0} (earns ${:.0}/day as {})   heartbreaks {}   children {}",
                num("money"), d["daily_pay"].as_f64().unwrap_or(0.0), d["title"].as_str().unwrap_or("no job"), a["heartbreaks"], a["children"].as_array().map(|c| c.len()).unwrap_or(0)
            )),
            Line::from(format!(
                "🏦 savings ${:.0}{}{}{}{}",
                d["savings"].as_f64().unwrap_or(0.0),
                if d["locked"].as_f64().unwrap_or(0.0) > 0.0 { format!("   🔒 ${:.0} locked until 18", d["locked"].as_f64().unwrap_or(0.0)) } else { String::new() },
                if d["debt"].as_f64().unwrap_or(0.0) > 0.0 { format!("   💳 owes the bank ${:.0}", d["debt"].as_f64().unwrap_or(0.0)) } else { String::new() },
                d["alimony"].as_array().map(|v| v.iter().map(|o| {
                    let (role, with, daily, behind) = (o["role"].as_str().unwrap_or(""), o["with"].as_str().unwrap_or("?"), o["daily"].as_f64().unwrap_or(0.0), o["arrears"].as_f64().unwrap_or(0.0));
                    if role == "pays" { format!("   ⚖ pays {with} ${daily:.0}/day alimony{}", if behind > 0.0 { format!(" (${behind:.0} behind)") } else { String::new() }) } else { format!("   ⚖ gets ${daily:.0}/day alimony from {with}") }
                }).collect::<String>()).unwrap_or_default(),
                {
                    let dl = &d["deals"];
                    let mut s = String::new();
                    for r in dl["rents"].as_array().cloned().unwrap_or_default() {
                        s += &format!("   🔑 rents {} ${:.0}/day", r["place"].as_str().unwrap_or("?"), r["rent"].as_f64().unwrap_or(0.0));
                    }
                    for r in dl["rents_out"].as_array().cloned().unwrap_or_default() {
                        s += &format!("   🔑 rents {} to {} ${:.0}/day", r["place"].as_str().unwrap_or("?"), r["to"].as_str().unwrap_or("?"), r["rent"].as_f64().unwrap_or(0.0));
                    }
                    for r in dl["selling"].as_array().cloned().unwrap_or_default() {
                        s += &format!("   🏷 selling {} ${:.0}", r["company"].as_str().unwrap_or("?"), r["price"].as_f64().unwrap_or(0.0));
                    }
                    let pl = &d["politics"];
                    if let Some(p) = pl["party"].as_str() {
                        s += &format!("   🎗 {p}{}", if pl["speaker"].as_bool() == Some(true) { " · Council Speaker" } else if pl["councillor"].as_bool() == Some(true) { " · councillor" } else { "" });
                    }
                    if let Some(o) = pl["opinion_of_mayor"].as_f64() {
                        s += &format!("   🗳 thinks of mayor {:.0}%", o * 100.0);
                    }
                    let ct = &d["court"];
                    if ct["is_judge"].as_bool() == Some(true) {
                        s += "   ⚖ Judge of Eden";
                    }
                    if let Some(t) = ct["jailed_until"].as_f64() {
                        s += &format!("   🔒 in jail ({:.0} days left)", ((t - self.status["year"].as_f64().unwrap_or(t)) * 365.0).max(0.0));
                    }
                    for p in ct["pending"].as_array().cloned().unwrap_or_default() {
                        s += &format!("   📋 {} {} ({})", if p["role"] == "defendant" { "sued by" } else { "suing" }, p["other"].as_str().unwrap_or("the town"), p["kind"].as_str().unwrap_or(""));
                    }
                    for c in d["custody"].as_array().cloned().unwrap_or_default() {
                        let kid = c["child"].as_str().unwrap_or("?").split(' ').next().unwrap_or("").to_string();
                        s += &match c["role"].as_str() {
                            Some("child") => format!("   👪 lives with {}", c["lives_with"].as_str().unwrap_or("?")),
                            Some("carer") => format!("   👪 has {kid}{}", if c["joint"].as_bool() == Some(true) { " (shared)" } else { "" }),
                            _ => format!("   👪 sees {kid} weekends"),
                        };
                        if c["payer"].is_string() && c["role"].as_str() != Some("child") && c["support"].as_f64().unwrap_or(0.0) > 0.0 {
                            s += &format!(" · ${:.0}/day support", c["support"].as_f64().unwrap_or(0.0));
                        }
                    }
                    s
                }
            )).light_green(),
            Line::from(format!(
                "job happiness {}   {}{}{}",
                d["satisfaction"].as_f64().map(bar).unwrap_or_else(|| "—".into()),
                d["owns"].as_array().filter(|o| !o.is_empty()).map(|o| format!("🏪 owns {}   ", o.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", "))).unwrap_or_default(),
                if d["crisis"].as_bool() == Some(true) { "🌀 mid-life crisis   " } else { "" },
                d["pregnancy_weeks"].as_f64().map(|w| format!("🤰 {w:.0} weeks pregnant")).unwrap_or_else(|| match d["cycle"].as_str() { Some("period") => "🩸 on her period".into(), Some("pms") => "🌦 PMS week".into(), _ => String::new() }),
            )),
            Line::from(format!("temperament: {}", d["temperament"].as_array().map(|t| t.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")).filter(|s| !s.is_empty()).unwrap_or_else(|| "even".into()))).light_blue(),
            Line::from(format!(
                "talents: {}",
                d["talents"].as_array().cloned().unwrap_or_default().iter().take(5).map(|t| format!("{} {}", t[0].as_str().unwrap_or(""), bar(t[1].as_f64().unwrap_or(0.0)))).collect::<Vec<_>>().join("  ")
            )).fg(Color::Rgb(150, 210, 255)),
            Line::from(d["jealousy"].as_array().filter(|g| !g.is_empty()).map(|g| format!("jealous of: {}", g.iter().map(|x| format!("{} ({}, {:.0}%)", x["of"].as_str().unwrap_or("?"), x["why"].as_str().unwrap_or(""), x["strength"].as_f64().unwrap_or(0.0) * 100.0)).collect::<Vec<_>>().join("; "))).unwrap_or_default()).fg(Color::Rgb(160, 200, 90)),
            Line::from(d["grudges"].as_array().filter(|g| !g.is_empty()).map(|g| format!("grudges: {}", g.iter().map(|x| format!("{} ({})", x["against"].as_str().unwrap_or("?"), x["why"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("; "))).unwrap_or_default()).fg(Color::Rgb(230, 120, 120)),
            Line::from(format!(
                "O {:.1} C {:.1} E {:.1} A {:.1} N {:.1}",
                t["openness"].as_f64().unwrap_or(0.0), t["conscientiousness"].as_f64().unwrap_or(0.0), t["extraversion"].as_f64().unwrap_or(0.0),
                t["agreeableness"].as_f64().unwrap_or(0.0), t["neuroticism"].as_f64().unwrap_or(0.0)
            ))
            .dark_gray(),
            Line::from(""),
            Line::from("Relationships").bold().underlined(),
        ];
        let mut rels = d["relationships"].as_array().cloned().unwrap_or_default();
        rels.sort_by(|x, y| {
            let s = |v: &Value| v["affinity"].as_f64().unwrap_or(0.0).abs() + v["romance"].as_f64().unwrap_or(0.0);
            s(y).partial_cmp(&s(x)).unwrap()
        });
        for rel in rels.iter().take(6) {
            lines.push(Line::from(format!(
                "  {:<18} {:<12} like {:+.2}  ♥ {:.2}",
                rel["name"].as_str().unwrap_or(""), rel["bond"].as_str().unwrap_or(""), rel["affinity"].as_f64().unwrap_or(0.0), rel["romance"].as_f64().unwrap_or(0.0)
            )));
        }
        if let Some(p) = d["project"].as_object() {
            lines.push(Line::from(""));
            lines.push(Line::from("Research").bold().underlined());
            let helpers: Vec<String> = p["collaborators"].as_array().cloned().unwrap_or_default().iter().filter_map(|c| c["name"].as_str().map(String::from)).collect();
            lines.push(Line::from(format!(
                "  \"{}\" ({})  {} {:.0}%{}{}",
                p["title"].as_str().unwrap_or(""), p["field"].as_str().unwrap_or(""), bar(p["progress"].as_f64().unwrap_or(0.0)), p["progress"].as_f64().unwrap_or(0.0) * 100.0,
                if p["lead"].as_u64() != a["id"].as_u64() { format!("  helping {}", p["lead_name"].as_str().unwrap_or("")) } else { String::new() },
                if helpers.is_empty() { String::new() } else { format!("  with {}", helpers.join(", ")) }
            )).light_cyan());
            lines.push(Line::from(format!("  Q: {}", p["question"].as_str().unwrap_or(""))).gray());
            for n in p["notes"].as_array().cloned().unwrap_or_default().iter() {
                lines.push(Line::from(format!("  📓 {}", n.as_str().unwrap_or(""))).dark_gray());
            }
        }
        for p in d["past_projects"].as_array().cloned().unwrap_or_default().iter().rev().take(3) {
            let ok = p["status"] == "succeeded";
            lines.push(Line::from(format!(
                "  {} \"{}\" {}",
                if ok { "✅" } else { "✗" },
                p["title"].as_str().unwrap_or(""),
                if ok { format!("→ {}", p["discovery"].as_str().unwrap_or("")) } else { "(failed)".into() }
            )).fg(if ok { Color::LightGreen } else { Color::Rgb(220, 140, 90) }));
        }
        let fam = d["family"].as_array().cloned().unwrap_or_default();
        if fam.len() > 1 || fam.first().map(|l| l.as_str().unwrap_or("").contains("─")).unwrap_or(false) {
            lines.push(Line::from(""));
            lines.push(Line::from("Family  (screen 6 for the full tree)").bold().underlined());
            for l in fam.iter().take(8) {
                lines.push(Line::from(format!("  {}", l.as_str().unwrap_or(""))).fg(Color::Rgb(170, 220, 170)));
            }
        }
        let dreams = d["dreams"].as_array().cloned().unwrap_or_default();
        if !dreams.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from("Dreams").bold().underlined());
            for x in &dreams {
                let ok = x["achieved"].as_bool() == Some(true);
                lines.push(Line::from(format!("  {} {}", if ok { "✅" } else { "…" }, x["dream"].as_str().unwrap_or(""))).fg(if ok { Color::LightGreen } else { Color::Gray }));
            }
        }
        lines.push(Line::from(""));
        lines.push(Line::from("Shopping").bold().underlined());
        let fav = a["fav_store"].as_u64().and_then(|id| self.places.iter().find(|p| p["id"].as_u64() == Some(id))).and_then(|p| p["name"].as_str()).unwrap_or("none yet");
        let mut spend: Vec<(String, f64)> = a["spending"].as_object().map(|o| o.iter().map(|(k, v)| (k.clone(), v.as_f64().unwrap_or(0.0))).collect()).unwrap_or_default();
        spend.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap());
        let total: f64 = spend.iter().map(|s| s.1).sum();
        lines.push(Line::from(format!("  {} trips · ${total:.0} spent · usually at {fav}", a["trips"])));
        if !spend.is_empty() {
            lines.push(Line::from(format!("  {}", spend.iter().take(4).map(|(k, v)| format!("{k} ${v:.0}")).collect::<Vec<_>>().join(" · "))).gray());
        }
        let top: Vec<String> = d["top_items"].as_array().cloned().unwrap_or_default().iter().map(|i| format!("{} ×{}", i["item"].as_str().unwrap_or(""), i["qty"])).collect();
        if !top.is_empty() {
            lines.push(Line::from(format!("  buys most: {}", top.join(", "))).gray());
        }
        let bag: Vec<String> = a["inventory"].as_object().map(|o| o.iter().map(|(k, v)| format!("{} ×{}", k.replace('_', " "), v)).collect()).unwrap_or_default();
        if !bag.is_empty() {
            lines.push(Line::from(format!("  🎒 carrying: {}", bag.join(", "))).light_magenta());
        }
        lines.push(Line::from(""));
        lines.push(Line::from("Memories").bold().underlined());
        for m in a["memories"].as_array().cloned().unwrap_or_default().iter().rev().take(6) {
            lines.push(Line::from(format!("  • {}", m.as_str().unwrap_or(""))).gray());
        }
        lines.push(Line::from(""));
        lines.push(Line::from("Their story").bold().underlined());
        for e in d["events"].as_array().cloned().unwrap_or_default().iter().filter(|e| e["kind"] != "activity").take(12) {
            lines.push(Line::from(format!("  y{:.1} {}", e["world_year"].as_f64().unwrap_or(0.0), e["text"].as_str().unwrap_or(""))).dark_gray());
        }
        let sc = self.sc(lines.len());
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).scroll((sc, 0)).block(Block::bordered().title(" Soul ")), r);
    }

    fn draw_tabs(&self, f: &mut Frame, r: Rect) {
        let mut spans = vec![Span::raw(" ")];
        for (i, (v, name)) in VIEWS.iter().enumerate() {
            let st = if *v == self.view { Style::new().black().on_yellow().bold() } else { Style::new().gray() };
            let key = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "t", "$", "V"][i];
            spans.push(Span::styled(format!(" {key} "), if *v == self.view { st } else { Style::new().fg(Color::Yellow) }));
            spans.push(Span::styled(format!("{name} "), st));
            spans.push(Span::raw(" "));
        }
        f.render_widget(Paragraph::new(Line::from(spans)), r);
    }

    /// A feed panel of selected event kinds, newest at the bottom.
    fn kind_feed(&self, f: &mut Frame, r: Rect, kinds: &[&str], title: &str) {
        let h = r.height.saturating_sub(2) as usize;
        let lines: Vec<Line> = self
            .view_events
            .iter()
            .filter(|e| kinds.contains(&e["kind"].as_str().unwrap_or("")))
            .rev()
            .take(h)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .map(|e| {
                let k = e["kind"].as_str().unwrap_or("");
                Line::from(vec![
                    Span::styled(format!("y{:.2} ", e["world_year"].as_f64().unwrap_or(0.0)), Style::new().dark_gray()),
                    Span::styled(e["text"].as_str().unwrap_or("").to_string(), Style::new().fg(ev_color(k))),
                ])
            })
            .collect();
        let lines = if lines.is_empty() { vec![Line::from("  nothing yet — give it time").dark_gray()] } else { lines };
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: true }).block(Block::bordered().title(title.to_string())), r);
    }

    fn draw_love(&self, f: &mut Frame, left: Rect, right: Rect) {
        let mut lines = vec![Line::from("Couples").bold().underlined()];
        let mut seen = std::collections::BTreeSet::new();
        for a in &self.agents {
            let id = a["id"].as_u64().unwrap_or(0);
            let mate = a["spouse"].as_str().or(a["partner"].as_str());
            let Some(m) = mate else { continue };
            let pair = { let mut v = [a["name"].as_str().unwrap_or("").to_string(), m.to_string()]; v.sort(); v.join("|") };
            if !seen.insert(pair) {
                continue;
            }
            let married = a["spouse"].is_string();
            let mate_id = self.agents.iter().find(|x| x["name"].as_str() == Some(m)).and_then(|x| x["id"].as_u64());
            let kids = a["kids"]
                .as_array()
                .map(|k| {
                    k.iter()
                        .filter(|c| {
                            let cid = c.as_u64();
                            self.agents.iter().find(|x| x["id"].as_u64() == cid).map(|x| x["parents"].as_array().map(|p| p.iter().any(|q| q.as_u64() == mate_id)).unwrap_or(false)).unwrap_or(false)
                        })
                        .count()
                })
                .unwrap_or(0);
            let preg = if a["pregnant"].as_bool() == Some(true) { " 🤰" } else { "" };
            let affair = if a["affair"].as_bool() == Some(true) { " 🤫" } else { "" };
            lines.push(Line::from(vec![
                Span::styled(if married { "  ⚭ " } else { "  ♥ " }, Style::new().light_magenta()),
                Span::raw(format!("{} & {}", a["name"].as_str().unwrap_or(""), m)),
                Span::styled(format!("{}{preg}{affair}", if kids > 0 { format!("  👶×{kids}") } else { String::new() }), Style::new().gray()),
            ]));
            let _ = id;
        }
        let singles = self.agents.iter().filter(|a| a["spouse"].is_null() && a["partner"].is_null() && a["age"].as_f64().unwrap_or(0.0) >= 18.0 && a["status"] != "dead").count();
        lines.push(Line::from(""));
        lines.push(Line::from(format!("  {} singles · {} secret affairs · {} expecting", singles,
            self.agents.iter().filter(|a| a["affair"].as_bool() == Some(true)).count(),
            self.agents.iter().filter(|a| a["pregnant"].as_bool() == Some(true)).count())).gray());
        lines.push(Line::from(""));
        lines.push(Line::from("Consent always: both must say yes, sober.").dark_gray().italic());
        let sc = self.sc(lines.len());
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).scroll((sc, 0)).block(Block::bordered().title(" ♥ Love & family life ")), left);
        self.kind_feed(f, right, LOVE_KINDS, " Love stories ");
    }

    fn draw_civic(&self, f: &mut Frame, left: Rect, right: Rect) {
        let c = &self.civic;
        let year = self.status["year"].as_f64().unwrap_or(0.0);
        let days = ((c["next_election"].as_f64().unwrap_or(0.0) - year) * 365.0).max(0.0);
        let appr = c["approval"].as_f64().unwrap_or(0.0);
        let mut lines = vec![
            Line::from(vec![Span::styled("🏛  Mayor: ", Style::new().bold()), Span::styled(c["mayor"].as_str().unwrap_or("vacant").to_string(), Style::new().light_yellow().bold())]),
            Line::from(format!("   policy: {}", c["policy_label"].as_str().unwrap_or("—"))),
            Line::from(format!("   approval {} {:.0}%   clerk: {}", bar(appr), appr * 100.0, c["clerk"].as_str().unwrap_or("—"))),
            Line::from(format!("   treasury ${:.0}   next election in {days:.0} days", c["treasury"].as_f64().unwrap_or(0.0))).light_green(),
        ];
        let cands = c["candidates"].as_array().cloned().unwrap_or_default();
        if !cands.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from("🗳  On the ballot").bold().underlined());
            for k in cands {
                lines.push(Line::from(format!("   {} — {}", k["name"].as_str().unwrap_or(""), k["slogan"].as_str().unwrap_or(""))).fg(Color::Rgb(255, 215, 120)));
            }
        }
        let past = c["past_mayors"].as_array().cloned().unwrap_or_default();
        if !past.is_empty() {
            lines.push(Line::from(format!("   past: {}", past.iter().map(|p| p["name"].as_str().unwrap_or("").to_string()).collect::<Vec<_>>().join(", "))).dark_gray());
        }
        lines.push(Line::from(""));
        let ct = &c["court"];
        lines.push(Line::from(vec![Span::styled("⚖  Eden Court: ", Style::new().bold()), Span::styled(ct["judge"].as_str().map(|j| format!("Judge {j}")).unwrap_or_else(|| "no judge yet".into()), Style::new().light_magenta().bold())]));
        let pending = ct["pending"].as_array().cloned().unwrap_or_default();
        for k in pending.iter().take(4) {
            lines.push(Line::from(format!("   📋 {} v. {} — {}{}", k["plaintiff"].as_str().unwrap_or("?"), k["defendant"].as_str().unwrap_or("?"), k["kind"].as_str().unwrap_or(""),
                k["lawyer"].as_str().map(|l| format!(" (defended by {l})")).unwrap_or_default())).light_magenta());
        }
        if pending.len() > 4 {
            lines.push(Line::from(format!("   … {} more on the docket", pending.len() - 4)).dark_gray());
        }
        for k in ct["recent"].as_array().cloned().unwrap_or_default().iter().take(3) {
            if let Some(r) = k["ruling"].as_str() {
                lines.push(Line::from(format!("   🔨 {r}")).gray());
            }
        }
        let jailed: Vec<String> = ct["jailed"].as_array().cloned().unwrap_or_default().iter().filter_map(|j| j["name"].as_str().map(String::from)).collect();
        if !jailed.is_empty() {
            lines.push(Line::from(format!("   🔒 in jail: {}", jailed.join(", "))).light_red());
        }
        lines.push(Line::from(""));
        lines.push(Line::from("🏪 Shops & owners   (Town: select a shop, S = sell)").bold().underlined());
        for sh in c["shops"].as_array().cloned().unwrap_or_default() {
            let owner = sh["owner"].as_str().map(|o| format!("owned by {o}")).unwrap_or_else(|| "town-run".into());
            let owner = match sh["tenant"].as_str() {
                Some(t) => format!("{owner} · 🔑 rented to {t} ${:.0}/day", sh["rent"].as_f64().unwrap_or(0.0)),
                None => owner,
            };
            let sale = if sh["for_sale"].as_bool() == Some(true) { format!("  🏷 FOR SALE ${:.0}", sh["price"].as_f64().unwrap_or(0.0)) } else { String::new() };
            let staff = sh["staff"].as_array().map(|v| v.len()).unwrap_or(0);
            lines.push(Line::from(vec![
                Span::styled(format!("   {} {}", kind_icon(sh["kind"].as_str().unwrap_or("")), sh["name"].as_str().unwrap_or("")), Style::new().fg(kind_color(sh["kind"].as_str().unwrap_or("")))),
                Span::raw(format!("  {owner} · {staff} staff · takings ${:.0}", sh["takings"].as_f64().unwrap_or(0.0))),
                Span::styled(sale, Style::new().light_red().bold()),
            ]));
        }
        let sc = self.sc(lines.len());
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).scroll((sc, 0)).block(Block::bordered().title(" Town Hall ")), left);
        self.kind_feed(f, right, CIVIC_KINDS, " Civic life · elections · sales · kindness & grudges ");
    }

    fn draw_economy(&self, f: &mut Frame, left: Rect, right: Rect) {
        let b = &self.bank;
        let mut lines = vec![Line::from(format!(
            "🏦 Bank: ${:.0} saved · ${:.0} lent · reserves ${:.0}   (screen 8 for details)",
            b["deposits"].as_f64().unwrap_or(0.0), b["lent"].as_f64().unwrap_or(0.0), b["reserves"].as_f64().unwrap_or(0.0)
        )).light_green()];
        lines.push(Line::from(""));
        lines.push(Line::from("🍽  Restaurants (resident-owned)").bold().underlined());
        let open: Vec<String> = self.civic["cuisines_open"].as_array().cloned().unwrap_or_default().iter().filter_map(|x| x.as_str().map(String::from)).collect();
        for sh in self.civic["shops"].as_array().cloned().unwrap_or_default().iter().filter(|s| s["kind"] == "restaurant") {
            lines.push(Line::from(format!(
                "   🍝 {} ({}) — {} · cooks: {} · takings ${:.0}",
                sh["name"].as_str().unwrap_or(""), sh["cuisine"].as_str().unwrap_or(""), sh["owner"].as_str().unwrap_or("?"),
                sh["staff"].as_array().map(|v| v.iter().filter_map(|x| x.as_str()).map(|x| x.split(' ').next().unwrap_or("").to_string()).collect::<Vec<_>>().join(", ")).unwrap_or_default(),
                sh["takings"].as_f64().unwrap_or(0.0)
            )).fg(Color::Rgb(255, 140, 100)));
        }
        let waiting: Vec<String> = self.civic["cuisines_all"].as_array().cloned().unwrap_or_default().iter().filter_map(|x| x.as_str().map(String::from)).filter(|c| !open.contains(c)).collect();
        if !waiting.is_empty() {
            lines.push(Line::from(format!("   not yet opened: {} (waiting for a cook with savings)", waiting.join(", "))).dark_gray());
        }
        lines.push(Line::from(""));
        lines.push(Line::from("⚙  Businesses").bold().underlined());
        let ads: Vec<String> = self.civic["ads"].as_array().cloned().unwrap_or_default().iter().filter_map(|a| a["business"].as_str().map(String::from)).collect();
        for b in self.businesses.iter().filter(|b| b["closed"].as_bool() != Some(true)).take(10) {
            let name = b["name"].as_str().unwrap_or("").to_string();
            let ad = if ads.contains(&name) { "  📣 advertising" } else { "" };
            let owners = b["owners"].as_array().map(|v| v.iter().filter_map(|x| x.as_str()).map(|x| x.split(' ').next().unwrap_or("").to_string()).collect::<Vec<_>>().join(" & ")).unwrap_or_default();
            let sale = b["for_sale"].as_f64().map(|p| format!("  🏷 for sale ${p:.0}")).unwrap_or_default();
            lines.push(Line::from(format!("   {name} ({owners})  worth ~${:.0} · funds ${:.0}{ad}{sale}", b["value"].as_f64().unwrap_or(0.0), b["funds"].as_f64().unwrap_or(0.0))));
        }
        lines.push(Line::from(""));
        lines.push(Line::from("📦 Eden-made products").bold().underlined());
        for p in self.products.iter().take(8) {
            lines.push(Line::from(format!("   {}  ${:.2} · {} sold", p["name"].as_str().unwrap_or(""), p["price"].as_f64().unwrap_or(0.0), p["units_sold"])).light_cyan());
        }
        lines.push(Line::from(""));
        lines.push(Line::from("💼 Job happiness (lowest first)").bold().underlined());
        let mut sat: Vec<&Value> = self.agents.iter().filter(|a| a["satisfaction"].is_number()).collect();
        sat.sort_by(|x, y| x["satisfaction"].as_f64().partial_cmp(&y["satisfaction"].as_f64()).unwrap());
        for a in sat.iter().take(6) {
            lines.push(Line::from(format!("   {} {:<18} {}", bar(a["satisfaction"].as_f64().unwrap_or(0.0)), a["name"].as_str().unwrap_or(""), a["title"].as_str().unwrap_or(""))).gray());
        }
        let sc = self.sc(lines.len());
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).scroll((sc, 0)).block(Block::bordered().title(" Economy ")), left);
        self.kind_feed(f, right, ECON_KINDS, " Jobs · applications · ads · deals ");
    }

    fn draw_politics(&self, f: &mut Frame, left: Rect, right: Rect) {
        let p = &self.civic["politics"];
        let c = &self.civic;
        let appr = p["approval"].as_f64().unwrap_or(0.0);
        let acting = if p["acting_mayor"].as_bool() == Some(true) { " (acting)" } else { "" };
        let mut lines = vec![
            Line::from(vec![Span::styled("🏛  Mayor: ", Style::new().bold()), Span::styled(format!("{}{acting}", c["mayor"].as_str().unwrap_or("vacant")), Style::new().light_yellow().bold())]),
            Line::from(format!("   approval {} {:.0}%   · {} adults fed up with the mayor", bar(appr), appr * 100.0, p["unhappy"].as_u64().unwrap_or(0))),
            {
                let b = &p["budget"];
                let lvl = b["alert"].as_u64().unwrap_or(0);
                let tag = ["ok", "⚠ shrinking", "🚨 CRISIS", "💀 nearly broke"][lvl.min(3) as usize];
                let run = b["runway_days"].as_f64().map(|d| format!(" · ~{d:.0} days left")).unwrap_or_default();
                let l = Line::from(format!("   💰 treasury ${:.0} ({:+.0}/30d{run})  budget: {tag}", b["treasury"].as_f64().unwrap_or(0.0), b["trend_30d"].as_f64().unwrap_or(0.0)));
                if lvl >= 2 { l.light_red() } else if lvl == 1 { l.light_yellow() } else { l.light_green() }
            },
            Line::from(format!("      30d out: {}", p["budget"]["spending"].as_array().cloned().unwrap_or_default().iter().map(|x| format!("{} ${:.0}", x[0].as_str().unwrap_or(""), x[1].as_f64().unwrap_or(0.0))).collect::<Vec<_>>().join(" · "))).dark_gray(),
            Line::from(format!("      30d in:  {}", p["budget"]["income"].as_array().cloned().unwrap_or_default().iter().map(|x| format!("{} ${:.0}", x[0].as_str().unwrap_or(""), x[1].as_f64().unwrap_or(0.0))).collect::<Vec<_>>().join(" · "))).dark_gray(),
            Line::from(""),
            Line::from("🎗  Parties").bold().underlined(),
        ];
        for pt in p["parties"].as_array().cloned().unwrap_or_default() {
            lines.push(Line::from(vec![
                Span::styled(format!("   {:<17}", pt["name"].as_str().unwrap_or("")), Style::new().fg(Color::Rgb(120, 180, 255)).bold()),
                Span::raw(format!(" {:>2}👤 {}🪑 {}", pt["members"].as_u64().unwrap_or(0), pt["seats"].as_u64().unwrap_or(0), pt["leader"].as_str().unwrap_or("—"))),
            ]));
            lines.push(Line::from(format!("      {} — {}", pt["platform"].as_str().unwrap_or(""), pt["slogan"].as_str().unwrap_or(""))).dark_gray());
            if let Some(f) = pt["founder"].as_str() {
                lines.push(Line::from(format!("      founded by {f} in year {:.1}{} — {}", pt["founded"].as_f64().unwrap_or(0.0), pt["split_from"].as_str().map(|s| format!(", split from the {s}")).unwrap_or_default(), pt["why"].as_str().unwrap_or(""))).dark_gray());
            }
        }
        lines.push(Line::from(format!("   independents: {}", p["independents"].as_u64().unwrap_or(0))).dark_gray());
        lines.push(Line::from(""));
        lines.push(Line::from("🪑 Eden Council (7 seats, meets Mondays)").bold().underlined());
        for m in p["council"].as_array().cloned().unwrap_or_default() {
            lines.push(Line::from(format!("   {}{} — {}", if m["speaker"].as_bool() == Some(true) { "★ " } else { "  " }, m["name"].as_str().unwrap_or(""), m["party"].as_str().unwrap_or("independent"))));
        }
        lines.push(Line::from(""));
        lines.push(Line::from("📜 Laws in force").bold().underlined());
        let laws = p["laws"].as_array().cloned().unwrap_or_default();
        if laws.is_empty() {
            lines.push(Line::from("   none yet").dark_gray());
        }
        for l in laws {
            lines.push(Line::from(format!("   {} — {}", l["law"].as_str().unwrap_or(""), l["effect"].as_str().unwrap_or(""))).light_green());
        }
        lines.push(Line::from(""));
        lines.push(Line::from("🗳  Recent votes").bold().underlined());
        for m in p["motions"].as_array().cloned().unwrap_or_default().iter().take(6) {
            let verb = m["what"].as_str().unwrap_or("").split(':').next().unwrap_or("");
            let res = if m["vetoed"].as_bool() == Some(true) { "vetoed" } else if m["passed"].as_bool() == Some(true) { "passed" } else { "failed" };
            lines.push(Line::from(format!("   {} {} — {} {}–{} ({})", verb, m["title"].as_str().unwrap_or(""), res, m["yes"], m["no"], m["proposer"].as_str().unwrap_or(""))).gray());
        }
        lines.push(Line::from(""));
        lines.push(Line::from("✊ Protests").bold().underlined());
        let pr = p["protests"].as_array().cloned().unwrap_or_default();
        if pr.is_empty() {
            lines.push(Line::from("   none yet").dark_gray());
        }
        for x in pr.iter().take(5) {
            lines.push(Line::from(format!("   {} led {} {}{}", x["organiser"].as_str().unwrap_or(""), x["turnout"], x["cause"].as_str().unwrap_or(""), if x["rowdy"].as_bool() == Some(true) { " (rowdy)" } else { "" })).fg(Color::Rgb(255, 150, 60)));
        }
        let sc = self.sc(lines.len());
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).scroll((sc, 0)).block(Block::bordered().title(" Politics ")), left);
        self.kind_feed(f, right, POL_KINDS, " Parties · Council · protests · elections ");
    }

    fn draw_transit(&self, f: &mut Frame, left: Rect, right: Rect) {
        let t = &self.transit;
        let r = &t["roads"];
        let b = &t["bus"];
        let m = &t["metro"];
        let pop = t["population"].as_u64().unwrap_or(0);
        let mut lines = vec![Line::from(vec![Span::styled("🚦 Getting around Eden", Style::new().bold().light_cyan()), Span::raw(format!("   population {pop}"))]), Line::from("")];
        lines.push(Line::from("🛣  Roads").bold().underlined());
        if r["built"].as_bool() == Some(true) {
            let q = r["condition"].as_f64().unwrap_or(0.0);
            let cg = r["congestion"].as_f64().unwrap_or(0.0);
            let ql = Line::from(format!("   {:.0} km · {} lanes · condition {} {:.0}%", r["km"].as_f64().unwrap_or(0.0), r["lanes"], bar(q), q * 100.0));
            lines.push(if q < 0.4 { ql.light_red() } else if q < 0.6 { ql.light_yellow() } else { ql.light_green() });
            let tl = Line::from(format!("   traffic {} {:.0}%{}", bar(cg.min(1.0)), cg * 100.0, if cg > 1.0 { "  🚗 JAMMED" } else { "" }));
            lines.push(if cg > 1.0 { tl.light_red() } else { tl.gray() });
        } else {
            lines.push(Line::from(format!("   dirt tracks — Town Hall paves roads once Eden has {} people", r["built_at_population"])).dark_gray());
        }
        lines.push(Line::from(""));
        lines.push(Line::from("🚌 Eden Bus Service").bold().underlined());
        if b["running"].as_bool() == Some(true) {
            lines.push(Line::from(format!("   {} buses (target {}) · {} riders today / {:.0} seats · ${:.2} a ride", b["buses"], t["bus_target"], b["riders_today"], b["seats"].as_f64().unwrap_or(0.0), b["fare"].as_f64().unwrap_or(0.0))));
            let ds: Vec<String> = b["drivers"].as_array().cloned().unwrap_or_default().iter().filter_map(|d| d.as_str().map(String::from)).collect();
            lines.push(Line::from(format!("   drivers: {}", ds.join(", "))).dark_gray());
        } else {
            lines.push(Line::from(format!("   not yet — buses start running when Eden reaches {} people ({} to go)", b["starts_at_population"], b["starts_at_population"].as_u64().unwrap_or(0).saturating_sub(pop))).dark_gray());
        }
        lines.push(Line::from(""));
        lines.push(Line::from("🚇 Eden Metro").bold().underlined());
        match m["stage"].as_str().unwrap_or("") {
            "open" => lines.push(Line::from(format!("   open since y{:.2} · {} riders today · ${:.0} a ride", m["opened"].as_f64().unwrap_or(0.0), m["riders_today"], m["fare"].as_f64().unwrap_or(0.0))).light_green()),
            "under construction" => {
                let pct = m["built_pct"].as_f64().unwrap_or(0.0);
                lines.push(Line::from(format!("   🚧 under construction {} {:.0}%", bar(pct.min(1.0)), pct * 100.0)).light_yellow());
            }
            _ => lines.push(Line::from(format!("   not yet — needs {} people, busy roads or buses, and ${:.0}k in the treasury to start", m["starts_at_population"], m["cost"].as_f64().unwrap_or(0.0) / 2000.0 + 10.0)).dark_gray()),
        }
        if let Some(ls) = t["lines"].as_array().filter(|l| !l.is_empty()) {
            lines.push(Line::from(""));
            lines.push(Line::from("🚉 Lines").bold().underlined());
            for l in ls {
                let col = match l["color"].as_str().unwrap_or("") { "yellow" => Color::Rgb(250, 210, 40), "red" => Color::Rgb(230, 60, 60), "blue" => Color::Rgb(70, 130, 240), "green" => Color::Rgb(60, 190, 100), _ => Color::White };
                let stage = match l["stage"].as_str().unwrap_or("") {
                    "open" => format!("{} riders / {} a day", l["riders_today"], l["capacity"]),
                    "building" => format!("🚧 {} {:.0}%", bar(l["built_pct"].as_f64().unwrap_or(0.0)), l["built_pct"].as_f64().unwrap_or(0.0) * 100.0),
                    _ => format!("planned — from {} people", l["needs_population"]),
                };
                lines.push(Line::from(vec![
                    Span::styled(format!("   {:<4}", l["id"].as_str().unwrap_or("")), Style::new().fg(Color::Black).bg(col).bold()),
                    Span::styled(format!(" {:<22}", l["name"].as_str().unwrap_or("")), Style::new().fg(col)),
                    Span::raw(stage),
                ]));
                let st: Vec<String> = l["stations"].as_array().cloned().unwrap_or_default().iter().filter_map(|x| x.as_str().map(String::from)).collect();
                lines.push(Line::from(format!("        {}", st.join(" · "))).dark_gray());
            }
        }
        lines.push(Line::from(""));
        lines.push(Line::from("🧭 How people get to work").bold().underlined());
        if let Some(c) = t["commutes"].as_object() {
            let total: u64 = c.values().filter_map(|v| v.as_u64()).sum();
            for (k, v) in c {
                let n = v.as_u64().unwrap_or(0);
                lines.push(Line::from(format!("   {:<16} {:>3}  {}", k, n, bar(n as f64 / total.max(1) as f64))));
            }
        }
        lines.push(Line::from(""));
        lines.push(Line::from("🪚 Old Mill Workshop").bold().underlined());
        let om = &t["old_mill"];
        let crew: Vec<String> = om["crew"].as_array().cloned().unwrap_or_default().iter().filter_map(|x| x.as_str().map(String::from)).collect();
        lines.push(Line::from(format!("   town crew {}/{}: {}", crew.len(), om["crew_target"], if crew.is_empty() { "hiring".into() } else { crew.join(", ") })));
        lines.push(Line::from(format!("   {} bikes repaired · public works {:.0}% cheaper", om["repairs_total"], om["public_works_discount"].as_f64().unwrap_or(0.0) * 100.0)).gray());
        match om["annex_tenant"]["company"].as_str() {
            Some(c) => lines.push(Line::from(format!("   factory floor leased to {c} (${:.0}/day)", om["annex_tenant"]["rent_per_day"].as_f64().unwrap_or(0.0))).light_green()),
            None => lines.push(Line::from("   factory floor: free to lease for a company that has outgrown its own").dark_gray()),
        }
        lines.push(Line::from(""));
        lines.push(Line::from(format!("   fares, last 30 days: ${:.0}", t["fares_last_30_days"].as_f64().unwrap_or(0.0))).dark_gray());
        let sc = self.sc(lines.len());
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).scroll((sc, 0)).block(Block::bordered().title(" Transit ")), left);
        self.kind_feed(f, right, TRANSIT_KINDS, " Roads · buses · metro ");
    }

    fn draw_stocks(&self, f: &mut Frame, left: Rect, right: Rect) {
        let m = &self.market;
        let spark = |v: &[f64]| -> String {
            const B: [char; 8] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
            let (lo, hi) = v.iter().fold((f64::MAX, f64::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
            v.iter().map(|x| if hi - lo < 1e-9 { B[3] } else { B[(((x - lo) / (hi - lo)) * 7.0).round() as usize] }).collect()
        };
        let nums = |v: &Value| v.as_array().cloned().unwrap_or_default().iter().filter_map(|x| x.as_f64()).collect::<Vec<f64>>();
        let pct = |x: &Value| x.as_f64().map(|c| format!("{:+.1}%", c * 100.0)).unwrap_or_else(|| "—".into());
        let col = |x: &Value| match x.as_f64() { Some(c) if c > 0.0 => Color::LightGreen, Some(c) if c < 0.0 => Color::LightRed, _ => Color::Gray };
        let e = &m["economy"];
        let mut lines = vec![Line::from(vec![Span::styled("📈 Eden Stock Exchange", Style::new().bold().light_cyan()), Span::raw(if m["open"].as_bool() == Some(true) { "" } else { "  (not open yet)" })])];
        match m["index"].as_f64() {
            Some(i) => {
                let ih = nums(&m["index_history"]);
                let ago = m["index_30d_ago"].as_f64();
                let ch = ago.map(|a| i / a - 1.0);
                lines.push(Line::from(vec![
                    Span::raw(format!("   Eden Index {i:.1}  ")),
                    Span::styled(ch.map(|c| format!("{:+.1}% 30d", c * 100.0)).unwrap_or_default(), Style::new().fg(if ch.unwrap_or(0.0) >= 0.0 { Color::LightGreen } else { Color::LightRed })),
                    Span::styled(format!("  {}", spark(&ih)), Style::new().light_cyan()),
                ]));
            }
            None => lines.push(Line::from("   no companies listed yet — a company needs a year in business and $15k a year in sales").dark_gray()),
        }
        lines.push(Line::from(format!("   GDP ${:.0}k/yr · ${:.0} per person · market cap ${:.0}k · exchange cash ${:.0}", e["gdp"].as_f64().unwrap_or(0.0) / 1000.0, e["per_person"].as_f64().unwrap_or(0.0), e["stock_market_cap"].as_f64().unwrap_or(0.0) / 1000.0, m["exchange_cash"].as_f64().unwrap_or(0.0))).gray());
        lines.push(Line::from(""));
        lines.push(Line::from(format!("   {:<24} {:>9} {:>7} {:>7} {:>9} {:>8}  {}", "Company", "Price", "1d", "30d", "Mkt cap", "Raised", "30-day")).bold().underlined());
        let mut ls = m["listings"].as_array().cloned().unwrap_or_default();
        ls.sort_by(|a, b| b["market_cap"].as_f64().unwrap_or(0.0).total_cmp(&a["market_cap"].as_f64().unwrap_or(0.0)));
        for l in &ls {
            let tag = if l["venture"].as_bool().unwrap_or(false) { "◆ " } else { "" };
            let name: String = format!("{tag}{}", l["company"].as_str().unwrap_or("")).chars().take(24).collect();
            lines.push(Line::from(vec![
                Span::raw(format!("   {name:<24} {:>9} ", format!("${:.2}", l["price"].as_f64().unwrap_or(0.0)))),
                Span::styled(format!("{:>7} ", pct(&l["change_1d"])), Style::new().fg(col(&l["change_1d"]))),
                Span::styled(format!("{:>7} ", pct(&l["change_30d"])), Style::new().fg(col(&l["change_30d"]))),
                Span::raw(format!("{:>9} {:>8}  ", format!("${:.0}k", l["market_cap"].as_f64().unwrap_or(0.0) / 1000.0), format!("${:.0}k", l["raised_for_company"].as_f64().unwrap_or(0.0) / 1000.0))),
                Span::styled(spark(&nums(&l["history"])), Style::new().fg(col(&l["change_30d"]))),
            ]));
            let holders: Vec<String> = l["top_holders"].as_array().cloned().unwrap_or_default().iter().take(3).map(|h| format!("{} {}", h[0].as_str().unwrap_or(""), h[1])).collect();
            lines.push(Line::from(format!("      listed y{:.2} at ${:.2} · fair ${:.2} · {} unsold · holders: {}", l["listed"].as_f64().unwrap_or(0.0), l["ipo_price"].as_f64().unwrap_or(0.0), l["fair_value"].as_f64().unwrap_or(0.0), l["unsold_ipo_shares"], holders.join(", "))).dark_gray());
        }
        let s = &m["sales_30d"];
        if s["days"].as_f64().unwrap_or(0.0) > 0.0 {
            let g = |k: &str| s[k].as_f64().unwrap_or(0.0);
            lines.push(Line::from(""));
            lines.push(Line::from(format!("🔻 Who's selling (last {:.0} days)", g("days"))).bold().underlined());
            lines.push(Line::from(format!("   {:.0} sales · {:.0} shares · ${:.0} · {} ${:.0} · {:.0} to pay bills, {:.0} taking profit, {:.0} in a panic", g("sellers"), g("shares"), g("value"), if g("gain") >= 0.0 { "gained" } else { "lost" }, g("gain").abs(), g("bills"), g("profit"), g("panic"))));
            if g("stuck") > 0.0 {
                lines.push(Line::from(format!("   {:.0} tries to sell (${:.0}) couldn't sell to the exchange — they left sell orders for other investors", g("stuck"), g("stuck_value"))).yellow());
            }
            let w = m["waiting_sales"].as_array().cloned().unwrap_or_default();
            if !w.is_empty() {
                let v: f64 = w.iter().map(|x| x["value"].as_f64().unwrap_or(0.0)).sum();
                lines.push(Line::from(format!("   ⏳ {} sell orders waiting for a buyer · ${v:.0}", w.len())).dark_gray());
            }
            for x in m["recent_sales"].as_array().cloned().unwrap_or_default().iter().take(8) {
                let gain = x["gain"].as_f64().unwrap_or(0.0);
                lines.push(Line::from(vec![
                    Span::raw(format!("   y{:.2} {} sold {} {} @ ${:.2} ({}) ", x["year"].as_f64().unwrap_or(0.0), x["seller"].as_str().unwrap_or(""), x["qty"], x["company"].as_str().unwrap_or(""), x["price"].as_f64().unwrap_or(0.0), x["why"].as_str().unwrap_or(""))),
                    Span::styled(format!("{}${:.0}", if gain >= 0.0 { "+" } else { "-" }, gain.abs()), Style::new().fg(if gain >= 0.0 { Color::LightGreen } else { Color::LightRed })),
                ]));
            }
        }
        lines.push(Line::from(""));
        lines.push(Line::from("💼 Biggest investors").bold().underlined());
        for x in m["top_investors"].as_array().cloned().unwrap_or_default().iter().take(8) {
            lines.push(Line::from(format!("   {:<20} ${:.0}", x[0].as_str().unwrap_or(""), x[1].as_f64().unwrap_or(0.0))));
        }
        let sc = self.sc(lines.len());
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).scroll((sc, 0)).block(Block::bordered().title(" Stocks ")), left);
        self.kind_feed(f, right, STOCK_KINDS, " IPOs · trades · surges & crashes ");
    }

    fn draw_bank(&self, f: &mut Frame, left: Rect, right: Rect) {
        let b = &self.bank;
        let n = |k: &str| b[k].as_f64().unwrap_or(0.0);
        let profit = n("interest_earned") + n("invest_income") - n("interest_paid") - n("written_off");
        let mut lines = vec![
            Line::from(vec![Span::styled("🏦 Eden Savings Bank", Style::new().bold().light_green()), Span::raw("  chartered by Town Hall")]),
            Line::from(format!("   savings earn {:.1}% a year (first $20k) · loans from {:.0}%", n("savings_rate") * 100.0, n("base_loan_rate") * 100.0)).gray(),
            Line::from(format!("   staff: {}", b["staff"].as_array().map(|v| v.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(", ")).filter(|s| !s.is_empty()).unwrap_or_else(|| "hiring".into()))).gray(),
            Line::from(""),
            Line::from("Balance sheet").bold().underlined(),
            Line::from(format!("   deposits   ${:>10.0}", n("deposits"))),
            Line::from(format!("   on loan    ${:>10.0}", n("lent"))),
            Line::from(format!("   reserves   ${:>10.0}", n("reserves"))),
            Line::from(format!("   capital    ${:>10.0}", n("equity"))).fg(if n("equity") >= 0.0 { Color::LightGreen } else { Color::LightRed }),
            Line::from(format!(
                "   interest earned ${:.0} + investments ${:.0} − paid to savers ${:.0} − written off ${:.0} = {}${:.0}",
                n("interest_earned"), n("invest_income"), n("interest_paid"), n("written_off"), if profit < 0.0 { "−" } else { "" }, profit.abs()
            )).dark_gray(),
            Line::from(format!("   loans repaid {} · rejected {} · defaults {}", b["loans_repaid"], b["loans_rejected"], b["defaulters"].as_array().map(|v| v.len()).unwrap_or(0))).dark_gray(),
            Line::from(""),
            Line::from("💳 Open loans").bold().underlined(),
        ];
        let loans = b["loans"].as_array().cloned().unwrap_or_default();
        if loans.is_empty() {
            lines.push(Line::from("   nobody owes the bank anything right now").dark_gray());
        }
        for l in &loans {
            let late = l["missed"].as_u64().unwrap_or(0);
            let paid = 1.0 - l["balance"].as_f64().unwrap_or(0.0) / (l["principal"].as_f64().unwrap_or(1.0) * (1.0 + l["rate"].as_f64().unwrap_or(0.0))).max(1.0);
            lines.push(Line::from(format!(
                "   {:<18} {} owes ${:.0} of ${:.0} at {:.0}% · ${:.0}/day · {}{}",
                l["borrower"].as_str().unwrap_or(""), bar(paid.clamp(0.0, 1.0)), l["balance"].as_f64().unwrap_or(0.0), l["principal"].as_f64().unwrap_or(0.0),
                l["rate"].as_f64().unwrap_or(0.0) * 100.0, l["daily"].as_f64().unwrap_or(0.0), l["purpose"].as_str().unwrap_or(""),
                if late > 0 { format!("  ⚠ {late} days behind") } else { String::new() }
            )).fg(if late > 10 { Color::LightRed } else if late > 0 { Color::Yellow } else { Color::Gray }));
        }
        lines.push(Line::from(""));
        lines.push(Line::from("💰 Savers").bold().underlined());
        let savers = b["savers"].as_array().cloned().unwrap_or_default();
        let top = savers.first().and_then(|x| x["balance"].as_f64()).unwrap_or(1.0).max(1.0);
        lines.push(Line::from(format!("   {} accounts (scroll with PgUp/PgDn or the mouse wheel)", savers.len())).dark_gray());
        for sv in savers.iter() {
            let v = sv["balance"].as_f64().unwrap_or(0.0);
            lines.push(Line::from(format!("   {:<18} {} ${:.0}", sv["name"].as_str().unwrap_or(""), bar(v / top), v)).light_green());
        }
        // Children's inheritance, locked until they turn 18.
        let locked = b["children_locked"].as_array().cloned().unwrap_or_default();
        if !locked.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from("🔒 Locked for children (released at 18)").bold().underlined());
            let ltop = locked.first().and_then(|x| x["balance"].as_f64()).unwrap_or(1.0).max(1.0);
            for c in &locked {
                let v = c["balance"].as_f64().unwrap_or(0.0);
                lines.push(Line::from(format!(
                    "   {:<18} {} ${:.0}   age {:.0} · unlocks in {:.1} years",
                    c["name"].as_str().unwrap_or(""), bar(v / ltop), v, c["age"].as_f64().unwrap_or(0.0), c["unlocks_in_years"].as_f64().unwrap_or(0.0)
                )).light_cyan());
            }
        }
        let bad = b["defaulters"].as_array().cloned().unwrap_or_default();
        if !bad.is_empty() {
            lines.push(Line::from(""));
            lines.push(Line::from(format!("⛔ Bad credit: {}", bad.iter().filter_map(|x| x["name"].as_str()).collect::<Vec<_>>().join(", "))).light_red());
        }
        let sc = self.sc(lines.len());
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).scroll((sc, 0)).block(Block::bordered().title(" Bank ")), left);
        self.kind_feed(f, right, BANK_KINDS, " Accounts · loans · repayments · defaults ");
    }

    fn draw_family(&self, f: &mut Frame, left: Rect, right: Rect) {
        let mut lines: Vec<Line> = vec![];
        let fam = self.detail["family"].as_array().cloned().unwrap_or_default();
        if fam.is_empty() {
            lines.push(Line::from("Select a being with ↑/↓ to see their tree.").dark_gray());
        }
        for l in fam {
            let t = l.as_str().unwrap_or("").to_string();
            let st = if t.contains('✝') { Style::new().dark_gray() } else if t.starts_with("Grandparents") || t.starts_with("Parents") || t.starts_with("Siblings") { Style::new().light_cyan() } else { Style::new() };
            lines.push(Line::styled(t, st));
        }
        let who = self.detail["agent"]["name"].as_str().unwrap_or("—").to_string();
        let sc = self.sc(lines.len());
        f.render_widget(Paragraph::new(lines).scroll((sc, 0)).block(Block::bordered().title(format!(" 🌳 {who}'s family tree "))), left);
        let mut all: Vec<Line> = vec![];
        for fam in &self.families {
            for l in fam.as_array().cloned().unwrap_or_default() {
                let t = l.as_str().unwrap_or("").to_string();
                all.push(Line::styled(t.clone(), if t.contains('✝') { Style::new().dark_gray() } else { Style::new().fg(Color::Rgb(170, 220, 170)) }));
            }
            all.push(Line::from(""));
        }
        if all.is_empty() {
            all.push(Line::from("No children born in Eden yet — every family tree starts with the first baby.").dark_gray());
        }
        f.render_widget(Paragraph::new(all).block(Block::bordered().title(" Every family line in Eden ")), right);
    }

    fn draw_calendar(&self, f: &mut Frame, left: Rect, right: Rect) {
        let today = self.status["weekday"].as_str().unwrap_or("");
        let days = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
        let strip: Vec<Span> = days
            .iter()
            .enumerate()
            .flat_map(|(i, d)| {
                let st = if *d == today { Style::new().black().on_yellow().bold() } else if i >= 5 { Style::new().light_green() } else { Style::new().gray() };
                [Span::styled(format!(" {} ", &d[..3]), st), Span::raw(" ")]
            })
            .collect();
        let mut lines = vec![Line::from(strip), Line::from("  weekdays: work 9–5 · weekends: day-outs, matches, lie-ins").dark_gray(), Line::from("")];
        lines.push(Line::from("🎉 Coming up").bold().underlined());
        let year = self.status["year"].as_f64().unwrap_or(0.0);
        for fe in self.civic["festivals"].as_array().cloned().unwrap_or_default() {
            let d = ((fe["year"].as_f64().unwrap_or(0.0) - year) * 365.0).max(0.0);
            lines.push(Line::from(format!("   {:<22} in {:>3.0} days", fe["name"].as_str().unwrap_or(""), d)).fg(Color::Rgb(255, 170, 200)));
        }
        let el = ((self.civic["next_election"].as_f64().unwrap_or(0.0) - year) * 365.0).max(0.0);
        lines.push(Line::from(format!("   {:<22} in {:>3.0} days", "🗳 Mayoral election", el)).fg(Color::Rgb(255, 215, 120)));
        lines.push(Line::from(""));
        lines.push(Line::from("🌀 Going through something").bold().underlined());
        for a in self.agents.iter().filter(|a| a["crisis"].as_bool() == Some(true)) {
            lines.push(Line::from(format!("   {} — mid-life crisis", a["name"].as_str().unwrap_or(""))).fg(Color::Rgb(200, 170, 230)));
        }
        for a in self.agents.iter().filter(|a| a["pregnant"].as_bool() == Some(true)) {
            lines.push(Line::from(format!("   {} — expecting a baby", a["name"].as_str().unwrap_or(""))).light_magenta());
        }
        let sc = self.sc(lines.len());
        f.render_widget(Paragraph::new(lines).wrap(Wrap { trim: false }).scroll((sc, 0)).block(Block::bordered().title(" Calendar ")), left);
        self.kind_feed(f, right, CAL_KINDS, " Weekends · festivals · sports · ups & downs ");
    }

    fn draw_footer(&self, f: &mut Frame, r: Rect) {
        let text = if let Some((m, t)) = &self.flash {
            if t.elapsed() < Duration::from_secs(4) { m.clone() } else { String::new() }
        } else {
            String::new()
        };
        let help = " 1-9 screens  click/arrows: places  S sell shop  s spawn  m/f  O opus  w whisper  b bless  x smite  p pause  Tab feed  ? help  q quit ";
        let line = if text.is_empty() { Line::from(help).dark_gray() } else { Line::from(text).yellow() };
        f.render_widget(Paragraph::new(line), r);
    }
}

fn kind_icon(k: &str) -> &'static str {
    match k {
        "home" => "🏠",
        "supermarket" => "🛒",
        "research_lab" => "🔬",
        "office" => "🏢",
        "workshop" => "🔧",
        "park" => "🌳",
        "cafe" => "☕",
        "hospital" => "🏥",
        "chapel" => "⛪",
        "cemetery" => "🪦",
        "pub" => "🍺",
        "sports" => "⚽",
        "restaurant" => "🍝",
        "bank" => "🏦",
        _ => "📍",
    }
}

fn kind_color(k: &str) -> Color {
    match k {
        "home" => Color::LightBlue,
        "supermarket" => Color::LightGreen,
        "research_lab" => Color::LightCyan,
        "office" | "workshop" => Color::Gray,
        "park" => Color::Green,
        "cafe" => Color::Rgb(200, 150, 100),
        "hospital" => Color::LightRed,
        "chapel" => Color::LightMagenta,
        "cemetery" => Color::DarkGray,
        "pub" => Color::Rgb(220, 170, 60),
        "sports" => Color::LightGreen,
        "restaurant" => Color::Rgb(255, 140, 100),
        _ => Color::White,
    }
}

fn tier_color(t: &str) -> Color {
    match t {
        "opus" => Color::Yellow,
        "sonnet" => Color::Magenta,
        _ => Color::Cyan,
    }
}

fn activity_icon(act: &str, status: &str, busy: bool) -> &'static str {
    if busy {
        return "💬";
    }
    if status == "asleep" {
        return "💤";
    }
    match act {
        "sleeping" => "😴",
        "resting" => "🛋",
        "eating" => "🍲",
        "shopping" => "🛍",
        "working" => "💼",
        "researching" => "🧪",
        "strolling" => "🚶",
        "socializing" => "🗣",
        "recovering" => "🩹",
        "studying" => "📚",
        "playing" => "🧸",
        _ => "·",
    }
}

fn bar(v: f64) -> String {
    let n = (v.clamp(0.0, 1.0) * 5.0).round() as usize;
    format!("{}{}", "█".repeat(n), "░".repeat(5 - n))
}

fn centered(area: Rect, w: u16, h: u16) -> Rect {
    let w = w.min(area.width);
    let h = h.min(area.height);
    Rect { x: area.x + (area.width - w) / 2, y: area.y + (area.height - h) / 2, width: w, height: h }
}

fn ev_color(k: &str) -> Color {
    match k {
        "kiss" | "first_night" | "baby_plans" | "pregnancy" | "cared_for" | "craving" => Color::LightMagenta,
        "one_night_stand" => Color::Rgb(220, 120, 200),
        "declined" | "waited" => Color::Rgb(170, 170, 220),
        "election_called" | "candidate" | "campaign" | "election_result" | "recall" | "mayor_gone" | "campaign_donation" | "campaign_ad" | "bought_mayor" => Color::Rgb(255, 215, 120),
        "for_sale" | "acquisition" | "business_for_sale" | "business_sold" | "lease_signed" | "lease_renewed" | "hired" | "restaurant_opened" | "advert" | "job_offer" | "job_change" => Color::Rgb(120, 220, 200),
        "job_rejected" | "miscarriage" | "diagnosis" | "revenge" => Color::Rgb(230, 120, 120),
        "match" | "day_out" | "talent_show" | "gig" | "taught" | "dined" => Color::Rgb(150, 210, 255),
        "helped" | "comfort" | "sympathy" | "let_go" => Color::Rgb(140, 220, 140),
        "midlife_start" | "midlife" | "midlife_over" | "mood_swing" | "period" | "period_late" | "negative_test" | "morning_sickness" | "maternity_leave" => Color::Rgb(200, 170, 230),
        "speech" => Color::White,
        "love" | "wedding" | "engagement" | "birth" => Color::LightMagenta,
        "death" | "accident" | "heartbreak" | "grief" | "divorce" | "breakup" | "rejection" | "alimony_missed" | "evicted" | "rent_missed" | "support_missed" | "jailed" => Color::LightRed,
        "protest" | "petition" | "no_confidence" | "veto" | "protest_scuffle" | "budget_warning" | "budget_cut" | "budget_report" => Color::Rgb(255, 150, 60),
        "law_passed" | "law_repealed" | "council_elected" | "veto_overridden" | "acting_mayor" | "parties_formed" | "party_founded" => Color::Rgb(120, 180, 255),
        "party_joined" | "party_failed" | "party_dissolved" | "party_switch" | "motion_failed" | "petition_failed" | "no_confidence_failed" => Color::Rgb(150, 160, 200),
        "case_filed" | "verdict" | "settled" | "lawyer_hired" | "judge_appointed" | "court_opened" | "released" => Color::LightMagenta,
        "police_founded" | "police_hired" | "police_solved" => Color::Rgb(90, 140, 255),
        "police_cut" | "police_dismissed" | "cold_case" => Color::Rgb(120, 130, 170),
        "business_founded" | "discovery" | "progress" => Color::LightGreen,
        "product_created" | "product_launched" | "contract" => Color::LightCyan,
        "promotion" | "mind_growth" | "ascension" | "mastery" | "windfall" => Color::LightYellow,
        "birthday" | "anniversary" | "party" | "festival" | "party_kiss" | "pet" => Color::Rgb(255, 170, 200),
        "good_deed" | "donation" => Color::Rgb(140, 220, 140),
        "bad_deed" | "theft" | "theft_caught" | "karma" | "bar_fight" | "party_fight" | "anniversary_forgotten" => Color::Rgb(230, 120, 80),
        "drunk" | "drunk_flirt" | "illness" => Color::Rgb(190, 160, 220),
        "research_started" | "lab_note" | "collaboration" => Color::LightCyan,
        "research_failed" => Color::Rgb(220, 140, 90),
        "purchase" => Color::Rgb(170, 150, 110),
        "gift" | "playful" => Color::LightMagenta,
        "tease" => Color::Rgb(230, 190, 120),
        "cry" | "cheating_discovered" => Color::Rgb(120, 160, 255),
        "affair" | "affair_ended" | "forgiven" => Color::Rgb(200, 90, 160),
        "creation" | "omen" | "divine_whisper" | "prayer" | "blessing" | "genesis" => Color::Yellow,
        "small_talk" | "bond" => Color::Gray,
        _ => Color::DarkGray,
    }
}

#[derive(Clone)]
struct Params {
    screen: Screen,
    show_dead: bool,
    last_event: u64,
    last_talk: u64,
    view: View,
    selected: Option<u64>,
    /// Also fetch the slow, rarely-changing data (shop stats, research, products).
    slow: bool,
}

#[derive(Default)]
struct Fetched {
    view: Option<View>,
    screen: Option<Screen>,
    inside: Option<(u64, Value)>,
    election: Option<Value>,
    status: Option<Result<Value, String>>,
    agents: Option<Value>,
    events: Option<Value>,
    talk: Option<Value>,
    products: Option<Value>,
    shops: Option<Value>,
    research: Option<Value>,
    civic: Option<Value>,
    families: Option<Value>,
    view_events: Option<Value>,
    market: Option<Value>,
    wealth: Option<Value>,
    ventures: Option<Value>,
    growth: Option<Value>,
    transit: Option<Value>,
    bank: Option<Value>,
    businesses: Option<Value>,
    places: Option<Value>,
    detail: Option<(u64, Value)>,
}

fn fetch(c: &Client, p: &Params) -> Fetched {
    let mut f = Fetched { view: Some(p.view), screen: Some(p.screen), ..Default::default() };
    match c.get("/status") {
        Ok(s) => f.status = Some(Ok(s)),
        Err(e) => {
            f.status = Some(Err(e.to_string()));
            return f;
        }
    }
    f.agents = c.get(if p.show_dead { "/agents?all=true" } else { "/agents" }).ok();
    f.events = c.get(&format!("/events?since={}&limit=200", p.last_event)).ok();
    f.talk = c.get(&format!("/conversations?since={}&limit=2000", p.last_talk)).ok();
    if p.slow {
        f.products = c.get("/products").ok();
        f.shops = c.get("/shops").ok();
        f.research = c.get("/research").ok();
    }
    f.civic = c.get("/civic").ok();
    if p.view == View::Family {
        f.families = c.get("/families").ok();
    }
    if let Screen::Inside(id) = p.screen {
        if let Ok(v) = c.get(&format!("/place/{id}")) {
            f.inside = Some((id, v));
        }
    }
    if p.screen == Screen::Election {
        f.election = c.get("/election").ok();
        f.view_events = c.get(&format!("/events?kinds={}&limit=300", election::CAMPAIGN_KINDS.join(","))).ok();
    }
    if p.screen == Screen::Map {
        f.transit = c.get("/transit").ok();
    }
    let kinds: Option<&[&str]> = if p.screen != Screen::Board { None } else { match p.view {
        View::Love => Some(LOVE_KINDS),
        View::Civic => Some(CIVIC_KINDS),
        View::Economy => Some(ECON_KINDS),
        View::Calendar => Some(CAL_KINDS),
        View::Bank => Some(BANK_KINDS),
        View::Politics => Some(POL_KINDS),
        View::Stocks => Some(STOCK_KINDS),
        View::Transit => Some(TRANSIT_KINDS),
        View::Ventures => Some(ventures::VENTURE_KINDS),
        _ => None,
    } };
    if let Some(k) = kinds {
        f.view_events = c.get(&format!("/events?kinds={}&limit=300", k.join(","))).ok();
    }
    if matches!(p.view, View::Stocks | View::Economy) {
        f.market = c.get("/market").ok();
    }
    if p.view == View::Economy {
        f.growth = c.get("/growth").ok();
    }
    if p.view == View::Wealth && p.screen == Screen::Board {
        f.wealth = c.get("/wealth").ok();
    }
    if p.view == View::Ventures && p.screen == Screen::Board {
        f.ventures = c.get("/ventures").ok();
    }
    if p.view == View::Transit {
        f.transit = c.get("/transit").ok();
    }
    if matches!(p.view, View::Economy | View::Bank) {
        f.bank = c.get("/bank").ok();
        f.businesses = c.get("/businesses").ok();
    }
    f.places = c.get("/places").ok();
    if let Some(id) = p.selected {
        if let Ok(d) = c.get(&format!("/agents/{id}")) {
            f.detail = Some((id, d));
        }
    }
    f
}
