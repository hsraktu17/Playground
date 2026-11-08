//! The Old Mill. Town Hall runs it as Eden's public workshop: a carpentry and
//! repair crew that fixes the town's bicycles and makes the timber, kerbs and
//! fittings for public works, so roads, buses and the metro cost less to
//! build. Carpenters looking for work are sent here rather than into other
//! people's companies. Part of the building can be leased to one growing
//! company as a second factory (see growth.rs): bigger output, more staff, and
//! workers hired from outside town when nobody local is free.

use super::*;
use serde_json::json;

pub const MILL: &str = "Old Mill Workshop";
const REPAIR_FEE: f64 = 8.0;
pub const ANNEX_RENT: f64 = 30.0;
pub const ANNEX_SETUP: f64 = 5000.0;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Mill {
    pub opened: Option<f64>,
    pub crew: Vec<AgentId>,
    /// The company leasing the annex, and since when.
    pub tenant: Option<(u64, f64)>,
    #[serde(default)]
    pub repairs_month: u32,
    #[serde(default)]
    pub repairs_total: u32,
    #[serde(default)]
    pub rent_missed: u32,
    #[serde(default)]
    pub last_report: f64,
}

impl World {
    pub fn old_mill(&self) -> Option<u32> {
        self.places.iter().find(|p| p.name == MILL).map(|p| p.id)
    }

    pub fn mill_crew(&self, id: AgentId) -> bool {
        self.civic.mill.crew.contains(&id)
    }

    /// Discount on public works from the Old Mill's own materials.
    pub(super) fn works_discount(&self) -> f64 {
        if self.civic.mill.opened.is_none() {
            return 1.0;
        }
        1.0 - (0.05 * self.civic.mill.crew.len() as f64).min(0.25)
    }

    fn crew_target(&self) -> usize {
        (2 + self.alive_count() / 20).min(6)
    }

