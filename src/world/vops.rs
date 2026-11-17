//! A venture's operating books: month-by-month takings, costs, customers,
//! tenants and travellers, its regulars, staff titles and its competition.
//! Recorded as the venture runs (ventures.rs, estate.rs); shown on the
//! Ventures board. All rule-based.

use super::ventures::{Stage, Venture, VentureKind};
use super::*;
use serde_json::{Value, json};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OpsMonth {
    #[serde(default)]
    pub month: i64,
    #[serde(default)]
    pub days: u32,
    /// Money taken in, before anyone is paid.
    #[serde(default)]
    pub takings: f64,
    #[serde(default)]
    pub staff_pay: f64,
    #[serde(default)]
    pub taxes: f64,
    /// Upkeep and other running costs the owner paid.
    #[serde(default)]
    pub costs: f64,
    /// What reached the owners (and shareholders).
    #[serde(default)]
    pub owner: f64,
    #[serde(default)]
    pub customers: u64,
    #[serde(default)]
    pub locals: u64,
    #[serde(default)]
    pub visitors: u64,
    /// Residents who flew out (airports).
    #[serde(default)]
    pub travellers: u64,
    #[serde(default)]
    pub newcomers: u32,
    /// Visitors' spending in Eden's cafés and shops (airports).
    #[serde(default)]
    pub town_spend: f64,
    /// Tenants at the end of the month (flats and homes).
    #[serde(default)]
    pub tenants: u32,
    /// Rent tenants could not pay.
    #[serde(default)]
    pub rent_short: f64,
    /// Goods made, contracts won or money invested.
    #[serde(default)]
    pub output: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct VentureOps {
    #[serde(default)]
    pub months: Vec<OpsMonth>,
    /// Local customers and how often they came.
    #[serde(default)]
    pub regulars: BTreeMap<AgentId, u32>,
    #[serde(default)]
    pub best_day: f64,
    #[serde(default)]
    pub best_day_at: f64,
    #[serde(default)]
    pub today: f64,
}

/// Job ladders for ventures that aren't tech companies or airports.
fn custom_ladder(category: &str) -> [&'static str; 5] {
    match category {
        "hospitality" => ["Housekeeper", "Receptionist", "Concierge", "Front Office Manager", "General Manager"],
        "leisure" => ["Attendant", "Host", "Shift Supervisor", "Operations Manager", "Venue Director"],
        "shop" => ["Sales Assistant", "Cashier", "Senior Sales Associate", "Assistant Manager", "Store Manager"],
        "transport" => ["Driver", "Dispatcher", "Route Planner", "Operations Manager", "Director of Operations"],
        "industry" => ["Line Worker", "Machinist", "Shift Lead", "Plant Supervisor", "Plant Manager"],
        "finance" => ["Clerk", "Analyst", "Adviser", "Portfolio Manager", "Managing Director"],
        "home" => ["Gardener", "Cook", "Housekeeper", "Butler", "Estate Manager"],
        _ => ["Assistant", "Specialist", "Senior Specialist", "Team Lead", "Manager"],
    }
}

pub const AIRPORT_LADDER: [&str; 5] = ["Ground Crew", "Check-in Agent", "Flight Dispatcher", "Operations Manager", "Airport Director"];

impl World {
    /// This month's page of a venture's books.
    pub(super) fn ops(&mut self, i: usize) -> &mut OpsMonth {
        let month = (self.year * 12.0).floor() as i64;
        let ops = &mut self.civic.ventures.list[i].ops;
        if ops.months.last().map(|m| m.month != month).unwrap_or(true) {
            ops.months.push(OpsMonth { month, ..Default::default() });
            if ops.months.len() > 12 {
                ops.months.remove(0);
            }
        }
        ops.months.last_mut().unwrap()
    }

    /// Start of a venture's day: close yesterday's takings, count the day.
    pub(super) fn ops_day(&mut self, i: usize) {
        let year = self.year;
        let o = &mut self.civic.ventures.list[i].ops;
        if o.today > o.best_day {
            o.best_day = o.today;
            o.best_day_at = year;
        }
        o.today = 0.0;
        self.ops(i).days += 1;
        // A fresh day in the last-30-days income.
        let inc = &mut self.civic.ventures.list[i].income_30;
        if inc.len() >= 30 {
            inc.remove(0);
        }
        inc.push(0.0);
    }

    /// Once: rebuild every venture's last-30-days income as daily figures,
    /// from its books (what reached the owners per day last month).
    pub(super) fn income_daily_migrate(&mut self) {
        if self.civic.ventures.income_daily {
            return;
        }
        self.civic.ventures.income_daily = true;
        let now = self.year;
        for v in self.civic.ventures.list.iter_mut() {
            let ms = &v.ops.months;
            // The latest month with enough days to go by (last month if this one has just begun).
            let m = ms.iter().rev().find(|m| m.days >= 10).or(ms.last());
            let Some(m) = m.filter(|m| m.days > 0) else { continue };
            let per_day = m.owner / m.days as f64;
            let days = v.opened.map(|o| ((now - o) * 365.0).floor().clamp(1.0, 30.0) as usize).unwrap_or(30);
            v.income_30 = vec![per_day; days];
        }
    }

    /// A local customer came in.
    pub(super) fn ops_regular(&mut self, i: usize, id: AgentId) {
        let r = &mut self.civic.ventures.list[i].ops.regulars;
        *r.entry(id).or_default() += 1;
        if r.len() > 60 {
            if let Some(k) = r.iter().min_by_key(|x| *x.1).map(|x| *x.0) {
                r.remove(&k);
            }
        }
    }

    /// A staff member's title at a venture that isn't a tech company.
    pub(super) fn venture_staff_title(&self, v: &Venture, id: AgentId) -> &'static str {
        let r = self.agents.get(&id).map(|a| a.job_rank.min(4) as usize).unwrap_or(0);
        if Self::is_airfield(v) {
            return AIRPORT_LADDER[r];
        }
        let cat = v.custom.as_ref().map(|c| c.category.as_str()).unwrap_or(if v.kind == VentureKind::Property { "home" } else { "" });
        custom_ladder(cat)[r]
    }

    fn top_talent(&self, id: AgentId) -> String {
        self.agents
            .get(&id)
            .and_then(|a| a.talents.iter().max_by(|x, y| x.1.total_cmp(y.1)).map(|(k, v)| format!("{k} {:.0}%", v * 100.0)))
            .unwrap_or_default()
    }

    /// The detail the Ventures board shows for one venture.
    pub fn venture_ops_json(&self, v: &Venture) -> Value {
        let o = &v.ops;
        let months: Vec<Value> = o
            .months
            .iter()
            .map(|m| json!({"month": m.month, "year": m.month as f64 / 12.0, "days": m.days, "takings": m.takings, "staff_pay": m.staff_pay, "taxes": m.taxes, "costs": m.costs, "owner": m.owner,
                "customers": m.customers, "locals": m.locals, "visitors": m.visitors, "travellers": m.travellers, "newcomers": m.newcomers, "town_spend": m.town_spend, "tenants": m.tenants, "rent_short": m.rent_short, "output": m.output}))
            .collect();
        let mut regs: Vec<(&AgentId, &u32)> = o.regulars.iter().filter(|(id, _)| self.agents.get(id).map(|a| a.alive()).unwrap_or(false)).collect();
        regs.sort_by(|a, b| b.1.cmp(a.1));
        let regulars: Vec<Value> = regs.iter().take(6).map(|(id, n)| json!({"name": self.name(**id), "visits": n})).collect();
        // Staff, most senior first.
        let mut staff: Vec<AgentId> = v.staff.clone();
        staff.sort_by_key(|s| std::cmp::Reverse(self.agents.get(s).map(|a| a.job_rank).unwrap_or(0)));
        let roster: Vec<Value> = staff
            .iter()
            .map(|s| {
                let title = if v.kind == VentureKind::Tech { self.tech_title(v.id, *s).unwrap_or_else(|| "Engineer".into()) } else { self.venture_staff_title(v, *s).to_string() };
                json!({"name": self.name(*s), "title": title, "since": v.hired.get(s), "age": self.agents.get(s).map(|a| a.age_years), "talent": self.top_talent(*s)})
            })
            .collect();
        // Who lives there (flats and homes).
        let tenants: Vec<Value> = match v.place {
            Some(pid) if v.kind == VentureKind::Property || v.custom.as_ref().map(|c| c.category == "home").unwrap_or(false) => self
                .agents
                .values()
                .filter(|a| a.alive() && a.home == pid)
                .map(|a| json!({"name": a.name, "age": a.age_years, "adult": a.is_adult(), "can_pay": a.money >= 9.0, "money": a.money, "job": self.job_title(a.id)}))
                .collect(),
            _ => vec![],
        };
        // Competition: other open ventures of the same sort.
        let sort_of = |x: &Venture| -> String {
            if Self::is_airfield(x) {
                "airport".into()
            } else {
                match x.kind {
                    VentureKind::Custom => x.custom.as_ref().map(|c| c.category.clone()).unwrap_or_default(),
                    k => format!("{k:?}"),
                }
            }
        };
        let mine = sort_of(v);
        let rivals: Vec<Value> = self
            .civic
            .ventures
            .list
            .iter()
            .filter(|x| x.id != v.id && x.stage == Stage::Open && sort_of(x) == mine)
            .map(|x| json!({"name": x.name, "owner": self.name(x.owner), "income_30d": x.income_30.iter().sum::<f64>()}))
            .collect();
        let price = v.custom.as_ref().map(|c| match c.category.as_str() {
            "hospitality" => 45.0,
            "leisure" => 12.0,
            "shop" => 15.0,
            "transport" => 6.0,
            "finance" => 25.0,
            "industry" => 0.0,
            _ => 20.0,
        });
        let want = match v.kind {
            VentureKind::Custom => v.custom.as_ref().map(|c| if c.category == "home" { (1.0 + c.scale() / 2.0).round() } else { (3.0 * c.scale()).round() }).unwrap_or(0.0) as usize,
            VentureKind::Airport => super::ventures::AIRPORT_STAFF + 5 * (v.terminals.max(1) as usize - 1),
            _ => 0,
        };
        json!({
            "months": months, "regulars": regulars, "roster": roster, "tenants": tenants, "rivals": rivals, "sort": mine,
            "best_day": o.best_day, "best_day_at": o.best_day_at, "price": price, "staff_wanted": want,
            "diary": v.diary.iter().rev().take(6).map(|(y, t)| json!({"year": y, "text": t})).collect::<Vec<_>>(),
            "visitors_today": if Self::is_airfield(v) { self.civic.ventures.visitors_today } else { 0.0 },
            "partner": v.partner.map(|p| json!({"name": self.name(p), "share": v.partner_share})),
        })
    }
}
