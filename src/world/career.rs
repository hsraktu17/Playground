//! Careers. Good work banks merit; enough merit earns a promotion up the
//! five ranks of a job (each pays 15% more). Someone already at the top of
//! their job who keeps excelling grows their mind instead:
//! low -> medium -> high capability, then haiku -> sonnet -> opus (starting
//! again at low). Opus stays rare: that last step needs twice the merit and
//! good karma.

use super::*;
use serde_json::json;

pub const TOP_RANK: u8 = 4;

pub fn rank_title(place_name: &str, kind: Option<PlaceKind>, rank: u8) -> &'static str {
    let r = rank.min(TOP_RANK) as usize;
    let titles: [&str; 5] = if place_name.contains("School") {
        ["Teaching Assistant", "Teacher", "Senior Teacher", "Deputy Head", "Headteacher"]
    } else {
        match kind {
            Some(PlaceKind::Hospital) => ["Orderly", "Nurse", "Doctor", "Senior Doctor", "Chief of Medicine"],
            Some(PlaceKind::ResearchLab) => ["Lab Assistant", "Researcher", "Senior Researcher", "Principal Scientist", "Lab Director"],
            Some(PlaceKind::Office) => ["Clerk", "Officer", "Manager", "Senior Manager", "Director"],
            Some(PlaceKind::Workshop) => ["Apprentice", "Craftsman", "Journeyman", "Master", "Foreman"],
            Some(PlaceKind::Supermarket) => ["Shelf Stacker", "Cashier", "Supervisor", "Assistant Manager", "Store Manager"],
            Some(PlaceKind::Cafe) => ["Barista", "Head Barista", "Cook", "Shift Lead", "Cafe Manager"],
            Some(PlaceKind::Bank) => ["Teller", "Senior Teller", "Loan Officer", "Branch Manager", "Bank Director"],
            Some(PlaceKind::Restaurant) => ["Dishwasher", "Line Cook", "Sous Chef", "Head Chef", "Executive Chef"],
            Some(PlaceKind::Pub) => ["Glass Collector", "Bartender", "Head Bartender", "Assistant Landlord", "Landlord"],
            _ => ["Worker", "Senior Worker", "Lead", "Manager", "Head"],
        }
    };
    titles[r]
}

pub fn rank_pay_mult(rank: u8) -> f64 {
    1.0 + 0.15 * rank.min(TOP_RANK) as f64
}

/// Merit needed for the next step from `rank` (or for a mind upgrade at the top).
fn merit_needed(rank: u8) -> f32 {
    30.0 * (rank as f32 + 1.0)
}

impl World {
    pub fn job_title(&self, id: AgentId) -> Option<String> {
        let a = self.agents.get(&id)?;
        if let Some(b) = a.business.and_then(|b| self.businesses.get(&b)) {
            return Some(format!("Founder of {}", b.name));
        }
        if self.civic.mayor == Some(id) {
            return Some("Mayor of Eden".into());
        }
        if self.civic.judge == Some(id) {
            return Some("Chief Justice of Eden".into());
        }
        if self.civic.associates.contains(&id) {
            return Some("Judge of Eden".into());
        }
        if let Some(t) = self.venture_title(id) {
            return Some(t);
        }
        let w = a.workplace?;
        let p = self.places.get(w as usize)?;
        if self.civic.leases.get(&w).map(|l| l.tenant) == Some(id) {
            return Some(format!("Runs {} (rented)", p.name));
        }
        if self.owner_of(w) == Some(id) {
            return Some(format!("Owner of {}", p.name));
        }
        if self.civic.clerk == Some(id) && p.kind == PlaceKind::Office && p.name.contains("Town Hall") {
            return Some("Town Clerk".into());
        }
        Some(format!("{} at {}", rank_title(&p.name, Some(p.kind), a.job_rank), p.name))
    }

    /// One working stretch: bank merit from how well this being works.
    pub(super) fn work_merit(&mut self, id: AgentId, dd: f32) {
        let Some(a) = self.agents.get(&id) else { return };
        let perf = 0.4 * a.traits.conscientiousness + 0.2 * a.energy + 0.15 * a.mood + 0.15 * (a.tier.smarts() + a.capability.bonus()) + 0.1 * a.karma + 0.2 * self.job_talent(id);
        let gain = perf.max(0.0) * dd * rf(0.5, 1.5);
        self.add_merit(id, gain);
    }

    pub(super) fn add_merit(&mut self, id: AgentId, gain: f32) {
        let Some(a) = self.agents.get_mut(&id) else { return };
        if !a.alive() || !a.is_adult() {
            return;
        }
        a.merit += gain;
        let need = if a.job_rank >= TOP_RANK { self.mind_merit_needed(id) } else { merit_needed(a.job_rank) };
        if self.agents[&id].merit >= need {
            self.agents.get_mut(&id).unwrap().merit -= need;
            if self.agents[&id].job_rank < TOP_RANK.min(self.rank_cap(id)) && self.agents[&id].business.is_none() {
                self.promote(id);
            } else {
                self.grow_mind(id);
            }
        }
    }

