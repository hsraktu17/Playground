//! The Port of Eden: a deep-water harbour where the railway meets the sea.
//!
//! * Once the railway is open (the port needs a freight line inland) and Town
//!   Hall can fund it, the mayor approves a harbour on the coast south-east of
//!   the Danube delta: about a month to build the breakwater, the quay
//!   wall, the piers and the cranes.
//! * Open, ships call every day, fewer in a winter gale (sometimes none):
//!   - Exports: firms with products to sell ship some of them abroad, at a
//!     world price a little under Eden's shop price. The maker, the inventors
//!     (royalties) and the town (customs) all get their share, as with a sale at
//!     home. Car makers ship more cars out.
//!   - Imports: grain, coffee and spices off the ships make food in Eden's
//!     supermarkets cheaper.
//!   - Cruise ships at weekends bring visitors, who spend in the town.
//!   - Harbour dues per ship and a customs cut of exports go to Town Hall; it
//!     pays the harbour crew and the upkeep.
//!
//! All rule-based.

use super::*;
use serde_json::json;

pub const PORT_NAME: &str = "Port of Eden";
const PORT_POP: usize = 200;
const PORT_COST: f64 = 400_000.0;
const PORT_DAYS: f64 = 30.0;
const PORT_CREW: usize = 8;
const PORT_UPKEEP: f64 = 120.0;
/// Harbour dues per ship that calls.
const DUES: f64 = 220.0;
/// Customs: the town's cut of every export.
const CUSTOMS: f64 = 0.04;
/// Abroad, Eden's goods fetch a little less than in its own shops.
const WORLD_PRICE: f64 = 0.85;
/// How much cheaper food gets with the ships bringing it in.
pub const IMPORT_FOOD: f64 = 0.92;
/// Each night a ship stays tied up at the quay.
const BERTH_FEE: f64 = 140.0;
/// Each ship riding out a gale at anchor off the breakwater.
const ANCHORAGE_FEE: f64 = 60.0;
/// The town's cut of everything landed.
const IMPORT_DUTY: f64 = 0.05;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Seaport {
    /// "" (not yet), "building" or "open".
    #[serde(default)]
    pub stage: String,
    #[serde(default)]
    pub started: Option<f64>,
    #[serde(default)]
    pub opened: Option<f64>,
    #[serde(default)]
    pub spent: f64,
    #[serde(default)]
    pub staff: Vec<AgentId>,
    #[serde(default)]
    pub ships_today: u32,
    #[serde(default)]
    pub cruise_today: u32,
    #[serde(default)]
    pub storm_today: bool,
    #[serde(default)]
    pub exports_today: f64,
    #[serde(default)]
    pub imports_today: f64,
    #[serde(default)]
    pub dues_today: f64,
    #[serde(default)]
    pub ships_total: u64,
    #[serde(default)]
    pub exports_total: f64,
    #[serde(default)]
    pub imports_total: f64,
    #[serde(default)]
    pub dues_total: f64,
    /// This month's exports by firm, for the monthly report.
    #[serde(default)]
    pub month: BTreeMap<u64, f64>,
    #[serde(default)]
    pub month_no: i64,
    /// The last few cargoes, newest last: (year, text).
    #[serde(default)]
    pub log: Vec<(f64, String)>,
    #[serde(default)]
    pub last_storm_log: f64,
    /// Everything that has crossed the quay, item by item: "out|<product>" and "in|<cargo>".
    #[serde(default)]
    pub ledger: BTreeMap<String, TradeLine>,
    /// The latest shipments, newest last.
    #[serde(default)]
    pub shipments: Vec<Shipment>,
    /// One row per day the port was open: (year, exports $, imports $, ships).
    #[serde(default)]
    pub days: Vec<(f64, f64, f64, u32)>,
    /// Port taxes and fees: today and all time, by kind.
    #[serde(default)]
    pub tax_today: BTreeMap<String, f64>,
    #[serde(default)]
    pub tax_total: BTreeMap<String, f64>,
    /// Ships still tied up from yesterday, and those waiting at anchor.
    /// Exports shipped today by other routes (cars, export deals), folded into the day's totals.
    #[serde(default)]
    pub side_exports: f64,
    #[serde(default)]
    pub side_customs: f64,
    #[serde(default)]
    pub berthed: u32,
    #[serde(default)]
    pub at_anchor: u32,
}

