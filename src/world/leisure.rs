//! Free time: a seven-day week with weekends off, day-outs planned with
//! friends, matches at the Sports Ground, a calendar of festivals, gigs at the
//! pub, and talents that people have, use and teach one another.

use super::*;
use serde_json::json;

pub const TALENTS: [&str; 11] = ["cooking", "music", "sports", "painting", "carpentry", "gardening", "comedy", "science", "selling", "healing", "storytelling"];
pub const WEEKDAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

/// (fraction of the year, name, place kind, highlights)
const FESTIVALS: [(f64, &str, PlaceKind, [&str; 3]); 7] = [
    (0.002, "New Year Fireworks", PlaceKind::Park, ["fireworks over the lake", "a countdown in the cold", "everyone singing at midnight"]),
    (0.15, "Founders' Day", PlaceKind::Office, ["speeches on the Town Hall steps", "a parade down the main road", "the oldest residents telling stories"]),
    (0.3, "Spring Fair", PlaceKind::Park, ["a pie contest", "a three-legged race", "a dance under the oaks"]),
    (0.47, "Midsummer Games", PlaceKind::Sports, ["a tug-of-war between the homes", "a relay race", "a penalty shoot-out"]),
    (0.62, "Lantern Festival", PlaceKind::Park, ["lanterns floating on the lake", "wishes written on paper", "quiet music under the stars"]),
    (0.8, "Night of Masks", PlaceKind::Pub, ["masks and costumes", "a dance contest", "strangers who turned out to be neighbours"]),
    (0.96, "Winter Feast", PlaceKind::Cafe, ["a long table of food", "hot cider", "gifts swapped under the lights"]),
];

impl World {
    pub fn day_number(&self) -> i64 {
        (self.year * 365.0).floor() as i64
    }

    pub fn weekday(&self) -> usize {
        (self.day_number().rem_euclid(7)) as usize
    }

    pub fn is_weekend(&self) -> bool {
        self.weekday() >= 5
    }

    pub fn upcoming_festivals(&self) -> Vec<(String, f64)> {
        let mut v: Vec<(String, f64)> = FESTIVALS
            .iter()
            .map(|(at, n, _, _)| {
                let mut y = self.year.floor() + at;
                if y < self.year {
                    y += 1.0;
                }
                (n.to_string(), y)
            })
            .collect();
        if self.civic.policy.as_deref() == Some("festivals") {
            let mut y = self.year.floor() + 0.55;
            if y < self.year {
                y += 1.0;
            }
            v.push(("Mayor's Summer Gala".into(), y));
        }
        v.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
        v
    }

    pub(super) fn festival_calendar(&mut self, prev_year: f64) {
        let now = self.year;
        let mut list: Vec<(f64, &str, PlaceKind, [&str; 3])> = FESTIVALS.to_vec();
        if self.civic.policy.as_deref() == Some("festivals") {
            list.push((0.55, "Mayor's Summer Gala", PlaceKind::Park, ["a free feast paid by Town Hall", "a brass band", "the mayor dancing badly"]));
        }
        for (at, name, kind, bits) in list {
            if (now - at).floor() > (prev_year - at).floor() {
                self.festival(name, kind, &bits);
            }
        }
    }