    fn mind_merit_needed(&self, id: AgentId) -> f32 {
        let a = &self.agents[&id];
        let base = 200.0;
        if a.tier == Tier::Sonnet && a.capability == Capability::High { base * 2.0 } else { base }
    }

    fn promote(&mut self, id: AgentId) {
        let (name, rank, place) = {
            let a = self.agents.get_mut(&id).unwrap();
            a.job_rank += 1;
            a.promotions += 1;
            (a.name.clone(), a.job_rank, a.workplace)
        };
        let (pname, kind) = place.and_then(|p| self.places.get(p as usize)).map(|p| (p.name.clone(), Some(p.kind))).unwrap_or_default();
        // At a venture with its own ladder (a tech company, the airport), use it.
        let vt = self.venture_title(id).and_then(|t| t.rsplit_once(" at ").map(|x| x.0.to_string()));
        let title: String = vt.unwrap_or_else(|| rank_title(&pname, kind, rank).to_string());
        if let Some(a) = self.agents.get_mut(&id) {
            a.remember(format!("I was promoted to {title} at {pname}."));
            a.mood = lift(a.mood, 0.2);
        }
        let top = if rank == TOP_RANK { " — the top of the ladder" } else { "" };
        self.log("promotion", id, None, place, format!("{name} was promoted to {title} at {pname}{top}!"), json!({"rank": rank, "title": title}));
    }

    /// Past the top of the job: the mind itself grows.
    fn grow_mind(&mut self, id: AgentId) {
        let a = &self.agents[&id];
        let (from_t, from_c) = (a.tier, a.capability);
        let (to_t, to_c) = match (from_t, from_c) {
            (t, Capability::Low) => (t, Capability::Medium),
            (t, Capability::Medium) => (t, Capability::High),
            (Tier::Haiku, Capability::High) => (Tier::Sonnet, Capability::Low),
            (Tier::Sonnet, Capability::High) if a.karma >= 0.0 => (Tier::Opus, Capability::Low),
            _ => {
                // Already as high as a mind goes (or karma holds them back).
                let n = a.name.clone();
                self.log("mastery", id, None, a.workplace, format!("{n} is a master of their craft; their mind can grow no further."), json!({}));
                return;
            }
        };
        let name = a.name.clone();
        {
            let a = self.agents.get_mut(&id).unwrap();
            a.tier = to_t;
            a.capability = to_c;
            a.mood = lift(a.mood, 0.3);
            a.remember(format!("My mind grew: {from_t} {from_c} → {to_t} {to_c}."));
        }
        self.feel(id, "proud");
        let kind = if to_t != from_t { "ascension" } else { "mind_growth" };
        self.log(kind, id, None, None, format!("{name}'s mind grew from {from_t} ({from_c}) to {to_t} ({to_c})."), json!({"from_tier": from_t, "from_cap": from_c, "to_tier": to_t, "to_cap": to_c}));
        if to_t == Tier::Opus {
            self.log("omen", GOD_ID, Some(id), None, format!("A rare light shines: {name} has become an Opus mind."), json!({}));
        }
    }

    /// 0..1: how content someone is with their job — does it use their gifts,
    /// does it pay, are they rising, how is life going.
    pub fn job_satisfaction(&self, id: AgentId) -> Option<f32> {
        let a = self.agents.get(&id)?;
        let w = a.workplace?;
        let kind = self.places.get(w as usize).map(|p| p.kind);
        let pay = (crate::world::job_pay(kind, a) * rank_pay_mult(a.job_rank) * self.teacher_pay_mult(id)) as f32;
        let fit = self.job_talent(id);
        let best = a.talents.values().copied().fold(0.0f32, f32::max);
        Some((0.35 * (fit / best.max(0.1)).min(1.0) + 0.25 * (pay / 200.0).min(1.0) + 0.2 * a.mood + 0.2 * a.job_rank as f32 / TOP_RANK as f32).clamp(0.0, 1.0))
    }

    /// The workplace that best suits someone's strongest talent.
    fn dream_job(&self, id: AgentId) -> Option<u32> {
        let a = self.agents.get(&id)?;
        let mut ts: Vec<(&String, &f32)> = a.talents.iter().collect();
        ts.sort_by(|x, y| y.1.partial_cmp(x.1).unwrap());
        for (t, _) in ts {
            let kind = match t.as_str() {
                "healing" => PlaceKind::Hospital,
                "science" if !self.lab_full() => PlaceKind::ResearchLab,
                "carpentry" => PlaceKind::Workshop,
                "selling" => PlaceKind::Supermarket,
                "cooking" => PlaceKind::Cafe,
                "music" | "comedy" => PlaceKind::Pub,
                "storytelling" | "painting" => PlaceKind::Office,
                _ => continue,
            };
            let p = if kind == PlaceKind::Office {
                self.places.iter().find(|p| p.name.contains("School")).map(|p| p.id)
            } else if kind == PlaceKind::Workshop {
                // Carpenters go to the town's Old Mill, not into someone else's company.
                self.old_mill()
            } else {
                Some(self.place_of(kind))
            };
            if let Some(p) = p {
                if Some(p) != a.workplace {
                    return Some(p);
                }
            }
        }
        None
    }