/// One item's running total through the port.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TradeLine {
    pub dir: String,
    pub item: String,
    /// Who made it (exports) or what kind of cargo it is (imports).
    pub firm: String,
    pub units: u64,
    pub value: f64,
    pub loads: u32,
    pub first: f64,
    pub last: f64,
    /// Where it went to or came from, and how many loads.
    pub partners: BTreeMap<String, u32>,
}

/// One load across the quay.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Shipment {
    pub year: f64,
    pub dir: String,
    pub item: String,
    pub firm: String,
    pub units: u32,
    pub unit: String,
    pub value: f64,
    pub partner: String,
    pub ship: String,
}

/// Where the ships come from and go to.
const WORLD_PORTS: &[&str] = &["Hamburg", "Rotterdam", "Genoa", "Marseille", "Lisbon", "Piraeus", "Istanbul", "Odessa", "Alexandria", "Valencia", "Trieste", "Antwerp", "Naples", "Constanța", "Tangier", "New York"];
const SHIPS: &[&str] = &["MV Danubia", "SS Morning Star", "MV Adriatic", "SS Helena", "MV Northwind", "SS Corvina", "MV Sea Lark", "SS Old Harbour", "MV Bluefin", "SS Mariana", "MV Saltmarsh", "SS Aurora"];
/// Cargo coming in: (what, kind, unit, value per unit range).
const IMPORTS: &[(&str, &str, &str, f64, f64)] = &[
    ("grain", "food", "tonnes", 18.0, 30.0), ("coffee", "food", "sacks", 9.0, 16.0), ("cocoa", "food", "sacks", 8.0, 14.0), ("tea", "food", "chests", 12.0, 20.0),
    ("spices", "food", "crates", 20.0, 40.0), ("rice", "food", "tonnes", 15.0, 26.0), ("oranges and lemons", "food", "crates", 3.0, 6.0), ("salt fish", "food", "barrels", 6.0, 11.0),
    ("cotton bales", "raw material", "bales", 10.0, 18.0), ("timber", "raw material", "tonnes", 12.0, 22.0), ("copper ingots", "metal", "tonnes", 60.0, 110.0),
    ("wool", "raw material", "bales", 9.0, 16.0), ("coal", "fuel", "tonnes", 5.0, 9.0), ("oil drums", "fuel", "drums", 7.0, 12.0), ("rubber", "raw material", "tonnes", 30.0, 55.0),
    ("machine parts", "machinery", "crates", 40.0, 90.0),
];


impl Seaport {
    fn record(&mut self, sh: Shipment) {
        let key = format!("{}|{}", sh.dir, sh.item);
        let l = self.ledger.entry(key).or_insert_with(|| TradeLine { dir: sh.dir.clone(), item: sh.item.clone(), firm: sh.firm.clone(), first: sh.year, ..Default::default() });
        l.units += sh.units as u64;
        l.value += sh.value;
        l.loads += 1;
        l.last = sh.year;
        l.firm = sh.firm.clone();
        *l.partners.entry(sh.partner.clone()).or_default() += 1;
        self.shipments.push(sh);
        if self.shipments.len() > 120 {
            self.shipments.remove(0);
        }
    }
}

impl World {
    pub(super) fn port_open(&self) -> bool {
        self.civic.port.stage == "open"
    }

    /// Food in the shops costs this much more or less because of the port.
    pub(super) fn port_food_mult(&self) -> f64 {
        if self.port_open() { IMPORT_FOOD } else { 1.0 }
    }

    /// Goods sold abroad by some other route (car makers, firms' export deals) go out through the port once it is
    /// open: the load is logged in the trade ledger and the town takes its customs cut, which this returns so the
    /// seller can pay it. Before the port opens nothing is logged and nothing is due.
    pub(super) fn port_export(&mut self, item: &str, firm: &str, units: u32, unit: &str, value: f64) -> f64 {
        if !self.port_open() || units == 0 || value <= 0.0 {
            return 0.0;
        }
        let cut = value * CUSTOMS;
        self.book("customs", cut);
        let year = self.year;
        let pm = &mut self.civic.port;
        pm.record(Shipment { year, dir: "out".into(), item: item.into(), firm: firm.into(), units, unit: unit.into(), value, partner: pick(WORLD_PORTS).to_string(), ship: pick(SHIPS).to_string() });
        pm.side_exports += value;
        pm.side_customs += cut;
        cut
    }

