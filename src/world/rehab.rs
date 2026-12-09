//! Eden Recovery Centre: help for people with a drinking problem. Town Hall
//! keeps count of nights someone gets drunk and the fights that follow. Heavy
//! drinkers may check themselves in, especially when life is going badly or
//! they have a family to think of; the court sends repeat brawlers there after
//! jail. A stay lasts four weeks, paid by Town Hall. Those who finish leave
//! sober and drink far less; some relapse, and some walk out early.

use super::*;
use serde_json::json;

pub const RECOVERY: &str = "Eden Recovery Centre";
/// Length of the programme, in days.
const PROGRAMME: f64 = 28.0;
/// What a day in the centre costs the treasury.
const DAILY_COST: f64 = 6.0;
/// Problem drinking: this many drunk nights in 60 days, or this many fights in 90.
const DRUNK_NIGHTS: usize = 6;
const FIGHTS: usize = 2;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Stay {
    pub since: f64,
    pub until: f64,
    pub ordered: bool,
}

impl World {
    pub fn recovery_centre(&self) -> Option<u32> {
        self.places.iter().find(|p| p.name == RECOVERY).map(|p| p.id)
    }

    pub fn in_rehab(&self, id: AgentId) -> bool {
        self.civic.rehab.contains_key(&id)
    }

    pub fn is_sober(&self, id: AgentId) -> bool {
        self.civic.sober.contains_key(&id)
    }

    fn drunk_nights(&self, id: AgentId) -> usize {
        let today = self.day_number();
        self.civic.drink_log.get(&id).map(|v| v.iter().filter(|d| today - **d <= 60).count()).unwrap_or(0)
    }

    fn fights(&self, id: AgentId) -> usize {
        let today = self.day_number();
        self.civic.fight_log.get(&id).map(|v| v.iter().filter(|d| today - **d <= 90).count()).unwrap_or(0)
    }

    pub fn problem_drinker(&self, id: AgentId) -> bool {
        self.drunk_nights(id) >= DRUNK_NIGHTS || self.fights(id) >= FIGHTS
    }

    /// Called from the pub when someone gets drunk; a sober person who drinks has relapsed.
    pub(super) fn note_drunk(&mut self, id: AgentId) {
        let today = self.day_number();
        let v = self.civic.drink_log.entry(id).or_default();
        v.push(today);
        v.retain(|d| today - *d <= 90);
        if let Some(since) = self.civic.sober.remove(&id) {
            self.civic.sober_marked.remove(&id);
            let n = self.name(id);
            let days = ((self.year - since) * 365.0).round();
            let pub_ = self.place_of(PlaceKind::Pub);
            self.log("relapse", id, None, Some(pub_), format!("{n} started drinking again after {days:.0} days sober."), json!({"days": days}));
            self.feel(id, "ashamed");
            if let Some(a) = self.agents.get_mut(&id) {
                a.remember(format!("I drank again after {days:.0} days sober. I let myself down."));
            }
        }
    }

    pub(super) fn note_fight(&mut self, id: AgentId) {
        let today = self.day_number();
        let v = self.civic.fight_log.entry(id).or_default();
        v.push(today);
        v.retain(|d| today - *d <= 120);
    }

    /// The court sends a drinker convicted of assault to rehab once they're out of jail.
    /// After a violent conviction: the court sends a problem drinker, or any
    /// repeat offender (3+ convictions) who hasn't stayed sober, to rehab.
    pub(super) fn order_rehab(&mut self, id: AgentId) {
        let repeat = self.civic.convictions.get(&id).copied().unwrap_or(0) >= 3;
        let sober_now = self.civic.sober.contains_key(&id) && !self.problem_drinker(id);
        if (self.problem_drinker(id) || (repeat && !sober_now)) && !self.in_rehab(id) {
            self.civic.rehab_orders.insert(id);
        }
    }

    fn admit(&mut self, id: AgentId, ordered: bool) {
        let Some(place) = self.recovery_centre() else { return };
        let n = self.name(id);
        let (nights, fights) = (self.drunk_nights(id), self.fights(id));
        let year = self.year;
        self.civic.rehab.insert(id, Stay { since: year, until: year + PROGRAMME / 365.0, ordered });
        self.civic.rehab_orders.remove(&id);
        *self.civic.rehab_stays.entry(id).or_default() += 1;
        let pl = |k: usize, w: &str| if k == 1 { format!("1 {w}") } else { format!("{k} {w}s") };
        let priors = self.civic.convictions.get(&id).copied().unwrap_or(0) as usize;
        let why = match (nights, fights) {
            _ if ordered && priors >= 3 => format!("{} for drunken violence", pl(priors, "conviction")),
            (0, 0) => format!("{} for drunken violence", pl(priors, "conviction")),
            (n, 0) => format!("{} in two months", pl(n, "drunk night")),
            (0, f) => pl(f, "pub fight"),
            (n, f) => format!("{} and {}", pl(n, "drunk night"), pl(f, "pub fight")),
        };
        let how = if ordered { format!("was sent by the court to {RECOVERY}") } else { format!("checked into {RECOVERY}") };
        self.log("rehab_admitted", id, None, Some(place), format!("{n} {how} for a four-week programme after {why}."), json!({"ordered": ordered, "nights": nights, "fights": fights}));
        if let Some(a) = self.agents.get_mut(&id) {
            a.location = place;
            a.remember(if ordered { "The court sent me to rehab. Maybe it's time." } else { "I checked myself into rehab. I want to stop drinking." });
        }
        self.feel(id, if ordered { "anxious" } else { "hopeful" });
    }

