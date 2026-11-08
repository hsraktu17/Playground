//! Wealthy outsiders: now and then a rich investor flies in through the
//! airport, likes what they see, and puts money into Eden — on the stock
//! exchange, as a partner in a local venture, or by building something the
//! town lacks. The busier the airport and the bigger Eden, the more come.
//! All rule-based, no AI calls.

use super::ventures::{Stage, VentureKind};
use super::*;
use serde_json::json;

const MEN: &[&str] = &["Victor", "Marcus", "Julian", "Adrian", "Sebastian", "Dominic", "Maximilian", "Leopold"];
const WOMEN: &[&str] = &["Isabella", "Celeste", "Octavia", "Valentina", "Aurelia", "Serena", "Genevieve", "Camille"];

fn first_names(g: Gender) -> &'static [&'static str] {
    if g == Gender::Female { WOMEN } else { MEN }
}
const LAST: &[&str] = &["Sterling", "Whitmore", "Ashford", "Castellane", "Rothwell", "Delacroix", "Hartley", "Vandermeer", "Blackwood", "Montague"];

impl World {
    /// Once: investors who arrived with a first name that doesn't match
    /// their gender (an old naming slip) take a fitting one.
    fn fix_investor_names(&mut self) {
        self.civic.ventures.investor_names_fixed = true;
        let ids: Vec<AgentId> = self.civic.ventures.investors.iter().map(|x| x.0).collect();
        for id in ids {
            let Some(a) = self.agents.get(&id) else { continue };
            let (old, g) = (a.name.clone(), a.gender);
            let mut parts = old.splitn(2, ' ');
            let (first, last) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
            let wrong = if g == Gender::Female { MEN.contains(&first.as_str()) } else { WOMEN.contains(&first.as_str()) };
            if !wrong {
                continue;
            }
            let Some(new) = first_names(g).iter().map(|f| format!("{f} {last}")).find(|n| !self.agents.values().any(|o| &o.name == n)) else { continue };
            if let Some(a) = self.agents.get_mut(&id) {
                a.name = new.clone();
                a.remember(format!("I go by {new} now (I used to be known as {old})."));
            }
            self.log("renamed", id, None, None, format!("{old} now goes by {new}."), json!({"old": old, "new": new}));
        }
    }