    /// Export deals ship more on days the freighters are in.
    pub(super) fn port_export_boost(&self) -> f64 {
        if self.port_open() && self.civic.port.ships_today > 0 { 1.3 } else { 1.0 }
    }

    /// Extra cars sold abroad on a day the ships call.
    pub(super) fn port_car_boost(&self) -> f64 {
        if self.port_open() { 0.05 * self.civic.port.ships_today as f64 } else { 0.0 }
    }

    /// Daily, from transit_day.
    pub(super) fn seaport_day(&mut self) {
        let pop = self.alive_count();
        let th = self.town_hall();
        let by = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        let year = self.year;
        let p = self.civic.port.clone();
        match p.stage.as_str() {
            "" => {
                if pop >= PORT_POP && self.rail_open() && !self.austerity() && self.civic.treasury > PORT_COST * 0.4 + 50_000.0 {
                    self.ensure_named(PORT_NAME, PlaceKind::Office, "Engineers survey the coast south-east of the Danube delta and stake out a harbour where the railway reaches the sea.");
                    let pm = &mut self.civic.port;
                    pm.stage = "building".into();
                    pm.started = Some(year);
                    let at = self.works(PORT_NAME);
                    self.log(
                        "port_approved",
                        GOD_ID,
                        self.civic.mayor,
                        at.or(Some(th)),
                        format!("{by} approved the Port of Eden: a deep-water harbour where the railway meets the sea, with a quay, two piers and cranes — about {PORT_DAYS:.0} days of work and ${PORT_COST:.0}. Eden's firms will be able to sell abroad."),
                        json!({"cost": PORT_COST}),
                    );
                }
            }
            "building" => {
                let daily = PORT_COST / PORT_DAYS;
                let at = self.works(PORT_NAME);
                if self.civic.treasury > daily + 10_000.0 {
                    self.book("port construction", -daily * self.works_discount());
                    self.civic.port.spent += daily;
                } else if chance(0.03) {
                    self.log("port_stalled", GOD_ID, None, at, format!("Work on the harbour stopped — Town Hall is short of money ({:.0}% built).", 100.0 * p.spent / PORT_COST), json!({}));
                }
                let pct = self.civic.port.spent / PORT_COST;
                let before = p.spent / PORT_COST;
                if (before * 4.0).floor() < (pct * 4.0).floor() && pct < 1.0 {
                    let what = ["the breakwater is in", "the quay wall and the piers are up", "the cranes are standing"][((pct * 4.0).floor() as usize).clamp(1, 3) - 1];
                    self.log("port_progress", GOD_ID, None, at, format!("The Port of Eden is {:.0}% built — {what}.", pct * 100.0), json!({"pct": pct}));
                }
                if pct >= 1.0 {
                    let pm = &mut self.civic.port;
                    pm.stage = "open".into();
                    pm.opened = Some(year);
                    pm.month_no = (year * 12.0).floor() as i64;
                    if let Some(s) = at {
                        let crew = self.crew_of(vec![], PORT_CREW, s, PORT_NAME, "port_hired", "dock worker");
                        self.civic.port.staff = crew;
                    }
                    self.log(
                        "port_opened",
                        GOD_ID,
                        self.civic.mayor,
                        at,
                        "The Port of Eden opened: the first freighter tied up at the new quay to ship horns and a crowd on the breakwater. Ships call every day now — Eden's goods go out to the world, and grain, coffee and spices come in.".to_string(),
                        json!({}),
                    );
                    if let Some(m) = self.civic.mayor {
                        self.feel(m, "proud");
                    }
                }
            }
            _ => self.ships_day(),
        }
    }

