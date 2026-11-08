//! Children when parents split up (married or not). Town Hall decides custody
//! the way a family court would, and gender plays no part: it weighs each
//! parent's bond with the children, the steadiness of the home they can offer,
//! how caring and dependable they are, their karma and health, and, from age
//! 12, what the children themselves want. Close calls between parents who can
//! still talk become joint custody. The children live with the main carer;
//! the other parent sees them on weekends and pays child support, and the
//! payments are chased like alimony. It all ends when the child grows up.

use super::*;
use serde_json::json;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Custody {
    pub child: AgentId,
    /// Who the child mainly lives with.
    pub primary: AgentId,
    pub other: AgentId,
    pub joint: bool,
    pub since: f64,
    /// Who pays child support to the primary carer, and how much a day.
    #[serde(default)]
    pub payer: Option<AgentId>,
    #[serde(default)]
    pub support: f64,
    #[serde(default)]
    pub paid: f64,
    #[serde(default)]
    pub arrears: f64,
    #[serde(default)]
    pub missed: u32,
}

/// Share of the payer's yearly earnings paid per child (falls off for more children).
const SUPPORT_SHARE: [f64; 3] = [0.08, 0.06, 0.04];

impl World {
    fn shared_minors(&self, a: AgentId, b: AgentId) -> Vec<AgentId> {
        self.agents
            .values()
            .filter(|c| c.alive() && !c.is_adult() && c.parents.contains(&a) && c.parents.contains(&b))
            .map(|c| c.id)
            .collect()
    }