    pub(super) fn investor_day(&mut self) {
        if !self.civic.ventures.investor_names_fixed {
            self.fix_investor_names();
        }
        let now = self.year;
        let vs = &self.civic.ventures;
        let Some(airport) = vs.list.iter().find(|v| v.kind == VentureKind::Airport && v.stage == Stage::Open) else { return };
        let pop = self.agents.values().filter(|a| a.alive()).count() as f64;
        if pop < 80.0 || now - vs.last_investor < 90.0 / 365.0 {
            return;
        }
        // About two or three a year, more as the airport and town grow.
        let busy = (airport.passengers as f64 / 20_000.0).min(1.0);
        let ap = airport.place;
        if !chance(0.005 * (0.6 + busy + pop / 300.0)) {
            return;
        }
        self.civic.ventures.last_investor = now;
        // Rarely, a tycoon: a big fortune and a first-rate mind. At most one
        // every two years, and only once Eden is a real town.
        if pop >= 150.0 && now - self.civic.ventures.last_tycoon >= 2.0 && chance(0.15) {
            return self.tycoon_arrives(ap);
        }
        // Mostly hundreds of thousands; once in a while a millionaire.
        let brought = if chance(0.2) { rf(1.0, 2.0) as f64 * 1_000_000.0 } else { rf(200_000.0, 700_000.0) as f64 }.round();
        let gender = if chance(0.5) { Gender::Male } else { Gender::Female };
        let name = (0..40).map(|_| format!("{} {}", pick(first_names(gender)), pick(LAST))).find(|n| !self.agents.values().any(|a| a.alive() && &a.name == n)).unwrap_or_else(|| self.unique_name(gender, None));
        let req = SpawnRequest { name: Some(name.clone()), gender: Some(gender), age: Some(rf(34.0, 62.0) as f64), backstory: Some("A wealthy investor from outside Eden, who flew in looking for a growing town to put money into.".into()), ..Default::default() };
        let id = self.spawn_unchecked(GOD_ID, req);
        // A little in cash (the exchange buys with cash), the rest in the bank.
        let cash = brought * 0.25;
        if let Some(a) = self.agents.get_mut(&id) {
            a.money = cash;
            a.traits.openness = a.traits.openness.max(0.6);
            a.traits.conscientiousness = a.traits.conscientiousness.max(0.55);
        }
        *self.bank.deposits.entry(id).or_default() += brought - cash;
        let mm = if brought >= 1_000_000.0 { format!("${:.1}M", brought / 1e6) } else { format!("${:.0}k", brought / 1000.0) };
        self.log("investor_arrived", id, None, ap, format!("{name}, a wealthy investor, flew into Eden Airport with about {mm} to invest — and liked Eden enough to stay."), json!({"brought": brought}));

        // What they do with it.
        let need = self.market_need();
        let open_partner = self
            .civic
            .ventures
            .list
            .iter()
            .enumerate()
            .filter(|(_, v)| v.stage == Stage::Open && v.partner.is_none() && v.cost >= 50_000.0 && v.cost.max(v.income_30.iter().sum::<f64>() * 48.0) * 0.3 <= brought * 0.6 && v.income_30.iter().sum::<f64>() > 0.0)
            .max_by(|a, b| {
                let r = |v: &super::ventures::Venture| v.income_30.iter().sum::<f64>() * 12.0 / v.cost;
                r(a.1).total_cmp(&r(b.1))
            })
            .map(|(i, _)| i);
        let roll = rf(0.0, 1.0);
        let plan = if need.is_some() && roll < 0.4 {
            "venture"
        } else if open_partner.is_some() && roll < 0.75 {
            "partner"
        } else {
            "shares"
        };
        match plan {
            "venture" => {
                let (kind, words, why) = need.unwrap();
                let pick = (kind, words, why.clone());
                self.own_idea_for(pick, Some(id));
                if let Some(a) = self.agents.get_mut(&id) {
                    a.remember(format!("I came to Eden with money to invest and saw it needs {words}: {why}."));
                }
            }
            "partner" => {
                let i = open_partner.unwrap();
                let v = self.civic.ventures.list[i].clone();
                let share = rf(0.2, 0.3) as f64;
                // Priced on what it's worth: its build cost, or about four years of its earnings if more.
                let value = v.cost.max(v.income_30.iter().sum::<f64>() * 12.0 * 4.0);
                let price = (value * share * rf(0.9, 1.15) as f64).round();
                if price > self.savings_of(id) {
                    return;
                }
                let on = self.name(v.owner);
                *self.bank.deposits.entry(id).or_default() -= price;
                *self.bank.deposits.entry(v.owner).or_default() += price;
                let vm = &mut self.civic.ventures.list[i];
                vm.partner = Some(id);
                vm.partner_share = share;
                if let Some(a) = self.agents.get_mut(&id) {
                    a.remember(format!("I bought {:.0}% of {} from {on} for ${:.0}k.", share * 100.0, v.name, price / 1000.0));
                }
                if let Some(a) = self.agents.get_mut(&v.owner) {
                    a.note_income("sold a venture stake", price);
                    a.remember(format!("An investor from outside, {name}, bought {:.0}% of my {} for ${:.0}k.", share * 100.0, v.name, price / 1000.0));
                }
                self.log("investor_stake", id, Some(v.owner), v.place, format!("{name} bought {:.0}% of {} from {on} for ${:.0}k and is now a partner.", share * 100.0, v.name, price / 1000.0), json!({"venture": v.id, "share": share, "price": price}));
            }
            _ => {
                // Shares: more cash for the exchange, where they buy as prices allow.
                let more = (brought * 0.35).min(self.savings_of(id));
                *self.bank.deposits.entry(id).or_default() -= more;
                if let Some(a) = self.agents.get_mut(&id) {
                    a.money += more;
                    a.remember("I came to Eden to buy into its companies on the stock exchange.");
                }
                self.log("investor_stake", id, None, ap, format!("{name} plans to buy into Eden's listed companies on the stock exchange."), json!({"plan": "shares"}));
            }
        }
        self.civic.ventures.investors.push((id, now, brought, plan.to_string()));
    }

