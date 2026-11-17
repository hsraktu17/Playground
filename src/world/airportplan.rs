//! How an airport comes to Eden. Three ways:
//! - Town Hall decides the town needs one and builds it from the treasury
//!   (selling airport bonds to residents if it's short);
//! - a well-off resident thinks of it on their own (see `market_need`);
//! - a founder who can't pay for it alone raises the money from backers —
//!   friends, investors who flew in, Eden's other well-off people — who each
//!   own a share of it in return. Backing works for any big build.

use super::ventures::{vplan, Stage, VentureKind};
use super::*;
use serde_json::json;

/// Town Hall never spends its treasury below this on a build.
pub(super) const TOWN_RESERVE: f64 = 150_000.0;
/// Builds this costly can be backed by several people.
pub(super) const BIG_BUILD: f64 = 400_000.0;
/// Eden needs this many people before anyone thinks it needs an airport.
pub(super) const AIRPORT_POP: f64 = 150.0;
/// Backers together never own more than this.
const BACKERS_MAX: f64 = 0.7;

impl World {
    /// An airport built or being built (not given up or merged away).
    pub(super) fn any_airport(&self) -> bool {
        self.civic.ventures.list.iter().any(|v| v.kind == VentureKind::Airport && v.stage != Stage::Abandoned)
    }

    /// Town Hall's airport while it's still being built.
    pub(super) fn town_airport_building(&self) -> Option<usize> {
        self.civic.ventures.list.iter().position(|v| v.kind == VentureKind::Airport && v.stage == Stage::Building && v.owner == GOD_ID)
    }

    /// Monthly: the council talks about building an airport.
    pub(super) fn town_airport_day(&mut self) {
        let month = (self.year * 12.0).floor() as i64;
        if month <= self.civic.ventures.last_airport_council {
            return;
        }
        // The first month after this arrives, the council only puts it on the agenda.
        let first = self.civic.ventures.last_airport_council == 0;
        self.civic.ventures.last_airport_council = month;
        if first {
            return;
        }
        if self.any_airport() || self.austerity() {
            return;
        }
        let pop = self.agents.values().filter(|a| a.alive()).count() as f64;
        if pop < AIRPORT_POP {
            return;
        }
        // Someone in town is already planning one: the council waits to see.
        let vs = &self.civic.ventures;
        if vs.ideas.iter().any(|i| i.kind == VentureKind::Airport) || vs.waiting.iter().any(|w| w.kind == VentureKind::Airport) {
            return;
        }
        // The bigger Eden gets, and the more outsiders want to fly in, the
        // louder the call for an airport; the growth plan wants one too.
        let investors = vs.investors.len().min(5) as f64;
        let plan = if self.civic.growth_plan.active { 0.03 } else { 0.0 };
        let odds = 0.02 + (pop - AIRPORT_POP) / 6000.0 + 0.005 * investors + plan;
        if !chance(odds.min(0.12)) {
            return;
        }
        let mayor_id = self.civic.mayor.unwrap_or(GOD_ID);
        let mayor = self.civic.mayor.map(|m| format!("Mayor {}", self.name(m))).unwrap_or_else(|| "Town Hall".into());
        let th = Some(self.town_hall());
        let (plots, cost, days) = vplan(VentureKind::Airport, &None);
        let treasury = self.civic.treasury;
        if treasury < cost * 0.35 + TOWN_RESERVE {
            self.log("airport_considered", mayor_id, None, th, format!("{mayor} raised the idea of a town airport — Eden has {pop:.0} people and no way to fly in or out — but the council agreed the treasury (${treasury:.0}) can't stretch to ${cost:.0} yet."), json!({"treasury": treasury, "cost": cost}));
            return;
        }
        if self.land_free() < plots {
            self.log("airport_considered", mayor_id, None, th, format!("{mayor} wants Eden to build an airport, but there aren't {plots} free plots left in town for the runway."), json!({"free": self.land_free()}));
            return;
        }
        let before = self.civic.ventures.list.len();
        self.start_venture(GOD_ID, VentureKind::Airport, None, None);
        if self.civic.ventures.list.len() == before {
            return;
        }
        let i = before;
        let name = self.civic.ventures.list[i].name.clone();
        let place = self.civic.ventures.list[i].place;
        let short = treasury < cost + TOWN_RESERVE;
        let text = format!(
            "{mayor} and the council voted to build {name}: Eden has {pop:.0} people and no way to fly in or out. Town Hall will pay the ${cost:.0} from the treasury over about {days:.0} days{}.",
            if short { ", and sell airport bonds to residents to cover the rest" } else { "" }
        );
        self.log("airport_decided", mayor_id, None, place.or(th), text, json!({"venture": self.civic.ventures.list[i].id, "cost": cost, "treasury": treasury}));
        if let Some(m) = self.civic.mayor {
            if let Some(a) = self.agents.get_mut(&m) {
                a.remember(format!("The council voted to build {name} while I was mayor."));
            }
            self.feel(m, "proud");
        }
        if short {
            let _ = self.issue_airport_bonds();
        }
    }

