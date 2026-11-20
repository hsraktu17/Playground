//! Town Hall buys out every airfield (and flying school) in Eden at three
//! times what each is worth, and joins them into one big public airport,
//! Eden Airport, run for the town. All rule-based.

use super::ventures::{Stage, Venture, VentureKind};
use super::*;
use serde_json::json;

/// Town Hall pays this many times a venture's worth.
const BUYOUT_MULT: f64 = 3.0;
const AIRPORT_NAME: &str = "Eden Airport";

const AVIATION: &[&str] = &["airport", "airfield", "airstrip", "air strip", "runway", "aerodrome", "skyway", "flying school", "flight school", "aviation", "pilot", "hangar", "flight"];

/// An airfield, airstrip or flying school: the things that merge into the airport.
pub fn is_aviation(v: &Venture) -> bool {
    World::is_airfield(v) || v.custom.as_ref().is_some_and(|c| {
        let t = format!("{} {}", c.what, v.name).to_lowercase();
        AVIATION.iter().any(|k| t.contains(k))
    })
}

/// A venture idea for an airfield or flying school.
pub fn custom_is_aviation(c: &Option<super::ventures::Custom>) -> bool {
    c.as_ref().is_some_and(|c| {
        let t = format!("{} {}", c.what, c.name).to_lowercase();
        // Gliders, balloons and kites fly from a hillside or a field, not a runway.
        let no_runway = ["glid", "balloon", "kite", "zip line", "zipline", "parachut", "skydiv"].iter().any(|k| t.contains(k));
        !no_runway && AVIATION.iter().any(|k| t.contains(k))
    })
}

impl World {
    /// The town-owned airport, if there is one.
    pub fn town_airport(&self) -> Option<usize> {
        self.civic.ventures.list.iter().position(|v| v.kind == VentureKind::Airport && v.stage == Stage::Open && v.town_share >= 1.0)
    }

    /// An airport's runways and terminals. A town airport made by merging
    /// airfields before these were counted gets 3 runways and 5 terminals.
    pub(super) fn airport_size(&mut self, i: usize) -> (u32, u32) {
        let id = self.civic.ventures.list[i].id;
        if self.civic.ventures.list[i].runways == 0 {
            let merged = self.civic.ventures.list.iter().filter(|x| x.merged_into == Some(id)).count() as u32;
            let v = &mut self.civic.ventures.list[i];
            (v.runways, v.terminals) = if merged > 0 { (merged.max(3), (merged + 2).max(5)) } else { (1, 1) };
        }
        let v = &self.civic.ventures.list[i];
        (v.runways.max(1), v.terminals.max(1))
    }

    /// For the map: runways and terminals of the airport at this place.
    pub fn airport_at(&self, place: u32) -> Option<(u32, u32)> {
        self.civic.ventures.list.iter().find(|v| v.kind == VentureKind::Airport && v.stage == Stage::Open && v.place == Some(place)).map(|v| (v.runways.max(1), v.terminals.max(1)))
    }

    /// Who a venture's owner is, as people say it.
    pub fn venture_owner_name(&self, v: &Venture) -> String {
        if v.town_share >= 1.0 && v.owner == GOD_ID { "Town Hall".into() } else { self.name(v.owner) }
    }