    /// A tycoon flies in: $5–20M and the sharpest kind of mind. They do it
    /// all at once — build what Eden lacks, buy into its best venture, and
    /// put money on the exchange.
    fn tycoon_arrives(&mut self, ap: Option<u32>) {
        let now = self.year;
        self.civic.ventures.last_tycoon = now;
        let brought = (rf(5.0, 20.0) as f64 * 1_000_000.0).round();
        let gender = if chance(0.5) { Gender::Male } else { Gender::Female };
        let name = (0..40).map(|_| format!("{} {}", pick(first_names(gender)), pick(LAST))).find(|n| !self.agents.values().any(|a| &a.name == n)).unwrap_or_else(|| self.unique_name(gender, None));
        let req = SpawnRequest {
            name: Some(name.clone()),
            gender: Some(gender),
            tier: Some(Tier::Opus),
            capability: Some(Capability::High),
            age: Some(rf(38.0, 60.0) as f64),
            backstory: Some("A tycoon from outside Eden: built and sold companies in the big cities, and flew in looking for a town on the rise to put a fortune into.".into()),
        };
        let id = self.spawn_unchecked(GOD_ID, req);
        let cash = brought * 0.1;
        if let Some(a) = self.agents.get_mut(&id) {
            a.money = cash;
            a.traits.openness = a.traits.openness.max(0.8);
            a.traits.conscientiousness = a.traits.conscientiousness.max(0.8);
            a.traits.extraversion = a.traits.extraversion.max(0.6);
            a.remember(format!("I came to Eden with about ${:.0}M to invest. I mean to build, buy and back the best of it.", brought / 1e6));
        }
        *self.bank.deposits.entry(id).or_default() += brought - cash;
        self.log("tycoon_arrived", id, None, ap, format!("💼 {name}, a tycoon with a first-rate mind and about ${:.1}M, flew into Eden Airport — the biggest fortune ever to arrive.", brought / 1e6), json!({"brought": brought}));
        let mut did = vec![];

        // 1. Build what the town lacks.
        if let Some(need) = self.market_need() {
            let words = need.1;
            self.own_idea_for(need, Some(id));
            did.push(format!("plans {words}"));
        }
        // 2. Buy into the best-earning venture that has no partner yet.
        let best = self
            .civic
            .ventures
            .list
            .iter()
            .enumerate()
            .filter(|(_, v)| v.stage == Stage::Open && v.partner.is_none() && v.owner != id && v.income_30.iter().sum::<f64>() > 0.0)
            .max_by(|a, b| a.1.income_30.iter().sum::<f64>().total_cmp(&b.1.income_30.iter().sum::<f64>()))
            .map(|(i, _)| i);
        if let Some(i) = best {
            let v = self.civic.ventures.list[i].clone();
            let share = rf(0.25, 0.35) as f64;
            let value = v.cost.max(v.income_30.iter().sum::<f64>() * 12.0 * 4.0);
            let price = (value * share * rf(1.0, 1.2) as f64).round();
            if price <= self.savings_of(id) * 0.5 {
                let on = self.name(v.owner);
                *self.bank.deposits.entry(id).or_default() -= price;
                *self.bank.deposits.entry(v.owner).or_default() += price;
                let vm = &mut self.civic.ventures.list[i];
                vm.partner = Some(id);
                vm.partner_share = share;
                if let Some(a) = self.agents.get_mut(&v.owner) {
                    a.note_income("sold a venture stake", price);
                    a.remember(format!("The tycoon {name} bought {:.0}% of my {} for ${:.0}k.", share * 100.0, v.name, price / 1000.0));
                }
                self.log("investor_stake", id, Some(v.owner), v.place, format!("{name} bought {:.0}% of {} from {on} for ${:.0}k.", share * 100.0, v.name, price / 1000.0), json!({"venture": v.id, "share": share, "price": price, "tycoon": true}));
                did.push(format!("bought {:.0}% of {}", share * 100.0, v.name));
            }
        }
        // 3. A war chest for the stock exchange.
        let more = (brought * 0.1).min(self.savings_of(id));
        *self.bank.deposits.entry(id).or_default() -= more;
        if let Some(a) = self.agents.get_mut(&id) {
            a.money += more;
        }
        did.push("is buying shares".into());
        if let Some(a) = self.agents.get_mut(&id) {
            a.remember(format!("My first moves in Eden: {}.", did.join("; ")));
        }
        self.civic.ventures.investors.push((id, now, brought, "tycoon".to_string()));
    }
}
