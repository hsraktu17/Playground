//! Land: Eden's plots fill up as ventures go up. When they're nearly gone,
//! Town Hall opens more on the edge of town (each batch pricier), and anyone
//! who couldn't get land waits on a list and starts building as soon as new
//! plots open. All rule-based, no AI calls.

use super::ventures::{vlabel, vplan, Custom, VentureKind};
use super::*;
use serde::{Deserialize, Serialize};
use serde_json::json;

/// The plots Eden started with.
pub const LAND_PLOTS: u32 = 60;
/// Town Hall opens new land at most this often.
const ANNEX_EVERY: f64 = 0.25;
/// Someone gives up waiting for land after this long.
const WAIT_YEARS: f64 = 2.0;

/// Someone who decided to build but found no land.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Waiting {
    pub owner: AgentId,
    pub kind: VentureKind,
    pub partner: Option<AgentId>,
    pub custom: Option<Custom>,
    pub since: f64,
}

impl World {
    pub fn land_total(&self) -> u32 {
        LAND_PLOTS + self.civic.ventures.extra_plots
    }

    pub fn land_free(&self) -> u32 {
        self.land_total().saturating_sub(self.civic.ventures.plots_sold)
    }

    /// No land for a venture someone decided to build: they join the list.
    pub(super) fn wait_for_land(&mut self, owner: AgentId, kind: VentureKind, partner: Option<AgentId>, custom: Option<Custom>) {
        let label = vlabel(kind, &custom);
        if self.civic.ventures.waiting.iter().any(|w| w.owner == owner && vlabel(w.kind, &w.custom) == label) {
            return;
        }
        let now = self.year;
        self.civic.ventures.waiting.push(Waiting { owner, kind, partner, custom, since: now });
        let n = self.name(owner);
        let place = Some(self.town_hall());
        if let Some(a) = self.agents.get_mut(&owner) {
            a.remember(format!("Town Hall has no land left, so I'm on the waiting list for a plot for {label}."));
        }
        self.log("land_short", owner, partner, place, format!("{n} wanted land for {label}, but Town Hall has no plots left — they're on the waiting list for new land."), json!({"waiting": self.civic.ventures.waiting.len()}));
    }

    /// Once, after an upgrade: people who were refused land before the
    /// waiting list existed get put on it (from Town Hall's record of who
    /// decided to build what).
    fn requeue_refused(&mut self) {
        self.civic.ventures.land_requeued = true;
        let now = self.year;
        let recent: Vec<(f64, String, String)> = self.civic.ventures.decisions.iter().filter(|d| d.3 && now - d.0 < 0.5).map(|d| (d.0, d.1.clone(), d.2.clone())).collect();
        for (year, who, label) in recent {
            let Some(id) = self.agents.values().find(|a| a.alive() && a.name == who).map(|a| a.id) else { continue };
            if self.civic.ventures.list.iter().any(|v| v.owner == id && v.started >= year - 1e-6) {
                continue;
            }
            let family = who.split(' ').nth(1).unwrap_or("Eden").to_string();
            let what = label.trim_start_matches("an ").trim_start_matches("a ").to_string();
            let (kind, custom) = match label.as_str() {
                "a tech company" => (VentureKind::Tech, None),
                "a block of flats" => (VentureKind::Property, None),
                "an airport" => (VentureKind::Airport, None),
                _ => {
                    let mut c = Custom::from_words(&what, &family).unwrap_or_else(|| Custom { what: what.clone(), name: format!("{family} {}", title(&what)), category: "services".into(), size: "medium".into(), budget: None });
                    c.what = what.clone();
                    (VentureKind::Custom, Some(c))
                }
            };
            self.wait_for_land(id, kind, None, custom);
        }
    }

    /// Daily: open new land when it runs low, and hand it to whoever waited longest.
    pub(super) fn land_day(&mut self) {
        if !self.civic.ventures.land_requeued {
            self.requeue_refused();
        }
        let now = self.year;
        // Drop the dead and those who've waited too long.
        let gone: Vec<Waiting> = self.civic.ventures.waiting.iter().filter(|w| now - w.since > WAIT_YEARS || !self.agents.get(&w.owner).map(|a| a.alive()).unwrap_or(false)).cloned().collect();
        self.civic.ventures.waiting.retain(|w| now - w.since <= WAIT_YEARS && self.agents.get(&w.owner).map(|a| a.alive()).unwrap_or(false));
        for w in gone {
            if let Some(a) = self.agents.get_mut(&w.owner).filter(|a| a.alive()) {
                a.remember(format!("I gave up waiting for land for {}.", vlabel(w.kind, &w.custom)));
            }
        }
        // Open new land: when nearly full, or the waiting list needs more than is free.
        let need: u32 = self.civic.ventures.waiting.iter().map(|w| vplan(w.kind, &w.custom).0).sum();
        let free = self.land_free();
        if (free < 4 || need > free) && now - self.civic.ventures.last_annex >= ANNEX_EVERY {
            let pop = self.agents.values().filter(|a| a.alive()).count() as u32;
            let add = (10 + pop / 40).max(need.saturating_sub(free) + 4);
            self.civic.ventures.extra_plots += add;
            self.civic.ventures.last_annex = now;
            let (total, price) = (self.land_total(), self.land_price());
            let waiting = self.civic.ventures.waiting.len();
            let wl = if waiting > 0 { format!(" {waiting} people on the waiting list get first pick.") } else { String::new() };
            self.log("land_opened", GOD_ID, None, Some(self.town_hall()), format!("🏗 Town Hall opened {add} new plots on the edge of Eden (now {total} in all). Land costs ${price:.0} a plot.{wl}"), json!({"added": add, "total": total, "price": price}));
        }
        // Hand out free land, oldest wait first.
        let mut i = 0;
        while i < self.civic.ventures.waiting.len() {
            let w = self.civic.ventures.waiting[i].clone();
            let (plots, cost, _) = vplan(w.kind, &w.custom);
            if plots > self.land_free() {
                i += 1;
                continue;
            }
            // Still able to pay for it? (land plus a start on the build)
            let can = self.wealth_of(w.owner) + w.partner.map(|p| self.wealth_of(p)).unwrap_or(0.0);
            if can < self.land_price() * plots as f64 + cost * 0.3 {
                i += 1;
                continue;
            }
            self.civic.ventures.waiting.remove(i);
            let n = self.name(w.owner);
            let label = vlabel(w.kind, &w.custom);
            let days = ((now - w.since) * 365.0).round();
            if let Some(a) = self.agents.get_mut(&w.owner) {
                a.remember(format!("At last Town Hall had land for me: I'm building {label}."));
            }
            self.log("land_granted", w.owner, w.partner, Some(self.town_hall()), format!("{n} got a plot from Town Hall{} and is starting {label}.", if days >= 1.0 { format!(" after {days:.0} days on the waiting list") } else { String::new() }), json!({"waited_days": days}));
            self.start_venture(w.owner, w.kind, w.partner, w.custom);
        }
    }

    pub(super) fn land_json(&self) -> serde_json::Value {
        let vs = &self.civic.ventures;
        json!({"plots": self.land_total(), "sold": vs.plots_sold, "free": self.land_free(), "added": vs.extra_plots, "price_per_plot": self.land_price(), "town_income": vs.land_income,
               "waiting": vs.waiting.iter().map(|w| json!({"who": self.name(w.owner), "idea": vlabel(w.kind, &w.custom), "since": w.since})).collect::<Vec<_>>()})
    }
}

fn title(s: &str) -> String {
    s.split(' ').map(|w| {
        let mut c = w.chars();
        c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
    }).collect::<Vec<_>>().join(" ")
}