    /// Who'd put money into someone's big build, and how much: close
    /// friends first, then investors who flew in, then Eden's other
    /// well-off people. Stops once `need` is covered.
    pub(super) fn raise_plan(&self, owner: AgentId, partner: Option<AgentId>, need: f64) -> Vec<(AgentId, f64)> {
        if need <= 0.0 {
            return vec![];
        }
        let Some(o) = self.agents.get(&owner) else { return vec![] };
        // Outgoing, trusted founders talk more people round.
        let pull = 0.6 + 0.4 * o.traits.extraversion as f64;
        let friends: BTreeMap<AgentId, f32> = self.relationships_of(owner).into_iter().collect();
        let investors: Vec<AgentId> = self.civic.ventures.investors.iter().map(|x| x.0).collect();
        let mut pool: Vec<(AgentId, f64, f64)> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.id != owner && Some(a.id) != partner && !self.in_jail(a.id))
            .filter_map(|a| {
                let w = self.wealth_of(a.id);
                if w < 40_000.0 {
                    return None;
                }
                let aff = friends.get(&a.id).copied().unwrap_or(0.0) as f64;
                if aff < -0.2 {
                    return None; // they don't get on
                }
                let inv = investors.contains(&a.id);
                // How much of their wealth they'd risk on it.
                let frac = if inv { 0.4 } else if aff > 0.5 { 0.35 } else { 0.15 + 0.1 * a.traits.openness as f64 } * pull;
                let rank = aff.max(0.0) * 2.0 + if inv { 1.5 } else { 0.0 } + w.ln() / 20.0;
                Some((a.id, (w * frac).min(500_000.0), rank))
            })
            .collect();
        pool.sort_by(|a, b| b.2.total_cmp(&a.2));
        let mut out = vec![];
        let mut got = 0.0;
        for (id, amt, _) in pool.into_iter().take(20) {
            if got >= need {
                break;
            }
            let amt = ((amt.min(need - got)) / 1000.0).round() * 1000.0;
            if amt < 5_000.0 {
                continue;
            }
            out.push((id, amt));
            got += amt;
        }
        out
    }

    /// Right after breaking ground: a founder short of money for a big build
    /// raises it from backers, who pay in now and own a share in return.
    pub(super) fn raise_backers(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        if v.owner == GOD_ID || v.cost < BIG_BUILD || !v.backers.is_empty() {
            return;
        }
        let own = self.wealth_of(v.owner);
        let partner_in = v.partner.map(|p| self.wealth_of(p) * 0.6).unwrap_or(0.0);
        let gap = v.cost - v.spent - own * 0.9 - partner_in;
        if gap <= 0.0 {
            return;
        }
        let plan = self.raise_plan(v.owner, v.partner, gap * 1.05);
        let n = self.name(v.owner);
        let mut paid_in: Vec<(AgentId, f64)> = vec![];
        for (id, amt) in plan {
            let paid = self.pay_from(id, amt);
            if paid < 1_000.0 {
                if let Some(a) = self.agents.get_mut(&id) {
                    a.money += paid;
                }
                continue;
            }
            paid_in.push((id, paid));
            if let Some(a) = self.agents.get_mut(&id) {
                a.remember(format!("I put ${paid:.0} into {n}'s {} — I own a share of it now.", v.name));
            }
            self.feel(id, "hopeful");
        }
        let pot: f64 = paid_in.iter().map(|p| p.1).sum();
        if pot <= 0.0 {
            return;
        }
        // Shares follow the money, but the founder keeps at least a tenth.
        let together = (pot / v.cost).min(BACKERS_MAX).min((0.9 - v.partner_share).max(0.0));
        let backers: BTreeMap<AgentId, f64> = paid_in.iter().map(|(id, p)| (*id, together * p / pot)).collect();
        {
            let vm = &mut self.civic.ventures.list[i];
            vm.backers = backers;
            vm.pot += pot;
        }
        paid_in.sort_by(|a, b| b.1.total_cmp(&a.1));
        let mut names: Vec<String> = paid_in.iter().take(6).map(|(id, p)| format!("{} (${:.0}k)", self.name(*id), p / 1000.0)).collect();
        if paid_in.len() > 6 {
            names.push(format!("{} more", paid_in.len() - 6));
        }
        let text = format!(
            "{n} couldn't pay for {} alone, so they went round Eden raising money: {} backers put in ${pot:.0} between them — {}. Together they own {:.0}% of it.",
            v.name,
            paid_in.len(),
            names.join(", "),
            together * 100.0
        );
        self.log("venture_backed", v.owner, paid_in.first().map(|p| p.0), v.place, text, json!({"venture": v.id, "raised": pot, "backers": paid_in.len(), "share": together}));
        self.site_note(i, format!("{} backers put in ${pot:.0}.", paid_in.len()));
        if let Some(a) = self.agents.get_mut(&v.owner) {
            a.remember(format!("I raised ${pot:.0} from {} backers to build {}.", paid_in.len(), v.name));
        }
    }

    /// Pays each backer their share of a venture's profits (to their heirs
    /// if they've died). Returns what was paid out.
    pub(super) fn pay_backers(&mut self, i: usize, amount: f64) -> f64 {
        let backers = self.civic.ventures.list[i].backers.clone();
        let mut given = 0.0;
        for (id, share) in backers {
            let part = amount * share;
            if part <= 0.0 {
                continue;
            }
            if self.agents.get(&id).map(|a| a.alive()).unwrap_or(false) {
                if let Some(a) = self.agents.get_mut(&id) {
                    a.earn("ventures", part);
                }
                given += part;
            } else {
                let heirs = self.heirs_of(id);
                if self.pay_heirs(&heirs, part, "ventures") {
                    given += part;
                }
            }
        }
        given
    }
}
