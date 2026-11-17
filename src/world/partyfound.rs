//! New parties: any adult with a following can found one.
//!
//! Eden starts with four parties. After that, a resident may set up a new
//! party when no existing party speaks for them, or when they've fallen
//! out with their own party (its record in office, being passed over for
//! leader, a cause it ignores). They need $500 to register at Town Hall and
//! at least two friends willing to join on day one. The new party has a
//! cause (one of the platforms a mayor can run on), a name, a slogan and
//! its own stance on each law. Friends of the founder are drawn to it.
//!
//! A founded party that falls below two members for three months is
//! wound up, and its last members sit as independents. All rule-based.

use super::*;
use serde_json::json;

/// Fee for registering a party at Town Hall.
const REGISTRATION: f64 = 500.0;
/// At most this many parties at once.
const MAX_PARTIES: usize = 7;
/// Years between one founding (or failed try) and the next.
const FOUNDING_GAP: f64 = 1.0;
/// Friends who must sign up on day one.
const FOUNDING_FRIENDS: usize = 2;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Party {
    pub name: String,
    /// Its cause: "business", "parks", "festivals", "science", "health" or "low_taxes".
    pub focus: String,
    pub slogan: String,
    /// Who founded it (None for the four Eden started with).
    #[serde(default)]
    pub founder: Option<AgentId>,
    #[serde(default)]
    pub founded: f64,
    /// The party the founder left to start this one.
    #[serde(default)]
    pub split_from: Option<String>,
    /// Why it was founded, in a few words.
    #[serde(default)]
    pub why: String,
    /// Its stance on each law, where it differs from its cause's usual line.
    #[serde(default)]
    pub stances: BTreeMap<String, f64>,
    /// Days in a row it has had fewer than two members.
    #[serde(default)]
    pub thin_days: u32,
    #[serde(default)]
    pub dissolved: Option<f64>,
}

/// Stances for the causes the four founding parties don't cover.
pub(super) fn new_focus_stance(focus: &str, law: &str) -> f64 {
    match (focus, law) {
        ("health", "child_benefit" | "profit_tax") => 1.0,
        ("health", "pub_curfew") => 0.5,
        ("health", "tax_cut") => -1.0,
        ("low_taxes", "tax_cut") => 1.0,
        ("low_taxes", "tax_rise" | "profit_tax") => -1.0,
        ("low_taxes", "child_benefit" | "business_grants") => -0.5,
        _ => 0.0,
    }
}

/// Words for naming a party after its cause.
fn names_for(focus: &str) -> &'static [&'static str] {
    match focus {
        "business" => &["Traders' Alliance", "Free Enterprise Party", "Shopkeepers' League", "Enterprise League"],
        "parks" => &["Common Ground Alliance", "Fair Shares Party", "Eden Greens", "Neighbours' Union"],
        "festivals" => &["Open Doors Party", "Bright Streets Party", "Young Eden Movement", "Carnival Party"],
        "science" => &["Future Eden Party", "Reason Party", "New Horizons Party", "Lamplighters"],
        "health" => &["Care First Party", "Health for All", "Eden Wellbeing Party", "Mending Hands"],
        "low_taxes" => &["Taxpayers' Union", "Lean Purse Party", "Thrift League", "Honest Ledger Party"],
        _ => &["People's Party"],
    }
}

fn slogan_for(focus: &str) -> &'static [&'static str] {
    match focus {
        "business" => &["\"Let Eden trade and Eden thrives.\"", "\"Every shop a success story.\""],
        "parks" => &["\"Nobody left behind.\"", "\"A fair share for every street.\""],
        "festivals" => &["\"A town that sings together stays together.\"", "\"More life in the streets!\""],
        "science" => &["\"Ideas today, a better Eden tomorrow.\"", "\"Trust the evidence.\""],
        "health" => &["\"No one in Eden goes without care.\"", "\"A healthy town is a happy town.\""],
        "low_taxes" => &["\"Your money, your choice.\"", "\"Every dollar Town Hall spends is yours.\""],
        _ => &["\"A better Eden.\""],
    }
}

const FOCUSES: [&str; 6] = ["business", "parks", "festivals", "science", "health", "low_taxes"];

impl World {
    /// The four parties Eden started with, written into the world the first time.
    pub(super) fn seed_parties(&mut self) {
        if !self.civic.politics.parties.is_empty() {
            return;
        }
        for (name, focus, slogan) in super::politics::PARTIES {
            self.civic.politics.parties.push(Party { name: name.into(), focus: focus.into(), slogan: slogan.into(), founder: None, founded: 0.0, split_from: None, why: String::new(), stances: BTreeMap::new(), thin_days: 0, dissolved: None });
        }
    }

    pub fn party(&self, name: &str) -> Option<&Party> {
        self.civic.politics.parties.iter().find(|p| p.name == name)
    }

    /// Names of the parties standing today.
    pub(super) fn party_names(&self) -> Vec<String> {
        if self.civic.politics.parties.is_empty() {
            return super::politics::PARTIES.iter().map(|p| p.0.to_string()).collect();
        }
        self.civic.politics.parties.iter().filter(|p| p.dissolved.is_none()).map(|p| p.name.clone()).collect()
    }