    pub(super) fn rehab_day(&mut self) {
        if self.ensure_named(RECOVERY, PlaceKind::Office, "Eden Recovery Centre opens beside the hospital: a four-week programme for people who want to stop drinking, paid for by Town Hall.") {
            return;
        }
        let Some(place) = self.recovery_centre() else { return };
        // One-time catch-up: repeat violent offenders convicted before rehab existed.
        if !self.civic.rehab_backfilled {
            self.civic.rehab_backfilled = true;
            let ids: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && !self.civic.police.contains(&a.id)).map(|a| a.id).collect();
            for id in ids {
                if self.civic.rehab_stays.get(&id).copied().unwrap_or(0) == 0 {
                    self.order_rehab(id);
                }
            }
        }
        // Court orders take effect once the prisoner is out.
        for id in self.civic.rehab_orders.clone() {
            let ok = self.agents.get(&id).map(|a| a.alive()).unwrap_or(false);
            if !ok {
                self.civic.rehab_orders.remove(&id);
            } else if !self.in_jail(id) {
                self.admit(id, true);
            }
        }
        // Volunteers: heavy drinkers who decide to get help.
        let drinkers: Vec<AgentId> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && !self.in_jail(a.id) && !self.civic.rehab.contains_key(&a.id) && !self.civic.sober.contains_key(&a.id))
            .map(|a| a.id)
            .collect();
        for id in drinkers {
            if !self.problem_drinker(id) {
                continue;
            }
            let a = &self.agents[&id];
            let low = if a.mood < 0.4 { 0.3 } else { 0.0 };
            let family = if a.spouse.is_some() || !a.children.is_empty() { 0.25 } else { 0.0 };
            let will = 0.2 + 0.6 * a.traits.conscientiousness as f64 + low + family;
            if chance(0.012 * will) {
                self.admit(id, false);
            }
        }
        // The programme: daily cost, walking out, finishing.
        for (id, st) in self.civic.rehab.clone() {
            let alive = self.agents.get(&id).map(|a| a.alive()).unwrap_or(false);
            if !alive {
                self.civic.rehab.remove(&id);
                continue;
            }
            if self.in_jail(id) {
                // The programme waits until they're out.
                if let Some(s) = self.civic.rehab.get_mut(&id) {
                    s.until += 1.0 / 365.0;
                }
                continue;
            }
            self.book("rehab centre", -DAILY_COST);
            let n = self.name(id);
            let consc = self.agents[&id].traits.conscientiousness as f64;
            if !st.ordered && chance(0.012 * (1.1 - consc)) {
                self.civic.rehab.remove(&id);
                let days = ((self.year - st.since) * 365.0).round();
                self.log("rehab_left", id, None, Some(place), format!("{n} walked out of {RECOVERY} after {days:.0} days."), json!({"days": days}));
                self.feel(id, "frustrated");
                continue;
            }
            if self.year >= st.until {
                self.civic.rehab.remove(&id);
                self.civic.sober.insert(id, self.year);
                self.civic.drink_log.remove(&id);
                self.civic.fight_log.remove(&id);
                self.karma(id, 0.05);
                if let Some(a) = self.agents.get_mut(&id) {
                    a.mood = lift(a.mood, 0.15);
                    a.health = (a.health + 0.1).min(1.0);
                    a.remember("I finished rehab. One day at a time.");
                }
                self.feel(id, "proud");
                self.log("rehab_completed", id, None, Some(place), format!("{n} completed the programme at {RECOVERY} and left sober."), json!({}));
            }
        }
        // Milestones.
        for (id, since) in self.civic.sober.clone() {
            if !self.agents.get(&id).map(|a| a.alive()).unwrap_or(false) {
                self.civic.sober.remove(&id);
                continue;
            }
            let days = ((self.year - since) * 365.0).floor() as i64;
            if days == 365 && self.civic.sober_marked.insert(id) {
                let n = self.name(id);
                self.log("sober_year", id, None, Some(place), format!("{n} marked one year sober."), json!({}));
                self.feel(id, "proud");
            }
        }
    }

    pub(super) fn rehab_lines(&self, me: AgentId) -> String {
        if let Some(s) = self.civic.rehab.get(&me) {
            format!("You are in {RECOVERY} for another {:.0} days, getting sober.\n", (s.until - self.year) * 365.0)
        } else if let Some(since) = self.civic.sober.get(&me) {
            format!("You have been sober for {:.0} days since rehab. You avoid drinking.\n", (self.year - since) * 365.0)
        } else if self.problem_drinker(me) {
            "You have been drinking too much lately.\n".to_string()
        } else {
            String::new()
        }
    }

    pub fn rehab_json(&self) -> serde_json::Value {
        json!({
            "patients": self.civic.rehab.iter().map(|(k, s)| json!({"name": self.name(*k), "since": s.since, "until": s.until, "court_ordered": s.ordered})).collect::<Vec<_>>(),
            "sober": self.civic.sober.iter().map(|(k, y)| json!({"name": self.name(*k), "since": y})).collect::<Vec<_>>(),
            "awaiting_court_order": self.civic.rehab_orders.iter().map(|k| self.name(*k)).collect::<Vec<_>>(),
            "problem_drinkers": self.agents.values().filter(|a| a.alive() && self.problem_drinker(a.id) && !self.in_rehab(a.id)).map(|a| json!({"name": a.name, "drunk_nights_60d": self.drunk_nights(a.id), "fights_90d": self.fights(a.id)})).collect::<Vec<_>>(),
            "daily_cost": DAILY_COST,
        })
    }
}
