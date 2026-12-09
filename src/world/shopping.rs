//! Real shopping: two stores with their own catalogs, and a basket built from
//! each being's personality, backstory, money and what's happening in their
//! life. Rule-based, so it costs no tokens. Some items are kept and used
//! later: gifts in romance, lab supplies in research, care items for kids.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cat {
    Staple,
    Fresh,
    Ready,
    Foodie,
    Drink,
    Treat,
    Gift,
    Health,
    Baby,
    Lab,
    Hobby,
}

impl Cat {
    pub fn label(self) -> &'static str {
        match self {
            Cat::Staple => "staples",
            Cat::Fresh => "fresh food",
            Cat::Ready => "ready meals",
            Cat::Foodie => "fine food",
            Cat::Drink => "drinks",
            Cat::Treat => "treats",
            Cat::Gift => "gifts",
            Cat::Health => "health",
            Cat::Baby => "kids",
            Cat::Lab => "lab supplies",
            Cat::Hobby => "hobbies",
        }
    }
    fn is_food(self) -> bool {
        matches!(self, Cat::Staple | Cat::Fresh | Cat::Ready | Cat::Foodie)
    }
}

/// Which store sells it. FreshMart is the big cheap supermarket; Corner Grocery
/// is small, a bit pricier, and carries tea, flowers and nicer things.
const F: u8 = 1;
const C: u8 = 2;

pub struct Item {
    pub key: &'static str,
    pub name: &'static str,
    pub cat: Cat,
    pub price: f64,
    /// Hunger removed when eaten.
    pub food: f32,
    pub mood: f32,
    pub energy: f32,
    pub stores: u8,
    /// Kept in the bag instead of used at once.
    pub keep: bool,
}

const fn it(key: &'static str, name: &'static str, cat: Cat, price: f64, food: f32, mood: f32, energy: f32, stores: u8, keep: bool) -> Item {
    Item { key, name, cat, price, food, mood, energy, stores, keep }
}