    /// Daily: unhappy workers may quit for a job that fits them better.
    pub(super) fn job_hunt_day(&mut self) {
        let ids: Vec<AgentId> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.business.is_none() && a.project.is_none() && a.workplace.is_some() && a.age_years < 65.0)
            .filter(|a| !self.is_official(a.id) && !self.is_venture_owner(a.id) && self.operator_of(a.workplace.unwrap()) != Some(a.id) && !self.is_company_staff(a.id))
            .map(|a| a.id)
            .collect();
        for id in ids {
            // Teachers stay at the school.
            if self.is_teacher(id) {
                continue;
            }
            let Some(sat) = self.job_satisfaction(id) else { continue };
            if sat > 0.55 || !chance(0.03 * (1.0 - sat as f64)) {
                continue;
            }
            let Some(to) = self.dream_job(id) else { continue };
            let from = self.agents[&id].workplace.unwrap();
            let (fname, tname) = (self.place_name(from), self.place_name(to));
            let n = self.name(id);
            let why = {
                let a = &self.agents[&id];
                let kind = self.places.get(from as usize).map(|p| p.kind);
                if (crate::world::job_pay(kind, a) * rank_pay_mult(a.job_rank)) < 110.0 && chance(0.5) {
                    "the pay was never enough"
                } else if a.job_rank == 0 {
                    "they were going nowhere there"
                } else {
                    "it never used what they're good at"
                }
            };
            // Apply: the employer decides.
            let tkind = self.places.get(to as usize).map(|p| p.kind);
            let fit = {
                let a = &self.agents[&id];
                let k = match tkind {
                    Some(PlaceKind::Hospital) => "healing",
                    Some(PlaceKind::ResearchLab) => "science",
                    Some(PlaceKind::Workshop) => "carpentry",
                    Some(PlaceKind::Supermarket) => "selling",
                    Some(PlaceKind::Cafe) | Some(PlaceKind::Restaurant) => "cooking",
                    Some(PlaceKind::Pub) => "music",
                    _ => "storytelling",
                };
                a.talents.get(k).copied().unwrap_or(0.0) as f64
            };
            let staff = self.agents.values().filter(|x| x.alive() && x.workplace == Some(to)).count();
            let (karma, rank) = (self.agents[&id].karma as f64, self.agents[&id].job_rank as f64);
            let p_accept = (0.15 + 0.55 * fit + 0.15 * karma + 0.05 * rank - if staff >= 10 { 0.2 } else { 0.0 }).clamp(0.05, 0.9);
            let boss = self.agents.values().filter(|x| x.alive() && x.workplace == Some(to) && x.id != id).max_by_key(|x| x.job_rank).map(|x| x.id);
            if !chance(p_accept) {
                let reason = if fit < 0.35 { "not enough experience" } else if staff >= 10 { "no openings right now" } else { "they went with someone else" };
                if let Some(a) = self.agents.get_mut(&id) {
                    a.mood = (a.mood - 0.08).max(0.0);
                    a.remember(format!("I applied to {tname} and was turned down: {reason}."));
                }
                self.log("job_rejected", id, boss, Some(to), format!("{n} applied for a job at {tname} and was turned down — {reason}."), json!({"reason": reason, "p": p_accept}));
                continue;
            }
            let bn = boss.map(|b| self.name(b)).unwrap_or_else(|| "the manager".into());
            self.log("job_offer", id, boss, Some(to), format!("{n} interviewed at {tname} and {bn} offered them the job!"), json!({"p": p_accept}));
            let new_rank = self.agents[&id].job_rank.saturating_sub(2);
            if let Some(a) = self.agents.get_mut(&id) {
                a.workplace = Some(to);
                a.job_rank = new_rank;
                a.merit = 0.0;
                a.mood = lift(a.mood, 0.15);
                a.remember(format!("I quit {fname} and started at {tname}."));
            }
            if self.civic.clerk == Some(id) {
                self.civic.clerk = None;
            }
            self.feel(id, "hopeful");
            let title = self.job_title(id).unwrap_or_default();
            self.log("job_change", id, None, Some(to), format!("{n} quit {fname} — {why} — and started as {title}."), json!({"from": from, "to": to, "satisfaction": sat}));
        }
    }
}
