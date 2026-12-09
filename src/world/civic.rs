//! Civic life: a town treasury, shops that can be bought and run by a being,
//! business advertising, and Town Hall with yearly mayoral elections.

use super::*;
use serde_json::json;
use std::collections::BTreeSet;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Civic {
    /// Residents' daydreams of businesses Eden has never seen.
    #[serde(default)]
    pub dreams: super::dreams::Dreams,
    /// Public works: the electricity department and those that follow it.
    #[serde(default)]
    pub utilities: super::utilities::Utilities,
    /// What a plot costs in each quarter, and where each company bought its land.
    #[serde(default)]
    pub land: super::landprice::LandMarket,
    /// The hills west of Buda: hiking, and the mayor's tourist destinations.
    #[serde(default)]
    pub mountains: super::mountains::Mountains,
    #[serde(default)]
    pub politics: super::politics::Politics,
    /// Town-built shops a being has bought: place -> owner.
    #[serde(default)]
    pub owners: BTreeMap<u32, AgentId>,
    #[serde(default)]
    pub for_sale: BTreeSet<u32>,
    #[serde(default)]
    pub treasury: f64,
    #[serde(default)]
    pub mayor: Option<AgentId>,
    #[serde(default)]
    pub mayor_since: f64,
    #[serde(default)]
    pub policy: Option<String>,
    #[serde(default = "half")]
    pub approval: f32,
    #[serde(default)]
    pub next_election: f64,
    #[serde(default)]
    pub candidates: Vec<Candidate>,
    #[serde(default)]
    pub past_mayors: Vec<(AgentId, f64, f64)>,
    #[serde(default)]
    pub clerk: Option<AgentId>,
    /// Business id -> advert boost lasts until this year.
    #[serde(default)]
    pub ads: BTreeMap<u64, f64>,
    #[serde(default)]
    pub firsts: BTreeSet<(AgentId, AgentId, String)>,
    #[serde(default)]
    pub trying: BTreeSet<(AgentId, AgentId)>,
    #[serde(skip)]
    pub drunk_on: BTreeMap<AgentId, i64>,
    #[serde(default)]
    pub last_match: i64,
    #[serde(default)]
    pub last_dayout: i64,
    #[serde(default)]
    pub cycles_seeded: bool,
    #[serde(skip)]
    pub tonight: BTreeSet<(AgentId, AgentId)>,
    /// When each owned shop changed hands (for averaging the owner's income).
    #[serde(default)]
    pub owned_since: BTreeMap<u32, f64>,
    /// Shops rented out: place -> lease.
    #[serde(default)]
    pub leases: BTreeMap<u32, super::market::Lease>,
    /// Companies (or a founder's stake) up for sale.
    #[serde(default)]
    pub company_sales: BTreeMap<u64, super::market::CompanyListing>,
    /// When each company last changed hands.
    #[serde(default)]
    pub biz_traded: BTreeMap<u64, f64>,
    #[serde(default)]
    pub custody_seeded: bool,
    /// Eden Court.
    #[serde(default)]
    pub judge: Option<AgentId>,
    /// Associate judges on the bench beside the Chief Justice.
    #[serde(default)]
    pub associates: Vec<AgentId>,
    #[serde(default)]
    pub cases: Vec<super::court::Case>,
    #[serde(default)]
    pub next_case: u64,
    #[serde(default)]
    pub convictions: BTreeMap<AgentId, u32>,
    /// Eden Police: the chief first, then officers.
    #[serde(default)]
    pub police: Vec<AgentId>,
    #[serde(default)]
    pub police_founded: bool,
    #[serde(default)]
    pub police_cut_at: f64,
    /// Officers posted to the pub full-time.
    #[serde(default)]
    pub pub_patrol: Vec<AgentId>,
    #[serde(default)]
    pub open_thefts: Vec<super::police::OpenTheft>,
    /// Jealousy (jealousy.rs): unsolved murders, the last attack on anyone's
    /// life, and when each person last had a jealous moment worth reporting.
    #[serde(default)]
    pub open_murders: Vec<super::jealousy::OpenMurder>,
    #[serde(default)]
    pub last_attack: f64,
    #[serde(default)]
    pub jealous_logged: BTreeMap<AgentId, f64>,
    /// Education: weekdays of school attended, diplomas (year; -1 = none),
    /// university students and degree holders.
    #[serde(default)]
    pub schooling: BTreeMap<AgentId, f64>,
    #[serde(default)]
    pub diplomas: BTreeMap<AgentId, f64>,
    #[serde(default)]
    pub students: BTreeMap<AgentId, super::education::Student>,
    #[serde(default)]
    pub degrees: BTreeMap<AgentId, super::education::Degree>,
    /// Drinking and recovery: drunk nights and pub fights (day numbers),
    /// people in rehab, court orders waiting, the sober (since year), stays.
    #[serde(default)]
    pub drink_log: BTreeMap<AgentId, Vec<i64>>,
    #[serde(default)]
    pub fight_log: BTreeMap<AgentId, Vec<i64>>,
    #[serde(default)]
    pub rehab: BTreeMap<AgentId, super::rehab::Stay>,
    #[serde(default)]
    pub rehab_orders: std::collections::BTreeSet<AgentId>,
    #[serde(default)]
    pub rehab_backfilled: bool,
    /// Wage garnishment orders for unpaid support: payer -> (payee, still owed).
    #[serde(default)]
    pub garnish: BTreeMap<AgentId, (AgentId, f64)>,
    #[serde(default)]
    pub sober: BTreeMap<AgentId, f64>,
    #[serde(default)]
    pub rehab_stays: BTreeMap<AgentId, u32>,
    #[serde(default)]
    pub sober_marked: std::collections::BTreeSet<AgentId>,
    /// Growth state of each product company.
    #[serde(default)]
    pub growth: BTreeMap<u64, super::growth::Growth>,
    #[serde(default)]
    pub ledgers: BTreeMap<u64, super::ledger::Ledger>,
    #[serde(default)]
    pub school: super::school::School,
    #[serde(default)]
    pub growth_plan: super::growthplan::GrowthPlan,
    /// The Port of Eden (seaport.rs).
    #[serde(default)]
    pub port: super::seaport::Seaport,
    /// The farms north of town (farms.rs).
    #[serde(default)]
    pub farms: super::farms::Farms,
    #[serde(default)]
    pub school_life: super::schoollife::SchoolLife,
    /// The month (year*12) each lab last used its one AI call.
    #[serde(default)]
    pub lab_ai: BTreeMap<String, i64>,
    /// Tech Lab results waiting for their monthly AI write-up: (lead, project, success).
    #[serde(default)]
    pub tech_ai_queue: Vec<(AgentId, u64, bool)>,
    #[serde(default)]
    pub takeovers: Vec<super::mergers::Takeover>,
    #[serde(default)]
    pub ventures: super::ventures::Ventures,
    /// Cars made in Eden and who owns them.
    #[serde(default)]
    pub cars: super::cars::Cars,
    /// Private banks' savings accounts, by venture id.
    #[serde(default)]
    pub pbanks: BTreeMap<u64, super::pbank::PrivBank>,
    /// Tech companies' products, by venture id.
    #[serde(default)]
    pub tech: BTreeMap<u64, super::techprod::TechLine>,
    /// Ventures left to several heirs: the owner's part of the profit is
    /// split equally between them. Venture id -> heirs.
    #[serde(default)]
    pub venture_heirs: BTreeMap<u64, Vec<AgentId>>,
    /// Shops left to several heirs, split the same way. Place id -> heirs.
    #[serde(default)]
    pub shop_heirs: BTreeMap<u32, Vec<AgentId>>,
    /// Companies left to several heirs or to children: profits split
    /// equally between them; Town Hall runs it while they're all children.
    #[serde(default)]
    pub business_heirs: BTreeMap<u64, Vec<AgentId>>,
    /// Managers Town Hall appoints to run a company for child heirs.
    /// Business id -> manager.
    #[serde(default)]
    pub business_managers: BTreeMap<u64, AgentId>,
    /// Starting money Town Hall lent to companies it runs for children,
    /// still owed. Business id -> amount.
    #[serde(default)]
    pub trust_loans: BTreeMap<u64, f64>,
    /// Months in a row a Town Hall-run company lost money: business id ->
    /// (last month checked, losing months).
    #[serde(default)]
    pub trust_losing: BTreeMap<u64, (i64, u32)>,
    /// Money held for children until they turn 18.
    #[serde(default)]
    pub child_trust: BTreeMap<AgentId, f64>,
    /// The Research Lab's hiring and hobby scientists.
    #[serde(default)]
    pub lab_staff: super::labstaff::LabStaff,
    /// The Old Mill: town workshop and leasable annex.
    #[serde(default)]
    pub mill: super::mill::Mill,
    /// Roads, buses and the metro.
    #[serde(default)]
    pub transit: super::transit::Transit,
    /// The stock exchange.
    #[serde(default)]
    pub exchange: super::stock::Exchange,
    /// Who children live with after their parents split.
    #[serde(default)]
    pub custody: Vec<super::custody::Custody>,
    /// Standing alimony orders from divorces.
    #[serde(default)]
    pub alimony: Vec<super::alimony::Alimony>,
    /// Lifetime takings per owned shop for the owner.
    #[serde(default)]
    pub owner_income: BTreeMap<u32, f64>,
    /// Campaign donations, spending and scandals.
    #[serde(default)]
    pub finance: super::finance::CampaignFinance,
}