pub const CATALOG: &[Item] = &[
    it("bread", "bread", Cat::Staple, 2.5, 0.25, 0.0, 0.0, F | C, false),
    it("rice", "rice", Cat::Staple, 3.0, 0.3, 0.0, 0.0, F | C, false),
    it("lentils", "lentils", Cat::Staple, 3.0, 0.3, 0.0, 0.0, F | C, false),
    it("eggs", "eggs", Cat::Staple, 3.5, 0.25, 0.0, 0.02, F | C, false),
    it("pasta", "pasta", Cat::Staple, 2.5, 0.3, 0.0, 0.0, F, false),
    it("milk", "milk", Cat::Staple, 2.0, 0.1, 0.0, 0.02, F | C, false),
    it("vegetables", "fresh vegetables", Cat::Fresh, 4.0, 0.25, 0.02, 0.03, F | C, false),
    it("fruit", "fruit", Cat::Fresh, 3.5, 0.15, 0.03, 0.03, F | C, false),
    it("fish", "fish", Cat::Fresh, 7.0, 0.35, 0.02, 0.03, F, false),
    it("chicken", "chicken", Cat::Fresh, 6.0, 0.4, 0.01, 0.02, F, false),
    it("noodles", "instant noodles", Cat::Ready, 1.5, 0.3, -0.01, 0.0, F, false),
    it("frozen_pizza", "frozen pizza", Cat::Ready, 5.0, 0.45, 0.03, 0.0, F, false),
    it("crisps", "crisps", Cat::Ready, 2.0, 0.1, 0.03, 0.0, F | C, false),
    it("spices", "spices", Cat::Foodie, 4.0, 0.05, 0.04, 0.0, C, false),
    it("cheese", "aged cheese", Cat::Foodie, 6.0, 0.2, 0.05, 0.0, C, false),
    it("mangoes", "mangoes", Cat::Foodie, 5.0, 0.15, 0.05, 0.02, C, false),
    it("sourdough", "sourdough loaf", Cat::Foodie, 4.5, 0.3, 0.04, 0.0, C, false),
    it("strong_tea", "strong black tea", Cat::Drink, 4.0, 0.0, 0.05, 0.12, C, false),
    it("green_tea", "green tea", Cat::Drink, 3.5, 0.0, 0.04, 0.08, F | C, false),
    it("coffee", "coffee beans", Cat::Drink, 6.0, 0.0, 0.03, 0.15, F, false),
    it("lemonade", "lemonade", Cat::Drink, 2.0, 0.02, 0.03, 0.03, F | C, false),
    it("chocolate", "chocolate bar", Cat::Treat, 3.0, 0.05, 0.08, 0.02, F | C, false),
    it("pastry", "pastry", Cat::Treat, 3.0, 0.1, 0.07, 0.0, C, false),
    it("ice_cream", "ice cream", Cat::Treat, 4.0, 0.05, 0.09, 0.0, F, false),
    it("wine", "a bottle of wine", Cat::Treat, 9.0, 0.0, 0.12, -0.05, F | C, false),
    it("flowers", "a bunch of flowers", Cat::Gift, 8.0, 0.0, 0.02, 0.0, C, true),
    it("chocolate_box", "a box of chocolates", Cat::Gift, 10.0, 0.0, 0.02, 0.0, F | C, true),
    it("candle", "a scented candle", Cat::Gift, 7.0, 0.0, 0.02, 0.0, C, true),
    it("bandages", "bandages", Cat::Health, 3.0, 0.0, 0.0, 0.0, F, false),
    it("vitamins", "vitamins", Cat::Health, 6.0, 0.0, 0.01, 0.03, F, false),
    it("painkillers", "painkillers", Cat::Health, 4.0, 0.0, 0.03, 0.0, F, false),
    it("baby_food", "baby food", Cat::Baby, 6.0, 0.0, 0.0, 0.0, F, false),
    it("diapers", "diapers", Cat::Baby, 7.0, 0.0, 0.0, 0.0, F, false),
    it("toy", "a toy", Cat::Baby, 6.0, 0.0, 0.03, 0.0, F | C, false),
    it("picture_book", "a picture book", Cat::Baby, 5.0, 0.0, 0.02, 0.0, C, false),
    it("lab_notebook", "a lab notebook", Cat::Lab, 3.0, 0.0, 0.01, 0.0, F | C, true),
    it("glassware", "lab glassware", Cat::Lab, 9.0, 0.0, 0.0, 0.0, F, true),
    it("lamp_oil", "lamp oil", Cat::Lab, 4.0, 0.0, 0.0, 0.0, F, true),
    it("seeds", "seed packets", Cat::Hobby, 2.0, 0.0, 0.04, 0.0, C, false),
    it("tools", "a set of small tools", Cat::Hobby, 8.0, 0.0, 0.05, 0.0, F, false),
    it("joke_book", "a joke book", Cat::Hobby, 4.0, 0.0, 0.06, 0.0, C, false),
    it("novel", "a romance novel", Cat::Hobby, 6.0, 0.0, 0.06, 0.0, C, false),
    it("puzzle", "a puzzle book", Cat::Hobby, 5.0, 0.0, 0.05, 0.0, C, false),
    it("journal", "a blank journal", Cat::Hobby, 4.0, 0.0, 0.04, 0.0, C, false),
];

pub fn item(key: &str) -> Option<&'static Item> {
    CATALOG.iter().find(|i| i.key == key)
}

pub const GIFTS: &[&str] = &["flowers", "chocolate_box", "candle"];

impl World {
    fn store_mask(&self, place: u32) -> u8 {
        match self.places.get(place as usize).map(|p| p.name.as_str()) {
            Some(n) if n.contains("Corner") => C,
            _ => F,
        }
    }

    fn price_at(&self, i: &Item, mask: u8) -> f64 {
        let markup = if mask == C && i.stores & F != 0 { 1.15 } else { 1.0 };
        let food_tech = if i.cat.is_food() { self.tech_grocery() } else { 1.0 };
        (i.price * markup * food_tech * 100.0).round() / 100.0
    }

    fn tech_grocery(&self) -> f64 {
        self.tech.grocery_mult() * self.port_food_mult() * self.farm_food_mult()
    }