    /// Buy every airfield at three times its worth and join them into Eden Airport.
    pub fn airport_buyout(&mut self) -> Result<String, String> {
        let targets: Vec<usize> = (0..self.civic.ventures.list.len())
            .filter(|&i| {
                let v = &self.civic.ventures.list[i];
                v.stage != Stage::Abandoned && v.town_share < 1.0 && (v.kind == VentureKind::Airport || is_aviation(v))
            })
            .collect();
        if targets.is_empty() {
            return Err("there are no airfields to buy".into());
        }
        // Prices: three times its worth (four years' earnings), or three
        // times what's been spent on it if it's new or still being built.
        let prices: Vec<(usize, f64, f64)> = targets
            .iter()
            .map(|&i| {
                let v = &self.civic.ventures.list[i];
                let worth = v.income_30.iter().sum::<f64>() * 365.0 / v.income_30.len().max(1) as f64 * 4.0;
                let base = worth.max(v.spent.min(v.cost));
                (i, base, (base * BUYOUT_MULT).round())
            })
            .collect();
        let total: f64 = prices.iter().map(|p| p.2).sum();
        if self.civic.treasury < total + 20_000.0 {
            return Err(format!("the treasury has ${:.0}; buying them all at 3× would cost ${total:.0}", self.civic.treasury));
        }
        let mayor = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        let th = self.places.iter().find(|p| p.name.contains("Town Hall")).map(|p| p.id);
        let mut lines = vec![];
        // ---- Pay each owner (and partner). ----
        for &(i, base, price) in &prices {
            let v = self.civic.ventures.list[i].clone();
            self.book("airport buyout", -price);
            let to_partner = v.partner.map(|_| price * v.partner_share).unwrap_or(0.0);
            // Backers are bought out by their share too.
            let to_backers = self.pay_backers(i, price);
            if let Some(a) = self.agents.get_mut(&v.owner) {
                a.earn("venture sale", (price - to_partner - to_backers).max(0.0));
                a.remember(format!("Town Hall bought {} from me for ${price:.0} — three times what it was worth. Eden is building one big airport.", v.name));
            }
            if let Some(p) = v.partner {
                if let Some(a) = self.agents.get_mut(&p) {
                    a.earn("venture sale", to_partner);
                    a.remember(format!("Town Hall bought {} — my share came to ${to_partner:.0}.", v.name));
                }
                self.feel(p, "excited");
            }
            self.feel(v.owner, "excited");
            let who = match v.partner {
                Some(p) => format!("{} and {}", self.name(v.owner), self.name(p)),
                None => self.name(v.owner),
            };
            let text = format!("{mayor} bought {} from {who} for ${price:.0} — three times its worth (${base:.0}) — to make it part of one big town airport.", v.name);
            self.log("airport_buyout", self.civic.mayor.unwrap_or(GOD_ID), Some(v.owner), v.place, text.clone(), json!({"venture": v.id, "price": price, "worth": base}));
            lines.push(text);
        }
        // ---- Join them into one airport, at the busiest airfield's site. ----
        let main = prices
            .iter()
            .filter(|p| self.civic.ventures.list[p.0].stage == Stage::Open && self.civic.ventures.list[p.0].place.is_some())
            .max_by(|a, b| a.1.total_cmp(&b.1))
            .map(|p| p.0)
            .or_else(|| prices.iter().find(|p| self.civic.ventures.list[p.0].place.is_some()).map(|p| p.0))
            .ok_or("none of them has a site")?;
        let pid = self.civic.ventures.list[main].place.unwrap();
        let new_id = self.civic.ventures.next_id;
        self.civic.ventures.next_id += 1;
        let year = self.year;
        let mut staff: Vec<AgentId> = vec![];
        let mut hired: BTreeMap<AgentId, f64> = BTreeMap::new();
        let mut perks: Vec<String> = vec![];
        let (mut cost, mut plots, mut passengers, mut newcomers, mut started) = (0.0, 0u32, 0u64, 0u32, year);
        let mut merged_names = vec![];
        for &(i, _, _) in &prices {
            let v = &mut self.civic.ventures.list[i];
            merged_names.push(v.name.clone());
            for s in v.staff.drain(..) {
                if !staff.contains(&s) {
                    hired.insert(s, year); // their airport bond starts now
                    staff.push(s);
                }
            }
            for p in &v.perks {
                if !perks.contains(p) {
                    perks.push(p.clone());
                }
            }
            cost += v.cost;
            plots += v.plots;
            passengers += v.passengers + v.visitors;
            newcomers += v.newcomers;
            started = started.min(v.started);
            v.stage = Stage::Abandoned;
            v.merged_into = Some(new_id);
            v.town_paid = prices.iter().find(|p| p.0 == i).map(|p| p.2).unwrap_or(0.0);
            if let Some(p) = v.place.take() {
                if p != pid {
                    self.civic.ventures.merged_places.push(p);
                }
            }
        }
        // Everyone who worked, stood or lived at the old sites moves to the airport.
        let gone = self.civic.ventures.merged_places.clone();
        for a in self.agents.values_mut() {
            if a.workplace.is_some_and(|w| gone.contains(&w)) {
                a.workplace = Some(pid);
            }
            if gone.contains(&a.location) {
                a.location = pid;
            }
        }
        if let Some(p) = self.places.get_mut(pid as usize) {
            p.name = AIRPORT_NAME.into();
            p.kind = PlaceKind::Office;
        }
        let mut v = self.civic.ventures.list[main].clone();
        v.id = new_id;
        v.kind = VentureKind::Airport;
        v.name = AIRPORT_NAME.into();
        v.owner = GOD_ID;
        v.partner = None;
        v.partner_share = 0.0;
        v.custom = None;
        v.stage = Stage::Open;
        v.place = Some(pid);
        v.cost = cost;
        v.spent = cost;
        v.plots = plots;
        v.started = started;
        v.opened = Some(year);
        v.staff = staff.clone();
        v.hired = hired;
        v.perks = perks;
        v.income = 0.0;
        v.income_30 = vec![];
        v.passengers = passengers;
        v.visitors = 0;
        v.newcomers = newcomers;
        v.town_share = 1.0;
        v.town_paid = total;
        v.town_income = 0.0;
        v.hire_policy = "outside".into();
        v.float = 0.0;
        v.merged_into = None;
        // Each airfield brings its runway; the merged airport gets at least
        // three runways and five terminals.
        let fields = prices.len() as u32;
        v.runways = fields.max(3);
        v.terminals = (fields + 2).max(5);
        v.ops = Default::default();
        v.diary = vec![(year, format!("Town Hall bought {} and joined them into one airport.", merged_names.join(", ")))];
        self.civic.ventures.list.push(v);
        let i = self.civic.ventures.list.len() - 1;
        // Staff from the airfields sign on to the airport's bond.
        for s in staff {
            if let Some(a) = self.agents.get_mut(&s) {
                a.workplace = Some(pid);
                a.remember(format!("My airfield became part of {AIRPORT_NAME}, run by the town."));
            }
            self.sign_airport_bond(i, s);
        }
        let text = format!(
            "{mayor} opened {AIRPORT_NAME}: Town Hall paid ${total:.0} for {} and joined them into one public airport. It flies more routes, brings more visitors to Eden's cafés, shops and hotels, and its earnings go to the town.",
            merged_names.join(", ")
        );
        self.log("airport_merged", self.civic.mayor.unwrap_or(GOD_ID), None, Some(pid), text.clone(), json!({"venture": new_id, "paid": total, "merged": merged_names}));
        let _ = th;
        lines.push(text);
        if let Ok(t) = self.issue_airport_bonds() {
            lines.push(t);
        }
        Ok(lines.join("\n"))
    }
}