fn half() -> f32 {
    0.5
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Candidate {
    pub id: AgentId,
    pub policy: String,
    pub slogan: String,
}

/// Shops the town built that can be sold, with asking prices.
pub fn sale_price(kind: PlaceKind) -> Option<f64> {
    match kind {
        PlaceKind::Supermarket => Some(9000.0),
        PlaceKind::Pub => Some(6000.0),
        PlaceKind::Cafe => Some(7000.0),
        PlaceKind::Restaurant => Some(5000.0),
        _ => None,
    }
}

/// Owner's share of the till (the rest is stock and running costs).
pub fn owner_share(kind: PlaceKind) -> f64 {
    match kind {
        PlaceKind::Pub => 0.35,
        PlaceKind::Cafe => 0.3,
        PlaceKind::Restaurant => 0.4,
        _ => 0.2,
    }
}

pub const TAX: f64 = 0.05;

pub fn policy_label(p: &str) -> &'static str {
    match p {
        "festivals" => "more festivals and fun",
        "low_taxes" => "lower taxes",
        "health" => "free care for the poor",
        "science" => "grants for the lab",
        "business" => "support for local business",
        "parks" => "greener, happier parks",
        _ => "a better Eden",
    }
}

impl World {
    // ---------- treasury & shops ----------

    pub(super) fn tax_rate(&self) -> f64 {
        (if self.civic.policy.as_deref() == Some("low_taxes") { TAX * 0.4 } else { TAX }) * self.tax_mult()
    }

