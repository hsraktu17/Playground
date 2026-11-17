//! Car makers: once Eden is big enough to keep one busy, a well-off resident
//! with an eye for industry dreams up a car factory. They think it over like
//! any other idea (and raise backers if it's beyond them). Once a factory is
//! open, someone opens a showroom to sell its cars, and someone else an engine
//! workshop to supply it. From then on cars.rs runs them. All rule-based.

use super::cars::about_cars;
use super::ventures::{Custom, Stage, VentureKind};
use super::*;

/// Eden needs this many people before anyone thinks a car factory would pay.
const FACTORY_POP: usize = 150;
const FACTORY_COST: f64 = 350_000.0;
const SHOWROOM_COST: f64 = 60_000.0;
const ENGINES_COST: f64 = 120_000.0;

#[derive(Clone, Copy, PartialEq)]
enum Car {
    Factory,
    Showroom,
    Engines,
}

impl World {
    /// What a venture (or idea) is, as far as cars go.
    fn car_kind(c: &Option<Custom>) -> Option<Car> {
        let c = c.as_ref()?;
        if c.what.contains("engine") {
            Some(Car::Engines)
        } else if about_cars(&c.what) {
            Some(if c.category == "industry" { Car::Factory } else { Car::Showroom })
        } else {
            None
        }
    }

    pub(super) fn car_makers_day(&mut self) {
        let pop = self.alive_count();
        if pop < FACTORY_POP || self.austerity() {
            return;
        }
        let have = |w: &World, k: Car, open_only: bool| {
            w.civic.ventures.list.iter().any(|v| Self::car_kind(&v.custom) == Some(k) && if open_only { v.stage == Stage::Open } else { v.stage != Stage::Abandoned })
                || (!open_only && w.civic.ventures.ideas.iter().any(|i| Self::car_kind(&i.custom) == Some(k)))
        };
        let factory_open = have(self, Car::Factory, true);
        let airport = self.any_airport();
        let (kind, cost, chance_per_day) = if !have(self, Car::Factory, false) {
            (Car::Factory, FACTORY_COST, 1.0 / 60.0)
        } else if factory_open && !have(self, Car::Showroom, false) {
            (Car::Showroom, SHOWROOM_COST, 1.0 / 30.0)
        } else if factory_open && !have(self, Car::Engines, false) {
            (Car::Engines, ENGINES_COST, 1.0 / 90.0)
        } else {
            return;
        };
        if !chance(chance_per_day) {
            return;
        }
        // Who thinks of it: someone with money (or the friends to raise it) and an open,
        // enterprising mind. The richest aren't always the ones who dream it up.
        let floor = if kind == Car::Factory { cost * 0.2 } else { cost * 0.5 };
        let mut pool: Vec<(AgentId, f64)> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.age_years < 70.0 && !self.in_jail(a.id) && !self.is_official(a.id))
            .filter_map(|a| {
                let w = self.wealth_of(a.id);
                (w >= floor).then(|| (a.id, w.ln() * (0.4 + a.traits.openness as f64) * (0.6 + a.traits.conscientiousness as f64 * 0.6)))
            })
            .collect();
        if pool.is_empty() {
            return;
        }
        pool.sort_by(|a, b| b.1.total_cmp(&a.1));
        let who = pool[rand::random_range(0..pool.len().min(6))].0;
        let n = self.name(who);
        let family = n.split(' ').nth(1).unwrap_or("Eden").to_string();
        let owned = self.civic.cars.owned.len();
        let (custom, words) = match kind {
            Car::Factory => (
                Custom { what: "car factory".into(), name: format!("{family} Motor Works"), category: "industry".into(), size: "large".into(), budget: Some(FACTORY_COST) },
                format!(
                    "Eden has {pop} people and nobody makes cars here{} — a line of small cars and delivery vans could sell to the town{}",
                    if owned > 0 { format!(" ({owned} people drive one bought elsewhere)") } else { String::new() },
                    if airport { " and ship the rest out through the airport" } else { "" }
                ),
            ),
            Car::Showroom => (
                Custom { what: "car showroom".into(), name: format!("{family} Motors"), category: "shop".into(), size: "small".into(), budget: Some(SHOWROOM_COST) },
                "the factory sells straight from its yard; a proper showroom in town would bring more buyers in and earn a cut of every sale".to_string(),
            ),
            Car::Engines => (
                Custom { what: "engine workshop".into(), name: format!("{family} Engines"), category: "industry".into(), size: "medium".into(), budget: Some(ENGINES_COST) },
                "every car the factory builds needs an engine, and right now nobody in Eden makes them".to_string(),
            ),
        };
        self.consider_idea_from(who, VentureKind::Custom, &words, 0.8, Some(custom), true);
    }
}