    fn festival(&mut self, name: &str, kind: PlaceKind, bits: &[&str; 3]) {
        if name == "Mayor's Summer Gala" && self.civic.politics.budget_alert >= 3 {
            let th = self.town_hall();
            self.log("budget_cut", self.civic.mayor.unwrap_or(GOD_ID), None, Some(th), "The Mayor's Summer Gala is cancelled: Eden can't afford it this year.".into(), serde_json::json!({}));
            return;
        }
        let place = if kind == PlaceKind::Office { self.town_hall() } else { self.place_of(kind) };
        let ids: Vec<AgentId> = self.agents.values().filter(|a| a.status == Status::Alive && !a.busy).map(|a| a.id).collect();
        let until = self.year + 1.0 / 365.0;
        for id in &ids {
            if let Some(a) = self.agents.get_mut(id) {
                a.plan = Some(Plan { place, until, what: name.into(), from: 12.0 });
                a.mood = lift(a.mood, 0.1);
                a.social = (a.social + 0.3).min(1.0);
            }
        }
        if name == "Mayor's Summer Gala" {
            self.book("summer gala", -300.0);
        }
        let n = ids.len();
        let bit = pick(bits);
        let pn = self.place_name(place);
        self.log("festival", self.civic.mayor.unwrap_or(GOD_ID), None, Some(place), format!("{name} at {pn}: {bit}. {n} souls come out."), json!({"name": name}));
        // A star of the day, by talent.
        let star = ids
            .iter()
            .filter_map(|i| self.agents.get(i).map(|a| (a.id, a.talents.iter().max_by(|x, y| x.1.partial_cmp(y.1).unwrap()).map(|(k, v)| (k.clone(), *v)))))
            .filter_map(|(i, t)| t.map(|t| (i, t)))
            .filter(|(_, (_, v))| *v > 0.7)
            .max_by(|a, b| a.1.1.partial_cmp(&b.1.1).unwrap());
        if let Some((s, (talent, _))) = star {
            if chance(0.6) {
                let sn = self.name(s);
                let did = talent_show(&talent);
                self.log("talent_show", s, None, Some(place), format!("At the {name}, {sn} {did}."), json!({"talent": talent}));
                self.feel(s, "proud");
            }
        }
    }

    /// A weekend morning: friends plan a day out together.
    pub(super) fn plan_day_outs(&mut self) {
        let ids: Vec<AgentId> = self.agents.values().filter(|a| a.status == Status::Alive && a.is_adult() && !a.busy && a.jailed_until <= self.year).map(|a| a.id).collect();
        let mut booked: std::collections::BTreeSet<AgentId> = Default::default();
        let until = self.year + 1.0 / 365.0;
        for id in ids {
            if booked.contains(&id) || self.agents[&id].plan.as_ref().is_some_and(|p| p.until > self.year) {
                continue;
            }
            let ex = self.agents[&id].traits.extraversion as f64;
            if !chance(0.12 + 0.25 * ex) {
                continue;
            }
            let friends: Vec<AgentId> = self.pals(id, 0.25, 4).into_iter().filter(|f| !booked.contains(f) && self.agents[f].is_adult()).collect();
            if friends.is_empty() {
                continue;
            }
            let sporty = self.agents[&id].talents.get("sports").copied().unwrap_or(0.0) > 0.5;
            let (kind, what, cost) = if sporty && chance(0.6) {
                (PlaceKind::Sports, "a match at the Sports Ground", 0.0f64)
            } else {
                *[
                    (PlaceKind::Park, "a picnic by Lakeside Park", 8.0),
                    (PlaceKind::Park, "a hike up Quiet Hill", 0.0),
                    (PlaceKind::Park, "fishing at the lake", 3.0),
                    (PlaceKind::Cafe, "a long brunch at the cafe", 15.0),
                    (PlaceKind::Sports, "a kickabout at the Sports Ground", 0.0),
                    (PlaceKind::Pub, "a pub quiz", 10.0),
                ]
                .get(rand::random_range(0..6))
                .unwrap()
            };
            let place = if what.contains("Lakeside") {
                self.places.iter().find(|p| p.name.contains("Lakeside")).map(|p| p.id).unwrap_or_else(|| self.place_of(kind))
            } else {
                self.place_of(kind)
            };
            let mut group = friends.clone();
            group.push(id);
            for g in &group {
                booked.insert(*g);
                if let Some(a) = self.agents.get_mut(g) {
                    a.plan = Some(Plan { place, until, what: what.into(), from: 10.0 });
                    a.money -= cost.min(a.money.max(0.0));
                }
            }
            let names: Vec<String> = friends.iter().map(|f| self.name(*f).split(' ').next().unwrap_or("").to_string()).collect();
            let n = self.name(id);
            self.log("day_out", id, friends.first().copied(), Some(place), format!("{n} planned {what} with {} this weekend.", names.join(", ")), json!({"group": group, "what": what}));
            for g in &group {
                self.feel(*g, "excited");
            }
        }
    }

