//! Tech products: a tech company designs a device (a phone, a laptop, a
//! tablet, a watch), sells it to Eden and beyond, advertises it, and looks
//! after the people who bought it. Its staff split into engineers, sales reps
//! (paid a commission on every sale they close) and customer support. A new
//! model comes out when the engineers have done enough work. Rule-based.

use super::ventures::{Stage, VentureKind};
use super::*;
use serde_json::json;

/// (kind, base price, what it does for its owner).
const DEVICES: &[(&str, f64, &str)] = &[
    ("Phone", 240.0, "keeps them in touch"),
    ("Laptop", 420.0, "makes work quicker"),
    ("Tablet", 180.0, "for reading and games"),
    ("Watch", 120.0, "tracks their health"),
];
/// Parts and assembly, as a share of the price.
const UNIT_COST: f64 = 0.45;
/// What a sales rep earns on each sale they close.
const COMMISSION: f64 = 0.08;
/// How many problems one support person sorts out a day.
const SUPPORT_CAP: f64 = 3.0;
const REPAIR_COST: f64 = 20.0;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TechLine {
    pub device: String,
    pub model: String,
    pub generation: u32,
    pub price: f64,
    /// 0.5..2: how good the current model is.
    pub quality: f64,
    /// 0.2..1.5: what people say about the company.
    pub reputation: f64,
    /// Engineering work toward the next model.
    pub rd: f64,
    /// Lift from advertising, fading day by day.
    pub ad_boost: f64,
    /// Staff roles: "engineer", "sales" or "support".
    pub roles: BTreeMap<AgentId, String>,
    /// Who owns one, and which generation.
    pub owners: BTreeMap<AgentId, u32>,
    /// Problems waiting for support.
    pub tickets: f64,
    pub sold: u64,
    pub exported: u64,
    pub revenue: f64,
    pub commissions: f64,
    pub ad_spend: f64,
    pub fixed: u64,
    pub unhappy: u64,
    /// This month: (units sold, revenue, top rep's units by rep).
    pub month_units: u64,
    pub month_revenue: f64,
    pub month_by_rep: BTreeMap<AgentId, u64>,
    /// Profit waiting to be counted in the company's takings.
    pub pending: f64,
    pub launched: f64,
    /// The leadership team: title -> who holds it (the owner is CEO).
    #[serde(default)]
    pub execs: BTreeMap<String, AgentId>,
}

/// An engineer's title by rank.
pub const ENGINEER_LADDER: [&str; 5] = ["Intern", "SDE 1", "SDE 2", "SDE 3", "Staff Engineer"];
pub const SALES_LADDER: [&str; 5] = ["Sales Rep", "Account Executive", "Senior Account Executive", "Sales Manager", "Head of Sales"];
pub const SUPPORT_LADDER: [&str; 5] = ["Support Agent", "Support Specialist", "Senior Support Specialist", "Support Lead", "Head of Customer Care"];

impl World {
    fn tech_line_for(&mut self, i: usize) -> &mut TechLine {
        let v = self.civic.ventures.list[i].clone();
        if !self.civic.tech.contains_key(&v.id) {
            let words = v.custom.as_ref().map(|c| format!("{} {}", c.what, c.name)).unwrap_or_default().to_lowercase();
            let pick = DEVICES.iter().position(|d| words.contains(&d.0.to_lowercase()) || (d.0 == "Phone" && words.contains("mobile"))).unwrap_or((v.id as usize + v.owner as usize) % DEVICES.len());
            let (kind, price, _) = DEVICES[pick];
            let brand = v.name.split_whitespace().next().unwrap_or("Eden").trim_end_matches("'s").to_string();
            let line = TechLine { device: kind.into(), model: format!("{brand} {kind} 1"), generation: 1, price, quality: 1.0, reputation: 0.8, launched: self.year, ..Default::default() };
            let (on, vn, model) = (self.name(v.owner), v.name.clone(), line.model.clone());
            self.civic.tech.insert(v.id, line);
            self.log("tech_launch", v.owner, None, v.place, format!("{vn} launched its first product: the {model}, ${price:.0} — designed and built in Eden by {on}'s team."), json!({"venture": v.id, "device": kind, "price": price}));
        }
        self.civic.tech.get_mut(&v.id).unwrap()
    }