    /// How a party feels about a law: its own line if it has one, else its cause's.
    pub fn stance(&self, party: &str, law: &str) -> f64 {
        match self.party(party) {
            Some(p) => p.stances.get(law).copied().unwrap_or_else(|| super::politics::focus_stance(&p.focus, law)),
            // Before the parties are written in, the founding four by name.
            None => super::politics::PARTIES.iter().find(|x| x.0 == party).map(|x| super::politics::focus_stance(x.1, law)).unwrap_or(0.0),
        }
    }

    pub(super) fn focus_label(&self, focus: &str) -> &'static str {
        super::civic::policy_label(focus)
    }

    /// Fit for the causes only founded parties take up.
    pub(super) fn new_focus_fit(&self, a: &Agent, focus: &str) -> f64 {
        let t = &a.traits;
        match focus {
            // The unwell, the old, and those who care for others.
            "health" => 0.5 * t.agreeableness as f64 + if a.health < 0.6 { 0.3 } else { 0.0 } + if a.age_years > 55.0 { 0.15 } else { 0.0 } + if a.children.is_empty() { 0.0 } else { 0.05 },
            // The careful and the comfortable.
            "low_taxes" => 0.5 * t.conscientiousness as f64 + (a.money.max(0.0) / 30_000.0).min(0.35) + if a.business.is_some() { 0.1 } else { 0.0 },
            _ => 0.0,
        }
    }

    /// Now and then, someone with a following founds a party of their own.
    pub(super) fn found_party_day(&mut self) {
        let live = self.party_names();
        if live.len() >= MAX_PARTIES || self.year - self.civic.politics.last_party_try < FOUNDING_GAP || !chance(0.01) {
            return;
        }
        let mayor = self.civic.mayor;
        let ruling = mayor.and_then(|m| self.party_of(m)).map(String::from);
        let bad = self.record_badness();
        // Who wants to: (id, cause, grievance, the party they'd leave, score).
        let mut keen: Vec<(AgentId, &'static str, String, Option<String>, f64)> = Vec::new();
        for a in self.agents.values() {
            if !a.alive() || !a.is_adult() || a.age_years < 21.0 || self.in_jail(a.id) || self.is_judge(a.id) || self.civic.police.contains(&a.id) || mayor == Some(a.id) {
                continue;
            }
            if self.wealth_of(a.id) < REGISTRATION * 3.0 {
                continue;
            }
            // What they care about most.
            let (focus, fit) = FOCUSES.iter().map(|f| (*f, self.focus_fit(a, f))).max_by(|x, y| x.1.total_cmp(&y.1)).unwrap();
            if fit < 0.5 {
                continue;
            }
            let mine = self.party_of(a.id).map(String::from);
            let served = live.iter().any(|p| self.party(p).is_some_and(|x| x.focus == focus));
            let (why, gain) = match &mine {
                // Nobody speaks for them.
                None if !served => (format!("no party in Eden stands for {}", self.focus_label(focus)), 0.6),
                None => {
                    let best = live.iter().map(|p| self.party_fit(a, p)).fold(f64::MIN, f64::max);
                    if best >= 0.45 {
                        continue;
                    }
                    ("none of Eden's parties feels like home".to_string(), 0.35)
                }
                // Founders stand by the party they made.
                Some(p) if self.party(p).is_some_and(|x| x.founder == Some(a.id)) => continue,
                Some(p) => {
                    let leader = self.party_leader(p) == Some(a.id);
                    let pfocus = self.party(p).map(|x| x.focus.clone()).unwrap_or_default();
                    if ruling.as_deref() == Some(p.as_str()) && bad > 0.3 && !leader {
                        (format!("the {p} has run the town's books into the ground"), 0.4 + 0.3 * bad.min(1.0))
                    } else if pfocus != focus && fit > self.party_fit(a, p) + 0.25 {
                        (format!("the {p} ignores {}", self.focus_label(focus)), 0.4)
                    } else if !leader && a.mood < 0.35 && self.political_pull(a.id) > self.party_leader(p).map(|l| self.political_pull(l)).unwrap_or(9.0) * 0.9 {
                        (format!("they were passed over to lead the {p}"), 0.35)
                    } else {
                        continue;
                    }
                }
            };
            let ambitious = if a.backstory.to_lowercase().contains("ambitious") { 0.4 } else { 0.0 };
            let score = gain + 0.4 * self.political_pull(a.id) + ambitious + 0.3 * a.traits.openness as f64 + rf(0.0, 0.4) as f64;
            keen.push((a.id, focus, why, mine, score));
        }
        let Some((founder, focus, why, left, _)) = keen.into_iter().max_by(|x, y| x.4.total_cmp(&y.4)) else { return };
        self.civic.politics.last_party_try = self.year;
        // Friends willing to sign up on day one.
        let a = &self.agents[&founder];
        let mut friends: Vec<(AgentId, f64)> = self
            .agents
            .values()
            .filter(|b| b.id != founder && b.alive() && b.is_adult() && !self.is_judge(b.id) && mayor != Some(b.id))
            .filter_map(|b| {
                let aff = self.rels.get(&key(founder, b.id)).map(|r| r.affinity as f64).unwrap_or(0.0);
                let pull = aff + 0.5 * self.focus_fit(b, focus) - if self.party_of(b.id).is_some() { 0.25 } else { 0.0 };
                (aff > 0.35 && pull > 0.6).then_some((b.id, pull))
            })
            .collect();
        friends.sort_by(|x, y| y.1.total_cmp(&x.1));
        friends.truncate(6);
        let n = a.name.clone();
        let th = self.town_hall();
        if friends.len() < FOUNDING_FRIENDS {
            self.log("party_failed", founder, None, Some(th), format!("{n} wanted to start a new party — {why} — but couldn't find enough friends to sign up."), json!({"focus": focus}));
            if let Some(x) = self.agents.get_mut(&founder) {
                x.remember(format!("I tried to start a party because {why}, but too few friends would join."));
            }
            return;
        }
        // A name: a rival to a party with the same cause takes a fresh name;
        // the founder's surname if every stock name is taken.
        let taken: Vec<String> = self.civic.politics.parties.iter().map(|p| p.name.clone()).collect();
        let surname = n.split(' ').nth(1).unwrap_or("Eden").to_string();
        let mut options: Vec<String> = names_for(focus).iter().map(|s| s.to_string()).filter(|s| !taken.contains(s)).collect();
        if options.is_empty() {
            options = [format!("{surname} Movement"), format!("New Eden Party ({surname})")].into_iter().filter(|s| !taken.contains(s)).collect();
        }
        let Some(name) = options.get(rand::random_range(0..options.len().max(1))).cloned() else { return };
        let slogans = slogan_for(focus);
        let slogan = slogans[rand::random_range(0..slogans.len())].to_string();
        // A breakaway keeps most of its old party's line on the laws.
        let mut stances: BTreeMap<String, f64> = BTreeMap::new();
        if let Some(old) = left.as_ref().and_then(|p| self.party(p)) {
            if old.focus != focus {
                for (law, _, _) in super::politics::LAWS {
                    let mix = 0.4 * self.stance(&old.name, law) + 0.6 * super::politics::focus_stance(focus, law);
                    stances.insert(law.to_string(), (mix * 2.0).round() / 2.0);
                }
            }
        }
        // Register and sign up.
        let paid = self.pay_from(founder, REGISTRATION);
        self.book("party registrations", paid);
        let year = self.year;
        self.civic.politics.parties.push(Party { name: name.clone(), focus: focus.into(), slogan: slogan.clone(), founder: Some(founder), founded: year, split_from: left.clone(), why: why.clone(), stances, thin_days: 0, dissolved: None });
        self.civic.politics.party_of.insert(founder, name.clone());
        let mut joined = vec![];
        for (f, _) in &friends {
            self.civic.politics.party_of.insert(*f, name.clone());
            joined.push(self.name(*f));
            if let Some(x) = self.agents.get_mut(f) {
                x.remember(format!("I helped {n} found the {name}."));
            }
            self.feel(*f, "hopeful");
        }
        if let Some(x) = self.agents.get_mut(&founder) {
            x.remember(format!("I founded the {name}, because {why}."));
        }
        self.feel(founder, "excited");
        let from = left.as_ref().map(|p| format!(" quit the {p} and")).unwrap_or_default();
        let text = format!(
            "{n}{from} founded a new party, the {name}, because {why}. It stands for {}: {slogan} {} signed up on the first day.",
            self.focus_label(focus),
            joined.join(", ")
        );
        self.log("party_founded", founder, None, Some(th), text, json!({"party": name, "focus": focus, "split_from": left, "members": joined.len() + 1}));
    }

    /// A founded party with fewer than two members for three months is wound up.
    pub(super) fn dissolve_parties_day(&mut self) {
        let th = self.town_hall();
        for i in 0..self.civic.politics.parties.len() {
            let p = self.civic.politics.parties[i].clone();
            if p.dissolved.is_some() || p.founder.is_none() {
                continue;
            }
            let members = self.party_members(&p.name);
            if members.len() >= 2 {
                self.civic.politics.parties[i].thin_days = 0;
                continue;
            }
            let thin = { let x = &mut self.civic.politics.parties[i]; x.thin_days += 1; x.thin_days };
            if thin < 90 {
                continue;
            }
            self.civic.politics.parties[i].dissolved = Some(self.year);
            for m in &members {
                self.civic.politics.party_of.remove(m);
                if let Some(x) = self.agents.get_mut(m) {
                    x.remember(format!("The {} was wound up; I'm an independent now.", p.name));
                }
            }
            let founder = p.founder.unwrap();
            let fname = self.name(founder);
            self.log("party_dissolved", founder, None, Some(th), format!("The {} has been wound up — {fname}'s party never found its following.", p.name), json!({"party": p.name}));
        }
    }
}
