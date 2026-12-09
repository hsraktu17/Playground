//! From lab bench to shop shelf. Every discovery becomes a product someone can
//! make. A natural "product person" (outgoing, curious, organised, ambitious)
//! licenses it, founds a company, sets the price, signs supply deals with the
//! hospital/lab/offices, and the town buys it on shopping trips. Inventors earn
//! royalties on every unit. Owning or using the product actually does
//! something: remedies heal, bicycles make work less tiring, primers speed up
//! research. All rule-based: no tokens.

use super::*;
use serde_json::json;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub field: Field,
    pub project: u64,
    pub discovery: String,
    pub inventors: Vec<AgentId>,
    pub business: Option<u64>,
    pub price: f64,
    pub unit_cost: f64,
    pub units_sold: u64,
    pub revenue: f64,
    pub royalties: f64,
    #[serde(default)]
    pub contract_income: f64,
    #[serde(default)]
    pub contract: Option<String>,
    pub created_year: f64,
    #[serde(default)]
    pub launched_year: Option<f64>,
    pub blurb: String,
    /// The first maker's exclusive licence runs until this year; after it,
    /// any company may make its own version.
    #[serde(default)]
    pub exclusive_until: Option<f64>,
    /// For a rival's version: the original product it copies.
    #[serde(default)]
    pub original: Option<u64>,
    /// The inventors chose an open licence: any company may make it from
    /// the start, no exclusive period.
    #[serde(default)]
    pub open_licence: bool,
    /// When its current supply deal was signed (deals last a year, then the
    /// institution re-tenders among every maker).
    #[serde(default)]
    pub contract_since: Option<f64>,
}

struct Spec {
    noun: &'static str,
    house: &'static str,
    price: f64,
    cost: f64,
    blurb: &'static str,
    /// Institution that buys it in bulk, if any.
    buyer: Option<PlaceKind>,
    #[allow(dead_code)]
    keep: bool,
}

/// The kind of company that makes a field's products (its market).
pub(super) fn house_of(f: Field) -> &'static str {
    spec(f).house
}

fn spec(f: Field) -> Spec {
    let s = |noun, house, price, cost, blurb, buyer, keep| Spec { noun, house, price, cost, blurb, buyer, keep };
    match f {
        Field::Medicine => s("Remedy", "Apothecary", 24.0, 6.0, "heals injuries and illness fast", Some(PlaceKind::Hospital), false),
        Field::Food => s("Staple", "Pantry Co.", 8.0, 2.0, "cheap, filling food that keeps you full longer", Some(PlaceKind::Supermarket), false),
        Field::Energy => s("Lamp", "Light Works", 15.0, 4.0, "restores energy on long days", Some(PlaceKind::Office), false),
        Field::Transport => s("Bicycle", "Wheelworks", 75.0, 25.0, "makes work and errands far less tiring", None, true),
        Field::Knowledge => s("Primer", "Press", 20.0, 5.0, "speeds up study and research", Some(PlaceKind::ResearchLab), true),
        Field::Society => s("Game", "Games Co.", 16.0, 4.0, "brings people together and lifts mood", Some(PlaceKind::Cafe), false),
        Field::Faith => s("Candle", "Candle House", 9.0, 2.0, "calms the mind and steadies the heart", Some(PlaceKind::Chapel), false),
    }
}

/// Store keeps this share; inventors split the royalty share.
const STORE_CUT: f64 = 0.10;
const ROYALTY: f64 = 0.08;
/// How long the first maker of a discovery has it to themselves.
const EXCLUSIVE_YEARS: f64 = 2.0;
/// What each institution may spend on supplies, per resident per day.
const SUPPLY_BUDGET: f64 = 0.4;
/// Below this, institutions buy less and less; at zero they stop.
const TIGHT_TREASURY: f64 = 200_000.0;
/// A supply deal lasts this long before the institution re-tenders it.
pub(super) const CONTRACT_YEARS: f64 = 1.0;
/// At most this many companies make the same discovery.
const MAX_MAKERS: usize = 3;
/// A company this big stops picking up brand-new discoveries.
pub(super) const BIG_LINE: usize = 6;