    /// Who does what at a tech company: the best at it gets each job, aiming
    /// for half engineers, a third sales and the rest support.
    fn assign_tech_roles(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let staff: Vec<AgentId> = v.staff.iter().copied().filter(|s| self.agents.get(s).map(|a| a.alive()).unwrap_or(false)).collect();
        let fit = |w: &World, s: AgentId, role: &str| {
            let a = &w.agents[&s];
            let t = &a.traits;
            let tal = |k: &str| a.talents.get(k).copied().unwrap_or(0.0) as f64;
            match role {
                "engineer" => tal("science") + 0.3 * t.conscientiousness as f64,
                "sales" => 0.6 * t.extraversion as f64 + tal("storytelling") + 0.2 * tal("comedy"),
                _ => 0.6 * t.agreeableness as f64 + 0.5 * tal("healing") + 0.2 * t.conscientiousness as f64,
            }
        };
        let n = staff.len();
        let want_sales = if n >= 2 { (n as f64 / 3.0).round().max(1.0) as usize } else { 0 };
        let want_support = if n >= 3 { ((n - want_sales) as f64 / 3.0).round().max(1.0) as usize } else { 0 };
        let mut left = staff.clone();
        let mut roles = BTreeMap::new();
        for (role, k) in [("sales", want_sales), ("support", want_support)] {
            for _ in 0..k {
                let Some(best) = left.iter().copied().max_by(|x, y| (fit(self, *x, role) - fit(self, *x, "engineer")).total_cmp(&(fit(self, *y, role) - fit(self, *y, "engineer")))) else { break };
                left.retain(|s| *s != best);
                roles.insert(best, role.to_string());
            }
        }
        for s in left {
            roles.insert(s, "engineer".to_string());
        }
        let old = self.tech_line_for(i).roles.clone();
        let changed: Vec<(AgentId, String)> = roles.iter().filter(|(s, r)| old.get(s) != Some(r)).map(|(s, r)| (*s, r.clone())).collect();
        self.tech_line_for(i).roles = roles;
        self.appoint_tech_execs(i);
        for (s, r) in changed {
            let job = match r.as_str() { "sales" => "a sales rep (8% commission on every sale)", "support" => "customer support", _ => "an engineer" };
            if let Some(a) = self.agents.get_mut(&s) {
                a.remember(format!("At {} I work as {job}.", v.name));
            }
        }
    }

