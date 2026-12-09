//! Politics: parties, the Eden Council, laws, protests and changing the mayor.
//!
//! Parties: four, each with a platform. Adults join the one that fits their
//! character (or stay independent) and may switch when disillusioned. Each
//! party's most influential member leads it and is its mayoral nominee.
//!
//! The Eden Council: twenty-one seats, elected with the mayor, shared out by each
//! party's share of the vote. It meets every Monday. A councillor proposes a
//! law when the town's troubles call for it (bar fights → a pub curfew,
//! evictions → a rent cap, ...). Councillors vote by party line, their own
//! views and their regard for whoever proposed it. A mayor can veto; two
//! thirds of the council overrides.
//!
//! The people: each adult has an opinion of the mayor (their mood, party,
//! regard for the mayor, the laws they like or hate). Unhappy people protest
//! at Town Hall; big crowds hurt the mayor, and a rowdy one ends in court.
//! A recall petition signed by 40% of adults forces a new election, and the
//! council can pass a motion of no confidence, putting its speaker in charge
//! until the town votes again.

use super::*;
use serde_json::json;

pub const PARTIES: [(&str, &str, &str); 4] = [
    ("Merchants' Guild", "business", "\"Prosperity first: open shops, low taxes.\""),
    ("Green Commons", "parks", "\"Care for each other and the land.\""),
    ("Lantern Party", "festivals", "\"Joy is a public good.\""),
    ("Progress League", "science", "\"Knowledge will lift every life.\""),
];

/// Mayors may serve this many full terms in a row.
pub const TERM_LIMIT: u32 = 2;
pub const SEATS: usize = 21;

/// Laws the council can pass: (key, title, what it does).
pub const LAWS: [(&str, &str, &str); 7] = [
    ("pub_curfew", "Pub Curfew Act", "the pub closes early; fewer late nights and fights"),
    ("rent_cap", "Fair Rent Act", "rent capped at a third of what a shop earns"),
    ("child_benefit", "Child Benefit Act", "the treasury pays carers $4 a day per child"),
    ("business_grants", "Small Business Grants Act", "every new company gets $600 from the treasury"),
    ("tax_cut", "Tax Relief Act", "the wage tax is cut by 40%"),
    ("profit_tax", "Company Profit Tax", "15% of every dividend company owners take goes to the treasury"),
    ("tax_rise", "Revenue Act", "wage and shop taxes go up by half"),
];

/// Motions that cost the treasury money (cutting taxes or adding spending).
pub fn is_cost(what: &str) -> bool {
    matches!(what, "repeal:profit_tax" | "repeal:tax_rise" | "pass:tax_cut" | "pass:business_grants" | "pass:child_benefit")
}

/// Motions that bring money into an empty treasury.
pub fn is_revenue(what: &str) -> bool {
    matches!(what, "repeal:tax_cut" | "repeal:business_grants" | "repeal:child_benefit" | "pass:profit_tax" | "pass:tax_rise")
}

/// How a party of this focus feels about each law: +1 for, -1 against, 0 open.
/// The four founding parties are "business", "parks", "festivals" and "science".
pub(super) fn focus_stance(focus: &str, law: &str) -> f64 {
    let party = match focus {
        "business" => "Merchants' Guild",
        "parks" => "Green Commons",
        "festivals" => "Lantern Party",
        "science" => "Progress League",
        _ => return super::partyfound::new_focus_stance(focus, law),
    };
    match (party, law) {
        ("Merchants' Guild", "business_grants" | "tax_cut") => 1.0,
        ("Merchants' Guild", "rent_cap" | "child_benefit") => -1.0,
        ("Green Commons", "rent_cap" | "child_benefit" | "pub_curfew") => 1.0,
        ("Green Commons", "tax_cut") => -1.0,
        ("Lantern Party", "child_benefit" | "rent_cap") => 1.0,
        ("Lantern Party", "pub_curfew") => -1.0,
        ("Progress League", "business_grants") => 1.0,
        ("Progress League", "pub_curfew") => 0.5,
        ("Merchants' Guild", "profit_tax" | "tax_rise") => -1.0,
        ("Green Commons", "profit_tax") => 1.0,
        ("Green Commons", "tax_rise") => 0.5,
        ("Lantern Party", "profit_tax") => 1.0,
        ("Lantern Party", "tax_rise") => -0.5,
        ("Progress League", "profit_tax") => 0.5,
        _ => 0.0,
    }
}

