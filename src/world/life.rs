//! The texture of ordinary life: birthdays, anniversaries, house parties, the
//! pub, town fairs, colds and flu, lost wallets, theft, windfalls, pets,
//! volunteering, donations. And karma: every good or bad deed nudges it, and
//! it quietly bends luck (accidents, windfalls, misfortune, promotions).
//! All rule-based, no tokens.

use super::*;
use serde_json::json;

impl World {
    pub(super) fn karma(&mut self, id: AgentId, delta: f32) {
        if let Some(a) = self.agents.get_mut(&id) {
            a.karma = (a.karma + delta).clamp(-1.0, 1.0);
        }
    }

    /// Karma from events, wherever they were logged.
    pub(super) fn karma_for(&mut self, kind: &str, actor: AgentId, target: Option<AgentId>, data: &serde_json::Value) {
        match kind {
            "gift" => self.karma(actor, 0.03),
            "affair" => self.karma(actor, -0.3),
            "cheating_discovered" => {
                if let Some(t) = target {
                    self.karma(t, -0.1);
                }
            }
            "forgiven" => self.karma(actor, 0.12),
            "argument" => self.karma(actor, -0.03),
            "tease" if data["landed"] == false => self.karma(actor, -0.03),
            "collaboration" => self.karma(actor, 0.04),
            "breakup" | "divorce" => self.karma(actor, -0.04),
            "helped" | "cared_for" => self.karma(actor, 0.04),
            "comfort" | "sympathy" => self.karma(actor, 0.03),
            "let_go" => self.karma(actor, 0.06),
            "revenge" => self.karma(actor, -0.08),
            "blessing" => {
                if let Some(t) = target {
                    self.karma(t, 0.1);
                }
            }
            _ => {}
        }
    }

    pub(super) fn pals(&self, id: AgentId, min_aff: f32, n: usize) -> Vec<AgentId> {
        let mut v: Vec<(AgentId, f32)> = self
            .rels
            .values()
            .filter(|r| r.a == id || r.b == id)
            .map(|r| (if r.a == id { r.b } else { r.a }, r.affinity))
            .filter(|(o, aff)| *aff >= min_aff && self.agents.get(o).map(|x| x.alive() && x.status == Status::Alive && x.jailed_until <= self.year).unwrap_or(false))
            .collect();
        v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        v.into_iter().take(n).map(|x| x.0).collect()
    }

    fn invite(&mut self, ids: &[AgentId], place: u32, what: &str) {
        let until = self.year + 1.0 / 365.0;
        for i in ids {
            if let Some(a) = self.agents.get_mut(i) {
                a.plan = Some(Plan { place, until, what: what.into(), from: 17.0 });
            }
        }
    }

    pub(super) fn active_plan(&self, id: AgentId, hour: f64) -> Option<u32> {
        let a = self.agents.get(&id)?;
        let p = a.plan.as_ref()?;
        (self.year < p.until && (p.from..23.0).contains(&hour)).then_some(p.place)
    }

    /// Called from `live` when a being's age crosses a whole year.
    pub(super) fn birthday(&mut self, id: AgentId, age: u32) {
        let (name, home, extra) = match self.agents.get(&id) {
            Some(a) => (a.name.clone(), a.home, a.traits.extraversion),
            None => return,
        };
        if self.in_jail(id) {
            if let Some(a) = self.agents.get_mut(&id) {
                a.mood = lift(a.mood, -0.05);
                a.remember(format!("I turned {age} behind bars."));
            }
            let jail = self.jail();
            self.log("birthday", id, None, Some(jail), format!("{name} turned {age} in {}.", super::court::JAIL), json!({"age": age, "jailed": true}));
            return;
        }
        let friends = self.pals(id, 0.35, 6);
        let fnames: Vec<String> = friends.iter().take(3).map(|f| self.name(*f)).collect();
        if let Some(a) = self.agents.get_mut(&id) {
            a.mood = lift(a.mood, 0.15);
            a.remember(format!("I turned {age}."));
        }
        if extra > 0.5 && !friends.is_empty() {
            let mut guests = friends.clone();
            guests.push(id);
            self.invite(&guests, home, "birthday party");
            self.log("birthday", id, None, Some(home), format!("{name} turned {age} and threw a birthday party! {} are coming.", fnames.join(", ")), json!({"age": age, "guests": friends}));
        } else if !friends.is_empty() {
            self.log("birthday", id, None, Some(home), format!("{name} turned {age}. {} remembered and sent wishes.", fnames.join(", ")), json!({"age": age}));
        } else {
            self.log("birthday", id, None, Some(home), format!("{name} turned {age}, and nobody remembered."), json!({"age": age, "alone": true}));
            if self.agents[&id].is_adult() && chance(0.4) {
                self.cry(id, "a forgotten birthday");
            }
        }
        self.feel(id, if friends.is_empty() { "lonely" } else { "joyful" });
    }