    /// Weekend afternoons at the Sports Ground: a match if enough turn up.
    pub(super) fn sports_tick(&mut self, hour: f64) {
        if !self.is_weekend() || !(11.0..17.0).contains(&hour) {
            return;
        }
        let Some(ground) = self.places.iter().find(|p| p.kind == PlaceKind::Sports).map(|p| p.id) else { return };
        let day = self.day_number();
        if self.civic.last_match == day {
            return;
        }
        let mut players: Vec<AgentId> = self.agents.values().filter(|a| a.status == Status::Alive && a.location == ground && a.age_years >= 10.0).map(|a| a.id).collect();
        if players.len() < 4 {
            return;
        }
        self.civic.last_match = day;
        // Shuffle, then split.
        for i in (1..players.len()).rev() {
            players.swap(i, rand::random_range(0..=i));
        }
        let half = players.len() / 2;
        let (red, blue) = players.split_at(half);
        let skill = |w: &World, t: &[AgentId]| -> f64 {
            t.iter().map(|i| w.agents[i].talents.get("sports").copied().unwrap_or(0.2) as f64 + w.agents[i].energy as f64 * 0.3).sum::<f64>() / t.len().max(1) as f64
        };
        let (sr, sb) = (skill(self, red), skill(self, blue));
        let goals = |s: f64| -> u32 { (0..5).filter(|_| chance(0.15 + 0.35 * s)).count() as u32 };
        let (gr, gb) = (goals(sr), goals(sb));
        let mvp = *players
            .iter()
            .max_by(|a, b| {
                let ta = self.agents[a].talents.get("sports").copied().unwrap_or(0.0) + rf(0.0, 0.4);
                let tb = self.agents[b].talents.get("sports").copied().unwrap_or(0.0) + rf(0.0, 0.4);
                ta.partial_cmp(&tb).unwrap()
            })
            .unwrap();
        let cap = |w: &World, t: &[AgentId]| w.name(t[0]).split(' ').next().unwrap_or("").to_string();
        let (rc, bc) = (cap(self, red), cap(self, blue));
        let mn = self.name(mvp);
        let result = if gr == gb { "a draw".to_string() } else if gr > gb { format!("{rc}'s side won") } else { format!("{bc}'s side won") };
        self.log(
            "match",
            mvp,
            None,
            Some(ground),
            format!("Weekend match at the Sports Ground, {} players: {rc}'s side {gr} – {gb} {bc}'s side ({result}). Player of the match: {mn}.", players.len()),
            json!({"red": red, "blue": blue, "score": [gr, gb], "mvp": mvp}),
        );
        for p in &players {
            let won = (red.contains(p) && gr > gb) || (blue.contains(p) && gb > gr);
            if let Some(a) = self.agents.get_mut(p) {
                a.energy = (a.energy - 0.25).max(0.0);
                a.social = (a.social + 0.3).min(1.0);
                a.mood = lift(a.mood, if won { 0.12 } else { 0.04 });
                let t = a.talents.entry("sports".into()).or_insert(0.1);
                *t = (*t + 0.006 * (1.0 - *t)).min(1.0);
            }
            self.feel(*p, if won { "joyful" } else { "playful" });
        }
        // Teammates bond.
        for team in [red, blue] {
            for i in 0..team.len() {
                for j in i + 1..team.len() {
                    let r = self.rel(team[i], team[j]);
                    r.affinity = (r.affinity + 0.03).min(1.0);
                }
            }
        }
        self.feel(mvp, "proud");
        if chance(0.12) {
            let hurt = players[rand::random_range(0..players.len())];
            let hn = self.name(hurt);
            let what = pick(&["twisted an ankle", "took a ball to the face", "pulled a hamstring", "collided with a teammate"]);
            if let Some(a) = self.agents.get_mut(&hurt) {
                a.health = (a.health - 0.15).max(0.1);
            }
            self.log("accident", hurt, None, Some(ground), format!("{hn} {what} during the match."), json!({"severity": 0.15, "fatal": false}));
        }
    }

    // ---------- talents ----------