    /// The store this being heads to, given what they're likely to need.
    pub(super) fn choose_store(&self, id: AgentId) -> u32 {
        let stores: Vec<&Place> = self.places.iter().filter(|p| p.kind == PlaceKind::Supermarket).collect();
        let fm = stores.iter().find(|p| !p.name.contains("Corner")).map(|p| p.id);
        let cg = stores.iter().find(|p| p.name.contains("Corner")).map(|p| p.id);
        let (Some(fm), Some(cg)) = (fm, cg) else { return self.place_of(PlaceKind::Supermarket) };
        let a = &self.agents[&id];
        let wants_corner = self.wants_gift(id).is_some() || (a.backstory.contains("tea") && chance(0.5)) || (a.backstory.contains("garden") && chance(0.3));
        if wants_corner && a.money > 40.0 {
            return cg;
        }
        if a.money < 60.0 {
            return fm;
        }
        match a.fav_store {
            Some(s) if chance(0.8) => s,
            _ => {
                let p_corner = 0.25 + 0.5 * a.traits.openness as f64 - 0.3 * a.traits.conscientiousness as f64;
                if chance(p_corner) { cg } else { fm }
            }
        }
    }

    /// Someone this being is sweet on and might give a gift to.
    fn wants_gift(&self, id: AgentId) -> Option<AgentId> {
        let a = self.agents.get(&id)?;
        if !a.is_adult() || GIFTS.iter().any(|g| a.inventory.get(*g).copied().unwrap_or(0) > 0) {
            return None;
        }
        self.rels
            .values()
            .filter(|r| (r.a == id || r.b == id) && (r.romance > 0.3 || matches!(r.bond, Bond::Dating | Bond::Engaged | Bond::Married)))
            .max_by(|x, y| x.romance.partial_cmp(&y.romance).unwrap())
            .map(|r| if r.a == id { r.b } else { r.a })
    }