    fn ships_day(&mut self) {
        let pop = self.alive_count();
        let year = self.year;
        let at = self.works(PORT_NAME);
        let weekend = self.is_weekend();
        if let Some(s) = at {
            let crew = self.civic.port.staff.clone();
            let crew = self.crew_of(crew, PORT_CREW, s, PORT_NAME, "port_hired", "dock worker");
            self.civic.port.staff = crew;
        }
        // ---- The weather: a gale keeps ships at anchor. ----
        let storm = if self.season() == "winter" { chance(0.12) } else if self.is_rainy() { chance(0.05) } else { chance(0.01) };
        let full = (2 + pop as u32 / 220).min(10);
        let ships = if storm { rand::random_range(0..=full / 3) } else { (full as f64 * rf(0.6, 1.3) as f64).round() as u32 };
        if storm && year - self.civic.port.last_storm_log > 20.0 / 365.0 {
            self.civic.port.last_storm_log = year;
            self.log("port_storm", GOD_ID, None, at, format!("A gale off the sea kept the ships at anchor — only {ships} made it into the Port of Eden today."), json!({"ships": ships}));
        }
        let crew = self.civic.port.staff.len().max(1) as f64;
        let handled = (crew / PORT_CREW as f64).min(1.0);
        // ---- Exports: a few of Eden's products go out on each ship. ----
        let mut on_sale: Vec<(u64, f64)> = self
            .products
            .values()
            .filter(|p| p.business.and_then(|b| self.businesses.get(&b)).map(|b| !b.closed).unwrap_or(false))
            .map(|p| (p.id, p.price))
            .collect();
        let mut exports = 0.0;
        let mut customs = 0.0;
        let picks = (ships as usize * 3).min(on_sale.len());
        for _ in 0..picks {
            let i = rand::random_range(0..on_sale.len());
            let (pid, price) = on_sale.swap_remove(i);
            let units = ((260.0 / price.max(5.0)).clamp(1.0, 40.0) * rf(0.5, 1.8) as f64 * handled).round() as u32;
            if units == 0 {
                continue;
            }
            // Sold abroad at the world price: shrink the price for this sale, then put it back.
            let home = self.products[&pid].price;
            self.products.get_mut(&pid).unwrap().price = home * WORLD_PRICE;
            let gross = self.record_sale(pid, units, None);
            self.products.get_mut(&pid).unwrap().price = home;
            let firm = self.products[&pid].business.and_then(|b| self.businesses.get(&b)).map(|b| b.name.clone()).unwrap_or_default();
            let item = self.products[&pid].name.clone();
            self.civic.port.record(Shipment { year, dir: "out".into(), item, firm, units, unit: "units".into(), value: gross, partner: pick(WORLD_PORTS).to_string(), ship: pick(SHIPS).to_string() });
            let cut = gross * CUSTOMS;
            if let Some(b) = self.products[&pid].business {
                if let Some(bz) = self.businesses.get_mut(&b) {
                    bz.funds -= cut;
                }
                self.biz_book(b, "export customs", -cut);
                *self.civic.port.month.entry(b).or_default() += gross;
            }
            exports += gross;
            customs += cut;
        }
        // ---- Imports: food off the ships (the saving shows up as lower supermarket prices). ----
        let mut imports = 0.0;
        let mut last_cargo = "";
        // What Eden needs from abroad: about $6 a resident a day, split across the ships that came in. Food
        // cargo shrinks as Eden's own farms grow more of it.
        // Plus the raw materials Eden's makers need for what they ship out: about 45% of yesterday's exports.
        let made = self.civic.port.days.last().map(|d| d.1).unwrap_or(exports);
        let demand = (pop as f64 * 6.0 + made * 0.45) * rf(0.7, 1.35) as f64 * handled;
        let home_grown = (1.0 - 0.06 * self.civic.farms.list.iter().filter(|f| !f.closed).count() as f64).max(0.35);
        for _ in 0..ships {
            let (what, kind, unit, lo, hi) = pick(IMPORTS);
            let value = demand / ships.max(1) as f64 * rf(0.6, 1.4) as f64 * if kind == "food" { home_grown } else { 1.0 };
            if value < 1.0 {
                continue;
            }
            let units = (value / rf(lo as f32, hi as f32) as f64).round().max(1.0) as u32;
            imports += value;
            last_cargo = what;
            self.civic.port.record(Shipment { year, dir: "in".into(), item: what.into(), firm: kind.into(), units, unit: unit.into(), value, partner: pick(WORLD_PORTS).to_string(), ship: pick(SHIPS).to_string() });
        }
        if ships > 0 && !last_cargo.is_empty() && chance(0.15) {
            let cargo = last_cargo;
            let line = format!("A freighter unloaded {cargo} at the Port of Eden.");
            let pl = &mut self.civic.port.log;
            pl.push((year, line.clone()));
            if pl.len() > 12 {
                pl.remove(0);
            }
            if chance(0.3) {
                self.log("ship_arrived", GOD_ID, None, at, line, json!({"cargo": cargo}));
            }
        }
        // ---- Cruise ships at weekends. ----
        let cruise = if weekend && !storm && chance(0.5) { 1 } else { 0 };
        if cruise > 0 {
            let visitors = rf(40.0, 120.0) as f64 * (1.0 + pop as f64 / 1000.0);
            self.civic.ventures.visitors_today += visitors.round();
            if chance(0.2) {
                self.log("cruise_ship", GOD_ID, None, at, format!("A cruise ship called at the Port of Eden: about {visitors:.0} passengers came ashore for the day."), json!({"visitors": visitors.round()}));
            }
        }
        // ---- The town's books: every ship that calls, stays or waits pays its way. ----
        let dues = (ships + cruise) as f64 * DUES;
        // Some ships stay a night or two at the quay to finish loading; in a gale the rest wait at anchor.
        let staying = ((ships as f64) * rf(0.2, 0.6) as f64).round() as u32 + self.civic.port.berthed / 2;
        let anchored = if storm { full.saturating_sub(ships) } else { 0 };
        let berth = staying as f64 * BERTH_FEE;
        let anchorage = anchored as f64 * ANCHORAGE_FEE;
        let duty = imports * IMPORT_DUTY;
        self.book("harbour dues", dues);
        self.book("customs", customs);
        self.book("berth fees", berth);
        self.book("anchorage fees", anchorage);
        self.book("import duty", duty);
        {
            let pm = &mut self.civic.port;
            pm.berthed = staying;
            pm.at_anchor = anchored;
            pm.tax_today.clear();
            for (k, v) in [("harbour dues", dues), ("berth fees", berth), ("anchorage fees", anchorage), ("export customs", customs), ("import duty", duty)] {
                pm.tax_today.insert(k.to_string(), v);
                *pm.tax_total.entry(k.to_string()).or_default() += v;
            }
        }
        let side = std::mem::take(&mut self.civic.port.side_exports);
        let side_cut = std::mem::take(&mut self.civic.port.side_customs);
        let exports = exports + side;
        if let Some(v) = self.civic.port.tax_today.get_mut("export customs") {
            *v += side_cut;
        }
        *self.civic.port.tax_total.entry("export customs".into()).or_default() += side_cut;
        let customs = customs + berth + anchorage + duty + side_cut;
        self.book("port upkeep", -PORT_UPKEEP);
        let staff = self.civic.port.staff.clone();
        for (i, s) in staff.iter().enumerate() {
            let pay = if i == 0 { 11.0 } else { 7.0 };
            self.book("port wages", -pay);
            if let Some(a) = self.agents.get_mut(s) {
                a.earn("wages", pay);
            }
        }
        // ---- Monthly: the export report. ----
        let month = (year * 12.0).floor() as i64;
        if month != self.civic.port.month_no {
            self.civic.port.month_no = month;
            let tally = std::mem::take(&mut self.civic.port.month);
            let total: f64 = tally.values().sum();
            if total > 0.0 {
                let mut top: Vec<(u64, f64)> = tally.into_iter().collect();
                top.sort_by(|a, b| b.1.total_cmp(&a.1));
                let names: Vec<String> = top.iter().take(3).filter_map(|(b, v)| self.businesses.get(b).map(|bz| format!("{} (${v:.0})", bz.name))).collect();
                self.log("port_exports", GOD_ID, None, at, format!("Eden shipped ${total:.0} of goods abroad through the Port of Eden last month. Biggest exporters: {}.", names.join(", ")), json!({"total": total}));
            }
        }
        let pm = &mut self.civic.port;
        pm.ships_today = ships;
        pm.cruise_today = cruise;
        pm.storm_today = storm;
        pm.exports_today = exports;
        pm.imports_today = imports;
        pm.dues_today = dues + customs;
        pm.ships_total += (ships + cruise) as u64;
        pm.exports_total += exports;
        pm.imports_total += imports;
        pm.dues_total += dues + customs;
        pm.days.push((year, exports, imports, ships));
        if pm.days.len() > 120 {
            pm.days.remove(0);
        }
    }