pub fn law_title(k: &str) -> &'static str {
    LAWS.iter().find(|l| l.0 == k).map(|l| l.1).unwrap_or("a law")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Motion {
    pub year: f64,
    /// "pass:<law>", "repeal:<law>" or "no_confidence"
    pub what: String,
    pub proposer: AgentId,
    pub yes: Vec<AgentId>,
    pub no: Vec<AgentId>,
    pub passed: bool,
    #[serde(default)]
    pub vetoed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Protest {
    pub year: f64,
    pub organiser: AgentId,
    pub cause: String,
    pub turnout: usize,
    #[serde(default)]
    pub rowdy: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Politics {
    /// Former mayors who can't stand again until this year (ousted by the Council).
    #[serde(default)]
    pub barred: BTreeMap<AgentId, f64>,
    /// The town's net money when the sitting mayor took office.
    #[serde(default)]
    pub start_treasury: f64,
    /// An opposition pact for the coming election: the joint candidate and the parties behind them.
    #[serde(default)]
    pub alliance: Option<(AgentId, Vec<String>)>,
    #[serde(default)]
    pub party_of: BTreeMap<AgentId, String>,
    /// Every party Eden has had: the four it started with, and any its people
    /// founded since (partyfound.rs). Empty until first read; then seeded.
    #[serde(default)]
    pub parties: Vec<super::partyfound::Party>,
    /// When someone last founded (or tried to found) a party.
    #[serde(default)]
    pub last_party_try: f64,
    #[serde(default)]
    pub council: Vec<AgentId>,
    #[serde(default)]
    pub speaker: Option<AgentId>,
    #[serde(default)]
    pub laws: BTreeMap<String, f64>,
    #[serde(default)]
    pub motions: Vec<Motion>,
    #[serde(default)]
    pub protests: Vec<Protest>,
    #[serde(default)]
    pub acting_mayor: bool,
    #[serde(default)]
    pub last_session: i64,
    #[serde(default)]
    pub last_protest: f64,
    #[serde(default)]
    pub last_petition: f64,
    #[serde(default)]
    pub seeded: bool,
    /// The treasury at the end of each day (most recent last), for the budget trend.
    #[serde(default)]
    pub treasury_log: Vec<f64>,
    /// Town Hall's books: money in (+) and out (-) by line, today and for past days.
    #[serde(default)]
    pub ledger_today: BTreeMap<String, f64>,
    #[serde(default)]
    pub ledger: Vec<BTreeMap<String, f64>>,
    #[serde(default)]
    pub last_report: f64,
    /// 0 fine, 1 warning, 2 crisis, 3 nearly broke.
    #[serde(default)]
    pub budget_alert: u8,
    /// Street pressure behind a motion, from protests.
    #[serde(default)]
    pub pressure: BTreeMap<String, f64>,
}

impl World {
    pub fn party_of(&self, id: AgentId) -> Option<&str> {
        self.civic.politics.party_of.get(&id).map(|s| s.as_str())
    }

    pub fn law(&self, k: &str) -> bool {
        self.civic.politics.laws.contains_key(k)
    }

    /// How well a party suits someone: its cause, plus (for a party a
    /// resident founded) how they feel about its founder.
    pub(super) fn party_fit(&self, a: &Agent, party: &str) -> f64 {
        let Some(pt) = self.party(party) else { return 0.0 };
        let founder = pt.founder.filter(|f| *f != a.id && self.agents.get(f).is_some_and(|x| x.alive())).map(|f| 0.35 * self.rels.get(&key(a.id, f)).map(|r| r.affinity as f64).unwrap_or(0.0)).unwrap_or(0.0);
        let own = if pt.founder == Some(a.id) { 1.0 } else { 0.0 };
        self.focus_fit(a, &pt.focus.clone()) + founder + own
    }

    /// How much a cause speaks to someone.
    pub(super) fn focus_fit(&self, a: &Agent, focus: &str) -> f64 {
        let t = &a.traits;
        match focus {
            // Owners and the well-off.
            "business" => 0.5 * t.conscientiousness as f64 + if a.business.is_some() || !self.owned_by(a.id).is_empty() { 0.4 } else { 0.0 } + (a.money / 20000.0).min(0.3),
            // Carers and those who are struggling: wages, rent, a fair share.
            "parks" => {
                let poor = if a.money < 500.0 || a.workplace.is_none() { 0.3 } else if a.money < 2000.0 { 0.15 } else { 0.0 };
                let parent = if a.children.is_empty() { 0.0 } else { 0.1 };
                0.6 * t.agreeableness as f64 + 0.3 * (1.0 - t.neuroticism as f64) + if a.backstory.to_lowercase().contains("garden") { 0.3 } else { 0.0 } + poor + parent
            }
            // The young and the sociable.
            "festivals" => 0.7 * t.extraversion as f64 + 0.2 * (1.0 - t.conscientiousness as f64) + if a.age_years < 30.0 { 0.25 } else { 0.0 },
            // Researchers, students and graduates.
            "science" => {
                let schooled = if self.is_student(a.id) || self.civic.degrees.contains_key(&a.id) { 0.3 } else { 0.0 };
                0.6 * t.openness as f64 + if self.is_researcher(a.id) { 0.35 } else { 0.0 } + schooled
            }
            other => self.new_focus_fit(a, other),
        }
    }

    fn best_party(&self, a: &Agent) -> (String, f64) {
        self.party_names().into_iter().map(|p| { let f = self.party_fit(a, &p); (p, f) }).max_by(|x, y| x.1.total_cmp(&y.1)).unwrap_or_default()
    }

    /// Fit as it feels today: big parties feel crowded and a governing
    /// party with a bad record puts people off; small ones feel like
    /// they could use you.
    fn live_fit(&self, a: &Agent, party: &str, sizes: &BTreeMap<String, usize>) -> f64 {
        let total = sizes.values().sum::<usize>().max(1) as f64;
        let share = *sizes.get(party).unwrap_or(&0) as f64 / total;
        let crowd = -0.6 * (share - 1.0 / sizes.len().max(1) as f64);
        let ruling = self.civic.mayor.and_then(|m| self.party_of(m)).is_some_and(|p| p == party);
        let record = if ruling { -0.3 * self.record_badness() } else { 0.0 };
        self.party_fit(a, party) + crowd + record
    }

    pub(super) fn party_members(&self, party: &str) -> Vec<AgentId> {
        self.civic.politics.party_of.iter().filter(|(id, p)| p.as_str() == party && self.agents.get(id).map(|a| a.alive()).unwrap_or(false)).map(|(id, _)| *id).collect()
    }

    pub(super) fn party_leader(&self, party: &str) -> Option<AgentId> {
        self.party_members(party)
            .into_iter()
            .filter(|id| self.agents[id].age_years >= 21.0 && !self.in_jail(*id) && !self.is_judge(*id))
            .max_by(|a, b| self.political_pull(*a).total_cmp(&self.political_pull(*b)))
    }

    pub(super) fn political_pull(&self, id: AgentId) -> f64 {
        let a = &self.agents[&id];
        self.influence(id) * 0.15 + a.traits.extraversion as f64 + a.karma as f64 * 0.3 + if a.backstory.to_lowercase().contains("ambitious") { 0.5 } else { 0.0 }
    }

    /// What one adult thinks of the mayor right now, 0..1.
    pub fn opinion_of_mayor(&self, v: AgentId) -> f64 {
        let Some(m) = self.civic.mayor else { return 0.5 };
        let Some(a) = self.agents.get(&v) else { return 0.5 };
        if v == m {
            return 1.0;
        }
        let party = match (self.party_of(v), self.party_of(m)) {
            (Some(x), Some(y)) if x == y => 0.9,
            (Some(_), Some(_)) => 0.1,
            _ => 0.5,
        };
        let regard = (self.rels.get(&key(v, m)).map(|r| r.affinity as f64).unwrap_or(0.0) + 1.0) / 2.0;
        let laws = match self.party_of(v) {
            Some(p) => {
                let s: f64 = self.civic.politics.laws.keys().map(|l| self.stance(p, l)).sum();
                (0.5 + 0.2 * s).clamp(0.0, 1.0)
            }
            None => 0.5,
        };
        // Hard times get blamed on whoever is in charge.
        let hardship = if a.money < 50.0 && a.workplace.is_none() && a.business.is_none() { 0.15 } else { 0.0 } + if self.in_crisis(v) { 0.1 } else { 0.0 };
        let broke = 0.12 * self.fiscal_stress() + 0.1 * self.mayor_blame();
        let record = 0.1 * self.agents.get(&m).map(|x| x.karma as f64).unwrap_or(0.0) - 0.03 * self.terms_served().saturating_sub(1) as f64 - 0.1 * self.treasury_lost();
        (0.2 * a.mood as f64 + 0.35 * party + 0.25 * regard + 0.2 * laws + record - hardship - broke).clamp(0.0, 1.0)
    }

    // ---------- parties ----------

    fn parties_day(&mut self) {
        self.seed_parties();
        let adults: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.is_adult()).map(|a| a.id).collect();
        let first = !self.civic.politics.seeded;
        self.civic.politics.seeded = true;
        let names = self.party_names();
        let sizes: BTreeMap<String, usize> = names.iter().map(|p| (p.clone(), self.party_members(p).len())).collect();
        for id in adults {
            let a = &self.agents[&id];
            let (best, fit) = if first {
                self.best_party(a)
            } else {
                names.iter().map(|p| (p.clone(), self.live_fit(a, p, &sizes))).max_by(|x, y| x.1.total_cmp(&y.1)).unwrap_or_default()
            };
            if best.is_empty() {
                continue;
            }
            match self.party_of(id).map(String::from) {
                None => {
                    let p = if first { 0.75 } else { 0.01 };
                    if fit > 0.45 && chance(p) {
                        self.civic.politics.party_of.insert(id, best.clone());
                        if !first {
                            let n = self.name(id);
                            self.log("party_joined", id, None, Some(self.town_hall()), format!("{n} joined the {best}."), json!({"party": best}));
                        }
                    }
                }
                Some(cur) => {
                    // Disillusioned members drift to a better fit; a few
                    // people change their minds anyway as life moves on.
                    let mine = self.live_fit(a, &cur, &sizes);
                    let unhappy = a.mood < 0.35 || mine + 0.15 < fit;
                    if cur != best && ((unhappy && chance(0.002)) || (mine < fit && chance(0.0004))) {
                        self.civic.politics.party_of.insert(id, best.clone());
                        let n = self.name(id);
                        self.log("party_switch", id, None, Some(self.town_hall()), format!("{n} left the {cur} for the {best}."), json!({"from": cur, "to": best}));
                    }
                }
            }
        }
        if !first {
            self.ruling_defections();
            self.found_party_day();
            self.dissolve_parties_day();
        }
        if first {
            let counts: Vec<String> = self.party_names().iter().map(|p| format!("{} {}", p, self.party_members(p).len())).collect();
            self.log("parties_formed", GOD_ID, None, Some(self.town_hall()), format!("Eden's politics take shape: {}.", counts.join(", ")), json!({}));
        }
        self.civic.politics.party_of.retain(|id, _| self.agents.get(id).map(|a| a.alive()).unwrap_or(false));
    }

    /// How bad the governing record looks, 0..~1.5: lost treasury, a slide
    /// that won't stop, budget stress and alerts, and debt to the bank.
    pub fn record_badness(&self) -> f64 {
        let debt = (self.town_debt() / 20000.0).min(1.0);
        1.2 * self.treasury_lost() + 0.8 * self.mayor_blame() + 0.5 * self.fiscal_stress() + 0.4 * debt + 0.1 * self.civic.politics.budget_alert as f64
    }

    /// When the governing party's record goes bad, some members quit it —
    /// for the party that suits them next best, or to sit as independents.
    fn ruling_defections(&mut self) {
        let Some(m) = self.civic.mayor else { return };
        let Some(rp) = self.party_of(m).map(String::from) else { return };
        let bad = self.record_badness();
        if bad < 0.15 {
            return;
        }
        for id in self.party_members(&rp) {
            if id == m {
                continue;
            }
            let a = &self.agents[&id];
            let care = 0.6 + 0.8 * a.traits.conscientiousness as f64;
            let hurting = if a.money < 50.0 && a.workplace.is_none() && a.business.is_none() { 0.5 } else { 0.0 } + if a.mood < 0.4 { 0.5 } else { 0.0 };
            // Councillors and business owners have more riding on the party.
            let stake = if self.civic.politics.council.contains(&id) { 0.5 } else { 1.0 } * if a.business.is_some() { 0.6 } else { 1.0 };
            if !chance(0.0015 * bad * care * (1.0 + hurting) * stake) {
                continue;
            }
            let next = self.party_names().into_iter().filter(|p| *p != rp).map(|p| { let f = self.party_fit(a, &p); (p, f) }).max_by(|x, y| x.1.total_cmp(&y.1));
            let n = a.name.clone();
            let lost = self.treasury_lost() * 100.0;
            let why = if lost >= 5.0 { format!("the treasury has lost {lost:.0}% under Mayor {}", self.name(m)) } else { "the town's books keep getting worse".to_string() };
            let th = self.town_hall();
            match next.filter(|x| x.1 >= 0.35) {
                Some((to, _)) => {
                    self.civic.politics.party_of.insert(id, to.to_string());
                    self.log("party_defection", id, Some(m), Some(th), format!("{n} quit the {rp} for the {to}: {why}."), json!({"from": rp, "to": to, "badness": bad}));
                }
                None => {
                    self.civic.politics.party_of.remove(&id);
                    self.log("party_defection", id, Some(m), Some(th), format!("{n} quit the {rp} to vote as an independent: {why}."), json!({"from": rp, "to": null, "badness": bad}));
                }
            }
            if let Some(x) = self.agents.get_mut(&id) {
                x.remember(format!("I left the {rp} — {why}."));
            }
        }
    }

    /// Mayoral nominees: each party's leader (the incumbent keeps their place).
    /// Each party's candidate: its strongest member who is allowed to stand.
    pub(super) fn party_nominees(&self) -> Vec<(AgentId, String, String)> {
        self.civic
            .politics
            .parties
            .iter()
            .filter(|p| p.dissolved.is_none() && self.party_members(&p.name).len() >= 2)
            .filter_map(|p| {
                self.party_members(&p.name)
                    .into_iter()
                    .filter(|id| self.agents[id].age_years >= 21.0 && !self.in_jail(*id) && !self.is_judge(*id) && !self.civic.police.contains(id) && self.can_run(*id))
                    .max_by(|a, b| self.political_pull(*a).total_cmp(&self.political_pull(*b)))
                    .map(|l| (l, p.focus.clone(), p.slogan.clone()))
            })
            .collect()
    }

    pub(super) fn party_bonus(&self, voter: AgentId, cand: AgentId) -> f64 {
        let vp = self.party_of(voter);
        match (vp, self.party_of(cand)) {
            (Some(x), Some(y)) if x == y => 0.8,
            // Allied parties back the joint candidate, a little less warmly.
            (Some(x), _) if self.civic.politics.alliance.as_ref().is_some_and(|(j, ps)| *j == cand && ps.iter().any(|p| p == x)) => 0.6,
            _ => 0.0,
        }
    }

    /// Full terms the sitting mayor has served in a row.
    pub fn terms_served(&self) -> u32 {
        if self.civic.mayor.is_none() || self.civic.politics.acting_mayor {
            return 0;
        }
        ((self.year - self.civic.mayor_since) + 0.15).floor().max(0.0) as u32
    }

    /// Term limit (two in a row) and the ban on ousted mayors.
    pub fn can_run(&self, id: AgentId) -> bool {
        if self.civic.politics.barred.get(&id).is_some_and(|until| *until > self.year) {
            return false;
        }
        !(self.civic.mayor == Some(id) && !self.civic.politics.acting_mayor && self.terms_served() >= TERM_LIMIT)
    }

    /// How the treasury has fared since the sitting mayor took office:
    /// 0 = held steady or grew, 1 = gone.
    pub fn treasury_lost(&self) -> f64 {
        let start = if self.civic.politics.start_treasury > 0.0 { self.civic.politics.start_treasury } else { self.civic.politics.treasury_log.iter().copied().fold(self.town_net(), f64::max) };
        ((start - self.town_net()) / start.max(1000.0)).clamp(0.0, 1.0)
    }

    /// One voter's verdict on the sitting mayor's record, added to the
    /// mayor's score (or, more faintly, to a successor from the same party).
    pub(super) fn record_vote(&self, voter: AgentId, cand: AgentId) -> f64 {
        let Some(m) = self.civic.mayor.filter(|_| !self.civic.politics.acting_mayor) else { return 0.0 };
        let mp = self.party_of(m);
        let weight = if cand == m { 1.0 } else if mp.is_some() && self.party_of(cand) == mp { 0.4 } else { return 0.0 };
        let Some(v) = self.agents.get(&voter) else { return 0.0 };
        let debt = (self.town_debt() / 20000.0).min(1.0);
        let books = 1.2 * self.treasury_lost() + 0.8 * self.mayor_blame() + 0.5 * self.fiscal_stress() + 0.4 * debt;
        // Careful voters read the books; party loyalists forgive a little.
        let care = (0.6 + 0.8 * v.traits.conscientiousness as f64) * if mp.is_some() && self.party_of(voter) == mp { 0.7 } else { 1.0 };
        let liked = (self.civic.approval as f64 - 0.55) * 1.2;
        let fatigue = if cand == m { 0.15 * self.terms_served().saturating_sub(1) as f64 } else { 0.0 };
        weight * (liked - books * care) - fatigue
    }

    /// Before an election: if one party dominates, the others may unite
    /// behind a single candidate. Returns the candidates who stand down.
    pub(super) fn form_alliance(&mut self, cands: &[AgentId]) -> Vec<AgentId> {
        self.civic.politics.alliance = None;
        let size = |w: &World, c: AgentId| w.party_of(c).map(|p| w.party_members(p).len()).unwrap_or(0);
        let Some(&top) = cands.iter().filter(|c| self.party_of(**c).is_some()).max_by_key(|c| size(self, **c)) else { return vec![] };
        let big = size(self, top);
        let tp = self.party_of(top).map(String::from);
        let opp: Vec<AgentId> = cands.iter().copied().filter(|c| self.party_of(*c).is_some() && self.party_of(*c).map(String::from) != tp).collect();
        let together: usize = opp.iter().map(|c| size(self, *c)).sum();
        // Only worth it when each is behind alone but together they'd come close.
        if opp.len() < 2 || opp.iter().any(|c| size(self, *c) >= big) || (together as f64) < 0.6 * big as f64 {
            return vec![];
        }
        // A sitting mayor among them leads the pact; otherwise the biggest party's candidate.
        let joint = match self.civic.mayor.filter(|m| opp.contains(m)) {
            Some(m) => m,
            None => *opp.iter().max_by(|a, b| (size(self, **a) as f64 + 0.1 * self.political_pull(**a)).total_cmp(&(size(self, **b) as f64 + 0.1 * self.political_pull(**b)))).unwrap(),
        };
        let parties: Vec<String> = opp.iter().filter_map(|c| self.party_of(*c).map(String::from)).collect();
        let out: Vec<AgentId> = opp.iter().copied().filter(|c| *c != joint).collect();
        let th = self.town_hall();
        let (jn, outn) = (self.name(joint), out.iter().map(|c| self.name(*c)).collect::<Vec<_>>().join(" and "));
        let against = tp.clone().unwrap_or_default();
        self.log("alliance", joint, None, Some(th), format!("{} unite against the {against}: they back {jn} for mayor, and {outn} stand down.", parties.join(", ")), json!({"parties": parties, "joint": jn}));
        for c in &out {
            self.feel(*c, "hopeful");
        }
        self.civic.politics.alliance = Some((joint, parties));
        out
    }

    // ---------- the council ----------

    /// Seats shared by vote share (D'Hondt), filled by each party's most influential members.
    pub(super) fn elect_council(&mut self) {
        let voters: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.is_adult()).map(|a| a.id).collect();
        let mut votes: BTreeMap<String, f64> = self.party_names().into_iter().map(|p| (p, 0.0)).collect();
        for v in &voters {
            let p = match self.party_of(*v) {
                Some(p) => Some(p.to_string()),
                None => Some(self.best_party(&self.agents[v]).0),
            };
            if let Some(x) = p.and_then(|p| votes.get_mut(&p)) {
                *x += 1.0;
            }
        }
        let mut seats: BTreeMap<String, usize> = BTreeMap::new();
        let mut taken: Vec<AgentId> = Vec::new();
        for _ in 0..SEATS {
            let pick = votes
                .iter()
                .filter(|(p, _)| {
                    let s = seats.get(p.as_str()).copied().unwrap_or(0);
                    self.party_members(p).iter().filter(|m| !taken.contains(m) && !self.is_official(**m) && !self.in_jail(**m)).count() > 0 && s < SEATS
                })
                .max_by(|x, y| (x.1 / (seats.get(x.0).copied().unwrap_or(0) as f64 + 1.0)).total_cmp(&(y.1 / (seats.get(y.0).copied().unwrap_or(0) as f64 + 1.0))))
                .map(|(p, _)| p.clone());
            let Some(p) = pick else { break };
            let member = self.party_members(&p).into_iter().filter(|m| !taken.contains(m) && !self.is_official(*m) && !self.in_jail(*m)).max_by(|a, b| self.political_pull(*a).total_cmp(&self.political_pull(*b)));
            if let Some(m) = member {
                taken.push(m);
                *seats.entry(p.clone()).or_default() += 1;
            }
        }
        self.civic.politics.council = taken.clone();
        // The speaker: the leading figure of the biggest bloc.
        self.civic.politics.speaker = seats.iter().max_by_key(|(_, n)| **n).and_then(|(p, _)| taken.iter().copied().filter(|c| self.party_of(*c) == Some(p.as_str())).max_by(|a, b| self.political_pull(*a).total_cmp(&self.political_pull(*b))));
        let th = self.town_hall();
        let shares: Vec<String> = seats.iter().map(|(p, n)| format!("{p} {n}")).collect();
        let names: Vec<String> = taken.iter().map(|c| self.name(*c)).collect();
        for c in &taken {
            if let Some(a) = self.agents.get_mut(c) {
                a.remember("I was elected to the Eden Council.");
            }
            self.feel(*c, "proud");
        }
        let speaker = self.civic.politics.speaker.map(|s| format!(" Speaker: {}.", self.name(s))).unwrap_or_default();
        self.log("council_elected", GOD_ID, None, Some(th), format!("Eden elects its Council — {}: {}.{speaker}", shares.join(", "), names.join(", ")), json!({"seats": seats, "votes": votes}));
    }

    fn propose_motion(&self) -> Option<(String, AgentId)> {
        let council = &self.civic.politics.council;
        if council.is_empty() {
            return None;
        }
        let recent = |kinds: &[&str], days: f64| self.feed.iter().filter(|e| kinds.contains(&e.kind.as_str()) && self.year - e.world_year < days / 365.0).count();
        let kids = self.agents.values().filter(|a| a.alive() && !a.is_adult()).count();
        let treasury = self.civic.treasury;
        // Which problems are pressing, and which laws are on the books.
        let mut ideas: Vec<String> = Vec::new();
        let on = |k: &str| self.law(k);
        if !on("pub_curfew") && recent(&["bar_fight"], 30.0) >= 2 {
            ideas.push("pass:pub_curfew".into());
        }
        if on("pub_curfew") && recent(&["bar_fight"], 90.0) == 0 {
            ideas.push("repeal:pub_curfew".into());
        }
        if !on("rent_cap") && (recent(&["evicted", "rent_missed"], 60.0) >= 1 || self.civic.leases.len() >= 2) {
            ideas.push("pass:rent_cap".into());
        }
        if !on("child_benefit") && kids >= 3 && treasury > 5000.0 {
            ideas.push("pass:child_benefit".into());
        }
        if !on("business_grants") && (recent(&["business_closed"], 180.0) >= 1 || treasury > 20000.0) {
            ideas.push("pass:business_grants".into());
        }
        if !on("tax_cut") && treasury > 40000.0 {
            ideas.push("pass:tax_cut".into());
        }
        if on("tax_cut") && treasury < 3000.0 {
            ideas.push("repeal:tax_cut".into());
        }
        if on("business_grants") && treasury < 3000.0 {
            ideas.push("repeal:business_grants".into());
        }
        if on("child_benefit") && treasury < 2000.0 {
            ideas.push("repeal:child_benefit".into());
        }
        // An emptying treasury: Town Hall asks for money.
        let stress = self.fiscal_stress();
        if stress > 0.3 {
            if on("tax_cut") {
                ideas.push("repeal:tax_cut".into());
            }
            if on("business_grants") {
                ideas.push("repeal:business_grants".into());
            }
            if !on("profit_tax") {
                ideas.push("pass:profit_tax".into());
            }
            if !on("tax_rise") && stress > 0.6 {
                ideas.push("pass:tax_rise".into());
            }
        }
        if on("tax_rise") && stress == 0.0 && treasury > 60000.0 {
            ideas.push("repeal:tax_rise".into());
        }
        if on("profit_tax") && stress == 0.0 && treasury > 100000.0 {
            ideas.push("repeal:profit_tax".into());
        }
        // A law a bloc on the Council hates comes up for repeal now and then,
        // once it has had half a year to work.
        for (l, since) in &self.civic.politics.laws {
            let hated = council.iter().any(|c| self.party_of(*c).map(|p| self.stance(p, l) < 0.0).unwrap_or(false));
            if hated && self.year - since > 0.5 && chance(0.05) {
                ideas.push(format!("repeal:{l}"));
            }
        }
        // What the streets are demanding.
        let pushed: Vec<String> = self
            .civic
            .politics
            .pressure
            .iter()
            .filter(|(_, p)| **p > 0.25)
            .map(|(w, _)| w.clone())
            // Even the street gives a new law a few months before repealing it.
            .filter(|w| match w.split_once(':') {
                Some(("repeal", l)) => self.civic.politics.laws.get(l).map(|y| self.year - y > 0.25).unwrap_or(false),
                _ => true,
            })
            .collect();
        // Repeals of the pressing kind also wait until the law has had a chance.
        ideas.retain(|w| match w.split_once(':') {
            Some(("repeal", l)) => self.civic.politics.laws.get(l).map(|y| self.year - y > 1.0).unwrap_or(false),
            _ => true,
        });
        // Don't re-run what was just voted on.
        let wait = |m: &Motion| if m.passed { 0.5 } else if stress > 0.3 && is_revenue(&m.what) { 60.0 / 365.0 } else { 1.0 };
        let fresh: Vec<String> = ideas.into_iter().filter(|w| !self.civic.politics.motions.iter().any(|m| &m.what == w && self.year - m.year < wait(m))).collect();
        // Nobody tables a cut to revenue while the books are under strain —
        // not even with a crowd outside Town Hall demanding it.
        let squeezed = self.civic.politics.budget_alert >= 1 || stress > 0.2 || treasury < 30000.0;
        let blocked = |w: &String| is_cost(w) && w != "pass:child_benefit" && squeezed;
        let fresh: Vec<String> = fresh.into_iter().filter(|w| !blocked(w)).collect();
        let pushed: Vec<String> = pushed.into_iter().filter(|w| !blocked(w)).collect();
        // In a budget crisis, money comes first.
        let money: Vec<String> = fresh.iter().filter(|w| is_revenue(w)).cloned().collect();
        let fresh = if stress > 0.3 && !money.is_empty() { money } else { fresh };
        let fresh: Vec<String> = if pushed.is_empty() { fresh } else { pushed };
        if fresh.is_empty() {
            return None;
        }
        let what = fresh[rand::random_range(0..fresh.len())].clone();
        // The keenest councillor brings it.
        let (verb, law) = what.split_once(':').unwrap_or(("pass", ""));
        let sign = if verb == "pass" { 1.0 } else { -1.0 };
        let proposer = council.iter().copied().max_by(|a, b| {
            let s = |x: AgentId| sign * self.party_of(x).map(|p| self.stance(p, law)).unwrap_or(0.0) + rf(0.0, 0.3) as f64;
            s(*a).total_cmp(&s(*b))
        })?;
        let keen = sign * self.party_of(proposer).map(|p| self.stance(p, law)).unwrap_or(0.0);
        (keen >= 0.0).then_some((what, proposer))
    }

    fn councillor_vote(&self, c: AgentId, what: &str, proposer: AgentId) -> bool {
        let a = &self.agents[&c];
        let regard = self.rels.get(&key(c, proposer)).map(|r| r.affinity as f64).unwrap_or(0.0);
        let s = if what == "no_confidence" {
            let mayor_party = self.civic.mayor.and_then(|m| self.party_of(m));
            let own_side = mayor_party.is_some() && mayor_party == self.party_of(c);
            // A failing budget wears down party loyalty and counts for more
            // than popularity: the councillors see the books.
            let blame = self.mayor_blame();
            let loyal = if own_side { -0.8 * (1.0 - 0.7 * blame) } else { 0.3 };
            let budget = blame * if own_side { 1.0 } else { 1.5 } + 0.3 * self.fiscal_stress();
            // The careful ones take the books more seriously.
            let careful = 0.5 + a.traits.conscientiousness as f64;
            loyal + (0.45 - self.civic.approval as f64) * 3.0 * (1.0 - 0.5 * blame) + budget * careful + 0.2 * regard
        } else {
            let (verb, law) = what.split_once(':').unwrap_or(("pass", ""));
            let sign = if verb == "pass" { 1.0 } else { -1.0 };
            let own = sign * self.party_of(c).map(|p| self.stance(p, law)).unwrap_or(0.0);
            // A councillor's own temperament nudges them too.
            let t = &a.traits;
            let lean = match law {
                "child_benefit" | "rent_cap" => t.agreeableness as f64 - 0.5,
                "tax_cut" | "business_grants" => t.conscientiousness as f64 - 0.5,
                "pub_curfew" => 0.5 - t.extraversion as f64,
                _ => 0.0,
            } * sign;
            // An empty treasury makes the responsible ones bite the bullet.
            let duty = self.fiscal_stress() * (0.5 + 0.9 * t.conscientiousness as f64) * if is_revenue(what) { 1.0 } else if is_cost(what) { -1.0 } else { 0.0 };
            own + 0.5 * lean + 0.25 * regard + duty + self.civic.politics.pressure.get(what).copied().unwrap_or(0.0)
        };
        s + rf(-0.25, 0.25) as f64 > 0.0
    }

    fn council_session(&mut self) {
        // A draining treasury: the opposition moves no confidence in the mayor.
        let stress = self.fiscal_stress();
        let recent_nc = self.civic.politics.motions.iter().any(|m| m.what == "no_confidence" && self.year - m.year < 90.0 / 365.0);
        if let Some(m) = self.civic.mayor.filter(|_| !self.civic.politics.acting_mayor && (self.civic.politics.budget_alert >= 2 || self.mayor_blame() >= 0.5) && !recent_nc && chance(0.3 * stress.max(self.mayor_blame()))) {
            let mp = self.party_of(m).map(String::from);
            if let Some(p) = self.civic.politics.council.iter().copied().filter(|c| self.party_of(*c).map(String::from) != mp).max_by(|a, b| self.political_pull(*a).total_cmp(&self.political_pull(*b))) {
                self.vote_on("no_confidence".into(), p);
                return;
            }
        }
        let Some((what, proposer)) = self.propose_motion() else { return };
        self.vote_on(what, proposer);
    }

    fn vote_on(&mut self, what: String, proposer: AgentId) {
        let council = self.civic.politics.council.clone();
        if council.is_empty() {
            return;
        }
        let (mut yes, mut no) = (vec![], vec![]);
        for c in &council {
            if self.in_jail(*c) || !self.agents.get(c).map(|a| a.alive()).unwrap_or(false) {
                continue;
            }
            if self.councillor_vote(*c, &what, proposer) {
                yes.push(*c);
            } else {
                no.push(*c);
            }
        }
        self.civic.politics.pressure.remove(&what);
        let th = self.town_hall();
        let pn = self.name(proposer);
        let passed = yes.len() > no.len();
        let tally = format!("{}–{}", yes.len(), no.len());
        let mut motion = Motion { year: self.year, what: what.clone(), proposer, yes: yes.clone(), no: no.clone(), passed, vetoed: false };
        if what == "no_confidence" {
            let mn = self.civic.mayor.map(|m| self.name(m)).unwrap_or_default();
            let over = if self.fiscal_stress() > 0.5 || self.mayor_blame() >= 0.5 { format!(" over the shrinking treasury (${:.0} left)", self.civic.treasury) } else { String::new() };
            let mp = self.civic.mayor.and_then(|m| self.party_of(m)).map(String::from);
            let rebels: Vec<String> = yes.iter().filter(|c| mp.is_some() && self.party_of(**c).map(String::from) == mp).map(|c| self.name(*c)).collect();
            if !rebels.is_empty() {
                self.log("party_rebellion", yes[0], self.civic.mayor, Some(th), format!("{} broke with the mayor's own party ({}) and voted no confidence over the budget.", rebels.join(", "), mp.clone().unwrap_or_default()), json!({"rebels": rebels, "blame": self.mayor_blame()}));
            }
            if passed {
                self.log("no_confidence", proposer, self.civic.mayor, Some(th), format!("The Council passed {pn}'s motion of no confidence in Mayor {mn}{over}, {tally}. The mayor is out."), json!({"yes": yes.len(), "no": no.len()}));
                self.oust_mayor(if over.is_empty() { "lost a vote of no confidence" } else { "lost a vote of no confidence over the budget" });
            } else {
                self.log("no_confidence_failed", proposer, self.civic.mayor, Some(th), format!("{pn}'s motion of no confidence in Mayor {mn}{over} failed, {tally}."), json!({"yes": yes.len(), "no": no.len()}));
                self.civic.approval = (self.civic.approval + 0.03).min(1.0);
            }
            self.civic.politics.motions.push(motion);
            return;
        }
        let (verb, law) = what.split_once(':').unwrap_or(("pass", ""));
        let title = law_title(law);
        let doing = if verb == "pass" { "pass" } else { "repeal" };
        if !passed {
            self.log("motion_failed", proposer, None, Some(th), format!("The Council voted down {pn}'s bid to {doing} the {title}, {tally}."), json!({"law": law, "verb": verb}));
            self.civic.politics.motions.push(motion);
            return;
        }
        // The mayor may veto what their party opposes; two thirds override.
        let sign = if verb == "pass" { 1.0 } else { -1.0 };
        let mayor_against = self.civic.mayor.filter(|_| !self.civic.politics.acting_mayor).and_then(|m| self.party_of(m)).map(|p| sign * self.stance(p, law) < 0.0).unwrap_or(false)
            && !(is_revenue(&what) && self.fiscal_stress() > 0.5);
        let mut enacted = true;
        if mayor_against {
            let mn = self.civic.mayor.map(|m| self.name(m)).unwrap_or_default();
            if yes.len() * 3 >= council.len() * 2 {
                self.log("veto_overridden", proposer, self.civic.mayor, Some(th), format!("Mayor {mn} vetoed the move to {doing} the {title}, but the Council overrode the veto, {tally}."), json!({"law": law}));
            } else {
                motion.vetoed = true;
                enacted = false;
                self.log("veto", self.civic.mayor.unwrap_or(GOD_ID), Some(proposer), Some(th), format!("The Council voted {tally} to {doing} the {title}, but Mayor {mn} vetoed it."), json!({"law": law}));
                self.civic.approval = (self.civic.approval - 0.02).max(0.0);
            }
        }
        if enacted {
            if verb == "pass" {
                self.civic.politics.laws.insert(law.into(), self.year);
                let effect = LAWS.iter().find(|l| l.0 == law).map(|l| l.2).unwrap_or("");
                self.log("law_passed", proposer, None, Some(th), format!("The Council passed {pn}'s {title}, {tally}: {effect}."), json!({"law": law, "yes": yes.len(), "no": no.len()}));
            } else {
                self.civic.politics.laws.remove(law);
                self.log("law_repealed", proposer, None, Some(th), format!("The Council repealed the {title}, {tally}, on {pn}'s motion."), json!({"law": law}));
            }
            self.feel(proposer, "proud");
        }
        self.civic.politics.motions.push(motion);
        let n = self.civic.politics.motions.len();
        if n > 200 {
            self.civic.politics.motions.drain(0..n - 200);
        }
    }

    /// The mayor is removed (recall or no confidence): the speaker acts until a snap election.
    fn oust_mayor(&mut self, why: &str) {
        let Some(m) = self.civic.mayor else { return };
        let mn = self.name(m);
        self.end_term_pub();
        self.feel(m, "ashamed");
        // Ousted mayors sit out the snap election.
        self.civic.politics.barred.insert(m, self.year + 0.5);
        if let Some(a) = self.agents.get_mut(&m) {
            a.remember(format!("I lost the mayoralty: I {why}."));
        }
        let th = self.town_hall();
        if let Some(s) = self.civic.politics.speaker.filter(|s| *s != m && self.agents.get(s).map(|a| a.alive()).unwrap_or(false)) {
            self.civic.mayor = Some(s);
            self.civic.mayor_since = self.year;
            self.civic.politics.acting_mayor = true;
            self.civic.approval = 0.5;
            let sn = self.name(s);
            self.log("acting_mayor", s, Some(m), Some(th), format!("With {mn} gone, Council Speaker {sn} becomes acting mayor until the snap election."), json!({}));
        }
        self.civic.candidates.clear();
        self.civic.next_election = self.year + 30.0 / 365.0;
    }

    // ---------- the people ----------

    fn people_day(&mut self) {
        let Some(m) = self.civic.mayor else { return };
        let adults: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.is_adult() && a.id != m && !self.in_jail(a.id)).map(|a| a.id).collect();
        if adults.is_empty() {
            return;
        }
        let ops: Vec<(AgentId, f64)> = adults.iter().map(|id| (*id, self.opinion_of_mayor(*id))).collect();
        // Approval drifts toward what people really think.
        let target = ops.iter().map(|x| x.1).sum::<f64>() / ops.len() as f64;
        self.civic.approval = (self.civic.approval as f64 + (target - self.civic.approval as f64) * 0.02).clamp(0.0, 1.0) as f32;
        let unhappy: Vec<AgentId> = ops.iter().filter(|x| x.1 < 0.45).map(|x| x.0).collect();
        let share = unhappy.len() as f64 / adults.len() as f64;
        let th = self.town_hall();
        let mn = self.name(m);
        let acting = self.civic.politics.acting_mayor;
        // Protests: a cause, its supporters, and the loudest of them calling people out.
        if self.year - self.civic.politics.last_protest > 45.0 / 365.0 && chance(if self.is_weekend() { 0.15 } else { 0.04 }) {
            self.protest(&adults, &unhappy, share);
        }
        // A recall petition when the town has had enough.
        if !acting && self.civic.mayor.is_some() && (share >= 0.3 || self.civic.approval < 0.35) && self.year - self.civic.mayor_since > 0.15 && self.year - self.civic.politics.last_petition > 0.25 && chance(0.02) {
            self.civic.politics.last_petition = self.year;
            let starter = unhappy.iter().copied().max_by(|a, b| self.agents[a].traits.extraversion.total_cmp(&self.agents[b].traits.extraversion)).unwrap_or(adults[0]);
            let signed = ops.iter().filter(|x| x.1 < 0.45).count();
            let need = (adults.len() as f64 * 0.4).ceil() as usize;
            let sn = self.name(starter);
            if signed >= need {
                self.log("petition", starter, Some(m), Some(th), format!("{sn}'s recall petition against Mayor {mn} got {signed} signatures — enough. A recall election is called."), json!({"signed": signed, "needed": need}));
                self.oust_mayor("was recalled by petition");
            } else {
                self.log("petition_failed", starter, Some(m), Some(th), format!("{sn}'s recall petition against Mayor {mn} fell short: {signed} of {need} signatures needed."), json!({"signed": signed, "needed": need}));
            }
        }
    }

    fn protest(&mut self, adults: &[AgentId], unhappy: &[AgentId], share: f64) {
        let Some(m) = self.civic.mayor else { return };
        let mn = self.name(m);
        let th = self.town_hall();
        let acting = self.civic.politics.acting_mayor;
        // (what the march is for, the motion it pushes, who backs it, aimed at the mayor?)
        let mut causes: Vec<(String, Option<String>, Vec<AgentId>, bool)> = Vec::new();
        if self.fiscal_stress() > 0.5 && share >= 0.1 {
            causes.push(("demanding Town Hall fix the budget".into(), None, unhappy.to_vec(), true));
        }
        if share >= 0.15 && !acting {
            let text = if self.civic.approval < 0.4 { format!("demanding Mayor {mn} resign") } else { format!("against Mayor {mn}'s government") };
            causes.push((text, None, unhappy.to_vec(), true));
        }
        let backers = |w: &World, law: &str, sign: f64| -> Vec<AgentId> { adults.iter().copied().filter(|a| w.party_of(*a).map(|p| sign * w.stance(p, law) > 0.0).unwrap_or(false)).collect() };
        for l in self.civic.politics.laws.keys() {
            causes.push((format!("against the {}", law_title(l)), Some(format!("repeal:{l}")), backers(self, l, -1.0), false));
        }
        let mut seen: Vec<String> = Vec::new();
        for mo in self.civic.politics.motions.iter().rev().filter(|x| !x.passed && x.what != "no_confidence" && self.year - x.year < 120.0 / 365.0) {
            if seen.contains(&mo.what) || causes.iter().any(|c| c.1.as_deref() == Some(mo.what.as_str())) {
                continue;
            }
            seen.push(mo.what.clone());
            let (verb, law) = mo.what.split_once(':').unwrap_or(("pass", ""));
            if (verb == "pass") == self.law(law) {
                continue;
            }
            let sign = if verb == "pass" { 1.0 } else { -1.0 };
            let text = if verb == "pass" { format!("for the {}", law_title(law)) } else { format!("to scrap the {}", law_title(law)) };
            causes.push((text, Some(mo.what.clone()), backers(self, law, sign), false));
        }
        // The same cause doesn't fill the square again for months.
        let recent: Vec<String> = self.civic.politics.protests.iter().filter(|p| self.year - p.year < 150.0 / 365.0).map(|p| p.cause.clone()).collect();
        causes.retain(|c| c.2.len() >= 3 && !recent.contains(&c.0));
        if causes.is_empty() {
            return;
        }
        // Bigger grievances are likelier to bring people out.
        let weights: Vec<(AgentId, f64)> = causes.iter().enumerate().map(|(i, c)| (i as AgentId, c.2.len() as f64)).collect();
        let Some(i) = World::pick_weighted_pub(&weights) else { return };
        let i = i as usize;
        let (cause, motion, backing, at_mayor) = causes.swap_remove(i);
        let Some(o) = backing.iter().copied().max_by(|a, b| {
            let s = |x: AgentId| self.agents[&x].traits.extraversion as f64 + (1.0 - self.opinion_of_mayor(x)) + rf(0.0, 0.3) as f64;
            s(*a).total_cmp(&s(*b))
        }) else {
            return;
        };
        let marchers: Vec<AgentId> = backing
            .iter()
            .copied()
            .filter(|x| *x == o || chance(0.2 + 0.45 * self.agents[x].traits.extraversion as f64 + if unhappy.contains(x) { 0.2 } else { 0.0 }))
            .collect();
        let n = marchers.len();
        if n < 3 {
            return;
        }
        self.civic.politics.last_protest = self.year;
        let on = self.name(o);
        let hothead = marchers.iter().copied().find(|x| self.temperament(*x).iter().any(|t| t.contains("hot-headed")));
        let rowdy = n >= 3 && hothead.is_some() && chance(0.2);
        for x in &marchers {
            if let Some(a) = self.agents.get_mut(x) {
                a.social = (a.social + 0.2).min(1.0);
                a.mood = lift(a.mood, 0.04);
                a.remember(format!("I marched at Town Hall {cause}."));
            }
        }
        let weight = n as f32 / adults.len().max(1) as f32;
        let hit = if at_mayor { 0.3 * weight } else { 0.1 * weight };
        self.civic.approval = (self.civic.approval - hit).max(0.0);
        let size = if n * 3 >= adults.len() { "a huge crowd" } else if n >= 6 { "a crowd" } else { "a small group" };
        let names: Vec<String> = marchers.iter().filter(|x| **x != o).take(4).map(|x| self.name(*x).split(' ').next().unwrap_or("").to_string()).collect();
        let with = if names.is_empty() { String::new() } else { format!(" With them: {}{}.", names.join(", "), if n > 5 { " and others" } else { "" }) };
        self.log("protest", o, Some(m), Some(th), format!("{on} led {size} ({n}) to Town Hall {cause}.{with}"), json!({"turnout": n, "cause": cause, "motion": motion}));
        if rowdy {
            let culprit = hothead.unwrap_or(o);
            let cn = self.name(culprit);
            self.log("protest_scuffle", culprit, None, Some(th), format!("The protest turned rowdy: {cn} smashed a Town Hall window and was arrested."), json!({}));
            self.file_case_pub("disorder", None, culprit, 60.0, 0.75);
        }
        if let Some(w) = &motion {
            *self.civic.politics.pressure.entry(w.clone()).or_default() += 2.0 * weight as f64;
        }
        self.civic.politics.protests.push(Protest { year: self.year, organiser: o, cause: cause.clone(), turnout: n, rowdy });
        let k = self.civic.politics.protests.len();
        if k > 100 {
            self.civic.politics.protests.drain(0..k - 100);
        }
        // A big crowd against the mayor pushes the Council to act.
        if at_mayor && n * 4 >= adults.len() {
            if let Some(p) = self.civic.politics.council.iter().copied().filter(|c| self.party_of(*c) != self.party_of(m)).max_by(|a, b| self.political_pull(*a).total_cmp(&self.political_pull(*b))) {
                self.vote_on("no_confidence".into(), p);
            }
        }
    }

    // ---------- the budget ----------

    /// The treasury's change over the last 30 days (negative = shrinking).
    pub fn treasury_trend(&self) -> f64 {
        let log = &self.civic.politics.treasury_log;
        match log.len() {
            0 | 1 => 0.0,
            n => {
                let back = log[n.saturating_sub(31)];
                self.town_net() - back
            }
        }
    }

    /// Days until the treasury runs dry at the current rate, if it's falling.
    pub fn runway_days(&self) -> Option<f64> {
        let n = self.civic.politics.treasury_log.len().min(31).max(1) as f64;
        let burn = -self.treasury_trend() / n;
        (burn > 1.0).then(|| self.town_net().max(0.0) / burn)
    }

    /// How much the books condemn the sitting mayor, 0..1: the treasury
    /// falling over 30 and 90 days, the stress it's under, and whether the
    /// mayor's own programme is the biggest drain.
    pub fn mayor_blame(&self) -> f64 {
        if self.civic.mayor.is_none() || self.civic.politics.acting_mayor {
            return 0.0;
        }
        let log = &self.civic.politics.treasury_log;
        let t = self.town_net();
        let drop = |days: usize| -> f64 {
            if log.len() <= days { return 0.0 }
            let back = log[log.len() - 1 - days];
            if back <= 0.0 { 0.0 } else { ((back - t) / back).max(0.0) }
        };
        let (d30, d90) = (drop(30), drop(90));
        // Only a sustained slide counts: one bad month isn't a failed mayor.
        if d90 < 0.05 {
            return 0.0;
        }
        let top = self.books(30).1.first().map(|x| x.0.clone()).unwrap_or_default();
        let own = if top == "business subsidies" || top == "mayor's stipend" { 0.25 } else { 0.0 };
        (1.0 * d30 + 2.0 * d90 + 0.5 * self.fiscal_stress() + own).clamp(0.0, 1.0)
    }

    /// 0 = the budget is fine, 1 = the treasury is about to run dry.
    pub fn fiscal_stress(&self) -> f64 {
        let t = self.town_net();
        let by_runway = self.runway_days().map(|d| ((540.0 - d) / 480.0).clamp(0.0, 1.0)).unwrap_or(0.0);
        let tr = self.treasury_trend();
        let dir = if tr < -0.01 * t.max(1000.0) { 1.0 } else if tr > 0.01 * t.max(1000.0) { 0.5 } else { 0.75 };
        let by_level = ((20000.0 - t) / 18000.0).clamp(0.0, 1.0) * dir;
        by_runway.max(by_level)
    }

    /// Every movement of town money goes through here, so the books add up.
    pub(super) fn book(&mut self, line: &str, amount: f64) {
        self.civic.treasury += amount;
        *self.civic.politics.ledger_today.entry(line.to_string()).or_default() += amount;
    }

    /// Totals per line over the last `days` days (memo lines excluded).
    pub fn books(&self, days: usize) -> (Vec<(String, f64)>, Vec<(String, f64)>, f64, f64) {
        let mut sum: BTreeMap<String, f64> = BTreeMap::new();
        let mut divs = 0.0;
        for d in self.civic.politics.ledger.iter().rev().take(days) {
            for (k, v) in d {
                if k == "memo:dividends" {
                    divs += v;
                } else if k == "bank loan" {
                    // Borrowed money isn't income.
                } else {
                    *sum.entry(k.clone()).or_default() += v;
                }
            }
        }
        let mut income: Vec<(String, f64)> = sum.iter().filter(|x| *x.1 > 0.0).map(|(k, v)| (k.clone(), *v)).collect();
        let mut spend: Vec<(String, f64)> = sum.iter().filter(|x| *x.1 < 0.0).map(|(k, v)| (k.clone(), -*v)).collect();
        income.sort_by(|a, b| b.1.total_cmp(&a.1));
        spend.sort_by(|a, b| b.1.total_cmp(&a.1));
        (income, spend, sum.values().sum(), divs)
    }

    /// The mayor's root-cause analysis of the treasury, in their own voice.
    pub fn budget_rca(&self) -> serde_json::Value {
        let days = self.civic.politics.ledger.len().min(30);
        let (income, spend, net, divs) = self.books(30);
        let tin: f64 = income.iter().map(|x| x.1).sum();
        let tout: f64 = spend.iter().map(|x| x.1).sum();
        let mut causes: Vec<String> = Vec::new();
        let pct = |x: f64| if tout > 0.0 { 100.0 * x / tout } else { 0.0 };
        for (k, v) in spend.iter().take(3) {
            causes.push(format!("{k}: ${v:.0} ({:.0}% of spending)", pct(*v)));
        }
        let wage = income.iter().find(|x| x.0 == "wage tax").map(|x| x.1).unwrap_or(0.0);
        if self.law("tax_cut") {
            causes.push(format!("the Tax Relief Act cut the wage tax by 40%: about ${:.0} a month not collected", wage / 0.6 * 0.4));
        }
        if !self.law("profit_tax") && divs > 0.0 {
            causes.push(format!("company owners took ${divs:.0} in dividends and paid no tax on it (a 15% profit tax would have raised ${:.0})", divs * 0.15));
        }
        if self.law("business_grants") {
            causes.push("the Small Business Grants Act pays $600 to every new company".into());
        }
        if self.town_debt() > 0.0 {
            causes.push(format!("we owe Eden Savings Bank ${:.0} and pay it back daily", self.town_debt()));
        }
        let mayor = self.civic.mayor;
        let name = mayor.map(|m| self.name(m)).unwrap_or_else(|| "Town Hall".into());
        // Honest mayors own their part; others point at the Council.
        let honest = mayor.and_then(|m| self.agents.get(&m)).map(|a| a.traits.conscientiousness as f64 * 0.6 + a.karma as f64 * 0.4 > 0.25).unwrap_or(true);
        let own = spend.first().map(|x| x.0.as_str()) == Some("business subsidies") || spend.first().map(|x| x.0.as_str()) == Some("mayor's stipend");
        let fix: Vec<&str> = [
            (self.law("tax_cut"), "repeal the Tax Relief Act"),
            (!self.law("profit_tax"), "tax company dividends"),
            (self.law("business_grants"), "end the startup grants"),
            (spend.iter().any(|x| x.0 == "business subsidies"), "suspend the business subsidies"),
        ]
        .iter()
        .filter(|x| x.0)
        .map(|x| x.1)
        .collect();
        let statement = if net >= 0.0 {
            format!("{name}: the treasury grew ${net:.0} over the last {days} days. Income ${tin:.0}, spending ${tout:.0}.")
        } else if honest {
            format!(
                "{name}: we lost ${:.0} in {days} days — ${tin:.0} in, ${tout:.0} out. {}The root causes: {}. My plan: {}.",
                -net,
                if own { "I'll be straight: my own programme is the biggest cost. " } else { "" },
                causes.join("; "),
                if fix.is_empty() { "hold spending steady".to_string() } else { fix.join(", ") }
            )
        } else {
            format!(
                "{name}: the treasury fell ${:.0} in {days} days, and the blame lies with the Council's laws and a slow economy. The figures: {}. I'm asking the Council to {}.",
                -net,
                causes.join("; "),
                if fix.is_empty() { "find savings".to_string() } else { fix.join(" and ") }
            )
        };
        json!({
            "days": days, "income": income, "spending": spend, "net": net, "untaxed_dividends": divs,
            "causes": causes, "fixes": fix, "honest": honest, "statement": statement,
            "treasury": self.civic.treasury, "trend_30d": self.treasury_trend(), "runway_days": self.runway_days(), "stress": self.fiscal_stress(), "alert": self.civic.politics.budget_alert,
        })
    }

    fn budget_day(&mut self) {
        let t = self.town_net();
        let today = std::mem::take(&mut self.civic.politics.ledger_today);
        self.civic.politics.ledger.push(today);
        let k = self.civic.politics.ledger.len();
        if k > 120 {
            self.civic.politics.ledger.drain(0..k - 120);
        }
        self.civic.politics.treasury_log.push(t);
        let n = self.civic.politics.treasury_log.len();
        if n > 120 {
            self.civic.politics.treasury_log.drain(0..n - 120);
        }
        if n < 15 {
            return;
        }
        let stress = self.fiscal_stress();
        let raw = if t < 2000.0 { 3 } else if stress > 0.6 { 2 } else if stress > 0.3 { 1 } else { 0 };
        let old = self.civic.politics.budget_alert;
        // Hysteresis: step down only once clearly past the line, so alerts don't flap.
        let level = if raw >= old {
            raw
        } else {
            match old {
                3 if t > 4000.0 => if stress > 0.6 { 2 } else { 1 },
                2 if stress < 0.45 => 1,
                // "Back in order" means real savings again, not just a pause in spending.
                1 if stress < 0.1 && t >= 20000.0 && self.treasury_trend() >= 0.0 => 0,
                _ => old,
            }
        };
        if level == old {
            return;
        }
        self.civic.politics.budget_alert = level;
        let th = self.town_hall();
        let who = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        let trend = self.treasury_trend();
        let runway = self.runway_days().map(|d| format!(", about {:.0} days of money left at this rate", d)).unwrap_or_default();
        let text = match level {
            0 => format!("Eden's books are back in order: the treasury holds ${t:.0}."),
            1 => format!("{who} warns the treasury is shrinking (${t:.0}, {:+.0} in a month{runway}). Town Hall will ask the Council for more revenue, and the mayor's programme is paused.", trend),
            2 => format!("Budget crisis: the treasury is down to ${t:.0}{runway}. {who} asks the Council for new taxes — the town can't keep paying for its services otherwise. Subsidies are suspended."),
            _ => format!("Eden is nearly broke (${t:.0}). Town Hall cuts every service it can: stipends halved, no subsidies, no festivals."),
        };
        let kind = if level == 0 { "budget_recovered" } else if level > old { "budget_warning" } else { "budget_easing" };
        self.log(kind, self.civic.mayor.unwrap_or(GOD_ID), None, Some(th), text, json!({"treasury": t, "trend_30d": trend, "stress": stress, "level": level}));
        // Each time things get worse, the mayor owes the town an explanation.
        if level > old && self.civic.mayor.is_some() && self.year - self.civic.politics.last_report > 90.0 / 365.0 {
            self.civic.politics.last_report = self.year;
            let r = self.budget_rca();
            let st = r["statement"].as_str().unwrap_or("").to_string();
            self.log("budget_report", self.civic.mayor.unwrap(), None, Some(th), format!("Budget report — {st}"), r);
        }
        if level >= 2 {
            if let Some(m) = self.civic.mayor {
                self.feel(m, "anxious");
            }
        }
    }

    /// Austerity: is the town too short of money to pay for extras?
    pub(super) fn austerity(&self) -> bool {
        self.civic.politics.budget_alert >= 1
    }

    // ---------- laws at work ----------

    fn laws_day(&mut self) {
        for p in self.civic.politics.pressure.values_mut() {
            *p *= 0.985;
        }
        self.civic.politics.pressure.retain(|_, p| *p > 0.05);
        if self.law("child_benefit") && self.civic.treasury > 2000.0 {
            let kids: Vec<(AgentId, AgentId)> = self
                .agents
                .values()
                .filter(|c| c.alive() && !c.is_adult())
                .filter_map(|c| {
                    let carer = self.civic.custody.iter().find(|x| x.child == c.id).map(|x| x.primary).or_else(|| c.parents.iter().copied().find(|p| self.agents.get(p).map(|a| a.alive()).unwrap_or(false)))?;
                    Some((c.id, carer))
                })
                .collect();
            for (_, carer) in kids {
                self.book("child benefit", -4.0);
                if let Some(a) = self.agents.get_mut(&carer) {
                    a.money += 4.0;
                }
            }
        }
        // Councillors' stipend.
        for c in self.civic.politics.council.clone() {
            if self.civic.treasury > 500.0 && self.civic.politics.budget_alert < 3 {
                self.book("council stipends", -10.0);
                if let Some(a) = self.agents.get_mut(&c) {
                    a.money += 10.0;
                }
            }
        }
    }

    /// Effects other systems ask about.
    pub(super) fn pub_mult(&self) -> f64 {
        if self.law("pub_curfew") { 0.6 } else { 1.0 }
    }
    pub(super) fn tax_mult(&self) -> f64 {
        (if self.law("tax_cut") { 0.6 } else { 1.0 }) * if self.law("tax_rise") { 1.5 } else { 1.0 }
    }
    pub(super) fn profit_tax(&self) -> f64 {
        if self.law("profit_tax") { 0.15 } else { 0.0 }
    }
    pub(super) fn rent_share(&self) -> f64 {
        if self.law("rent_cap") { 0.33 } else { 0.5 }
    }
    /// A grant for a newly founded company, if the law provides one.
    pub(super) fn startup_grant(&mut self) -> f64 {
        if self.law("business_grants") && self.civic.treasury > 3000.0 {
            self.book("startup grants", -600.0);
            600.0
        } else {
            0.0
        }
    }

    /// Once a day.
    pub(super) fn politics_day(&mut self) {
        self.parties_day();
        // No council yet, or fewer than half its seats filled (deaths, or the chamber was enlarged): the town
        // elects a full council again. A small town can't fill all the seats, so "half" means half of the
        // seats its party members could actually take; otherwise it would vote again every single day.
        let council = &self.civic.politics.council;
        let could_sit = self
            .civic
            .politics
            .party_of
            .keys()
            .filter(|id| self.agents.get(id).is_some_and(|a| a.alive()) && !self.in_jail(**id) && (council.contains(id) || !self.is_official(**id)))
            .count();
        let need = could_sit.min(SEATS).div_ceil(2).max(1);
        if could_sit > 0 && self.civic.politics.council.len() < need && self.civic.mayor.is_some() {
            self.elect_council();
        }
        self.civic.politics.council.retain(|c| self.agents.get(c).map(|a| a.alive()).unwrap_or(false));
        let today = self.day_number();
        if self.weekday() == 0 && self.civic.politics.last_session != today {
            self.civic.politics.last_session = today;
            self.council_session();
        }
        self.people_day();
        self.laws_day();
        self.budget_day();
    }

    pub(super) fn politics_lines(&self, me: AgentId) -> String {
        let mut s = String::new();
        match self.civic.politics.budget_alert {
            1 => s += &format!("Town Hall's money is running low (${:.0} left).\n", self.civic.treasury),
            2 => s += &format!("Eden is in a budget crisis (${:.0} left); new taxes are being debated.\n", self.civic.treasury),
            3 => s += "Eden is nearly broke and Town Hall has cut its services.\n",
            _ => {}
        }
        if let Some(p) = self.party_of(me) {
            s += &format!("You belong to the {p}.\n");
        }
        if self.civic.politics.speaker == Some(me) {
            s += "You are Speaker of the Eden Council.\n";
        } else if self.civic.politics.council.contains(&me) {
            s += "You sit on the Eden Council.\n";
        }
        if self.civic.mayor.is_some() && self.civic.mayor != Some(me) {
            let o = self.opinion_of_mayor(me);
            if o < 0.45 {
                s += "You are fed up with the mayor.\n";
            } else if o > 0.7 {
                s += "You like the mayor.\n";
            }
        }
        if let Some(p) = self.party_of(me) {
            for l in self.civic.politics.laws.keys() {
                let st = self.stance(p, l);
                if st != 0.0 {
                    s += &format!("The {} is law; you {} it.\n", law_title(l), if st > 0.0 { "support" } else { "resent" });
                }
            }
        }
        s
    }

    pub fn politics_json(&self) -> serde_json::Value {
        let nm = |id: AgentId| self.name(id);
        let p = &self.civic.politics;
        json!({
            "parties": p.parties.iter().filter(|x| x.dissolved.is_none()).map(|x| json!({
                "name": x.name, "platform": self.focus_label(&x.focus), "focus": x.focus, "slogan": x.slogan,
                "members": self.party_members(&x.name).len(), "leader": self.party_leader(&x.name).map(nm),
                "seats": p.council.iter().filter(|c| self.party_of(**c) == Some(x.name.as_str())).count(),
                "founder": x.founder.map(nm), "founded": x.founded, "split_from": x.split_from, "why": x.why,
            })).collect::<Vec<_>>(),
            "former_parties": p.parties.iter().filter(|x| x.dissolved.is_some()).map(|x| json!({"name": x.name, "founder": x.founder.map(nm), "founded": x.founded, "dissolved": x.dissolved})).collect::<Vec<_>>(),
            "independents": self.agents.values().filter(|a| a.alive() && a.is_adult() && self.party_of(a.id).is_none()).count(),
            "seats": SEATS, "council": p.council.iter().map(|c| json!({"name": nm(*c), "party": self.party_of(*c), "speaker": p.speaker == Some(*c)})).collect::<Vec<_>>(),
            "laws": p.laws.iter().map(|(k, y)| json!({"law": law_title(k), "since": y, "effect": LAWS.iter().find(|l| l.0 == k).map(|l| l.2)})).collect::<Vec<_>>(),
            "motions": p.motions.iter().rev().take(15).map(|m| json!({"year": m.year, "what": m.what, "title": m.what.split_once(':').map(|(_, l)| law_title(l)).unwrap_or("no confidence"), "proposer": nm(m.proposer), "yes": m.yes.len(), "no": m.no.len(), "passed": m.passed, "vetoed": m.vetoed})).collect::<Vec<_>>(),
            "protests": p.protests.iter().rev().take(10).map(|x| json!({"year": x.year, "organiser": nm(x.organiser), "cause": x.cause, "turnout": x.turnout, "rowdy": x.rowdy})).collect::<Vec<_>>(),
            "acting_mayor": p.acting_mayor,
            "budget": json!({"spending": self.books(30).1.into_iter().take(4).collect::<Vec<_>>(), "income": self.books(30).0.into_iter().take(3).collect::<Vec<_>>(), "treasury": self.civic.treasury, "trend_30d": self.treasury_trend(), "runway_days": self.runway_days(), "stress": self.fiscal_stress(), "mayor_blame": self.mayor_blame(), "alert": p.budget_alert, "debt": self.town_debt(), "treasury_at_start_of_term": p.start_treasury, "treasury_lost": self.treasury_lost(), "terms_served": self.terms_served(), "record_badness": self.record_badness(), "term_limit": TERM_LIMIT, "barred": p.barred.iter().filter(|x| *x.1 > self.year).map(|x| self.name(*x.0)).collect::<Vec<_>>(), "alliance": p.alliance.as_ref().map(|(j, ps)| json!({"candidate": self.name(*j), "parties": ps})), "loan": self.bank.town_loan.as_ref().map(|l| json!({"balance": l.balance, "rate": l.rate, "daily": l.daily_payment, "since": l.taken, "borrowed": l.borrowed}))}),
            "approval": self.civic.approval,
            "unhappy": self.agents.values().filter(|a| a.alive() && a.is_adult() && self.civic.mayor != Some(a.id) && self.opinion_of_mayor(a.id) < 0.45).count(),
        })
    }

    pub fn politics_of(&self, id: AgentId) -> serde_json::Value {
        json!({
            "party": self.party_of(id),
            "councillor": self.civic.politics.council.contains(&id),
            "speaker": self.civic.politics.speaker == Some(id),
            "opinion_of_mayor": if self.civic.mayor.is_some() && self.civic.mayor != Some(id) && self.agents.get(&id).map(|a| a.is_adult()).unwrap_or(false) { Some(self.opinion_of_mayor(id)) } else { None },
        })
    }
}
