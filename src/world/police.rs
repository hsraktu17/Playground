//! Eden Police. Town Hall pays a small force out of the treasury: a chief and
//! a couple of officers, fewer when money is tight. Patrols put off would-be
//! thieves and catch more of them in the act; thefts nobody saw become open
//! cases the police investigate, and a solved case goes to court.

use super::*;
use serde_json::json;

/// What an officer is paid each day from the treasury.
const OFFICER_PAY: f64 = 5.0;
const CHIEF_PAY: f64 = 8.0;
/// Officers on the force.
const FORCE: usize = 6;
/// Unsolved cases go cold after this many years.
const COLD: f64 = 120.0 / 365.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenTheft {
    pub thief: AgentId,
    pub victim: AgentId,
    pub amount: f64,
    pub year: f64,
}

/// Officers on the pub beat.
pub const PUB_PATROL: usize = 2;

impl World {
    pub fn on_pub_patrol(&self, id: AgentId) -> bool {
        self.civic.pub_patrol.contains(&id) && !self.in_jail(id)
    }

    /// Patrol officers at the pub right now.
    pub(super) fn pub_officers(&self) -> Vec<AgentId> {
        let pub_ = self.place_of(PlaceKind::Pub);
        self.civic.pub_patrol.iter().copied().filter(|p| self.agents.get(p).map(|a| a.alive() && a.location == pub_).unwrap_or(false)).collect()
    }


    /// Officers on duty today (not in jail, alive).
    fn on_duty(&self) -> usize {
        self.civic.police.iter().filter(|p| self.agents.get(p).map(|a| a.alive()).unwrap_or(false) && !self.in_jail(**p)).count()
    }

    /// How much patrols put thieves off, 0..0.6.
    pub(super) fn police_deterrence(&self) -> f64 {
        (0.1 * self.on_duty() as f64).min(0.6)
    }

    /// Chance a theft is caught in the act.
    pub(super) fn catch_chance(&self) -> f64 {
        (0.4 + 0.07 * self.on_duty() as f64).min(0.85)
    }

    /// A theft no one saw: the police open a case.
    pub(super) fn report_theft(&mut self, thief: AgentId, victim: AgentId, amount: f64) {
        self.civic.open_thefts.push(OpenTheft { thief, victim, amount, year: self.year });
    }

    /// A career officer hired from outside town: steady, fair-minded, full-time.
    fn hire_officer(&mut self, chief: bool) -> AgentId {
        let age = rf(24.0, 45.0) as f64;
        let req = SpawnRequest { age: Some(age), backstory: Some(if chief { "A veteran police chief who came to Eden to build its first force." } else { "A career police officer who moved to Eden for the job." }.into()), ..Default::default() };
        let id = self.spawn_unchecked(GOD_ID, req);
        let court = self.police_station();
        if let Some(a) = self.agents.get_mut(&id) {
            a.traits.conscientiousness = a.traits.conscientiousness.max(0.75);
            a.traits.agreeableness = a.traits.agreeableness.max(0.6);
            a.karma = 0.3;
            a.money = 400.0;
            a.workplace = Some(court);
            a.project = None;
            a.job_rank = if chief { career::TOP_RANK } else { 1 };
            a.remember(if chief { "I am Eden's chief of police. Keep the town safe and treat people fairly." } else { "I am an officer of the Eden Police. It's a full-time job and I take it seriously." });
        }
        self.feel(id, "proud");
        id
    }