    pub(super) fn init_talents(&mut self, id: AgentId) {
        let Some(a) = self.agents.get(&id) else { return };
        if !a.talents.is_empty() {
            return;
        }
        let b = a.backstory.to_lowercase();
        let t = a.traits.clone();
        let smarts = a.tier.smarts();
        let mut m: BTreeMap<String, f32> = BTreeMap::new();
        for k in TALENTS {
            let mut v = rf(0.0, 0.35);
            v += match k {
                "music" | "painting" | "storytelling" => 0.3 * t.openness,
                "comedy" => 0.3 * t.extraversion,
                "selling" => 0.25 * t.extraversion + 0.1 * t.conscientiousness,
                "sports" => 0.3 * (1.0 - t.neuroticism),
                "carpentry" | "cooking" => 0.25 * t.conscientiousness,
                "gardening" => 0.2 * t.agreeableness,
                "healing" => 0.3 * t.agreeableness,
                "science" => 0.4 * smarts,
                _ => 0.0,
            };
            let hint = match k {
                "cooking" => b.contains("cook") || b.contains("bak") || b.contains("food"),
                "music" => b.contains("music") || b.contains("sing") || b.contains("song"),
                "sports" => b.contains("athlet") || b.contains("sport") || b.contains("run"),
                "painting" => b.contains("paint") || b.contains("art"),
                "carpentry" => b.contains("build") || b.contains("craft") || b.contains("wood"),
                "gardening" => b.contains("garden") || b.contains("flower") || b.contains("farm"),
                "comedy" => b.contains("joke") || b.contains("funny") || b.contains("laugh"),
                "science" => b.contains("curious") || b.contains("scien") || b.contains("invent"),
                "selling" => b.contains("trade") || b.contains("merchant") || b.contains("ambitious") || b.contains("business"),
                "healing" => b.contains("heal") || b.contains("care") || b.contains("nurse"),
                "storytelling" => b.contains("stor") || b.contains("book") || b.contains("dream"),
                _ => false,
            };
            if hint {
                v += 0.35;
            }
            m.insert(k.into(), v.clamp(0.0, 1.0));
        }
        self.agents.get_mut(&id).unwrap().talents = m;
    }

    pub fn best_talents(&self, id: AgentId, n: usize) -> Vec<(String, f32)> {
        let Some(a) = self.agents.get(&id) else { return vec![] };
        let mut v: Vec<(String, f32)> = a.talents.iter().map(|(k, v)| (k.clone(), *v)).collect();
        v.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        v.truncate(n);
        v
    }

    /// During a chat: the more gifted one may pass something on.
    pub(super) fn maybe_teach(&mut self, a: AgentId, b: AgentId, place: u32) {
        if !chance(0.05) {
            return;
        }
        let gap = |w: &World, t: AgentId, s: AgentId| -> Option<(String, f32)> {
            let (ta, sa) = (&w.agents[&t].talents, &w.agents[&s].talents);
            ta.iter().map(|(k, v)| (k.clone(), v - sa.get(k).copied().unwrap_or(0.0))).filter(|(_, g)| *g > 0.3).max_by(|x, y| x.1.partial_cmp(&y.1).unwrap())
        };
        let (teacher, student, (talent, g)) = match (gap(self, a, b), gap(self, b, a)) {
            (Some(x), Some(y)) => {
                if x.1 >= y.1 { (a, b, x) } else { (b, a, y) }
            }
            (Some(x), None) => (a, b, x),
            (None, Some(y)) => (b, a, y),
            _ => return,
        };
        let aff = self.rels.get(&key(a, b)).map(|r| r.affinity).unwrap_or(0.0);
        if aff < 0.1 {
            return;
        }
        let gain = g * 0.04;
        if let Some(s) = self.agents.get_mut(&student) {
            let v = s.talents.entry(talent.clone()).or_insert(0.0);
            *v = (*v + gain * (1.0 - *v)).min(1.0);
        }
        {
            let r = self.rel(a, b);
            r.affinity = (r.affinity + 0.03).min(1.0);
            r.trust = (r.trust + 0.02).min(1.0);
        }
        if chance(0.35) {
            let (tn, sn) = (self.name(teacher), self.name(student));
            let how = teach_line(&talent);
            self.log("taught", teacher, Some(student), Some(place), format!("{tn} taught {sn} {how}."), json!({"talent": talent, "gain": gain}));
            if let Some(s) = self.agents.get_mut(&student) {
                s.remember(format!("{tn} taught me {how}."));
            }
            self.feel(student, "grateful");
        }
    }