    /// One shopping trip: build a basket, pay, eat what's eaten, keep the rest.
    pub(super) fn shop(&mut self, id: AgentId, store: u32) {
        let mask = self.store_mask(store);
        let sells = |k: &str| item(k).map(|i| i.stores & mask != 0).unwrap_or(false);
        let a = self.agents[&id].clone();
        let t = &a.traits;
        let lower = a.backstory.to_lowercase();
        let frugal = a.money < 120.0 || (t.conscientiousness > 0.7 && a.money < 800.0);
        let rich = a.money > 1200.0;
        let mut basket: Vec<&'static str> = Vec::new();
        let mut why: Vec<String> = Vec::new();

        // Food to cover hunger, in their style.
        let mut need = a.hunger.max(0.35);
        let style: Vec<&str> = if frugal {
            vec!["rice", "lentils", "bread", "noodles", "eggs", "pasta"]
        } else if t.openness > 0.65 && sells("spices") {
            vec!["sourdough", "cheese", "vegetables", "mangoes", "fish", "spices"]
        } else if t.conscientiousness > 0.55 {
            vec!["vegetables", "chicken", "fish", "eggs", "fruit", "rice"]
        } else {
            vec!["frozen_pizza", "noodles", "bread", "crisps", "pasta", "eggs"]
        };
        let mut tries = 0;
        while need > 0.05 && tries < 12 {
            tries += 1;
            let k = style[rand::random_range(0..style.len())];
            if !sells(k) {
                continue;
            }
            if let Some(i) = item(k) {
                if i.food > 0.0 {
                    basket.push(k);
                    need -= i.food;
                }
            }
        }
        if lower.contains("big family") {
            basket.push(if sells("rice") { "rice" } else { "bread" });
            why.push("stocking up for the family they want".into());
        }

        // Drinks.
        if lower.contains("tea") && sells("strong_tea") {
            basket.push("strong_tea");
        } else if t.neuroticism > 0.65 && sells("green_tea") && chance(0.5) {
            basket.push("green_tea");
        } else if (a.energy < 0.4 || t.conscientiousness > 0.65) && sells("coffee") && chance(0.6) {
            basket.push("coffee");
        } else if chance(0.25) && sells("lemonade") {
            basket.push("lemonade");
        }

        // Comfort or celebration.
        if a.mood < 0.45 && chance(0.4 + 0.5 * t.neuroticism as f64) {
            let k = if a.heartbreaks > 0 && sells("ice_cream") { "ice_cream" } else if sells("chocolate") { "chocolate" } else { "pastry" };
            basket.push(k);
            why.push("comfort food".into());
        } else if rich && a.mood > 0.8 && chance(0.15) && sells("wine") {
            basket.push("wine");
        } else if !frugal && chance(0.12) {
            basket.push(if sells("pastry") { "pastry" } else { "chocolate" });
        }

        // A gift for someone they're sweet on.
        if let Some(crush) = self.wants_gift(id) {
            let opts: Vec<&str> = GIFTS.iter().copied().filter(|g| sells(g)).collect();
            if !opts.is_empty() && chance(0.5 + 0.3 * t.agreeableness as f64) {
                basket.push(opts[rand::random_range(0..opts.len())]);
                why.push(format!("a gift for {}", self.name(crush)));
            }
        }

        // Health.
        if a.health < 0.6 && sells("bandages") {
            basket.push("bandages");
            basket.push("painkillers");
        } else if a.health < 0.85 && sells("vitamins") && chance(0.4) {
            basket.push("vitamins");
        }

        // Kids.
        let young: Vec<AgentId> = a.children.iter().copied().filter(|c| self.agents.get(c).map(|k| k.alive() && k.age_years < 6.0).unwrap_or(false)).collect();
        if !young.is_empty() {
            if sells("baby_food") {
                basket.push("baby_food");
            }
            if sells("diapers") && young.iter().any(|c| self.agents[c].age_years < 2.5) {
                basket.push("diapers");
            }
            if chance(0.3) {
                basket.push(if sells("picture_book") { "picture_book" } else { "toy" });
            }
        }

        // Lab supplies for an active project.
        if a.project.is_some() {
            let have = |k: &str| a.inventory.get(k).copied().unwrap_or(0) > 0;
            for k in ["lab_notebook", "lamp_oil", "glassware"] {
                if !have(k) && sells(k) && (k != "glassware" || !frugal) {
                    basket.push(k);
                    why.push("supplies for the lab".into());
                    break;
                }
            }
        }

        // Hobbies from their backstory.
        let hobby = if lower.contains("garden") {
            Some("seeds")
        } else if lower.contains("takes everything apart") || lower.contains("how things work") {
            Some("tools")
        } else if lower.contains("jokes") {
            Some("joke_book")
        } else if lower.contains("romantic") {
            Some("novel")
        } else if lower.contains("notebook") || lower.contains("forgotten") {
            Some("journal")
        } else if t.extraversion < 0.25 {
            Some("puzzle")
        } else {
            None
        };
        if let Some(h) = hobby {
            if sells(h) && !frugal && chance(0.12) {
                basket.push(h);
            }
        }

        // Pay: drop the least needed items until it fits the budget.
        let budget = (a.money - 10.0).max(0.0);
        let mut total: f64 = basket.iter().filter_map(|k| item(k)).map(|i| self.price_at(i, mask)).sum();
        while total > budget && !basket.is_empty() {
            let drop_at = basket.iter().rposition(|k| item(k).map(|i| !i.cat.is_food()).unwrap_or(true)).unwrap_or(basket.len() - 1);
            let k = basket.remove(drop_at);
            total -= item(k).map(|i| self.price_at(i, mask)).unwrap_or(0.0);
        }
        if basket.is_empty() {
            let name = a.name.clone();
            self.log("cant_afford", id, None, Some(store), format!("{name} couldn't afford anything at {}.", self.place_name(store)), serde_json::json!({"money": a.money}));
            return;
        }

        // Group, apply effects.
        let mut counts: BTreeMap<&str, u32> = BTreeMap::new();
        for k in &basket {
            *counts.entry(k).or_default() += 1;
        }
        let mut lines = Vec::new();
        let mut spent_by_cat: BTreeMap<&str, f64> = BTreeMap::new();
        let (mut food, mut mood, mut energy) = (0.0f32, 0.0f32, 0.0f32);
        let mut kept: Vec<(&str, u32)> = Vec::new();
        for (k, n) in &counts {
            let i = item(k).unwrap();
            let price = self.price_at(i, mask) * *n as f64;
            *spent_by_cat.entry(i.cat.label()).or_default() += price;
            food += i.food * *n as f32;
            mood += i.mood * *n as f32;
            energy += i.energy * *n as f32;
            if i.keep {
                kept.push((k, *n));
            }
            lines.push(serde_json::json!({"item": i.name, "key": k, "qty": n, "price": (price * 100.0).round() / 100.0, "category": i.cat.label()}));
        }
        let health_boost = if counts.contains_key("bandages") { 0.1 } else { 0.0 } + if counts.contains_key("vitamins") { 0.03 } else { 0.0 };
        let total = (total * 100.0).round() / 100.0;
        {
            let ag = self.agents.get_mut(&id).unwrap();
            ag.money -= total;
            ag.hunger = (ag.hunger - food).max(0.0);
            ag.mood = lift(ag.mood, mood);
            ag.energy = (ag.energy + energy).clamp(0.0, 1.0);
            ag.health = (ag.health + health_boost).min(1.0);
            ag.fav_store = Some(store);
            for (k, n) in kept {
                *ag.inventory.entry(k.to_string()).or_default() += n;
            }
            for (c, v) in &spent_by_cat {
                *ag.spending.entry(c.to_string()).or_default() += v;
            }
            ag.trips += 1;
        }
        *self.store_revenue.entry(store).or_default() += total;
        self.till(store, total);

        // Eden-made products from the lab's discoveries.
        let (plines, pnames, ptotal, pwhy) = self.buy_products(id, store);
        lines.extend(plines);
        why.extend(pwhy);
        let total = ((total + ptotal) * 100.0).round() / 100.0;

        let mut names: Vec<String> = counts
            .iter()
            .map(|(k, n)| {
                let nm = item(k).unwrap().name;
                if *n > 1 { format!("{n}× {nm}") } else { nm.to_string() }
            })
            .collect();
        names.extend(pnames);
        let list = match names.len() {
            1 => names[0].clone(),
            n => format!("{} and {}", names[..n - 1].join(", "), names[n - 1]),
        };
        why.dedup();
        let why_txt = if why.is_empty() { String::new() } else { format!(" ({})", why.join("; ")) };
        self.log(
            "purchase",
            id,
            None,
            Some(store),
            format!("{} bought {list} at {} for ${total:.2}{why_txt}.", a.name, self.place_name(store)),
            serde_json::json!({"items": lines, "total": total, "store": store, "reasons": why}),
        );
    }