    pub(super) fn police_day(&mut self) {
        self.ensure_named(super::court::STATION, PlaceKind::Office, "Eden Police Station opens on Market Street: the town's officers now work from their own station.");
        self.ensure_named(super::court::JAIL, PlaceKind::Office, "Eden Jail is built behind the police station: prisoners leave the courthouse cells for proper cells, with meals and a doctor's visit.");
        let court = self.police_station();
        // Two officers (never the chief) are posted to the pub full-time.
        let pub_ = self.place_of(PlaceKind::Pub);
        self.civic.pub_patrol.retain(|p| self.civic.police.iter().skip(1).any(|x| x == p));
        let mut new_beat = Vec::new();
        for p in self.civic.police.iter().skip(1) {
            if self.civic.pub_patrol.len() >= PUB_PATROL {
                break;
            }
            if !self.civic.pub_patrol.contains(p) {
                self.civic.pub_patrol.push(*p);
                new_beat.push(*p);
            }
        }
        for p in self.civic.police.clone() {
            let beat = self.civic.pub_patrol.contains(&p);
            if let Some(a) = self.agents.get_mut(&p) {
                a.workplace = Some(if beat { pub_ } else { court });
            }
        }
        if !new_beat.is_empty() && self.civic.police_founded {
            let names = new_beat.iter().map(|p| self.name(*p)).collect::<Vec<_>>().join(" and ");
            self.log("police_patrol", new_beat[0], None, Some(pub_), format!("{names} {} now posted to The Crooked Pint full-time, from late morning until the last drinker goes home.", if new_beat.len() == 1 { "is" } else { "are" }), json!({}));
        }
        let by = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        // The dead and the jailed leave the force.
        let gone: Vec<AgentId> = self
            .civic
            .police
            .iter()
            .copied()
            .filter(|p| !self.agents.get(p).map(|a| a.alive()).unwrap_or(false) || self.in_jail(*p) || self.civic.convictions.get(p).copied().unwrap_or(0) > 0)
            .collect();
        for p in gone {
            self.civic.police.retain(|x| *x != p);
            if let Some(a) = self.agents.get_mut(&p).filter(|a| a.alive()) {
                a.workplace = None;
                let n = a.name.clone();
                self.log("police_dismissed", p, None, Some(court), format!("{n} was dismissed from the Eden Police."), json!({}));
            }
        }
        // A full-time force of six, hired from outside town.
        let founding = !self.civic.police_founded;
        while self.civic.police.len() < FORCE {
            let chief = self.civic.police.is_empty();
            let r = self.hire_officer(chief);
            self.civic.police.push(r);
            if !founding {
                let rn = self.name(r);
                let role = if chief { "chief of police" } else { "a police officer" };
                self.log("police_hired", r, self.civic.mayor, Some(court), format!("{by} hired {rn} from outside town as {role}."), json!({"chief": chief}));
            }
        }
        if founding {
            self.civic.police_founded = true;
            let names: Vec<String> = self.civic.police.iter().map(|p| self.name(*p)).collect();
            self.log("police_founded", GOD_ID, self.civic.mayor, Some(court), format!("{by} founds the Eden Police: six full-time officers hired from outside town, working from Eden Police Station — Chief {} with {}.", names[0], names[1..].join(", ")), json!({"officers": names}));
        }
        // Pay the force.
        let pay: Vec<(AgentId, f64)> = self.civic.police.iter().enumerate().map(|(i, p)| (*p, if i == 0 { CHIEF_PAY } else { OFFICER_PAY })).collect();
        for (p, amt) in pay {
            self.book("police wages", -amt);
            if let Some(a) = self.agents.get_mut(&p) {
                a.earn("wages", amt);
            }
        }
        // Investigate open thefts.
        let duty = self.on_duty() as f64;
        let chief_wit = self.civic.police.first().and_then(|c| self.agents.get(c)).map(|a| 0.5 + a.traits.conscientiousness as f64).unwrap_or(0.5);
        let cases = std::mem::take(&mut self.civic.open_thefts);
        let mut keep = Vec::new();
        for c in cases {
            let alive = |w: &World, id: AgentId| w.agents.get(&id).map(|a| a.alive()).unwrap_or(false);
            if !alive(self, c.thief) || !alive(self, c.victim) {
                continue;
            }
            if self.year - c.year > COLD {
                let vn = self.name(c.victim);
                if duty > 0.0 {
                    self.log("cold_case", c.victim, None, Some(court), format!("The police gave up on the theft of ${:.0} from {vn} — the case went cold.", c.amount), json!({}));
                }
                continue;
            }
            if duty > 0.0 && chance(0.03 * duty * chief_wit) {
                let officer = self.civic.police[rand::random_range(0..self.civic.police.len())];
                let (on, tn, vn) = (self.name(officer), self.name(c.thief), self.name(c.victim));
                let back = c.amount.min(self.agents[&c.thief].money.max(0.0));
                self.agents.get_mut(&c.thief).unwrap().money -= back;
                self.agents.get_mut(&c.victim).unwrap().earn("court awards", back);
                self.log("police_solved", officer, Some(c.thief), Some(court), format!("Officer {on} tracked down {tn} for stealing ${:.0} from {vn}; ${back:.0} was recovered and the case goes to court.", c.amount), json!({"amount": c.amount, "recovered": back}));
                self.karma(officer, 0.03);
                self.feel(c.victim, "grateful");
                self.feel(c.thief, "ashamed");
                self.grudge(c.victim, c.thief, 0.5, "stealing from me");
                self.file_case_pub("theft", Some(c.victim), c.thief, c.amount, 0.8);
                continue;
            }
            keep.push(c);
        }
        self.civic.open_thefts = keep;
    }

    pub fn police_json(&self) -> serde_json::Value {
        json!({
            "officers": self.civic.police.iter().enumerate().map(|(i, p)| json!({"name": self.name(*p), "role": if i == 0 { "chief" } else { "officer" }, "pay": if i == 0 { CHIEF_PAY } else { OFFICER_PAY }})).collect::<Vec<_>>(),
            "on_duty": self.on_duty(), "pub_patrol": self.civic.pub_patrol.iter().map(|p| self.name(*p)).collect::<Vec<_>>(),
            "deterrence": self.police_deterrence(),
            "catch_chance": self.catch_chance(),
            "open_cases": self.civic.open_thefts.iter().map(|c| json!({"victim": self.name(c.victim), "amount": c.amount, "since": c.year})).collect::<Vec<_>>(),
        })
    }
}