    /// The leadership team. CTO (the best engineer, once there are two),
    /// Director of Engineering (four engineers) and VP of Engineering (six);
    /// COO (a team of five: the best organiser outside engineering) and CFO
    /// (a team of six: the most careful head for money). Whoever holds a post
    /// keeps it while they're still on the team.
    fn appoint_tech_execs(&mut self, i: usize) {
        let v = self.civic.ventures.list[i].clone();
        let t = self.civic.tech[&v.id].clone();
        let engineers: Vec<AgentId> = t.roles.iter().filter(|(_, r)| r.as_str() == "engineer").map(|(s, _)| *s).collect();
        let staff: Vec<AgentId> = t.roles.keys().copied().collect();
        let eng_score = |w: &World, s: AgentId| w.agents.get(&s).map(|a| a.job_rank as f64 + 2.0 * a.talents.get("science").copied().unwrap_or(0.0) as f64).unwrap_or(0.0);
        let org_score = |w: &World, s: AgentId| w.agents.get(&s).map(|a| a.job_rank as f64 * 0.5 + a.talents.get("leadership").copied().unwrap_or(0.0) as f64 + a.traits.conscientiousness as f64 + 0.3 * a.traits.extraversion as f64).unwrap_or(0.0);
        let money_score = |w: &World, s: AgentId| w.agents.get(&s).map(|a| a.job_rank as f64 * 0.5 + 1.5 * a.traits.conscientiousness as f64 + 0.5 * a.talents.get("leadership").copied().unwrap_or(0.0) as f64 - 0.5 * a.traits.neuroticism as f64).unwrap_or(0.0);
        // Posts, in order of seniority, with who may hold them.
        let posts: Vec<(&str, bool, bool)> = vec![
            ("CTO", engineers.len() >= 2, true),
            ("VP of Engineering", engineers.len() >= 6, true),
            ("Director of Engineering", engineers.len() >= 4, true),
            ("COO", staff.len() >= 5, false),
            ("CFO", staff.len() >= 6, false),
        ];
        let mut execs = t.execs.clone();
        // Drop holders who left, changed role, or whose post no longer exists.
        execs.retain(|title, who| {
            let Some(p) = posts.iter().find(|p| p.0 == title) else { return false };
            p.1 && staff.contains(who) && (!p.2 || engineers.contains(who))
        });
        let mut appointed: Vec<(String, AgentId)> = Vec::new();
        for (title, open, eng) in &posts {
            if !open || execs.contains_key(*title) {
                continue;
            }
            let taken: Vec<AgentId> = execs.values().copied().collect();
            let pool: Vec<AgentId> = if *eng { engineers.clone() } else { staff.iter().copied().filter(|s| !engineers.contains(s) || *title == "CFO").collect() };
            let best = pool.into_iter().filter(|s| !taken.contains(s)).max_by(|a, b| {
                let sc = |s: AgentId| match *title { "CFO" => money_score(self, s), "COO" => org_score(self, s), _ => eng_score(self, s) };
                sc(*a).total_cmp(&sc(*b))
            });
            if let Some(b) = best {
                execs.insert(title.to_string(), b);
                appointed.push((title.to_string(), b));
            }
        }
        self.civic.tech.get_mut(&v.id).unwrap().execs = execs;
        for (title, who) in appointed {
            let n = self.name(who);
            let on = self.name(v.owner);
            if let Some(a) = self.agents.get_mut(&who) {
                a.mood = lift(a.mood, 0.2);
                a.remember(format!("{on} named me {title} of {}.", v.name));
            }
            self.log("promotion", who, Some(v.owner), v.place, format!("{on} named {n} {title} of {}.", v.name), json!({"venture": v.id, "title": title}));
            self.feel(who, "proud");
        }
    }

    /// Someone's title at a tech company: CEO for the owner, their exec post
    /// if they hold one, else their role's ladder by rank.
    pub(super) fn tech_title(&self, vid: u64, id: AgentId) -> Option<String> {
        let v = self.civic.ventures.list.iter().find(|v| v.id == vid)?;
        if v.owner == id {
            return Some("Founder & CEO".into());
        }
        let t = self.civic.tech.get(&vid)?;
        if let Some((title, _)) = t.execs.iter().find(|(_, w)| **w == id) {
            return Some(title.clone());
        }
        let r = self.agents.get(&id)?.job_rank.min(4) as usize;
        Some(match t.roles.get(&id).map(|x| x.as_str()) {
            Some("sales") => SALES_LADDER[r],
            Some("support") => SUPPORT_LADDER[r],
            _ => ENGINEER_LADDER[r],
        }.to_string())
    }