    fn carpenter_candidate(&self) -> Option<AgentId> {
        let mill = self.old_mill()?;
        self.agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.age_years < 63.0 && a.business.is_none() && a.project.is_none() && a.workplace != Some(mill))
            .filter(|a| !self.is_official(a.id) && !self.is_venture_owner(a.id) && !self.is_company_staff(a.id) && !self.in_jail(a.id) && !self.in_rehab(a.id) && a.job_rank <= 2 && !self.civic.students.contains_key(&a.id))
            .filter(|a| a.workplace.map(|w| self.operator_of(w).is_none() && !self.businesses.values().any(|b| b.place == w && b.founders.contains(&a.id))).unwrap_or(true))
            .map(|a| (a.id, a.talents.get("carpentry").copied().unwrap_or(0.0) as f64 + if a.workplace.is_none() { 0.5 } else { 0.0 } + 0.2 * a.traits.conscientiousness as f64))
            .filter(|x| x.1 > 0.2)
            .max_by(|x, y| x.1.total_cmp(&y.1))
            .map(|x| x.0)
    }

    pub(super) fn mill_day(&mut self) {
        let Some(mill) = self.old_mill() else { return };
        let by = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        if self.civic.mill.opened.is_none() {
            self.civic.mill.opened = Some(self.year);
            self.log("mill_reopened", GOD_ID, self.civic.mayor, Some(mill), format!("{by} reopened the Old Mill Workshop as the town's own workshop: a carpentry crew to repair Eden's bicycles and make materials for its roads and buildings."), json!({}));
        }
        // Crew: those who left or died drop off; fill up to the target.
        self.civic.mill.crew.retain(|c| self.agents.get(c).map(|a| a.alive() && a.workplace == Some(mill)).unwrap_or(false));
        if self.civic.mill.crew.len() < self.crew_target() && chance(0.2) {
            if let Some(c) = self.carpenter_candidate() {
                let from = self.agents[&c].workplace.map(|w| self.place_name(w));
                if let Some(a) = self.agents.get_mut(&c) {
                    a.workplace = Some(mill);
                    a.job_rank = a.job_rank.min(1);
                    a.remember("I joined the crew at the Old Mill Workshop.");
                }
                self.civic.mill.crew.push(c);
                let n = self.name(c);
                let left = from.map(|f| format!(", leaving {f}")).unwrap_or_default();
                self.log("mill_hired", c, None, Some(mill), format!("{n} joined the Old Mill crew{left} (crew of {}).", self.civic.mill.crew.len()), json!({}));
                self.feel(c, "hopeful");
            }
        }
        // Bicycle repairs, paid to Town Hall.
        let crew = self.civic.mill.crew.len();
        if crew > 0 && !self.is_weekend() {
            let riders: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.money > 30.0 && self.owns(a.id, Field::Transport)).map(|a| a.id).collect();
            let p = 0.004 * crew as f64 * if self.civic.transit.roads_built { 1.0 + (1.0 - self.civic.transit.road_quality) } else { 1.0 };
            for r in riders {
                if chance(p) {
                    if let Some(a) = self.agents.get_mut(&r) {
                        a.money -= REPAIR_FEE;
                        *a.spending.entry("repairs".into()).or_default() += REPAIR_FEE;
                        a.mood = lift(a.mood, 0.02);
                    }
                    self.book("workshop repairs", REPAIR_FEE);
                    self.civic.mill.repairs_month += 1;
                    self.civic.mill.repairs_total += 1;
                }
            }
        }
        if self.year - self.civic.mill.last_report > 30.0 / 365.0 {
            self.civic.mill.last_report = self.year;
            let n = std::mem::take(&mut self.civic.mill.repairs_month);
            if n > 0 {
                self.log("mill_report", GOD_ID, None, Some(mill), format!("The Old Mill crew fixed {n} bicycles this month and kept Eden's public works {:.0}% cheaper.", (1.0 - self.works_discount()) * 100.0), json!({"repairs": n}));
            }
        }
        // The annex tenant pays rent.
        if let Some((bid, _)) = self.civic.mill.tenant {
            let open = self.businesses.get(&bid).map(|b| !b.closed).unwrap_or(false);
            let funds = self.businesses.get(&bid).map(|b| b.funds).unwrap_or(0.0);
            if !open {
                self.end_annex(bid, "the company closed");
            } else if funds >= ANNEX_RENT + super::growth::FLOOR {
                self.businesses.get_mut(&bid).unwrap().funds -= ANNEX_RENT;
                self.biz_book(bid, "annex rent", -ANNEX_RENT);
                self.book("Old Mill rent", ANNEX_RENT);
                self.civic.mill.rent_missed = 0;
            } else {
                self.civic.mill.rent_missed += 1;
                if self.civic.mill.rent_missed >= 30 {
                    self.end_annex(bid, "it couldn't pay the rent");
                }
            }
        }
    }

    pub(super) fn end_annex(&mut self, bid: u64, why: &str) {
        let Some(mill) = self.old_mill() else { return };
        self.civic.mill.tenant = None;
        self.civic.mill.rent_missed = 0;
        let place = self.businesses.get(&bid).map(|b| b.place);
        if let Some(g) = self.civic.growth.get_mut(&bid) {
            g.annex = false;
            g.capacity = g.capacity.min(5);
        }
        // Annex staff move back to the main site.
        if let (Some(place), Some(g)) = (place, self.civic.growth.get(&bid).cloned()) {
            for s in g.staff {
                if let Some(a) = self.agents.get_mut(&s).filter(|a| a.workplace == Some(mill)) {
                    a.workplace = Some(place);
                }
            }
        }
        let bn = self.businesses.get(&bid).map(|b| b.name.clone()).unwrap_or_default();
        self.log("annex_closed", GOD_ID, None, Some(mill), format!("{bn} gave up its factory floor at the Old Mill — {why}."), json!({"business_id": bid}));
    }

    pub fn mill_json(&self) -> serde_json::Value {
        let m = &self.civic.mill;
        json!({
            "opened": m.opened,
            "crew": m.crew.iter().map(|c| self.name(*c)).collect::<Vec<_>>(),
            "crew_target": self.crew_target(),
            "repairs_total": m.repairs_total,
            "public_works_discount": 1.0 - self.works_discount(),
            "annex_tenant": m.tenant.map(|(b, since)| json!({"company": self.businesses.get(&b).map(|x| x.name.clone()), "since": since, "rent_per_day": ANNEX_RENT})),
        })
    }
}