// ---------------------------------------------------------------------------
// Eden Airport bonds: Town Hall borrows from the people of Eden to pay for
// the airport. Residents buy $1,000 bonds, get interest every month, and are
// paid back in full when the bonds mature.
// ---------------------------------------------------------------------------

/// How much Town Hall sets out to raise.
const BOND_ISSUE: f64 = 500_000.0;
const BOND_UNIT: f64 = 1_000.0;
/// Interest a year, paid monthly.
const BOND_RATE: f64 = 0.06;
/// Years until the bonds are repaid.
const BOND_TERM: f64 = 5.0;
/// Bonds are on sale for this long after they're issued.
const BOND_SALE_YEARS: f64 = 1.0;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AirportBonds {
    pub issued: f64,
    pub rate: f64,
    pub issue_year: f64,
    pub matures: f64,
    /// Who holds how much (face value).
    #[serde(default)]
    pub holders: BTreeMap<AgentId, f64>,
    #[serde(default)]
    pub sold: f64,
    #[serde(default)]
    pub interest_paid: f64,
    #[serde(default)]
    pub repaid: f64,
    #[serde(default)]
    pub last_coupon_month: i64,
    #[serde(default)]
    pub missed: u32,
    #[serde(default)]
    pub done: bool,
}

impl World {
    /// Town Hall puts Eden Airport bonds on sale (once at a time).
    pub fn issue_airport_bonds(&mut self) -> Result<String, String> {
        let Some(i) = self.town_airport().or_else(|| self.town_airport_building()) else { return Err("Eden has no town airport".into()) };
        if self.civic.ventures.airport_bonds.as_ref().is_some_and(|b| !b.done) {
            return Err("Eden Airport bonds are already out".into());
        }
        let year = self.year;
        self.civic.ventures.airport_bonds = Some(AirportBonds {
            issued: BOND_ISSUE,
            rate: BOND_RATE,
            issue_year: year,
            matures: year + BOND_TERM,
            last_coupon_month: (year * 12.0).floor() as i64,
            ..Default::default()
        });
        let mayor = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        let pid = self.civic.ventures.list[i].place;
        let text = format!(
            "{mayor} put ${BOND_ISSUE:.0} of Eden Airport bonds on sale: ${BOND_UNIT:.0} each, {:.0}% a year paid every month, and your money back in full in year {:.1}. Anyone in Eden can buy them at Town Hall for the next year.",
            BOND_RATE * 100.0,
            year + BOND_TERM
        );
        self.log("airport_bonds_issued", self.civic.mayor.unwrap_or(GOD_ID), None, pid, text.clone(), json!({"issue": BOND_ISSUE, "rate": BOND_RATE}));
        Ok(text)
    }