    /// Money spent at a town shop: the cut goes to whoever runs it (a tenant
    /// if it's rented, else the owner), or to the treasury if unowned.
    pub(super) fn till(&mut self, place: u32, amount: f64) {
        let kind = self.places.get(place as usize).map(|p| p.kind).unwrap_or(PlaceKind::Supermarket);
        // A shop left to several heirs: they share the takings equally.
        if !self.civic.leases.contains_key(&place) && self.civic.shop_heirs.contains_key(&place) {
            let cut = amount * owner_share(kind);
            let tax = cut * self.tax_rate();
            let heirs = self.civic.shop_heirs[&place].clone();
            if self.pay_heirs(&heirs, cut - tax, "shop takings") {
                *self.civic.owner_income.entry(place).or_default() += cut - tax;
                self.book("shop tax", tax);
                return;
            }
        }
        match self.operator_of(place) {
            Some(o) => {
                let cut = amount * owner_share(kind);
                let tax = cut * self.tax_rate();
                if let Some(a) = self.agents.get_mut(&o) {
                    a.earn("shop takings", cut - tax);
                }
                match self.civic.leases.get_mut(&place) {
                    Some(l) => l.takings += cut - tax,
                    None => *self.civic.owner_income.entry(place).or_default() += cut - tax,
                }
                self.book("shop tax", tax);
            }
            None => self.book("town-run shops", amount * owner_share(kind)),
        }
    }

    pub fn owner_of(&self, place: u32) -> Option<AgentId> {
        self.civic.owners.get(&place).copied()
    }

    pub fn owned_by(&self, id: AgentId) -> Vec<u32> {
        self.civic.owners.iter().filter(|(_, o)| **o == id).map(|(p, _)| *p).collect()
    }

    /// God (or the town) puts a shop up for sale.
    pub fn list_for_sale(&mut self, place: u32) -> Result<String, String> {
        let p = self.places.get(place as usize).cloned().ok_or("no such place")?;
        let price = self.shop_price(place).ok_or(format!("{} isn't something that can be sold", p.name))?;
        if let Some(o) = self.owner_of(place) {
            // The owner is bought out at the asking price if someone wants it.
            self.civic.for_sale.insert(place);
            let on = self.name(o);
            self.log("for_sale", GOD_ID, Some(o), Some(place), format!("{} (owned by {on}) is up for sale at ${price:.0}.", p.name), json!({"price": price}));
        } else {
            self.civic.for_sale.insert(place);
            self.log("for_sale", GOD_ID, None, Some(place), format!("Town Hall has put {} up for sale at ${price:.0}.", p.name), json!({"price": price}));
        }
        self.try_sell(place);
        Ok(match self.owner_of(place) {
            Some(o) if !self.civic.for_sale.contains(&place) => format!("sold to {}", self.name(o)),
            _ => "listed; waiting for a buyer who can afford it".into(),
        })
    }

    /// A listed shop looks for a buyer. Each candidate decides for themselves;
    /// the keener are likelier to get it, not simply the richest.
    fn try_sell(&mut self, place: u32) {
        let Some(p) = self.places.get(place as usize).cloned() else { return };
        let Some(price) = self.shop_price(place) else { return };
        let current = self.owner_of(place);
        let owns_any = |w: &World, id: AgentId| w.civic.owners.values().any(|o| *o == id);
        let tenant = self.civic.leases.get(&place).map(|l| l.tenant);
        let free = |w: &World, a: &Agent| a.alive() && a.is_adult() && Some(a.id) != current && !owns_any(w, a.id) && (w.tenancy_of(a.id).is_none() || Some(a.id) == tenant);
        let cash: Vec<(AgentId, f64)> = self
            .agents
            .values()
            .filter(|a| free(self, a) && a.money + self.savings_of(a.id) >= price * 1.1)
            .map(|a| (a.id, self.entrepreneur_score(a) + if Some(a.id) == tenant { 0.3 } else { 0.0 }))
            .filter(|(_, s)| *s > 0.45 && chance(0.25 * s))
            .collect();
        let mut buyer = Self::pick_weighted_pub(&cash);
        if buyer.is_none() {
            // Nobody has the cash: an ambitious being may borrow to buy it.
            let c = self
                .agents
                .values()
                .filter(|a| free(self, a) && a.money >= price * 0.4 && a.money < price * 1.1 && self.debt_of(a.id) == 0.0)
                .map(|a| (a.id, self.entrepreneur_score(a)))
                .filter(|(_, s)| *s > 0.6)
                .max_by(|x, y| x.1.partial_cmp(&y.1).unwrap());
            if let Some(c) = c {
                if chance(0.2) {
                    let need = (price * 1.1 - self.agents[&c.0].money).ceil();
                    let what = format!("buying {}", p.name);
                    if self.apply_for_loan(c.0, need, &what) {
                        buyer = Some(c.0);
                    }
                }
            }
        }
        let Some(b) = buyer else { return };
        let cash_ok = if self.agents[&b].money >= price {
            self.agents.get_mut(&b).unwrap().money -= price;
            true
        } else if self.agents[&b].money + self.savings_of(b) >= price {
            let from_bank = price - self.agents[&b].money.max(0.0);
            self.agents.get_mut(&b).unwrap().money -= price - from_bank;
            self.take_savings(b, from_bank);
            true
        } else {
            false
        };
        if cash_ok {
            self.transfer_shop(place, b, price);
        }
    }