    /// The trade tab: everything in and out of the port.
    pub fn trade_json(&self) -> serde_json::Value {
        let p = &self.civic.port;
        let line = |l: &TradeLine| {
            let mut partners: Vec<(&String, &u32)> = l.partners.iter().collect();
            partners.sort_by(|a, b| b.1.cmp(a.1));
            json!({"item": l.item, "firm": l.firm, "units": l.units, "value": l.value, "loads": l.loads, "first": l.first, "last": l.last,
                   "partners": partners.iter().take(4).map(|(k, v)| json!([k, v])).collect::<Vec<_>>()})
        };
        let mut out: Vec<&TradeLine> = p.ledger.values().filter(|l| l.dir == "out").collect();
        let mut inn: Vec<&TradeLine> = p.ledger.values().filter(|l| l.dir == "in").collect();
        out.sort_by(|a, b| b.value.total_cmp(&a.value));
        inn.sort_by(|a, b| b.value.total_cmp(&a.value));
        let mut partners: BTreeMap<String, (f64, f64)> = BTreeMap::new();
        for s in &p.shipments {
            let e = partners.entry(s.partner.clone()).or_default();
            if s.dir == "out" { e.0 += s.value } else { e.1 += s.value }
        }
        let mut firms: BTreeMap<String, f64> = BTreeMap::new();
        for l in &out {
            *firms.entry(l.firm.clone()).or_default() += l.value;
        }
        let mut firms: Vec<(String, f64)> = firms.into_iter().collect();
        firms.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut kinds: BTreeMap<String, f64> = BTreeMap::new();
        for l in &inn {
            *kinds.entry(l.firm.clone()).or_default() += l.value;
        }
        json!({
            "port": self.port_json(),
            "exports": out.iter().map(|l| line(l)).collect::<Vec<_>>(),
            "imports": inn.iter().map(|l| line(l)).collect::<Vec<_>>(),
            "shipments": p.shipments.iter().rev().map(|s| json!({"year": s.year, "dir": s.dir, "item": s.item, "firm": s.firm, "units": s.units, "unit": s.unit, "value": s.value, "partner": s.partner, "ship": s.ship})).collect::<Vec<_>>(),
            "days": p.days.iter().map(|d| json!({"year": d.0, "exports": d.1, "imports": d.2, "ships": d.3})).collect::<Vec<_>>(),
            "partners": partners.iter().map(|(k, v)| json!({"port": k, "exports": v.0, "imports": v.1})).collect::<Vec<_>>(),
            "exporters": firms.iter().take(15).map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
            "import_kinds": kinds.iter().map(|(k, v)| json!([k, v])).collect::<Vec<_>>(),
        })
    }