    /// Daily: residents buy bonds; interest goes out monthly; repayment at maturity.
    pub(super) fn airport_bonds_day(&mut self) {
        let Some(b) = self.civic.ventures.airport_bonds.clone() else { return };
        if b.done {
            return;
        }
        let year = self.year;
        let pid = self.town_airport().or_else(|| self.town_airport_building()).and_then(|i| self.civic.ventures.list[i].place);
        // ---- Sales: people with savings to spare buy a few. ----
        if year - b.issue_year < BOND_SALE_YEARS && b.sold < b.issued {
            let buyers: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.is_adult() && !self.in_jail(a.id)).map(|a| a.id).collect();
            for id in buyers {
                let left = self.civic.ventures.airport_bonds.as_ref().map(|b| b.issued - b.sold).unwrap_or(0.0);
                if left < BOND_UNIT {
                    break;
                }
                let wealth = self.wealth_of(id);
                if wealth < 3_000.0 {
                    continue;
                }
                // Careful, comfortable people like a safe 6%.
                let c = self.agents[&id].traits.conscientiousness as f64;
                if !chance(0.004 + 0.008 * c) {
                    continue;
                }
                let units = ((wealth * rf(0.1, 0.3) as f64).min(25_000.0).min(left) / BOND_UNIT).floor();
                if units < 1.0 {
                    continue;
                }
                let amount = units * BOND_UNIT;
                let paid = self.pay_from(id, amount);
                if paid < amount {
                    if let Some(a) = self.agents.get_mut(&id) {
                        a.money += paid;
                    }
                    continue;
                }
                self.book("airport bonds sold", amount);
                let first = !b.holders.contains_key(&id);
                let bm = self.civic.ventures.airport_bonds.as_mut().unwrap();
                *bm.holders.entry(id).or_default() += amount;
                bm.sold += amount;
                if let Some(a) = self.agents.get_mut(&id) {
                    a.remember(format!("I bought ${amount:.0} of Eden Airport bonds — {:.0}% a year, my money back in year {:.1}.", BOND_RATE * 100.0, b.matures));
                }
                if first || amount >= 5_000.0 {
                    let n = self.name(id);
                    self.log("airport_bond_bought", id, None, pid, format!("{n} bought ${amount:.0} of Eden Airport bonds."), json!({"amount": amount}));
                }
            }
        }
        // ---- Interest, once a month. ----
        let month = (year * 12.0).floor() as i64;
        let b = self.civic.ventures.airport_bonds.clone().unwrap();
        if month > b.last_coupon_month && !b.holders.is_empty() {
            let total: f64 = b.holders.values().sum::<f64>() * b.rate / 12.0;
            if self.civic.treasury >= total + 1_000.0 {
                self.book("airport bond interest", -total);
                for (id, face) in &b.holders {
                    let pay = face * b.rate / 12.0;
                    if self.agents.get(id).map(|a| a.alive()).unwrap_or(false) {
                        if let Some(a) = self.agents.get_mut(id) {
                            a.earn("bond interest", pay);
                        }
                    } else {
                        let heirs = self.heirs_of(*id);
                        self.pay_heirs(&heirs, pay, "bond interest");
                    }
                }
                let bm = self.civic.ventures.airport_bonds.as_mut().unwrap();
                bm.interest_paid += total;
                bm.missed = 0;
                bm.last_coupon_month = month;
                if month % 6 == 0 {
                    let n = bm.holders.len();
                    self.log("airport_bond_interest", self.civic.mayor.unwrap_or(GOD_ID), None, pid, format!("Town Hall paid ${total:.0} of interest to {n} Eden Airport bondholders this month."), json!({"paid": total}));
                }
            } else {
                let bm = self.civic.ventures.airport_bonds.as_mut().unwrap();
                bm.missed += 1;
                bm.last_coupon_month = month;
                self.log("airport_bond_missed", self.civic.mayor.unwrap_or(GOD_ID), None, pid, format!("Town Hall couldn't pay this month's interest on Eden Airport bonds (${total:.0}) — the treasury is too low."), json!({"owed": total}));
            }
        }
        // ---- Maturity: everyone gets their money back. ----
        let b = self.civic.ventures.airport_bonds.clone().unwrap();
        if year >= b.matures {
            let owed: f64 = b.holders.values().sum();
            if self.civic.treasury < owed + 1_000.0 {
                return; // waits until the treasury can
            }
            self.book("airport bonds repaid", -owed);
            for (id, face) in &b.holders {
                if self.agents.get(id).map(|a| a.alive()).unwrap_or(false) {
                    if let Some(a) = self.agents.get_mut(id) {
                        a.earn("bond repaid", *face);
                        a.remember(format!("My Eden Airport bonds matured: Town Hall paid back my ${face:.0}."));
                    }
                } else {
                    let heirs = self.heirs_of(*id);
                    self.pay_heirs(&heirs, *face, "bond repaid");
                }
            }
            let bm = self.civic.ventures.airport_bonds.as_mut().unwrap();
            bm.repaid = owed;
            bm.done = true;
            self.log("airport_bonds_repaid", self.civic.mayor.unwrap_or(GOD_ID), None, pid, format!("Eden Airport bonds matured: Town Hall paid ${owed:.0} back to {} bondholders, after ${:.0} of interest.", b.holders.len(), b.interest_paid), json!({"repaid": owed}));
        }
    }

    pub fn airport_bonds_json(&self) -> serde_json::Value {
        let Some(b) = &self.civic.ventures.airport_bonds else { return serde_json::Value::Null };
        let mut hs: Vec<(&AgentId, &f64)> = b.holders.iter().collect();
        hs.sort_by(|x, y| y.1.total_cmp(x.1));
        json!({
            "issued": b.issued, "sold": b.sold, "rate": b.rate, "issue_year": b.issue_year, "matures": b.matures, "on_sale": !b.done && self.year - b.issue_year < BOND_SALE_YEARS && b.sold < b.issued,
            "holders_count": b.holders.len(), "interest_paid": b.interest_paid, "monthly_interest": b.holders.values().sum::<f64>() * b.rate / 12.0, "repaid": b.repaid, "done": b.done, "missed": b.missed,
            "holders": hs.iter().take(8).map(|(id, f)| json!({"name": self.name(**id), "face": f})).collect::<Vec<_>>(),
        })
    }
}