    /// How well this parent can care for these children, and what tips it.
    fn parent_score(&self, p: AgentId, other: AgentId, kids: &[AgentId]) -> (f64, [(f64, &'static str); 4]) {
        let Some(a) = self.agents.get(&p) else { return (-1.0, [(0.0, ""); 4]) };
        let n = kids.len().max(1) as f64;
        let bond = kids.iter().map(|k| self.rels.get(&key(p, *k)).map(|r| r.affinity as f64).unwrap_or(0.5)).sum::<f64>() / n;
        // Children 12 and up have a say.
        let voice = kids
            .iter()
            .filter(|k| self.agents.get(k).map(|c| c.age_years >= 12.0).unwrap_or(false))
            .map(|k| {
                let to = |x| self.rels.get(&key(x, *k)).map(|r| r.affinity as f64).unwrap_or(0.5);
                to(p) - to(other)
            })
            .sum::<f64>()
            / n;
        let stable = (self.earning_power(p) / 40000.0).min(1.0);
        let care = 0.5 * a.traits.agreeableness as f64 + 0.5 * a.traits.conscientiousness as f64;
        let mut s = 0.35 * bond + 0.2 * voice + 0.2 * stable + 0.2 * care + 0.15 * a.karma as f64 + 0.1 * a.health as f64;
        if self.in_crisis(p) {
            s -= 0.15;
        }
        if a.age_years > 65.0 {
            s -= 0.2;
        }
        (s, [(0.35 * bond + 0.2 * voice, "the children are closest to"), (0.2 * stable, "can give them the steadier home"), (0.2 * care, "is the more dependable carer"), (0.15 * a.karma as f64, "has the better record")])
    }

    /// Called whenever a couple with children under 18 splits up.
    pub(super) fn settle_custody(&mut self, a: AgentId, b: AgentId) {
        self.settle_custody_for(a, b, None);
    }

    /// A baby born to parents who have already split: a ruling for that child only.
    pub(super) fn custody_for_newborn(&mut self, mom: AgentId, dad: AgentId, baby: AgentId) {
        let together = self.rels.get(&key(mom, dad)).map(|r| matches!(r.bond, Bond::Dating | Bond::Engaged | Bond::Married)).unwrap_or(false);
        if mom != dad && !together {
            self.settle_custody_for(mom, dad, Some(baby));
        }
    }

    fn settle_custody_for(&mut self, a: AgentId, b: AgentId, only: Option<AgentId>) {
        let kids: Vec<AgentId> = self.shared_minors(a, b).into_iter().filter(|k| only.map(|o| o == *k).unwrap_or(true)).collect();
        if kids.is_empty() {
            return;
        }
        let (sa, fa) = self.parent_score(a, b, &kids);
        let (sb, fb) = self.parent_score(b, a, &kids);
        let (primary, other, why) = {
            let (p, o, fp, fo) = if sa >= sb { (a, b, fa, fb) } else { (b, a, fb, fa) };
            let why = fp.iter().zip(fo.iter()).max_by(|x, y| (x.0 .0 - x.1 .0).total_cmp(&(y.0 .0 - y.1 .0))).map(|x| x.0 .1).unwrap_or("");
            (p, o, why)
        };
        let civil = self.rels.get(&key(a, b)).map(|r| r.affinity > -0.5).unwrap_or(true);
        let joint = (sa - sb).abs() < 0.12 && civil;
        // Support: from the other parent, or in joint custody from the higher earner if the gap is real.
        let (ep, eo) = (self.earning_power(primary), self.earning_power(other));
        let (payer, base) = if !joint {
            (Some(other), eo)
        } else if eo > ep * 1.25 {
            (Some(other), eo - ep)
        } else {
            (None, 0.0)
        };
        let share: f64 = SUPPORT_SHARE.iter().take(kids.len()).sum::<f64>() + 0.04 * kids.len().saturating_sub(3) as f64;
        let total = if payer.is_some() { (share * base / 365.0).max(3.0 * kids.len() as f64).round() } else { 0.0 };
        let per_kid = total / kids.len() as f64;
        // The children move in with the main carer; a parent sharing that home moves out.
        let home = self.agents[&primary].home;
        if self.agents[&other].home == home {
            let homes: Vec<u32> = self.places.iter().filter(|p| p.kind == PlaceKind::Home && p.id != home).map(|p| p.id).collect();
            if !homes.is_empty() {
                let h = pick(&homes);
                if let Some(x) = self.agents.get_mut(&other) {
                    x.home = h;
                }
            }
        }
        let (np, no) = (self.name(primary), self.name(other));
        let kid_names: Vec<String> = kids.iter().map(|k| self.name(*k).split(' ').next().unwrap_or("").to_string()).collect();
        let list = match kid_names.len() {
            1 => kid_names[0].clone(),
            _ => format!("{} and {}", kid_names[..kid_names.len() - 1].join(", "), kid_names.last().unwrap()),
        };
        for k in &kids {
            self.civic.custody.retain(|c| c.child != *k);
            self.civic.custody.push(Custody { child: *k, primary, other, joint, since: self.year, payer, support: per_kid, paid: 0.0, arrears: 0.0, missed: 0 });
            if let Some(c) = self.agents.get_mut(k) {
                c.home = home;
                c.mood = (c.mood - 0.3).max(0.0);
                c.remember(if joint { format!("My parents split up. I live mostly with {np}, and {no} and I still share lots of time.") } else { format!("My parents split up. I live with {np} now and see {no} on weekends.") });
            }
            self.feel(*k, "sad");
        }
        let th = self.courthouse();
        let money = match payer {
            Some(p) => format!(" {} will pay ${total:.0} a day in child support.", self.name(p)),
            None => " Neither pays child support — they earn about the same.".into(),
        };
        let text = if joint {
            format!("{np} and {no} will share custody of {list}, who will live mainly with {np}.{money}")
        } else {
            format!("{} gave {np} custody of {list} — {np} {why}. {no} will see them on weekends.{money}", self.court_voice())
        };
        self.log("custody", primary, Some(other), Some(th), text, json!({"children": kids, "joint": joint, "support": total, "scores": [sa, sb]}));
        if let Some(x) = self.agents.get_mut(&primary) {
            x.remember(format!("{list} will live with me after the split."));
        }
        if let Some(x) = self.agents.get_mut(&other) {
            x.remember(if joint { format!("{np} and I share custody of {list}.") } else { format!("{list} live with {np} now; I see them on weekends.") });
        }
        if !joint {
            self.feel(other, "heartbroken");
        }
        self.persist_civic();
    }

    /// Once a day: support payments, weekend visits, and growing up.
    pub(super) fn custody_day(&mut self) {
        // Couples who split before custody existed get a ruling once.
        if !self.civic.custody_seeded {
            self.civic.custody_seeded = true;
            let exes: Vec<(AgentId, AgentId)> = self.rels.values().filter(|r| r.bond == Bond::Ex).map(|r| (r.a, r.b)).collect();
            for (a, b) in exes {
                let both = [a, b].iter().all(|x| self.agents.get(x).map(|g| g.alive()).unwrap_or(false));
                let pending = self.shared_minors(a, b).into_iter().any(|k| !self.civic.custody.iter().any(|c| c.child == k));
                if both && pending {
                    self.settle_custody(a, b);
                }
            }
        }
        if self.civic.custody.is_empty() {
            return;
        }
        let th = self.courthouse();
        let weekend = self.is_weekend();
        let orders = self.civic.custody.clone();
        let mut keep = Vec::new();
        for mut c in orders {
            let alive = |w: &World, id: AgentId| w.agents.get(&id).map(|a| a.alive()).unwrap_or(false);
            let kn = self.name(c.child);
            if !alive(self, c.child) {
                continue;
            }
            if self.agents[&c.child].is_adult() {
                let end = c.payer.map(|p| format!(" Child support from {} ends.", self.name(p))).unwrap_or_default();
                self.log("custody_ended", c.child, Some(c.primary), Some(th), format!("{kn} is grown up now.{end}"), json!({"paid": c.paid}));
                continue;
            }
            if !alive(self, c.primary) {
                if !alive(self, c.other) {
                    continue;
                }
                std::mem::swap(&mut c.primary, &mut c.other);
                c.joint = false;
                c.payer = None;
                c.support = 0.0;
                let home = self.agents[&c.primary].home;
                if let Some(k) = self.agents.get_mut(&c.child) {
                    k.home = home;
                }
                let pn = self.name(c.primary);
                self.log("custody_change", c.primary, Some(c.child), Some(th), format!("{kn} has gone to live with {pn}."), json!({}));
            } else if c.payer.is_some_and(|p| !alive(self, p)) {
                c.payer = None;
                c.support = 0.0;
            }
            if let Some(p) = c.payer {
                let due = c.support + c.arrears.min(c.support * 2.0);
                let cash = self.agents[&p].money;
                let paid = if cash >= due + 10.0 {
                    self.agents.get_mut(&p).unwrap().money -= due;
                    due
                } else if self.savings_of(p) >= due {
                    *self.bank.deposits.get_mut(&p).unwrap() -= due;
                    due
                } else {
                    let part = (cash - 10.0).max(0.0);
                    self.agents.get_mut(&p).unwrap().money -= part;
                    part
                };
                if let Some(r) = self.agents.get_mut(&c.primary) {
                    r.earn("child support", paid);
                }
                c.paid += paid;
                c.arrears = (c.arrears + c.support - paid).max(0.0);
                if paid + 1e-6 < c.support {
                    c.missed += 1;
                    if c.missed % 30 == 0 {
                        let (pn, rn) = (self.name(p), self.name(c.primary));
                        self.log("support_missed", p, Some(c.primary), Some(th), format!("{pn} is behind on child support for {kn} — ${:.0} owed to {rn}.", c.arrears), json!({"arrears": c.arrears}));
                        self.karma(p, -0.04);
                        self.grudge(c.primary, p, 0.15, "unpaid child support");
                        self.feel(c.primary, "angry");
                    }
                } else if c.arrears <= 0.0 {
                    c.missed = 0;
                }
            }
            // Weekend time with the other parent.
            if weekend && alive(self, c.other) && chance(if c.joint { 0.5 } else { 0.3 }) {
                {
                    let r = self.rel(c.other, c.child);
                    r.affinity = (r.affinity + 0.02).min(1.0);
                }
                for x in [c.other, c.child] {
                    if let Some(a) = self.agents.get_mut(&x) {
                        a.mood = lift(a.mood, 0.05);
                    }
                }
                if chance(0.08) {
                    let on = self.name(c.other);
                    let what = pick(&["went to the park", "had pancakes and watched the lake", "kicked a ball around at the sports ground", "built a fort in the living room", "fed the ducks"]);
                    let home = self.agents[&c.other].home;
                    self.log("weekend_visit", c.other, Some(c.child), Some(home), format!("{kn} spent the weekend with {on} — they {what}."), json!({}));
                }
            }
            keep.push(c);
        }
        self.civic.custody = keep;
    }

    pub(super) fn custody_lines(&self, me: AgentId) -> String {
        let mut s = String::new();
        for c in &self.civic.custody {
            let kn = self.name(c.child);
            if c.primary == me {
                s += &format!("{kn} lives with you since the split{}.\n", if c.joint { " (you share custody)" } else { "" });
            } else if c.other == me {
                s += &format!("{kn} lives with {}; you see them {}.\n", self.name(c.primary), if c.joint { "often (shared custody)" } else { "on weekends" });
            } else if c.child == me {
                s += &format!("Your parents split up. You live with {} and see {} {}.\n", self.name(c.primary), self.name(c.other), if c.joint { "a lot" } else { "on weekends" });
            }
            if c.payer == Some(me) {
                s += &format!("You pay ${:.0} a day in child support for {kn}{}.\n", c.support, if c.arrears > 0.0 { format!(" and are ${:.0} behind", c.arrears) } else { String::new() });
            }
        }
        s
    }

    pub fn custody_of(&self, id: AgentId) -> Vec<serde_json::Value> {
        self.civic
            .custody
            .iter()
            .filter(|c| c.child == id || c.primary == id || c.other == id)
            .map(|c| {
                json!({"child": self.name(c.child), "lives_with": self.name(c.primary), "other_parent": self.name(c.other), "joint": c.joint,
                       "support": c.support, "payer": c.payer.map(|p| self.name(p)), "arrears": c.arrears, "paid": c.paid,
                       "role": if c.child == id { "child" } else if c.primary == id { "carer" } else { "visits" }})
            })
            .collect()
    }
}