fn short_name(discovery: &str) -> String {
    let d = discovery.split(':').next().unwrap_or(discovery).trim().trim_start_matches("The ").trim_start_matches("the ");
    let words: Vec<&str> = d.split_whitespace().take(3).collect();
    words.join(" ").trim_end_matches([',', '.', ':', ';']).to_string()
}

impl World {
    pub(super) fn entrepreneur_score(&self, a: &Agent) -> f64 {
        let t = &a.traits;
        let ambitious = if a.backstory.to_lowercase().contains("ambitious") { 0.15 } else { 0.0 };
        (0.35 * t.extraversion + 0.25 * t.openness + 0.2 * t.conscientiousness + 0.1 * (1.0 - t.neuroticism)) as f64 + ambitious
    }

    /// Called when a project succeeds (and on load for older discoveries).
    pub(super) fn create_product(&mut self, pid: u64) {
        if self.products.values().any(|p| p.project == pid) {
            return;
        }
        let Some(proj) = self.projects.get(&pid) else { return };
        if proj.status != ProjectStatus::Succeeded {
            return;
        }
        let sp = spec(proj.field);
        let discovery = proj.discovery.clone().unwrap_or_else(|| proj.title.clone());
        // The same discovery made twice doesn't make a second product.
        if self.products.values().any(|p| p.discovery.eq_ignore_ascii_case(&discovery)) {
            return;
        }
        let name = format!("{} {}", short_name(&discovery), sp.noun);
        let inventors: Vec<AgentId> = std::iter::once(proj.lead).chain(proj.collaborators.iter().copied()).collect();
        // Generous inventors share their discovery with every maker; others
        // give the first maker a couple of years to themselves.
        let agree = inventors.iter().filter_map(|i| self.agents.get(i)).map(|a| a.traits.agreeableness as f64).sum::<f64>() / inventors.len().max(1) as f64;
        let open_licence = chance(0.15 + 0.4 * agree);
        let id = self.next_product;
        self.next_product += 1;
        let p = Product {
            id,
            name: name.clone(),
            field: proj.field,
            project: pid,
            discovery: discovery.clone(),
            inventors: inventors.clone(),
            business: None,
            price: sp.price,
            unit_cost: sp.cost,
            units_sold: 0,
            revenue: 0.0,
            royalties: 0.0,
            contract_income: 0.0,
            contract: None,
            created_year: self.year,
            launched_year: None,
            blurb: sp.blurb.into(),
            exclusive_until: None,
            original: None,
            open_licence,
            contract_since: None,
        };
        self.products.insert(id, p);
        let lab = self.place_of(PlaceKind::ResearchLab);
        let inv = inventors.iter().map(|i| self.name(*i)).collect::<Vec<_>>().join(" & ");
        self.log(
            "product_created",
            inventors[0],
            None,
            Some(lab),
            format!("{inv}'s discovery \"{discovery}\" could become a product: {name} ({}). {}", sp.blurb, if open_licence { "They chose an open licence: any company that wants to can make it." } else { "Its first maker will have it to themselves for 2 years." }),
            json!({"product_id": id, "field": proj.field, "open_licence": open_licence}),
        );
        self.find_product_founder(id);
    }

    pub(super) fn ensure_products(&mut self) {
        let done: Vec<u64> = self.projects.values().filter(|p| p.status == ProjectStatus::Succeeded).map(|p| p.id).collect();
        for pid in done {
            self.create_product(pid);
        }
    }

    fn product_business(&self, bid: u64) -> bool {
        self.products.values().any(|p| p.business == Some(bid))
    }