    /// Once per tick: things that happen to the town and to couples.
    pub(super) fn life_tick(&mut self, prev_year: f64, dy: f64, hour: f64) {
        let now = self.year;
        // Anniversaries.
        let couples: Vec<((AgentId, AgentId), Bond, f64)> =
            self.rels.values().filter(|r| matches!(r.bond, Bond::Dating | Bond::Engaged | Bond::Married)).filter(|r| self.agents.get(&r.a).map(|a| a.alive()).unwrap_or(false) && self.agents.get(&r.b).map(|a| a.alive()).unwrap_or(false)).map(|r| ((r.a, r.b), r.bond, r.since_year)).collect();
        for ((a, b), bond, since) in couples {
            let (n0, n1) = ((prev_year - since).floor(), (now - since).floor());
            if n1 >= 1.0 && n1 > n0 {
                self.anniversary(a, b, bond, n1 as u32);
            }
        }
        // Festivals through the year.
        self.festival_calendar(prev_year);
        // Once a sim day: the town's daily business.
        if (now * 365.0).floor() > (prev_year * 365.0).floor() {
            self.daily();
        }
        if self.is_weekend() && (8.0..11.0).contains(&hour) && self.civic.last_dayout != self.day_number() {
            self.civic.last_dayout = self.day_number();
            self.plan_day_outs();
        }
        self.sports_tick(hour);
        // Personal happenings, roughly a handful a year each.
        let ids: Vec<AgentId> = self.agents.values().filter(|a| a.status == Status::Alive && a.is_adult()).map(|a| a.id).collect();
        for id in ids {
            self.happenings(id, dy, hour);
            if self.agents.get(&id).map(|a| a.location == self.place_of(PlaceKind::Pub) && a.status == Status::Alive).unwrap_or(false) {
                self.pub_night(id);
            }
        }
    }

    fn daily(&mut self) {
        let today = self.day_number();
        self.civic.drunk_on.retain(|_, d| *d >= today - 1);
        self.intimacy_day();
        self.civic_day();
        self.advertise_tick();
        self.shop_market_day();
        self.job_hunt_day();
        self.restaurant_day();
        self.psyche_day();
        self.jealousy_day();
        self.bank_day();
        self.estates_day();
        self.lab_staff_day();
        self.town_loan_day();
        self.orphan_research_day();
        self.alimony_day();
        self.deals_day();
        self.custody_day();
        self.court_day();
        self.police_day();
        self.utilities_day();
        self.education_day();
        self.school_day();
        self.tech_lab_day();
        self.growth_plan_day();
        self.rehab_day();
        self.growth_day();
        self.mergers_day();
        self.ventures_day();
        self.wealth_snapshot();
        self.stock_day();
        self.mill_day();
        self.transit_day();
        self.mountains_day();
        self.politics_day();
        self.civic.tonight.clear();
    }

    fn anniversary(&mut self, a: AgentId, b: AgentId, bond: Bond, n: u32) {
        let (na, nb) = (self.name(a), self.name(b));
        let what = if bond == Bond::Married { "wedding anniversary" } else { "anniversary" };
        let years = if n == 1 { "one year".to_string() } else { format!("{n} years") };
        // Someone careless might forget.
        let forgetful = [a, b].into_iter().find(|x| self.agents.get(x).map(|g| g.traits.conscientiousness < 0.35).unwrap_or(false) && chance(0.35));
        if let Some(f) = forgetful {
            let other = if f == a { b } else { a };
            let (nf, no) = (self.name(f), self.name(other));
            {
                let r = self.rel(a, b);
                r.affinity = (r.affinity - 0.12).max(-1.0);
            }
            self.log("anniversary_forgotten", f, Some(other), None, format!("{nf} forgot their {what} with {no} ({years})."), json!({"years": n}));
            self.feel(other, "sad");
            self.feel(f, "guilty");
            return;
        }
        let cafe = self.restaurants().first().copied().filter(|_| chance(0.6)).unwrap_or_else(|| self.place_of(PlaceKind::Cafe));
        {
            let r = self.rel(a, b);
            r.romance = (r.romance + 0.06).min(1.0);
            r.affinity = (r.affinity + 0.05).min(1.0);
        }
        self.invite(&[a, b], cafe, "anniversary dinner");
        for x in [a, b] {
            if let Some(g) = self.agents.get_mut(&x) {
                g.mood = lift(g.mood, 0.15);
                g.money -= 20.0;
            }
            self.feel(x, "loving");
        }
        self.log("anniversary", a, Some(b), Some(cafe), format!("{na} and {nb} celebrated their {what}: {years} together, dinner at {}.", self.place_name(cafe)), json!({"years": n, "bond": bond}));
    }