    /// Give a kept gift during a romantic moment. Returns the gift's name.
    pub(super) fn give_gift(&mut self, from: AgentId, to: AgentId, place: u32) -> Option<&'static str> {
        let a = self.agents.get_mut(&from)?;
        let key = GIFTS.iter().copied().find(|g| a.inventory.get(*g).copied().unwrap_or(0) > 0)?;
        let left = a.inventory.get_mut(key).unwrap();
        *left -= 1;
        if *left == 0 {
            a.inventory.remove(key);
        }
        let gift = item(key).unwrap().name;
        let (nf, nt) = (self.name(from), self.name(to));
        {
            let r = self.rel(from, to);
            r.romance = (r.romance + 0.06).min(1.0);
            r.affinity = (r.affinity + 0.05).min(1.0);
        }
        if let Some(b) = self.agents.get_mut(&to) {
            b.mood = lift(b.mood, 0.1);
            b.remember(format!("{nf} gave me {gift}."));
        }
        if let Some(a) = self.agents.get_mut(&from) {
            a.remember(format!("I gave {nt} {gift}."));
        }
        self.log("gift", from, Some(to), Some(place), format!("{nf} gave {nt} {gift}."), serde_json::json!({"gift": key}));
        Some(gift)
    }

    /// Lab supplies speed research; one is used up now and then.
    pub(super) fn lab_supply_bonus(&mut self, id: AgentId, dd: f32) -> f32 {
        let primer = if self.owns(id, Field::Knowledge) { 0.2 } else { 0.0 };
        let Some(a) = self.agents.get_mut(&id) else { return 1.0 };
        let mut bonus = 1.0 + primer;
        for (k, b) in [("glassware", 0.25), ("lamp_oil", 0.1), ("lab_notebook", 0.1)] {
            if let Some(n) = a.inventory.get_mut(k) {
                bonus += b;
                if chance((0.15 * dd) as f64) {
                    *n -= 1;
                    if *n == 0 {
                        a.inventory.remove(k);
                    }
                }
            }
        }
        bonus
    }

    pub fn carrying(&self, id: AgentId) -> Vec<String> {
        self.agents
            .get(&id)
            .map(|a| a.inventory.iter().map(|(k, n)| {
                    let nm = item(k).map(|i| i.name.to_string()).unwrap_or_else(|| k.clone());
                    if *n > 1 { format!("{n}× {nm}") } else { nm }
                }).collect())
            .unwrap_or_default()
    }

    pub fn persist_shops(&self) {
        let _t = crate::db::metrics::tick_timer();
        let _ = self.db.send(DbMsg::World("store_revenue".into(), serde_json::to_string(&self.store_revenue).unwrap_or_default()));
    }
}