    /// New owners recruit the most talented people they know, with a raise.
    pub(super) fn hire_for(&mut self, place: u32, owner: AgentId) {
        let kind = self.places.get(place as usize).map(|p| p.kind);
        let talent = match kind {
            Some(PlaceKind::Pub) => "music",
            Some(PlaceKind::Cafe) | Some(PlaceKind::Restaurant) => "cooking",
            _ => "selling",
        };
        let staff = self.agents.values().filter(|a| a.alive() && a.workplace == Some(place)).count();
        let want = 2usize.saturating_sub(staff);
        let mut picks: Vec<(AgentId, f32)> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.id != owner && a.business.is_none() && a.workplace != Some(place) && a.project.is_none())
            .filter(|a| a.workplace.map(|w| !self.civic.owners.contains_key(&w)).unwrap_or(true) && !self.is_official(a.id) && !self.is_company_staff(a.id))
            .filter(|a| self.job_satisfaction(a.id).map(|s| s < 0.6).unwrap_or(true))
            .map(|a| (a.id, a.talents.get(talent).copied().unwrap_or(0.1) + self.rels.get(&key(a.id, owner)).map(|r| r.affinity).unwrap_or(0.0) * 0.3))
            .collect();
        picks.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap());
        let on = self.name(owner);
        let pn = self.place_name(place);
        for (h, _) in picks.into_iter().take(want) {
            let hn = self.name(h);
            if let Some(a) = self.agents.get_mut(&h) {
                a.workplace = Some(place);
                a.job_rank = a.job_rank.max(1);
                a.remember(format!("{on} hired me at {pn} for my {talent}."));
            }
            self.log("hired", owner, Some(h), Some(place), format!("{on} hired {hn} at {pn} — for their {talent}."), json!({"talent": talent}));
        }
    }

    /// Daily: listed shops look for buyers; now and then Town Hall decides to
    /// sell one of its own shops, or an owner tired of it sells up.
    pub(super) fn shop_market_day(&mut self) {
        let listed: Vec<u32> = self.civic.for_sale.iter().copied().collect();
        for p in listed {
            self.try_sell(p);
        }
        // Owners keep recruiting until the shop is staffed.
        let owned: Vec<(u32, AgentId)> = self.civic.owners.keys().filter_map(|p| self.operator_of(*p).map(|o| (*p, o))).collect();
        for (p, o) in owned {
            let kind = self.places.get(p as usize).map(|x| x.kind);
            if kind != Some(PlaceKind::Restaurant) && chance(0.05) && self.agents.get(&o).map(|a| a.alive()).unwrap_or(false) {
                self.hire_for(p, o);
            }
        }
        let sellable: Vec<u32> = self.places.iter().filter(|p| sale_price(p.kind).is_some()).map(|p| p.id).collect();
        for p in sellable {
            if self.civic.for_sale.contains(&p) {
                continue;
            }
            match self.owner_of(p) {
                None if chance(0.004) => {
                    let _ = self.list_for_sale(p);
                }
                // Owner died: the shop goes back on the market (a tenant keeps
                // renting, now from the town, until someone buys it). Owners who
                // simply want out decide for themselves in deals_day.
                Some(o) if !self.agents.get(&o).map(|a| a.alive()).unwrap_or(false) => {
                    self.civic.owners.remove(&p);
                    let _ = self.list_for_sale(p);
                }
                _ => {}
            }
        }
    }

    // ---------- advertising ----------

    pub(super) fn ad_boost(&self, bid: u64) -> f64 {
        if self.civic.ads.get(&bid).map(|u| *u > self.year).unwrap_or(false) { 1.6 } else { 1.0 }
    }

    pub(super) fn advertise_tick(&mut self) {
        let biz: Vec<(u64, AgentId, String)> = self
            .businesses
            .values()
            .filter(|b| !b.closed && b.funds > 400.0)
            .filter_map(|b| self.biz_lead(b.id).map(|f| (b.id, f, b.name.clone())))
            .collect();
        for (bid, founder, bname) in biz {
            if self.civic.ads.get(&bid).map(|u| *u > self.year).unwrap_or(false) || !chance(0.012) {
                continue;
            }
            let selling = self.agents.get(&founder).and_then(|a| a.talents.get("selling").copied()).unwrap_or(0.2) as f64;
            let product = self.products.values().filter(|p| p.business == Some(bid)).map(|p| p.name.clone()).next();
            let cost = 60.0 + 60.0 * rand::random::<f64>();
            if let Some(b) = self.businesses.get_mut(&bid) {
                b.funds -= cost;
            }
            self.biz_book(bid, "advertising", -cost);
            self.civic.ads.insert(bid, self.year + (14.0 + 20.0 * selling) / 365.0);
            let medium = pick(&["put posters up all over town", "hung a banner over the market", "paid the cafe to hand out flyers", "painted a sign by the lake road", "hired a kid to shout it from the park bench"]);
            let pitch = match &product {
                Some(p) => pick(&[
                    format!("\"{p} — Eden-made, Eden-loved!\"").as_str(),
                    format!("\"Try {p} today. You'll wonder how you lived without it.\"").as_str(),
                    format!("\"{p}: born in the lab, made for you.\"").as_str(),
                ])
                .to_string(),
                None => format!("\"Visit {bname}!\""),
            };
            let fname = self.name(founder);
            self.log("advert", founder, None, None, format!("{fname} {medium} for {bname}: {pitch}"), json!({"business_id": bid, "cost": cost}));
        }
    }

    // ---------- Town Hall ----------

    pub fn town_hall(&self) -> u32 {
        self.places.iter().find(|p| p.name.contains("Town Hall")).map(|p| p.id).unwrap_or_else(|| self.place_of(PlaceKind::Office))
    }

    /// How well-liked someone is: one point per warm relationship, plus half
    /// their total affinity. Worked out for everyone in one pass over the
    /// relationships, once per Eden day (it was rescanned on every call).
    pub(super) fn influence(&self, id: AgentId) -> f64 {
        let day = (self.year * 365.0).floor() as i64;
        let mut cache = self.influence_cache.borrow_mut();
        if cache.as_ref().map(|c| c.0 != day).unwrap_or(true) {
            let mut m: HashMap<AgentId, f64> = HashMap::new();
            for r in self.rels.values() {
                let v = if r.affinity > 0.3 { 1.0 } else { 0.0 } + r.affinity as f64 * 0.5;
                *m.entry(r.a).or_default() += v;
                if r.b != r.a {
                    *m.entry(r.b).or_default() += v;
                }
            }
            *cache = Some((day, m));
        }
        cache.as_ref().and_then(|c| c.1.get(&id).copied()).unwrap_or(0.0)
    }

    fn platform(&self, id: AgentId) -> &'static str {
        let a = &self.agents[&id];
        let t = &a.traits;
        let b = a.backstory.to_lowercase();
        if a.business.is_some() || !self.owned_by(id).is_empty() {
            "business"
        } else if self.is_researcher(id) && t.openness > 0.5 {
            "science"
        } else if b.contains("garden") {
            "parks"
        } else if t.agreeableness > 0.65 {
            "health"
        } else if a.money > 8000.0 && t.conscientiousness > 0.5 {
            "low_taxes"
        } else {
            "festivals"
        }
    }

    /// Daily: campaign season, election day, mayor's work, approval.
    pub(super) fn civic_day(&mut self) {
        let now = self.year;
        // Income tax on a working day's wage funds Town Hall.
        if !self.is_weekend() {
            let rate = self.tax_rate();
            let wm = self.tech.wage_mult();
            let mut take = 0.0;
            let workers: Vec<(AgentId, f64)> = self
                .agents
                .values()
                .filter(|a| a.alive() && a.is_adult() && a.business.is_none() && a.workplace.is_some())
                .map(|a| (a.id, crate::world::job_pay(a.workplace.and_then(|w| self.places.get(w as usize)).map(|p| p.kind), a) * career::rank_pay_mult(a.job_rank) * self.teacher_pay_mult(a.id) * wm * rate))
                .collect();
            for (id, t) in workers {
                if let Some(a) = self.agents.get_mut(&id) {
                    let t = t.min(a.money.max(0.0));
                    a.money -= t;
                    take += t;
                }
            }
            self.book("wage tax", take);
        }
        if self.civic.next_election <= 0.0 {
            self.civic.next_election = now + 0.12;
        }
        // Campaign opens a month before.
        if self.civic.candidates.is_empty() && now >= self.civic.next_election - 30.0 / 365.0 && now < self.civic.next_election {
            self.open_campaign();
        }
        self.campaign_finance_day();
        if !self.civic.candidates.is_empty() && now < self.civic.next_election && chance(0.3) {
            let c = self.civic.candidates[rand::random_range(0..self.civic.candidates.len())].clone();
            let cn = self.name(c.id);
            let park = self.place_of(PlaceKind::Park);
            let how = pick(&["gave a speech in Central Park", "knocked on doors all afternoon", "shook hands at the market", "debated at the cafe", "handed out pamphlets at the pub"]);
            self.log("campaign", c.id, None, Some(park), format!("{cn} {how}: {}", c.slogan), json!({"policy": c.policy}));
            // Campaigning wins a few hearts.
            let fans: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.id != c.id && chance(0.2)).map(|a| a.id).collect();
            for f in fans {
                let r = self.rel(c.id, f);
                r.affinity = (r.affinity + 0.02).min(1.0);
            }
        }
        if !self.civic.candidates.is_empty() && now >= self.civic.next_election {
            self.hold_election();
        }
        // The mayor at work.
        if let Some(m) = self.civic.mayor {
            if !self.agents.get(&m).map(|a| a.alive()).unwrap_or(false) {
                let n = self.name(m);
                self.log("mayor_gone", GOD_ID, Some(m), Some(self.town_hall()), format!("Eden has lost its mayor, {n}. A new election is called."), json!({}));
                self.end_term();
                self.civic.next_election = now + 30.0 / 365.0;
                return;
            }
            // A stipend on top of the Town Hall wage, if the town can pay it.
            let pay = if self.civic.treasury <= 40.0 { 0.0 } else if self.austerity() { 20.0 } else { 40.0 };
            self.book("mayor's stipend", -pay);
            if let Some(a) = self.agents.get_mut(&m) {
                a.earn("mayor's stipend", pay);
            }
            self.apply_policy();
            if self.civic.approval < 0.15 && now - self.civic.mayor_since > 0.1 && !self.civic.politics.acting_mayor {
                let n = self.name(m);
                self.log("recall", GOD_ID, Some(m), Some(self.town_hall()), format!("The town has lost faith in Mayor {n}. A recall election is called."), json!({"approval": self.civic.approval}));
                self.end_term();
                self.civic.next_election = now + 30.0 / 365.0;
            }
        }
    }

    fn open_campaign(&mut self) {
        let mut pool: Vec<(AgentId, f64)> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.age_years >= 21.0 && self.can_run(a.id) && !self.civic.police.contains(&a.id))
            .map(|a| {
                let ambitious = a.backstory.to_lowercase().contains("ambitious") as u8 as f64;
                (a.id, self.influence(a.id) * 0.15 + a.traits.extraversion as f64 + ambitious * 0.5 + a.karma as f64 * 0.3 + rf(0.0, 0.5) as f64)
            })
            .collect();
        pool.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap());
        // Parties put up their leaders; independents fill in if there are few.
        let nominees = self.party_nominees();
        let mut cands: Vec<AgentId> = nominees.iter().map(|n| n.0).collect();
        for (id, _) in &pool {
            if cands.len() >= 3 {
                break;
            }
            if !cands.contains(id) {
                cands.push(*id);
            }
        }
        cands.truncate(4);
        let acting = self.civic.politics.acting_mayor;
        let th = self.town_hall();
        if let Some(m) = self.civic.mayor {
            if !self.can_run(m) && !acting {
                cands.retain(|c| *c != m);
                let mn = self.name(m);
                let t = self.terms_served();
                self.log("term_limit", m, None, Some(th), format!("Mayor {mn} has served {t} terms in a row and must step down: Eden's mayors may serve only {} in a row.", super::politics::TERM_LIMIT), json!({"terms": t}));
            } else if !cands.contains(&m) && !acting {
                cands.insert(0, m);
                cands.truncate(4);
            }
        }
        // One candidate per party: a sitting mayor who can stand is their party's candidate.
        if let Some(m) = self.civic.mayor.filter(|m| cands.contains(m)) {
            let mp = self.party_of(m).map(String::from);
            if mp.is_some() {
                cands.retain(|c| *c == m || self.party_of(*c).map(String::from) != mp);
            }
        }
        let mut seen: Vec<String> = Vec::new();
        cands.retain(|c| match self.party_of(*c).map(String::from) {
            Some(p) if seen.contains(&p) => false,
            Some(p) => {
                seen.push(p);
                true
            }
            None => true,
        });
        let out = self.form_alliance(&cands);
        cands.retain(|c| !out.contains(c));
        for c in cands {
            // A party member runs on the party's platform.
            let party = nominees.iter().find(|n| n.0 == c).cloned().or_else(|| {
                let p = self.party(self.party_of(c)?)?;
                Some((c, p.focus.clone(), p.slogan.clone()))
            });
            let policy: String = party.as_ref().map(|n| n.1.clone()).unwrap_or_else(|| self.platform(c).to_string());
            let slogan: String = if let Some(n) = &party { n.2.clone() } else { match policy.as_str() {
                "festivals" => "\"More fairs, more music, more joy — vote for fun!\"",
                "low_taxes" => "\"Your money belongs in your pocket.\"",
                "health" => "\"Nobody in Eden should go without care.\"",
                "science" => "\"Fund the lab, and the lab will save us all.\"",
                "business" => "\"Eden-made means Eden-strong. Back local business!\"",
                "parks" => "\"Green parks, open skies, happy people.\"",
                _ => "\"A better Eden.\"",
            }.to_string() };
            self.civic.candidates.push(Candidate { id: c, policy: policy.clone(), slogan: slogan.clone() });
            let cn = self.name(c);
            let banner = self.party_of(c).map(|p| format!(" for the {p}")).unwrap_or_else(|| " as an independent".into());
            self.log("candidate", c, None, Some(th), format!("{cn} is running for mayor{banner}, promising {}.", policy_label(&policy)), json!({"policy": policy, "party": self.party_of(c)}));
            self.feel(c, "excited");
        }
        let n = self.civic.candidates.len();
        self.log("election_called", GOD_ID, None, Some(th), format!("Town Hall announces Eden's mayoral election: {n} candidates, voting in a month."), json!({}));
    }

    /// How much a voter likes a candidate, before the luck of polling day.
    pub(super) fn vote_score(&self, v: AgentId, c: &Candidate) -> f64 {
        if c.id == v {
            return 99.0;
        }
        let vt = &self.agents[&v].traits;
        let aff = self.rels.get(&key(v, c.id)).map(|r| r.affinity).unwrap_or(0.0) as f64;
        let fit = match c.policy.as_str() {
            "festivals" => vt.extraversion,
            "low_taxes" => vt.conscientiousness,
            "health" => vt.agreeableness,
            "science" | "business" => vt.openness,
            "parks" => 1.0 - vt.neuroticism,
            _ => 0.5,
        } as f64;
        aff * 1.5 + fit * 0.6 + self.agents[&c.id].karma as f64 * 0.5 + self.party_bonus(v, c.id) + self.record_vote(v, c.id) + self.money_edge(c.id)
    }

    /// The campaign as it stands: an opinion poll of every adult (no luck).
    pub fn election_json(&self) -> serde_json::Value {
        let voters: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.is_adult()).map(|a| a.id).collect();
        let mut poll: BTreeMap<AgentId, (u32, Vec<String>)> = self.civic.candidates.iter().map(|c| (c.id, (0, vec![]))).collect();
        let mut undecided = 0;
        for v in &voters {
            let mut sc: Vec<(AgentId, f64)> = self.civic.candidates.iter().map(|c| (c.id, self.vote_score(*v, c))).collect();
            sc.sort_by(|x, y| y.1.total_cmp(&x.1));
            match sc.as_slice() {
                [a, b, ..] if a.1 - b.1 < 0.15 => undecided += 1,
                [a, ..] => {
                    let e = poll.get_mut(&a.0).unwrap();
                    e.0 += 1;
                    if e.1.len() < 6 {
                        e.1.push(self.name(*v));
                    }
                }
                _ => {}
            }
        }
        let n = voters.len().max(1) as f64;
        let cands: Vec<serde_json::Value> = self
            .civic
            .candidates
            .iter()
            .map(|c| {
                let a = self.agents.get(&c.id);
                let (votes, fans) = poll.get(&c.id).cloned().unwrap_or_default();
                json!({"id": c.id, "name": self.name(c.id), "party": self.party_of(c.id), "policy": policy_label(&c.policy), "slogan": c.slogan,
                       "poll": votes as f64 / n, "backers": fans, "age": a.map(|a| a.age_years), "karma": a.map(|a| a.karma),
                       "incumbent": self.civic.mayor == Some(c.id), "title": self.job_title(c.id), "influence": self.influence(c.id),
                       "money": self.finance_json(c.id)})
            })
            .collect();
        json!({
            "mayor": self.civic.mayor.map(|m| self.name(m)), "mayor_id": self.civic.mayor, "mayor_since": self.civic.mayor_since,
            "policy": self.civic.policy.as_deref().map(policy_label), "approval": self.civic.approval,
            "next_election": self.civic.next_election, "days_left": ((self.civic.next_election - self.year) * 365.0).max(0.0),
            "campaign_open": !self.civic.candidates.is_empty(), "candidates": cands, "last_money": self.civic.finance.last, "undecided": undecided as f64 / n, "voters": voters.len(),
            "past_mayors": self.civic.past_mayors.iter().rev().take(8).map(|(m, a, b)| json!({"name": self.name(*m), "from": a, "to": b})).collect::<Vec<_>>(),
        })
    }

    fn hold_election(&mut self) {
        let th = self.town_hall();
        let cands = std::mem::take(&mut self.civic.candidates);
        let voters: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.is_adult()).map(|a| a.id).collect();
        let mut votes: BTreeMap<AgentId, u32> = cands.iter().map(|c| (c.id, 0)).collect();
        for v in &voters {
            let best = cands
                .iter()
                .map(|c| (c.id, self.vote_score(*v, c) + rf(-0.3, 0.3) as f64))
                .max_by(|x, y| x.1.partial_cmp(&y.1).unwrap());
            if let Some((c, _)) = best {
                *votes.get_mut(&c).unwrap() += 1;
            }
        }
        let tally: Vec<String> = votes.iter().map(|(c, n)| format!("{} {n}", self.name(*c))).collect();
        let Some((&winner, &wv)) = votes.iter().max_by_key(|(_, n)| **n) else { return };
        let policy = cands.iter().find(|c| c.id == winner).map(|c| c.policy.clone()).unwrap_or_default();
        let wn = self.name(winner);
        let reelected = self.civic.mayor == Some(winner) && !self.civic.politics.acting_mayor;
        if !reelected {
            self.end_term();
        }
        self.civic.politics.acting_mayor = false;
        self.civic.mayor = Some(winner);
        if !reelected {
            self.civic.mayor_since = self.year;
            self.civic.politics.start_treasury = self.town_net();
        }
        self.civic.politics.alliance = None;
        self.civic.policy = Some(policy.clone());
        self.civic.approval = (wv as f32 / voters.len().max(1) as f32).max(0.4);
        self.civic.next_election = self.year + 1.0;
        let ids: Vec<AgentId> = cands.iter().map(|c| c.id).collect();
        self.close_campaign_finance(&ids, winner);
        let clerk = self
            .rels
            .values()
            .filter(|r| r.a == winner || r.b == winner)
            .filter(|r| r.affinity > 0.3)
            .map(|r| if r.a == winner { r.b } else { r.a })
            .find(|o| !self.is_official(*o) && !self.is_company_staff(*o) && self.agents.get(o).map(|a| a.alive() && a.business.is_none() && a.project.is_none() && a.is_adult()).unwrap_or(false));
        if let Some(a) = self.agents.get_mut(&winner) {
            if a.business.is_none() {
                a.workplace = Some(th);
            }
            a.remember(format!("I was {} mayor of Eden.", if reelected { "re-elected" } else { "elected" }));
            a.mood = lift(a.mood, 0.3);
        }
        self.feel(winner, "proud");
        for c in &cands {
            if c.id != winner {
                self.feel(c.id, "frustrated");
            }
        }
        self.log(
            "election_result",
            winner,
            None,
            Some(th),
            format!("{wn} {} mayor of Eden with {wv} of {} votes ({}), promising {}.", if reelected { "is re-elected" } else { "is elected" }, voters.len(), tally.join(", "), policy_label(&policy)),
            json!({"votes": votes, "policy": policy}),
        );
        self.elect_council();
        if let Some(c) = clerk {
            if self.civic.clerk != Some(c) {
                self.civic.clerk = Some(c);
                let cn = self.name(c);
                if let Some(a) = self.agents.get_mut(&c) {
                    a.workplace = Some(th);
                    a.remember(format!("{wn} made me Town Clerk."));
                }
                self.log("hired", winner, Some(c), Some(th), format!("Mayor {wn} appointed {cn} as Town Clerk."), json!({}));
            }
        }
    }

    pub(super) fn end_term_pub(&mut self) {
        self.end_term();
        self.civic.politics.acting_mayor = false;
    }

    fn end_term(&mut self) {
        if let Some(m) = self.civic.mayor.take() {
            self.civic.past_mayors.push((m, self.civic.mayor_since, self.year));
        }
        self.civic.policy = None;
    }

    fn apply_policy(&mut self) {
        let Some(p) = self.civic.policy.clone() else { return };
        // In a budget crisis, the mayor's programme is suspended.
        if self.civic.treasury < 300.0 || self.austerity() {
            return;
        }
        match p.as_str() {
            "health" => {
                // Treasury pays for the poor at the hospital.
                let poor: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.health < 0.7 && a.money < 200.0).map(|a| a.id).collect();
                for id in poor {
                    self.book("health programme", -20.0);
                    if let Some(a) = self.agents.get_mut(&id) {
                        a.health = (a.health + 0.1).min(1.0);
                    }
                }
            }
            "parks" => {
                let park = self.place_of(PlaceKind::Park);
                for a in self.agents.values_mut().filter(|a| a.location == park) {
                    a.mood = lift(a.mood, 0.03);
                }
                self.book("parks programme", -10.0);
            }
            "business" => {
                let open: Vec<u64> = self.businesses.values().filter(|b| !b.closed).map(|b| b.id).collect();
                for b in open {
                    if let Some(bz) = self.businesses.get_mut(&b) {
                        bz.funds += 8.0;
                    }
                    self.biz_book(b, "town subsidy", 8.0);
                    self.book("business subsidies", -8.0);
                }
            }
            _ => {}
        }
    }

    /// The mayor's reputation follows their deeds.
    pub(super) fn civic_react(&mut self, kind: &str, actor: AgentId) {
        if self.civic.mayor != Some(actor) {
            return;
        }
        let d = match kind {
            "theft" | "theft_caught" | "bar_fight" | "cheating_discovered" | "bad_deed" | "affair" => -0.12,
            "good_deed" | "donation" | "festival" => 0.04,
            _ => 0.0,
        };
        self.civic.approval = (self.civic.approval + d).clamp(0.0, 1.0);
    }

    pub fn persist_civic(&self) {
        let _t = crate::db::metrics::tick_timer();
        let _ = self.db.send(DbMsg::World("civic".into(), serde_json::to_string(&self.civic).unwrap_or_default()));
    }
}