    /// Which talent a tech company is shortest of, to hire for.
    pub(super) fn tech_hiring_talent(&self, i: usize) -> &'static str {
        let v = &self.civic.ventures.list[i];
        let Some(t) = self.civic.tech.get(&v.id) else { return "science" };
        let count = |r: &str| t.roles.values().filter(|x| x.as_str() == r).count();
        if t.month_units > 0 && count("sales") * 3 < v.staff.len() + 1 {
            "storytelling"
        } else if count("support") == 0 && v.staff.len() >= 3 {
            "healing"
        } else {
            "science"
        }
    }

    /// A tech company's day with its product. Returns the day's profit.
    pub(super) fn tech_product_day(&mut self, i: usize) -> f64 {
        let v = self.civic.ventures.list[i].clone();
        if v.kind != VentureKind::Tech || v.stage != Stage::Open {
            return 0.0;
        }
        self.assign_tech_roles(i);
        let weekday = !self.is_weekend();
        let line = self.tech_line_for(i).clone();
        let role_of = |r: &str| line.roles.iter().filter(|(_, x)| x.as_str() == r).map(|(s, _)| *s).collect::<Vec<_>>();
        let (engineers, reps, support) = (role_of("engineer"), role_of("sales"), role_of("support"));
        let skill = |w: &World, ids: &[AgentId], tal: &str| ids.iter().filter_map(|s| w.agents.get(s)).map(|a| 0.4 + a.talents.get(tal).copied().unwrap_or(0.0) as f64).sum::<f64>();
        let eng = skill(self, &engineers, "science") + self.agents.get(&v.owner).map(|a| 0.3 + a.talents.get("science").copied().unwrap_or(0.0) as f64 * 0.5).unwrap_or(0.0);
        let sell = skill(self, &reps, "storytelling");
        let mut profit = 0.0;
        let now = self.year;

        // Engineering: work toward the next model.
        if weekday {
            let t = self.civic.tech.get_mut(&v.id).unwrap();
            t.rd += eng / 260.0;
            if t.rd >= 1.6 && now - t.launched > 0.75 {
                t.rd = 0.0;
                t.generation += 1;
                t.quality = (t.quality + rf(0.08, 0.22) as f64).min(2.0);
                t.price = (t.price * 1.05).round();
                t.launched = now;
                let brand = t.model.rsplit_once(' ').map(|x| x.0.to_string()).unwrap_or_default();
                t.model = format!("{brand} {}", t.generation);
                let (model, price) = (t.model.clone(), t.price);
                self.log("tech_launch", v.owner, None, v.place, format!("{} launched the {model} at ${price:.0}: faster and better made than the last one. Owners of older models are already eyeing it.", v.name), json!({"venture": v.id, "generation": model, "price": price}));
                self.feel(v.owner, "proud");
            }
        }

        // Sales to residents: more with good reps, good ads, a good name.
        let t = self.civic.tech[&v.id].clone();
        let pull = (0.4 + sell * 0.5) * (1.0 + t.ad_boost) * t.reputation * t.quality;
        let buyers: Vec<AgentId> = self.agents.values().filter(|a| a.alive() && a.is_adult()).filter(|a| t.owners.get(&a.id).map(|g| *g + 1 < t.generation).unwrap_or(true)).map(|a| a.id).collect();
        let mut sold_today = 0u64;
        for b in buyers {
            let wealth = self.wealth_of(b);
            if wealth < t.price * 3.0 {
                continue;
            }
            let upgrade = t.owners.contains_key(&b);
            let open = self.agents[&b].traits.openness as f64;
            let p = 0.0012 * pull * (0.5 + open) * if upgrade { 1.5 } else { 1.0 } * (wealth / (t.price * 20.0)).min(2.0);
            if !chance(p) {
                continue;
            }
            if self.pay_from(b, t.price) < t.price * 0.999 {
                continue;
            }
            // Which rep closed it: by skill, at random.
            let rep = if reps.is_empty() { None } else { Some(reps[rand::random_range(0..reps.len())]) };
            let commission = if rep.is_some() { t.price * COMMISSION } else { 0.0 };
            if let Some(r) = rep {
                if let Some(a) = self.agents.get_mut(&r) {
                    a.earn("sales commission", commission);
                }
            }
            let generation = t.generation;
            let model = t.model.clone();
            let what = DEVICES.iter().find(|d| d.0 == t.device).map(|d| d.2).unwrap_or("");
            if let Some(a) = self.agents.get_mut(&b) {
                a.mood = lift(a.mood, 0.08);
                a.remember(format!("I bought a {model} from {} — {what}.", v.name));
            }
            let tm = self.civic.tech.get_mut(&v.id).unwrap();
            tm.owners.insert(b, generation);
            tm.sold += 1;
            tm.revenue += t.price;
            tm.commissions += commission;
            tm.month_units += 1;
            tm.month_revenue += t.price;
            if let Some(r) = rep {
                *tm.month_by_rep.entry(r).or_default() += 1;
            }
            profit += t.price * (1.0 - UNIT_COST) - commission;
            sold_today += 1;
            let n = tm.sold;
            if n == 1 || n % 50 == 0 {
                let bn = self.name(b);
                self.log("tech_sale", b, None, v.place, format!("{bn} bought a {model} from {}{}.", v.name, if n == 1 { " — its very first sale".to_string() } else { format!(": {n} sold in Eden so far") }), json!({"venture": v.id, "sold": n}));
            }
        }
        // Exports: reps sell abroad, and visitors take them home.
        if weekday {
            let expect = (0.3 * sell + self.civic.ventures.visitors_today / 100.0) * t.reputation * t.quality * rf(0.5, 1.5) as f64;
            let n = expect.floor() as u64 + if chance(expect.fract()) { 1 } else { 0 };
            if n > 0 {
                let price = t.price * 0.85;
                let rev = n as f64 * price;
                let commission = if reps.is_empty() { 0.0 } else { rev * COMMISSION * 0.5 };
                for r in &reps {
                    if let Some(a) = self.agents.get_mut(r) {
                        a.earn("sales commission", commission / reps.len() as f64);
                    }
                }
                let tm = self.civic.tech.get_mut(&v.id).unwrap();
                tm.exported += n;
                tm.revenue += rev;
                tm.commissions += commission;
                tm.month_units += n;
                tm.month_revenue += rev;
                profit += rev - n as f64 * t.price * UNIT_COST - commission;
            }
        }
        let _ = sold_today;

        // Customer support: devices go wrong; support staff fix them.
        let broke = t.owners.len() as f64 * 0.0012 * (2.2 - t.quality);
        let cap = support.len() as f64 * SUPPORT_CAP + 0.3 * engineers.len() as f64;
        let tm = self.civic.tech.get_mut(&v.id).unwrap();
        tm.tickets += broke;
        let fixed = tm.tickets.min(cap).floor();
        tm.tickets -= fixed;
        tm.fixed += fixed as u64;
        profit -= fixed * REPAIR_COST;
        if fixed >= 0.5 {
            tm.reputation = (tm.reputation + 0.002 * fixed).min(1.5);
        }
        let waiting = tm.tickets;
        if waiting > 3.0 {
            tm.reputation = (tm.reputation - 0.004 * waiting).max(0.2);
            if chance(0.08) {
                // Someone gives up waiting and complains.
                let owners: Vec<AgentId> = tm.owners.keys().copied().collect();
                tm.unhappy += 1;
                tm.tickets -= 1.0;
                let model = tm.model.clone();
                if let Some(c) = owners.get(rand::random_range(0..owners.len().max(1))).copied() {
                    if let Some(a) = self.agents.get_mut(&c) {
                        a.mood = lift(a.mood, -0.1);
                        a.remember(format!("My {model} broke and {} support never got back to me.", v.name));
                    }
                    let cn = self.name(c);
                    self.log("tech_support", c, None, v.place, format!("{cn} complained all over town: their {model} broke and nobody at {} answered. {:.0} customers are waiting for help.", v.name, waiting), json!({"venture": v.id, "waiting": waiting}));
                    self.feel(c, "frustrated");
                }
            }
        }

        // Advertising, and the month's numbers, on the first of the month.
        let tm = self.civic.tech.get_mut(&v.id).unwrap();
        tm.ad_boost *= 0.97;
        let month = (now * 12.0).floor();
        let new_month = ((now - 1.0 / 365.0) * 12.0).floor() < month;
        if new_month {
            let budget = (tm.month_revenue * 0.06).max(if tm.sold < 20 { 400.0 } else { 150.0 });
            tm.ad_spend += budget;
            tm.ad_boost = (tm.ad_boost + budget / 1500.0).min(1.5);
            profit -= budget;
            let (units, rev, model) = (tm.month_units, tm.month_revenue, tm.model.clone());
            let top = tm.month_by_rep.iter().max_by_key(|x| x.1).map(|(r, n)| (*r, *n));
            tm.month_units = 0;
            tm.month_revenue = 0.0;
            tm.month_by_rep.clear();
            let pitch = match t.device.as_str() {
                "Phone" => "the phone that keeps Eden talking",
                "Laptop" => "get more done before lunch",
                "Tablet" => "a whole library in your hands",
                _ => "know your heart, every step",
            };
            let medium = pick(&["put up posters on the lake road", "paid the cafe to hand out flyers", "ran an ad in the town newsletter", "set up a stand at the market"]);
            self.log("advert", v.owner, None, v.place, format!("{} {medium} for the {model}: \"{pitch}\" (${budget:.0}).", v.name), json!({"venture": v.id, "cost": budget}));
            if units > 0 {
                let topline = top.map(|(r, n)| format!(" Top seller: {} with {n} sale{}.", self.name(r), if n == 1 { "" } else { "s" })).unwrap_or_default();
                let unit_word = if units == 1 { "unit" } else { "units" };
                self.log("tech_sales", v.owner, None, v.place, format!("{} sold {units} {unit_word} of the {model} last month, in Eden and abroad, for ${rev:.0}.{topline}", v.name), json!({"venture": v.id, "units": units, "revenue": rev}));
                if let Some((r, n)) = top.filter(|t| t.1 >= 3) {
                    let bonus = 50.0 + 10.0 * n as f64;
                    if let Some(a) = self.agents.get_mut(&r) {
                        a.earn("sales bonus", bonus);
                        a.mood = lift(a.mood, 0.1);
                        a.remember(format!("I was {}'s top seller last month and got a ${bonus:.0} bonus.", v.name));
                    }
                    profit -= bonus;
                }
            }
        }
        profit
    }

    pub(super) fn tech_lines(&self, me: AgentId) -> String {
        let mut out = String::new();
        for (vid, t) in &self.civic.tech {
            if let Some(g) = t.owners.get(&me) {
                let name = self.civic.ventures.list.iter().find(|v| v.id == *vid).map(|v| v.name.clone()).unwrap_or_default();
                let brand = t.model.rsplit_once(' ').map(|x| x.0).unwrap_or("");
                out.push_str(&format!("You own a {brand} {g} from {name}{}.\n", if *g < t.generation { format!(" (the {} is out now)", t.model) } else { String::new() }));
            }
            if let Some(r) = t.roles.get(&me) {
                let what = match r.as_str() { "sales" => format!("a sales rep selling the {} (you earn 8% on every sale you close)", t.model), "support" => format!("in customer support for the {}", t.model), _ => format!("an engineer on the {}", t.model) };
                out.push_str(&format!("At work you are {what}.\n"));
            }
        }
        out
    }

    pub fn tech_json(&self, vid: u64) -> serde_json::Value {
        let Some(t) = self.civic.tech.get(&vid) else { return serde_json::Value::Null };
        let roles = |r: &str| t.roles.iter().filter(|(_, x)| x.as_str() == r).map(|(s, _)| self.name(*s)).collect::<Vec<_>>();
        json!({"device": t.device, "model": t.model, "generation": t.generation, "price": t.price, "quality": t.quality, "reputation": t.reputation,
               "sold_in_eden": t.sold, "exported": t.exported, "owners": t.owners.len(), "revenue": t.revenue, "commissions": t.commissions, "ad_spend": t.ad_spend,
               "support_fixed": t.fixed, "support_waiting": t.tickets, "complaints": t.unhappy, "next_model_progress": (t.rd / 1.6).min(1.0),
               "engineers": roles("engineer"), "sales": roles("sales"), "support": roles("support")})
    }
}