    pub fn port_json(&self) -> serde_json::Value {
        let p = &self.civic.port;
        json!({
            "stage": if p.stage.is_empty() { "not yet" } else { p.stage.as_str() },
            "built_pct": (p.spent / PORT_COST).min(1.0), "started": p.started, "opened": p.opened, "cost": PORT_COST,
            "starts_at_population": PORT_POP, "needs_railway": true,
            "ships_today": p.ships_today, "cruise_today": p.cruise_today, "storm_today": p.storm_today,
            "exports_today": p.exports_today, "imports_today": p.imports_today, "dues_today": p.dues_today,
            "ships_total": p.ships_total, "exports_total": p.exports_total, "imports_total": p.imports_total, "dues_total": p.dues_total,
            "food_prices": if self.port_open() { -(1.0 - IMPORT_FOOD) } else { 0.0 },
            "recent": p.log.iter().rev().map(|(y, t)| json!({"year": y, "text": t})).collect::<Vec<_>>(),
            "staff": p.staff.iter().map(|x| self.name(*x)).collect::<Vec<_>>(), "name": PORT_NAME,
            "berthed": p.berthed, "at_anchor": p.at_anchor,
            "taxes": p.tax_total.iter().map(|(k, v)| json!({"kind": k, "total": v, "today": p.tax_today.get(k).copied().unwrap_or(0.0)})).collect::<Vec<_>>(),
            "rates": {"harbour_dues": DUES, "berth_fee": BERTH_FEE, "anchorage_fee": ANCHORAGE_FEE, "export_customs": CUSTOMS, "import_duty": IMPORT_DUTY},
        })
    }
}