    /// How much someone's gifts help at their job.
    pub(super) fn job_talent(&self, id: AgentId) -> f32 {
        let Some(a) = self.agents.get(&id) else { return 0.0 };
        let kind = a.workplace.and_then(|w| self.places.get(w as usize)).map(|p| p.kind);
        let k = match kind {
            Some(PlaceKind::Hospital) => "healing",
            Some(PlaceKind::ResearchLab) => "science",
            Some(PlaceKind::Workshop) => "carpentry",
            Some(PlaceKind::Supermarket) => "selling",
            Some(PlaceKind::Cafe) | Some(PlaceKind::Restaurant) => "cooking",
            Some(PlaceKind::Pub) => "music",
            _ => "storytelling",
        };
        a.talents.get(k).copied().unwrap_or(0.0)
    }

    /// A musician (or comic) at the pub may play for the room.
    pub(super) fn pub_gig(&mut self, id: AgentId, pub_: u32) {
        let Some(a) = self.agents.get(&id) else { return };
        let (music, comedy) = (a.talents.get("music").copied().unwrap_or(0.0), a.talents.get("comedy").copied().unwrap_or(0.0));
        let (talent, v) = if music >= comedy { ("music", music) } else { ("comedy", comedy) };
        if v < 0.6 || !chance(0.06) {
            return;
        }
        let n = a.name.clone();
        let crowd: Vec<AgentId> = self.agents.values().filter(|o| o.id != id && o.location == pub_ && o.status == Status::Alive).map(|o| o.id).collect();
        let tips = crowd.len() as f64 * rf(1.0, 4.0) as f64;
        if let Some(a) = self.agents.get_mut(&id) {
            a.earn("tips", tips);
            let t = a.talents.entry(talent.into()).or_insert(0.0);
            *t = (*t + 0.005 * (1.0 - *t)).min(1.0);
        }
        for c in &crowd {
            if let Some(o) = self.agents.get_mut(c) {
                o.mood = lift(o.mood, 0.05);
            }
            let r = self.rel(id, *c);
            r.affinity = (r.affinity + 0.02).min(1.0);
        }
        let what = if talent == "music" {
            pick(&["played guitar", "sang an old folk song", "played the fiddle", "sang a song they wrote themselves"])
        } else {
            pick(&["did a set of stand-up", "told a story that had the room in tears of laughter", "did impressions of half the town"])
        };
        self.log("gig", id, None, Some(pub_), format!("{n} {what} at The Crooked Pint; {} listened and tipped ${tips:.0}.", crowd.len()), json!({"talent": talent, "tips": tips}));
        self.feel(id, "proud");
    }

    pub(super) fn ensure_place(&mut self, name: &str, kind: PlaceKind) {
        if !self.places.iter().any(|p| p.kind == kind) {
            let id = self.places.len() as u32;
            self.places.push(Place { id, name: name.into(), kind });
        }
    }
}

fn talent_show(t: &str) -> &'static str {
    match t {
        "music" => "played a song that had everyone dancing",
        "cooking" => "won the cooking contest",
        "sports" => "won every race",
        "painting" => "painted a mural everyone stopped to admire",
        "carpentry" => "built the stage everyone stood on",
        "gardening" => "won best flowers",
        "comedy" => "had the whole crowd in stitches",
        "science" => "showed off a dazzling experiment",
        "selling" => "sold out their stall in an hour",
        "healing" => "patched up three scraped knees and a sprain",
        _ => "told a story the children will remember for years",
    }
}

fn teach_line(t: &str) -> &'static str {
    match t {
        "music" => "a few chords on the guitar",
        "cooking" => "a family recipe",
        "sports" => "how to kick a ball properly",
        "painting" => "how to mix colours",
        "carpentry" => "how to plane a board straight",
        "gardening" => "how to keep tomatoes alive",
        "comedy" => "how to land a joke",
        "science" => "a trick for thinking through problems",
        "selling" => "how to close a sale",
        "healing" => "how to dress a wound",
        _ => "how to tell a good story",
    }
}