    fn host_party(&mut self, host: AgentId) {
        let guests = self.pals(host, 0.2, 6);
        if guests.len() < 2 {
            return;
        }
        let home = self.agents[&host].home;
        let hn = self.name(host);
        let mut all = guests.clone();
        all.push(host);
        self.invite(&all, home, "house party");
        if let Some(h) = self.agents.get_mut(&host) {
            h.money -= 40.0;
        }
        let gn: Vec<String> = guests.iter().map(|g| self.name(*g).split(' ').next().unwrap_or("").to_string()).collect();
        self.log("party", host, None, Some(home), format!("{hn} threw a house party: {} came.", gn.join(", ")), json!({"guests": guests}));
        for g in &all {
            if let Some(a) = self.agents.get_mut(g) {
                a.social = (a.social + 0.4).min(1.0);
                a.mood = lift(a.mood, 0.12);
            }
        }
        // Party drama.
        let singles: Vec<AgentId> = all.iter().copied().filter(|g| self.partner_of(*g).is_none()).collect();
        if singles.len() >= 2 && chance(0.3) {
            let (x, y) = (singles[0], singles[1 + rand::random_range(0..singles.len() - 1)]);
            if self.can_romance(x, y) {
                {
                    let r = self.rel(x, y);
                    r.romance = (r.romance + 0.15).min(1.0);
                }
                let (nx, ny) = (self.name(x), self.name(y));
                self.log("party_kiss", x, Some(y), Some(home), format!("At {hn}'s party, {nx} and {ny} kissed in the kitchen."), json!({}));
                self.feel(x, "flirty");
                self.feel(y, "flirty");
            }
        } else if chance(0.15) {
            let (x, y) = (all[0], all[all.len() - 1]);
            if x != y {
                {
                    let r = self.rel(x, y);
                    r.affinity = (r.affinity - 0.2).max(-1.0);
                }
                let (nx, ny) = (self.name(x), self.name(y));
                self.log("party_fight", x, Some(y), Some(home), format!("{nx} and {ny} had a shouting match at {hn}'s party."), json!({}));
                self.feel(x, "angry");
                self.feel(y, "angry");
            }
        }
        self.feel(host, "joyful");
    }

