//! Restaurants: never built by the town. A resident who cooks well and has
//! saved enough opens one in a cuisine Eden doesn't have yet (up to four),
//! hires cooks for their talent, and lives off the takings. Townsfolk eat out
//! in the evenings, on dates and on weekends.

use super::*;
use serde_json::json;

/// (cuisine, name pattern, dishes)
pub const CUISINES: [(&str, &str, [&str; 4]); 4] = [
    ("Italian", "Trattoria", ["handmade pasta", "wood-fired pizza", "risotto", "tiramisu"]),
    ("Indian", "Spice House", ["butter chicken", "dal and naan", "biryani", "masala chai"]),
    ("Japanese", "Sushi Bar", ["sushi", "ramen", "tempura", "matcha ice cream"]),
    ("Mexican", "Cantina", ["tacos", "enchiladas", "guacamole and chips", "churros"]),
];

pub const OPEN_COST: f64 = 3500.0;

impl World {
    pub fn restaurants(&self) -> Vec<u32> {
        self.places.iter().filter(|p| p.kind == PlaceKind::Restaurant).map(|p| p.id).collect()
    }

    pub fn cuisine_of(&self, place: u32) -> Option<&'static str> {
        let n = &self.places.get(place as usize)?.name;
        CUISINES.iter().find(|c| n.contains(c.1)).map(|c| c.0)
    }

    /// Daily: a cook with savings may open the next restaurant.
    pub(super) fn restaurant_day(&mut self) {
        // Understaffed kitchens keep hiring.
        for r in self.restaurants() {
            let staff = self.agents.values().filter(|a| a.alive() && a.workplace == Some(r)).count();
            if staff < 3 && chance(0.1) {
                if let Some(o) = self.operator_of(r) {
                    self.hire_cooks(r, o);
                }
            }
        }
        let have: Vec<&str> = self.restaurants().iter().filter_map(|p| self.cuisine_of(*p)).collect();
        let Some(&(cuisine, pattern, _)) = CUISINES.iter().find(|c| !have.contains(&c.0)) else { return };
        if !chance(0.08) {
            return;
        }
        let owns_any = |w: &World, id: AgentId| w.civic.owners.values().any(|o| *o == id);
        let chef = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.age_years < 62.0 && a.money >= OPEN_COST * 1.15 && a.project.is_none() && !owns_any(self, a.id))
            .filter(|a| !self.is_official(a.id))
            .map(|a| (a.id, a.talents.get("cooking").copied().unwrap_or(0.0) + 0.2 * a.traits.openness))
            .filter(|(_, s)| *s > 0.55)
            .max_by(|x, y| x.1.partial_cmp(&y.1).unwrap());
        let Some((chef, _)) = chef.or_else(|| {
            // No cook can pay outright: the best one may borrow the difference.
            let c = self
                .agents
                .values()
                .filter(|a| a.alive() && a.is_adult() && a.age_years < 62.0 && a.project.is_none() && a.money >= OPEN_COST * 0.35 && a.money < OPEN_COST * 1.15)
                .filter(|a| !self.is_official(a.id) && !self.civic.owners.values().any(|o| *o == a.id) && self.debt_of(a.id) == 0.0)
                .map(|a| (a.id, a.talents.get("cooking").copied().unwrap_or(0.0) + 0.2 * a.traits.openness))
                .filter(|(_, s)| *s > 0.6)
                .max_by(|x, y| x.1.partial_cmp(&y.1).unwrap())?;
            let need = (OPEN_COST * 1.15 - self.agents[&c.0].money).ceil();
            self.apply_for_loan(c.0, need, "opening a restaurant").then_some(c)
        }) else {
            return;
        };
        let surname = self.name(chef).split(' ').next_back().unwrap_or("").to_string();
        let first = self.name(chef).split(' ').next().unwrap_or("").to_string();
        let name = if chance(0.5) { format!("{first}'s {pattern}") } else { format!("{surname} {pattern}") };
        let id = self.places.len() as u32;
        self.places.push(Place { id, name: name.clone(), kind: PlaceKind::Restaurant });
        self.civic.owners.insert(id, chef);
        let cn = self.name(chef);
        if let Some(a) = self.agents.get_mut(&chef) {
            a.money -= OPEN_COST;
            if a.business.is_none() {
                a.workplace = Some(id);
                a.job_rank = career::TOP_RANK;
            }
            a.remember(format!("I opened {name}, Eden's first {cuisine} restaurant — my dream."));
            a.mood = lift(a.mood, 0.3);
        }
        self.feel(chef, "proud");
        self.log("restaurant_opened", chef, None, Some(id), format!("{cn} opened {name}, Eden's first {cuisine} restaurant, with ${OPEN_COST:.0} of their savings."), json!({"cuisine": cuisine}));
        self.hire_cooks(id, chef);
    }

    fn hire_cooks(&mut self, place: u32, owner: AgentId) {
        let mut picks: Vec<(AgentId, f32)> = self
            .agents
            .values()
            .filter(|a| a.alive() && a.is_adult() && a.id != owner && a.business.is_none() && a.project.is_none() && a.workplace != Some(place))
            .filter(|a| !self.is_official(a.id) && !self.is_venture_owner(a.id) && !self.is_company_staff(a.id) && !self.civic.owners.values().any(|o| *o == a.id))
            .filter(|a| a.workplace.map(|w| !self.civic.owners.contains_key(&w)).unwrap_or(true))
            .map(|a| (a.id, a.talents.get("cooking").copied().unwrap_or(0.0) + self.rels.get(&key(a.id, owner)).map(|r| r.affinity).unwrap_or(0.0) * 0.3))
            .filter(|(_, s)| *s > 0.25)
            .filter(|(id, _)| self.job_satisfaction(*id).map(|s| s < 0.65).unwrap_or(true))
            .collect();
        picks.sort_by(|x, y| y.1.partial_cmp(&x.1).unwrap());
        let on = self.name(owner);
        let pn = self.place_name(place);
        let have = self.agents.values().filter(|a| a.alive() && a.workplace == Some(place) && a.id != owner).count();
        for (h, _) in picks.into_iter().take(2usize.saturating_sub(have)) {
            let hn = self.name(h);
            if let Some(a) = self.agents.get_mut(&h) {
                a.workplace = Some(place);
                a.job_rank = 1;
                a.remember(format!("{on} hired me to cook at {pn}."));
            }
            self.log("hired", owner, Some(h), Some(place), format!("{on} hired {hn} as a cook at {pn}."), json!({"talent": "cooking"}));
        }
    }

    /// Where to eat out tonight, if at all.
    pub(super) fn pick_restaurant(&self, id: AgentId) -> Option<u32> {
        let rs = self.restaurants();
        if rs.is_empty() {
            return None;
        }
        let a = self.agents.get(&id)?;
        if a.money < 60.0 {
            return None;
        }
        Some(rs[(id as usize + self.day_number() as usize) % rs.len()])
    }

    /// A meal out: paid to the till, quality from the kitchen's cooks.
    pub(super) fn dine(&mut self, id: AgentId, place: u32) {
        let day = self.day_number();
        let Some(a) = self.agents.get(&id) else { return };
        if a.last_meal_out == day {
            return;
        }
        let Some(cuisine) = self.cuisine_of(place) else { return };
        let dishes = CUISINES.iter().find(|c| c.0 == cuisine).map(|c| c.2).unwrap();
        let owner = self.operator_of(place);
        let cooks: Vec<f32> = self.agents.values().filter(|o| o.alive() && (o.workplace == Some(place) || Some(o.id) == owner)).map(|o| o.talents.get("cooking").copied().unwrap_or(0.2)).collect();
        let best = cooks.iter().copied().fold(0.0f32, f32::max);
        let quality = if cooks.is_empty() { 0.25 } else { 0.6 * best + 0.4 * cooks.iter().sum::<f32>() / cooks.len() as f32 + 0.1 * (cooks.len().min(3) as f32 - 1.0) };
        let bill = (rf(15.0, 35.0) as f64 * (0.8 + quality as f64 * 0.5)).min(a.money);
        let name = a.name.clone();
        {
            let a = self.agents.get_mut(&id).unwrap();
            a.last_meal_out = day;
            a.money -= bill;
            a.hunger = 0.0;
            a.mood = lift(a.mood, 0.06 + 0.1 * quality);
            *a.spending.entry("restaurants".into()).or_default() += bill;
        }
        *self.store_revenue.entry(place).or_default() += bill;
        self.till(place, bill);
        if chance(0.06) {
            let dish = pick(&dishes);
            let pn = self.place_name(place);
            let verdict = if quality > 0.6 { "and swore it was the best meal in Eden" } else if quality > 0.35 { "and enjoyed it" } else { "and thought it was a bit bland" };
            self.log("dined", id, None, Some(place), format!("{name} had {dish} at {pn} ${bill:.0} {verdict}."), json!({"bill": bill, "quality": quality}));
        }
    }
}