    /// The product person: picks up an unlicensed product.
    pub(super) fn find_product_founder(&mut self, prod: u64) {
        let Some(p) = self.products.get(&prod).cloned() else { return };
        if p.business.is_some() {
            return;
        }
        // An existing product company may add it to its line.
        let expanding = self
            .businesses
            .values()
            .filter(|b| !b.closed && self.product_business(b.id))
            // Only a company in the same line of work, and not one that's already huge.
            .filter(|b| self.main_field(b.id) == Some(p.field) && self.line_size(b.id) < BIG_LINE)
            .filter_map(|b| self.biz_lead(b.id).and_then(|f| self.agents.get(&f)).map(|a| (b.id, self.entrepreneur_score(a))))
            .max_by(|x, y| x.1.partial_cmp(&y.1).unwrap());
        if let Some((bid, score)) = expanding {
            if chance(0.3 + 0.4 * score) {
                self.license(prod, bid);
                return;
            }
        }
        let year = self.year;
        let best = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.business.is_none() && a.money >= 150.0 && year - a.last_business_closed >= 3.0 && !self.is_teacher(a.id) && !self.venture_keeps(a.id))
            .map(|a| (a.id, self.entrepreneur_score(a) + rf(0.0, 0.15) as f64))
            .filter(|(_, s)| *s > 0.5)
            .max_by(|x, y| x.1.partial_cmp(&y.1).unwrap());
        let Some((founder, _)) = best else { return };
        let sp = spec(p.field);
        let first = self.name(founder).split(' ').next().unwrap_or("").to_string();
        let biz_name = format!("{first}'s {}", sp.house);
        let pitch = format!("makes and sells {}: {}", p.name, sp.blurb);
        let bid = self.next_business;
        self.found_business(vec![founder], biz_name, pitch);
        if self.businesses.contains_key(&bid) {
            self.license(prod, bid);
        }
    }

    fn license(&mut self, prod: u64, bid: u64) {
        let Some(b) = self.businesses.get(&bid).cloned() else { return };
        // The owner, or Town Hall's manager for a company run for children.
        let Some(founder) = self.biz_lead(bid) else { return };
        let (o, c) = self.agents.get(&founder).map(|a| (a.traits.openness as f64, a.traits.conscientiousness as f64)).unwrap_or((0.5, 0.5));
        let year = self.year;
        let Some(p) = self.products.get_mut(&prod) else { return };
        p.business = Some(bid);
        p.launched_year = Some(year);
        if p.original.is_none() && p.exclusive_until.is_none() {
            p.exclusive_until = Some(if p.open_licence { year } else { year + EXCLUSIVE_YEARS });
        }
        // A curious founder prices boldly; an organised one keeps costs down.
        p.price = (spec(p.field).price * (0.9 + 0.3 * o) * 100.0).round() / 100.0;
        p.unit_cost = spec(p.field).cost * (1.2 - 0.4 * c);
        let p = p.clone();
        let fname = self.name(founder);
        let inv = p.inventors.iter().map(|i| self.name(*i)).collect::<Vec<_>>().join(" & ");
        if let Some(a) = self.agents.get_mut(&founder) {
            a.remember(format!("I licensed {} from {inv} and started selling it.", p.name));
        }
        for i in &p.inventors {
            if let Some(a) = self.agents.get_mut(i) {
                a.remember(format!("{fname} is selling our discovery as {}. I get royalties.", p.name));
                a.mood = (a.mood + 0.15).min(1.0);
            }
        }
        self.feel(founder, "excited");
        self.log(
            "product_launched",
            founder,
            p.inventors.first().copied(),
            Some(b.place),
            format!("{fname} licensed \"{}\" from {inv} and launched {} through {} at ${:.2}.", p.discovery, p.name, b.name, p.price),
            json!({"product_id": p.id, "business_id": bid, "price": p.price}),
        );
    }

    /// Split one sale between store, inventors and the maker.
    pub(super) fn record_sale(&mut self, prod: u64, qty: u32, store: Option<u32>) -> f64 {
        let Some(p) = self.products.get(&prod).cloned() else { return 0.0 };
        let gross = p.price * qty as f64;
        let store_cut = if store.is_some() { gross * STORE_CUT } else { 0.0 };
        let royalty = gross * ROYALTY;
        let maker = gross - store_cut - royalty - p.unit_cost * qty as f64;
        if let Some(s) = store {
            *self.store_revenue.entry(s).or_default() += store_cut;
            self.till(s, store_cut);
        }
        let alive: Vec<AgentId> = p.inventors.iter().copied().filter(|i| self.agents.get(i).map(|a| a.alive()).unwrap_or(false)).collect();
        for i in &alive {
            if let Some(a) = self.agents.get_mut(i) {
                a.earn("product royalties", royalty / alive.len() as f64);
            }
        }
        if let Some(b) = p.business.and_then(|b| self.businesses.get_mut(&b)) {
            b.funds += maker;
        }
        if let Some(b) = p.business {
            self.biz_book(b, "product sales", maker);
        }
        let pm = self.products.get_mut(&prod).unwrap();
        pm.units_sold += qty as u64;
        pm.revenue += gross;
        pm.royalties += if alive.is_empty() { 0.0 } else { royalty };
        gross
    }

    fn on_market(&self) -> Vec<Product> {
        self.products
            .values()
            .filter(|p| p.business.and_then(|b| self.businesses.get(&b)).map(|b| !b.closed).unwrap_or(false))
            .cloned()
            .collect()
    }

    fn marketing(&self, p: &Product) -> f64 {
        let e = p.business.and_then(|b| self.biz_lead(b)).and_then(|f| self.agents.get(&f)).map(|a| a.traits.extraversion as f64).unwrap_or(0.3);
        let sell = p.business.and_then(|b| self.biz_lead(b)).and_then(|f| self.agents.get(&f)).and_then(|a| a.talents.get("selling").copied()).unwrap_or(0.2) as f64;
        (0.6 + 0.8 * e + 0.3 * sell) * p.business.map(|b| self.ad_boost(b) * self.brand_mult(b)).unwrap_or(1.0)
    }

    pub(super) fn owns(&self, id: AgentId, field: Field) -> bool {
        let Some(a) = self.agents.get(&id) else { return false };
        self.products.values().any(|p| p.field == field && a.inventory.contains_key(&p.name))
    }

    /// Products picked up on a shopping trip. Returns (event lines, names, total).
    pub(super) fn buy_products(&mut self, id: AgentId, store: u32) -> (Vec<serde_json::Value>, Vec<String>, f64, Vec<String>) {
        let (mut lines, mut names, mut total, mut why) = (vec![], vec![], 0.0, vec![]);
        // Several companies may make the same discovery: the shopper picks
        // one version, the better-known and cheaper the likelier.
        let market = self.on_market();
        let mut groups: BTreeMap<String, Vec<Product>> = BTreeMap::new();
        for p in market {
            groups.entry(p.discovery.to_lowercase()).or_default().push(p);
        }
        for (_, versions) in groups {
            let p = self.pick_version(&versions);
            let a = &self.agents[&id];
            let t = &a.traits;
            let mk = self.marketing(&p);
            let have = versions.iter().any(|v| a.inventory.contains_key(&v.name));
            let (want, reason) = match p.field {
                Field::Medicine => (a.health < 0.85 && chance(0.6 * mk), "feeling unwell"),
                Field::Food => (chance((if a.money < 300.0 { 0.45 } else { 0.2 }) * mk), "cheap and filling"),
                Field::Energy => (a.energy < 0.5 && chance(0.4 * mk), "worn out"),
                Field::Transport => (!have && a.is_adult() && a.money > 250.0 && chance(0.12 * mk), "tired of walking"),
                Field::Knowledge => (!have && (self.is_researcher(id) || !a.is_adult()) && chance(0.3 * mk), "for study"),
                Field::Society => (t.extraversion > 0.5 && chance(0.15 * mk), "for game night"),
                Field::Faith => (t.neuroticism > 0.55 && chance(0.25 * mk), "to calm their nerves"),
            };
            if !want || a.money - 10.0 < p.price {
                continue;
            }
            let qty = if p.field == Field::Food && a.money > 100.0 { 2 } else { 1 };
            let paid = self.record_sale(p.id, qty, Some(store));
            let keep = spec(p.field).keep;
            {
                let ag = self.agents.get_mut(&id).unwrap();
                ag.money -= paid;
                match p.field {
                    Field::Medicine => ag.health = (ag.health + 0.25).min(1.0),
                    Field::Food => ag.hunger = (ag.hunger - 0.35 * qty as f32).max(0.0),
                    Field::Energy => ag.energy = (ag.energy + 0.25).min(1.0),
                    Field::Society => {
                        ag.mood = lift(ag.mood, 0.12);
                        ag.social = (ag.social + 0.2).min(1.0);
                    }
                    Field::Faith => ag.mood = lift(ag.mood, 0.08),
                    _ => {}
                }
                if keep {
                    *ag.inventory.entry(p.name.clone()).or_default() += 1;
                }
                *ag.spending.entry("eden-made".into()).or_default() += paid;
            }
            if p.field == Field::Faith {
                self.feel(id, "calm");
            }
            total += paid;
            names.push(if qty > 1 { format!("{qty}× {}", p.name) } else { p.name.clone() });
            why.push(format!("{} ({reason})", p.name));
            lines.push(json!({"item": p.name, "key": format!("product:{}", p.id), "qty": qty, "price": (paid * 100.0).round() / 100.0, "category": "eden-made"}));
        }
        (lines, names, total, why)
    }

    /// Daily product business: hospital sales, supply contracts, dividends,
    /// orphaned products finding a new maker.
    pub(super) fn products_tick(&mut self, dd: f32) {
        let dd64 = dd as f64;
        self.rival_makers(dd64);
        self.retender_contracts();
        // Patients buy remedies at the hospital.
        let remedies: Vec<Product> = self.on_market().into_iter().filter(|p| p.field == Field::Medicine).collect();
        let first_root = remedies.first().map(|p| p.discovery.to_lowercase());
        let remedies: Vec<Product> = remedies.into_iter().filter(|p| Some(p.discovery.to_lowercase()) == first_root).collect();
        if let Some(rem) = (!remedies.is_empty()).then(|| self.pick_version(&remedies)) {
            let hosp = self.place_of(PlaceKind::Hospital);
            let patients: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.activity == Activity::Recovering && a.money > rem.price + 10.0).map(|a| a.id).collect();
            for id in patients {
                if chance(0.5 * dd64) {
                    let paid = self.record_sale(rem.id, 1, None);
                    let n = {
                        let a = self.agents.get_mut(&id).unwrap();
                        a.money -= paid;
                        a.health = (a.health + 0.3).min(1.0);
                        *a.spending.entry("eden-made".into()).or_default() += paid;
                        a.remember(format!("{} helped me heal.", rem.name));
                        a.name.clone()
                    };
                    self.log(
                        "purchase",
                        id,
                        None,
                        Some(hosp),
                        format!("{n} was treated with {} at the hospital for ${paid:.2}.", rem.name),
                        json!({"items": [{"item": rem.name, "key": format!("product:{}", rem.id), "qty": 1, "price": paid, "category": "eden-made"}], "total": paid, "store": hosp, "reasons": ["treatment"]}),
                    );
                    self.feel(id, "grateful");
                }
            }
        }
        // Supply deals: the product person sells in bulk to an institution,
        // which pays from the town budget, up to what it can spend.
        let residents = self.agents.values().filter(|a| a.alive()).count() as f64;
        // Institutions buy less as the treasury runs down.
        let thrift = (self.civic.treasury / TIGHT_TREASURY).clamp(0.0, 1.0);
        let budget_each = SUPPLY_BUDGET * residents * dd64 * thrift;
        let mut spent: BTreeMap<String, f64> = BTreeMap::new();
        for p in self.on_market() {
            let Some(kind) = spec(p.field).buyer else { continue };
            let Some(bid) = p.business else { continue };
            let Some(founder) = self.biz_lead(bid) else { continue };
            let e = self.agents.get(&founder).map(|a| a.traits.extraversion as f64).unwrap_or(0.3);
            if p.contract.is_none() {
                // The supply deal stays with whichever version signed it first.
                let root = p.discovery.to_lowercase();
                if self.products.values().any(|q| q.id != p.id && q.discovery.to_lowercase() == root && q.contract.is_some()) {
                    continue;
                }
                if chance(0.15 * dd64 * (0.5 + e)) {
                    let inst = self.place_of(kind);
                    let iname = self.place_name(inst);
                    let (fname, bname) = (self.name(founder), self.businesses[&bid].name.clone());
                    {
                        let pm = self.products.get_mut(&p.id).unwrap();
                        pm.contract = Some(iname.clone());
                        pm.contract_since = Some(self.year);
                    }
                    self.log("contract", founder, None, Some(inst), format!("{fname} signed a deal for {bname} to supply {iname} with {}.", p.name), json!({"product_id": p.id, "business_id": bid}));
                    self.feel(founder, "proud");
                }
                continue;
            }
            let offered = ((1.0 + 2.0 * e) * self.output_mult(bid) * dd64 * rf(0.6, 1.4) as f64).max(0.0);
            // The institution buys what its budget allows (shared by all its deals).
            let inst = p.contract.clone().unwrap_or_default();
            let left = (budget_each - spent.get(&inst).copied().unwrap_or(0.0)).max(0.0);
            let unit_price = p.price * 0.8;
            let units = offered.min(left / unit_price.max(0.01));
            if units <= 0.0 {
                continue;
            }
            let cost = units * unit_price;
            *spent.entry(inst).or_default() += cost;
            self.book("supply contracts", -cost);
            let royalty = cost * ROYALTY;
            let income = cost - units * p.unit_cost - royalty;
            let alive: Vec<AgentId> = p.inventors.iter().copied().filter(|i| self.agents.get(i).map(|a| a.alive()).unwrap_or(false)).collect();
            for i in &alive {
                if let Some(a) = self.agents.get_mut(i) {
                    a.earn("product royalties", royalty / alive.len() as f64);
                }
            }
            if !alive.is_empty() {
                self.products.get_mut(&p.id).unwrap().royalties += royalty;
            }
            if let Some(b) = self.businesses.get_mut(&bid) {
                b.funds += income;
            }
            self.biz_book(bid, "contracts", income);
            let pm = self.products.get_mut(&p.id).unwrap();
            pm.contract_income += income;
            pm.units_sold += units.round() as u64;
        }
        // Dividends to the founders of product companies.
        let biz: Vec<u64> = self.businesses.values().filter(|b| !b.closed && self.product_business(b.id)).map(|b| b.id).collect();
        let tax_rate = self.profit_tax();
        let mut profit_tax = 0.0;
        let mut paid_out = 0.0;
        for bid in biz {
            // A Town Hall-run company still owing its starting loan pays no
            // dividends: the loan money is for growing it, and only what it
            // earns beyond the loan goes to paying it back.
            let owed = self.civic.trust_loans.get(&bid).copied().unwrap_or(0.0);
            if owed >= 1.0 && self.civic.business_managers.contains_key(&bid) {
                let spare = self.businesses[&bid].funds - super::growth::FLOOR - owed;
                if spare > 0.0 {
                    let r = (spare * super::growth::PAYOUT * 4.0).max(spare.min(5.0)).min(owed).min(spare);
                    self.businesses.get_mut(&bid).unwrap().funds -= r;
                    *self.civic.trust_loans.get_mut(&bid).unwrap() -= r;
                    self.biz_book(bid, "town loan repaid", -r);
                    self.book("loans repaid by children's companies", r);
                }
                continue;
            }
            let b = self.businesses.get_mut(&bid).unwrap();
            // Owners take a slice of savings; the rest stays in the company to grow it.
            if b.funds > super::growth::FLOOR {
                let gross = (b.funds - super::growth::FLOOR) * super::growth::PAYOUT;
                b.funds -= gross;
                let tax = gross * tax_rate;
                let mut pay = gross - tax;
                // A Town Hall-run company first repays its starting loan, and
                // its manager gets a tenth of the profit.
                pay -= self.trust_company_share(bid, pay);
                profit_tax += tax;
                paid_out += gross;
                self.biz_book(bid, "dividends", -gross);
                self.pay_dividend(bid, pay);
            }
        }
        self.book("company profit tax", profit_tax);
        *self.civic.politics.ledger_today.entry("memo:dividends".into()).or_default() += paid_out;
        // Products whose company closed go back on the shelf for a new maker.
        let orphans: Vec<u64> = self
            .products
            .values()
            .filter(|p| p.business.map(|b| self.businesses.get(&b).map(|x| x.closed).unwrap_or(true)).unwrap_or(true))
            .map(|p| p.id)
            .collect();
        for id in orphans {
            if self.products[&id].business.is_some() {
                self.products.get_mut(&id).unwrap().business = None;
            }
            if chance(0.05 * dd64) {
                self.find_product_founder(id);
            }
        }
    }

    /// How many products a company makes.
    pub(super) fn line_size(&self, bid: u64) -> usize {
        self.products.values().filter(|p| p.business == Some(bid)).count()
    }

    /// A company's own line of work: the field of the first thing it made.
    fn main_field(&self, bid: u64) -> Option<Field> {
        self.products.values().filter(|p| p.business == Some(bid)).min_by(|a, b| a.launched_year.unwrap_or(0.0).total_cmp(&b.launched_year.unwrap_or(0.0)).then(a.id.cmp(&b.id))).map(|p| p.field)
    }

    /// Pick one version of a product, weighted by marketing and price.
    fn pick_version(&self, versions: &[Product]) -> Product {
        if versions.len() == 1 {
            return versions[0].clone();
        }
        let avg = versions.iter().map(|v| v.price).sum::<f64>() / versions.len() as f64;
        let w: Vec<f64> = versions.iter().map(|v| self.marketing(v) * (avg / v.price.max(0.01)).powf(1.5)).collect();
        let total: f64 = w.iter().sum();
        let mut r = rand::random_range(0.0..total.max(1e-9));
        for (v, x) in versions.iter().zip(&w) {
            if r < *x {
                return v.clone();
            }
            r -= x;
        }
        versions[0].clone()
    }

    /// Supply deals run for a year. Then the institution re-tenders: every
    /// company making that discovery may bid, and the best-known, best-priced
    /// one wins. One deal per discovery per institution.
    fn retender_contracts(&mut self) {
        let year = self.year;
        let due: Vec<u64> = self.products.values().filter(|p| p.contract.is_some() && year - p.contract_since.or(p.launched_year).unwrap_or(0.0) >= CONTRACT_YEARS).map(|p| p.id).collect();
        let mut done = std::collections::BTreeSet::new();
        for pid in due {
            let Some(p) = self.products.get(&pid).cloned() else { continue };
            let Some(inst) = p.contract.clone() else { continue };
            let key = (p.discovery.to_lowercase(), inst.clone());
            if !done.insert(key.clone()) {
                continue;
            }
            // Everyone holding this deal loses it; the tender picks one winner.
            let holders: Vec<u64> = self.products.values().filter(|q| q.discovery.to_lowercase() == key.0 && q.contract.as_deref() == Some(inst.as_str())).map(|q| q.id).collect();
            let before: Vec<Option<u64>> = holders.iter().map(|h| self.products[h].business).collect();
            for h in &holders {
                let q = self.products.get_mut(h).unwrap();
                q.contract = None;
                q.contract_since = None;
            }
            let bidders: Vec<Product> = self.on_market().into_iter().filter(|q| q.discovery.to_lowercase() == key.0).collect();
            if bidders.is_empty() {
                continue;
            }
            // One bid per company.
            let mut seen = std::collections::BTreeSet::new();
            let bidders: Vec<Product> = bidders.into_iter().filter(|q| seen.insert(q.business)).collect();
            let win = self.pick_version(&bidders);
            {
                let w = self.products.get_mut(&win.id).unwrap();
                w.contract = Some(inst.clone());
                w.contract_since = Some(year);
            }
            let wb = win.business.and_then(|b| self.businesses.get(&b)).map(|b| b.name.clone()).unwrap_or_default();
            let kept = before.contains(&win.business);
            let lead = win.business.and_then(|b| self.biz_lead(b)).unwrap_or(GOD_ID);
            let text = if bidders.len() == 1 {
                format!("{inst} renewed its supply deal for {} with {wb} — nobody else makes it yet.", p.discovery)
            } else if kept {
                format!("{inst} re-tendered its supply deal for {}: {} companies bid, and {wb} kept it.", p.discovery, bidders.len())
            } else {
                format!("{inst} re-tendered its supply deal for {}: {} companies bid, and {wb} won it.", p.discovery, bidders.len())
            };
            if bidders.len() > 1 {
                self.log("contract_retendered", lead, None, None, text, json!({"product_id": win.id, "institution": inst, "bidders": bidders.len(), "kept": kept}));
            }
        }
    }

    /// When a first maker's exclusive licence ends, rivals may make their
    /// own version (the inventors earn royalties from every maker).
    fn rival_makers(&mut self, dd: f64) {
        let year = self.year;
        let mut open: Vec<Product> = self.on_market().into_iter().filter(|p| p.original.is_none() && p.exclusive_until.map(|u| year >= u).unwrap_or(p.launched_year.map(|l| year - l >= EXCLUSIVE_YEARS).unwrap_or(false))).collect();
        // One entry per discovery (some were made twice before).
        open.sort_by_key(|p| p.id);
        let mut seen = std::collections::BTreeSet::new();
        open.retain(|p| seen.insert(p.discovery.to_lowercase()));
        for orig in open {
            if !chance(if orig.open_licence { 0.05 } else { 0.02 } * dd) {
                continue;
            }
            let dkey = orig.discovery.to_lowercase();
            let mut makers: Vec<u64> = self.products.values().filter(|q| q.discovery.to_lowercase() == dkey).filter_map(|q| q.business).filter(|b| self.businesses.get(b).map(|x| !x.closed).unwrap_or(false)).collect();
            makers.sort();
            makers.dedup();
            if makers.len() >= MAX_MAKERS {
                continue;
            }
            // A company in the same line of work, or a newcomer.
            let rival = self
                .businesses
                .values()
                .filter(|b| !b.closed && !makers.contains(&b.id) && self.product_business(b.id))
                .filter(|b| self.main_field(b.id) == Some(orig.field) && self.line_size(b.id) < BIG_LINE)
                .filter_map(|b| self.biz_lead(b.id).and_then(|f| self.agents.get(&f)).map(|a| (b.id, self.entrepreneur_score(a))))
                .max_by(|x, y| x.1.total_cmp(&y.1))
                .filter(|(_, sc)| chance(0.4 + 0.4 * sc))
                .map(|x| x.0);
            let bid = match rival {
                Some(b) => b,
                None => {
                    let year = self.year;
                    let best = self
                        .agents
                        .values()
                        .filter(|a| a.alive() && a.is_adult() && a.business.is_none() && a.money >= 150.0 && year - a.last_business_closed >= 3.0 && !self.is_teacher(a.id) && !self.venture_keeps(a.id))
                        .map(|a| (a.id, self.entrepreneur_score(a) + rf(0.0, 0.15) as f64))
                        .filter(|(_, s)| *s > 0.5)
                        .max_by(|x, y| x.1.total_cmp(&y.1));
                    let Some((founder, _)) = best else { continue };
                    let sp = spec(orig.field);
                    let first = self.name(founder).split(' ').next().unwrap_or("").to_string();
                    let bid = self.next_business;
                    self.found_business(vec![founder], format!("{first}'s {}", sp.house), format!("makes its own {}: {}", orig.name, sp.blurb));
                    if !self.businesses.contains_key(&bid) {
                        continue;
                    }
                    bid
                }
            };
            // The rival's own version.
            let bname = self.businesses[&bid].name.clone();
            let id = self.next_product;
            self.next_product += 1;
            let mut v = orig.clone();
            v.id = id;
            v.name = format!("{} by {}", orig.name, bname);
            v.business = None;
            v.units_sold = 0;
            v.revenue = 0.0;
            v.royalties = 0.0;
            v.contract_income = 0.0;
            v.contract = None;
            v.contract_since = None;
            v.created_year = year;
            v.launched_year = None;
            v.exclusive_until = None;
            v.original = Some(orig.id);
            self.products.insert(id, v);
            self.license(id, bid);
            let first_maker = orig.business.and_then(|b| self.businesses.get(&b)).map(|b| b.name.clone()).unwrap_or_default();
            let lead = self.biz_lead(bid).unwrap_or(GOD_ID);
            let place = self.businesses[&bid].place;
            self.log("product_rival", lead, None, Some(place), format!("{bname} started making its own {} now that {first_maker}'s exclusive licence has ended. Shoppers can pick either; the inventors get royalties from both.", orig.name), json!({"product_id": id, "original": orig.id, "business_id": bid}));
        }
    }

    pub(super) fn is_product_business(&self, bid: u64) -> bool {
        self.product_business(bid)
    }

    pub fn persist_products(&self) {
        let _t = crate::db::metrics::tick_timer();
        let _ = self.db.send(DbMsg::World("products".into(), serde_json::to_string(&self.products).unwrap_or_default()));
    }
}