    fn happenings(&mut self, id: AgentId, dy: f64, _hour: f64) {
        let Some(a) = self.agents.get(&id) else { return };
        let (t, karma, money, name, social, home) = (a.traits.clone(), a.karma as f64, a.money, a.name.clone(), a.social, a.home);
        let (agree, consc, extra) = (t.agreeableness as f64, t.conscientiousness as f64, t.extraversion as f64);

        // Karma slowly fades back toward neutral: people forget, and so does fate.
        if let Some(a) = self.agents.get_mut(&id) {
            a.karma *= 1.0 - (0.4 * dy) as f32;
        }
        // Throwing a party.
        if extra > 0.55 && money > 120.0 && chance(1.5 * dy * extra) {
            self.host_party(id);
            return;
        }
        // Colds and flu.
        if chance(0.6 * dy * (1.0 - 0.3 * karma)) {
            let (what, hit) = pick(&[("caught a cold", 0.12f32), ("came down with the flu", 0.3), ("got food poisoning", 0.25), ("had a migraine all day", 0.08)]);
            if let Some(a) = self.agents.get_mut(&id) {
                a.health = (a.health - hit).max(0.05);
                a.energy = (a.energy - 0.3).max(0.0);
                a.remember(format!("I {what}."));
            }
            self.log("illness", id, None, Some(home), format!("{name} {what}."), json!({"severity": hit}));
            self.feel(id, "sad");
            return;
        }
        // A lost wallet on the path: return it or keep it?
        if chance(0.5 * dy) {
            let owners: Vec<AgentId> = self.agents.values().filter(|o| o.id != id && o.alive() && o.money > 60.0).map(|o| o.id).collect();
            if !owners.is_empty() {
                let owner = owners[rand::random_range(0..owners.len())];
                let on = self.name(owner);
                let honest = chance(0.25 + 0.4 * agree + 0.3 * consc - if money < 60.0 { 0.25 } else { 0.0 });
                let cash = rf(20.0, 70.0) as f64;
                if honest {
                    self.karma(id, 0.1);
                    {
                        let r = self.rel(id, owner);
                        r.affinity = (r.affinity + 0.1).min(1.0);
                        r.trust = (r.trust + 0.1).min(1.0);
                    }
                    self.log("good_deed", id, Some(owner), None, format!("{name} found {on}'s wallet and returned it, cash untouched."), json!({"deed": "returned_wallet"}));
                    self.feel(owner, "grateful");
                    self.feel(id, "proud");
                } else {
                    let cash = cash.min(self.agents[&owner].money);
                    self.agents.get_mut(&owner).unwrap().money -= cash;
                    self.agents.get_mut(&id).unwrap().earn("found money", cash);
                    self.karma(id, -0.15);
                    self.log("bad_deed", id, Some(owner), None, format!("{name} found {on}'s wallet and kept the ${cash:.0} inside."), json!({"deed": "kept_wallet", "cash": cash}));
                    self.feel(id, "guilty");
                }
                return;
            }
        }
        // Theft, from the desperate or the low-minded.
        let tempted = (money < 80.0) as u8 as f64 * 0.5 + (1.0 - agree) * (1.0 - consc) + (-karma).max(0.0) * 0.5;
        if !self.civic.police.contains(&id) && chance(0.25 * dy * tempted * (1.0 - self.police_deterrence())) {
            let marks: Vec<AgentId> = self.agents.values().filter(|o| o.id != id && o.alive() && o.money > 200.0).map(|o| o.id).collect();
            if !marks.is_empty() {
                let v = marks[rand::random_range(0..marks.len())];
                let vn = self.name(v);
                let take = (rf(30.0, 120.0) as f64).min(self.agents[&v].money);
                self.agents.get_mut(&v).unwrap().money -= take;
                self.agents.get_mut(&id).unwrap().earn("theft", take);
                self.karma(id, -0.25);
                self.feel(v, "angry");
                if chance(self.catch_chance()) {
                    // Caught: the money goes back now; the court decides the rest.
                    let back = take.min(self.agents[&id].money);
                    self.agents.get_mut(&id).unwrap().money -= back;
                    self.agents.get_mut(&v).unwrap().money += back;
                    {
                        let r = self.rel(id, v);
                        r.affinity = (r.affinity - 0.4).max(-1.0);
                        r.trust = 0.0;
                    }
                    self.log("theft_caught", id, Some(v), None, format!("{name} stole ${take:.0} from {vn} and got caught red-handed; the money went back and the case goes to court."), json!({"amount": take - back}));
                    self.feel(id, "ashamed");
                } else {
                    self.log("theft", id, Some(v), None, format!("Someone stole ${take:.0} from {vn}. (It was {name}.)"), json!({"amount": take}));
                    self.report_theft(id, v, take);
                    self.feel(id, "guilty");
                }
                return;
            }
        }
        // Helping out: volunteering at the hospital, a neighbour's roof.
        if chance(0.8 * dy * agree) {
            let what = pick(&["volunteered at the hospital", "helped a neighbour fix their roof", "cooked dinner for a sick friend", "picked litter in the park", "taught a child to read"]);
            self.karma(id, 0.06);
            if let Some(a) = self.agents.get_mut(&id) {
                a.mood = lift(a.mood, 0.06);
            }
            self.log("good_deed", id, None, None, format!("{name} {what}."), json!({"deed": what}));
            return;
        }
        // The rich and kind give.
        if money > 3000.0 && chance(0.6 * dy * agree) {
            let poorest = self.agents.values().filter(|o| o.alive() && o.id != id).min_by(|x, y| x.money.partial_cmp(&y.money).unwrap()).map(|o| o.id);
            if let Some(p) = poorest {
                let gift = (money * 0.05).min(400.0);
                self.agents.get_mut(&id).unwrap().money -= gift;
                self.agents.get_mut(&p).unwrap().earn("gifts", gift);
                self.karma(id, 0.15);
                let pn = self.name(p);
                self.log("donation", id, Some(p), None, format!("{name} quietly gave ${gift:.0} to {pn}, who was struggling."), json!({"amount": gift}));
                self.feel(p, "grateful");
                return;
            }
        }
        // Windfalls favour good karma; misfortune finds bad karma.
        if chance(0.25 * dy * (1.0 + karma)) {
            let (what, amt) = pick(&[("won the town raffle", 300.0), ("found an old coin worth a fortune", 500.0), ("got an unexpected inheritance", 800.0), ("won a bet at the pub", 120.0)]);
            self.agents.get_mut(&id).unwrap().earn("windfalls", amt);
            self.log("windfall", id, None, None, format!("{name} {what} (+${amt:.0})."), json!({"amount": amt, "karma": karma}));
            self.feel(id, "excited");
            return;
        }
        if karma < -0.25 && chance(0.8 * dy * -karma) {
            let what = pick(&["lost their purse in the lake", "got soaked by a sudden storm", "tripped in front of everyone at the cafe", "had their bicycle stolen", "got snubbed by everyone at the market"]);
            if let Some(a) = self.agents.get_mut(&id) {
                a.money = (a.money - 60.0).max(0.0);
                a.mood = (a.mood - 0.12).max(0.0);
            }
            self.log("karma", id, None, None, format!("Karma caught up with {name}: they {what}."), json!({"karma": karma}));
            self.feel(id, "frustrated");
            return;
        }
        // Lonely people adopt pets.
        if social < 0.3 && self.agents[&id].pet.is_none() && money > 100.0 && chance(0.5 * dy) {
            let (kind, pname) = (pick(&["cat", "dog", "rabbit", "parrot"]), pick(&["Biscuit", "Pepper", "Mochi", "Juniper", "Tofu", "Olive", "Rufus", "Clover"]));
            let pet = format!("{pname} the {kind}");
            if let Some(a) = self.agents.get_mut(&id) {
                a.pet = Some(pet.clone());
                a.money -= 60.0;
                a.remember(format!("I adopted {pet}."));
            }
            self.log("pet", id, None, Some(home), format!("{name} adopted {pet}."), json!({"pet": pet}));
            self.feel(id, "happy");
        }
    }

    /// An evening at The Crooked Pint (processed once per visit).
    fn pub_night(&mut self, id: AgentId) {
        let day = (self.year * 365.0).floor();
        let Some(a) = self.agents.get(&id) else { return };
        if (a.last_pub * 365.0).floor() == day || a.busy || self.civic.police.contains(&id) {
            // Officers on the beat don't drink.
            return;
        }
        let (name, money, consc, agree) = (a.name.clone(), a.money, a.traits.conscientiousness as f64, a.traits.agreeableness as f64);
        let pub_ = self.place_of(PlaceKind::Pub);
        let underage = a.age_years < 21.0;
        let drinks = (if underage { rf(2.0, 5.0) } else { rf(6.0, 18.0) } as f64).min(money);
        {
            let year = self.year;
            let a = self.agents.get_mut(&id).unwrap();
            a.last_pub = year;
            a.money -= drinks;
            a.mood = lift(a.mood, 0.08);
            a.social = (a.social + 0.3).min(1.0);
            *a.spending.entry("pub".into()).or_default() += drinks;
        }
        *self.store_revenue.entry(pub_).or_default() += drinks;
        self.till(pub_, drinks);
        self.pub_gig(id, pub_);
        if underage {
            // Under 21: soft drinks only, no alcohol served.
            return;
        }
        if self.in_rehab(id) {
            return;
        }
        // The sober mostly stick to soft drinks.
        let sober = if self.is_sober(id) { 0.15 } else { 1.0 };
        if !chance((0.35 - 0.3 * consc) * sober) {
            // Sober evening: maybe someone catches their eye and both want the same thing.
            let eyes: Vec<AgentId> = self.agents.values().filter(|o| o.id != id && o.location == pub_ && o.status == Status::Alive && o.is_adult()).map(|o| o.id).collect();
            if let Some(o) = eyes.into_iter().find(|o| self.can_romance(id, *o) && self.rels.get(&key(id, *o)).map(|r| r.romance > 0.35).unwrap_or(false)) {
                self.maybe_one_night(id, o, pub_);
            }
            return;
        }
        // Drunk tonight: no consent possible until sober.
        let day = self.day_number();
        self.civic.drunk_on.insert(id, day);
        self.note_drunk(id);
        // Drunk.
        let others: Vec<AgentId> = self.agents.values().filter(|o| o.id != id && o.location == pub_ && o.status == Status::Alive).map(|o| o.id).collect();
        let roll = rand::random_range(0..4);
        match (roll, others.first().copied()) {
            (0, Some(o)) if agree < 0.5 && !self.pub_officers().is_empty() && chance(0.65) => {
                // An officer steps in before it turns into a fight.
                let cops = self.pub_officers();
                let cop = cops[rand::random_range(0..cops.len())];
                {
                    let r = self.rel(id, o);
                    r.affinity = (r.affinity - 0.1).max(-1.0);
                }
                if chance(0.25) {
                    let (cn, on) = (self.name(cop), self.name(o));
                    self.log("fight_stopped", cop, Some(id), Some(pub_), format!("Officer {cn} stepped between {name} and {on} at The Crooked Pint before any punches were thrown, and sent {name} home to sleep it off."), json!({}));
                }
                self.feel(id, "ashamed");
            }
            (0, Some(o)) if agree < 0.5 => {
                let on = self.name(o);
                let cops = self.pub_officers();
                {
                    let r = self.rel(id, o);
                    r.affinity = (r.affinity - 0.3).max(-1.0);
                }
                self.karma(id, -0.08);
                if let Some(a) = self.agents.get_mut(&id) {
                    a.health = (a.health - 0.1).max(0.05);
                }
                self.log("bar_fight", id, Some(o), Some(pub_), format!("{name} got drunk and picked a fight with {on} at The Crooked Pint."), json!({}));
                if let Some(&cop) = cops.first() {
                    // Officers on the beat make the arrest on the spot.
                    let cn = self.name(cop);
                    self.log("pub_arrest", cop, Some(id), Some(pub_), format!("Officer {cn} arrested {name} on the spot for starting a fight at The Crooked Pint."), json!({}));
                    self.file_case_pub("disorder", None, id, 60.0, 0.85);
                }
                self.note_fight(id);
                self.feel(id, "angry");
                self.feel(o, "angry");
            }
            (1, Some(o)) if self.can_romance(id, o) => {
                let on = self.name(o);
                {
                    let r = self.rel(id, o);
                    r.romance = (r.romance + 0.1).min(1.0);
                }
                self.log("drunk_flirt", id, Some(o), Some(pub_), format!("A few drinks in, {name} flirted shamelessly with {on}."), json!({}));
                self.feel(id, "flirty");
                if self.partner_of(id).is_some_and(|p| p != o) && chance(0.08) {
                    self.start_affair(id, o, pub_);
                }
            }
            (2, _) if chance(0.4) => {
                if let Some(a) = self.agents.get_mut(&id) {
                    a.health = (a.health - 0.15).max(0.05);
                }
                self.log("accident", id, None, Some(pub_), format!("{name} stumbled home drunk and fell into a hedge."), json!({"severity": 0.15, "fatal": false}));
            }
            _ => {
                if let Some(a) = self.agents.get_mut(&id) {
                    a.energy = (a.energy - 0.35).max(0.0);
                }
                self.log("drunk", id, None, Some(pub_), format!("{name} had one too many at The Crooked Pint and sang badly until closing."), json!({}));
                self.feel(id, "playful");
            }
        }
    }

    /// Lines for LLM prompts: conscience and circumstances.
    pub(super) fn life_lines(&self, me: AgentId) -> String {
        let a = &self.agents[&me];
        let mut s = String::new();
        if let Some(t) = self.job_title(me) {
            s += &format!("You work as {t}.\n");
        }
        if a.karma > 0.3 {
            s += "Your conscience is clear: you've been kind and honest lately.\n";
        } else if a.karma < -0.3 {
            s += "You've done things lately you're not proud of.\n";
        }
        if let Some(p) = &a.pet {
            s += &format!("You have a pet: {p}.\n");
        }
        if let Some(p) = &a.plan {
            if self.year < p.until {
                s += &format!("Tonight: {}.\n", p.what);
            }
        }
        s
    }

    pub(super) fn ensure_pub(&mut self) {
        if !self.places.iter().any(|p| p.kind == PlaceKind::Pub) {
            let id = self.places.len() as u32;
            self.places.push(Place { id, name: "The Crooked Pint".into(), kind: PlaceKind::Pub });
        }
    }
}
