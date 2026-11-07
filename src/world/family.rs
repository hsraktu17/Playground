//! Family tree: lineage is recorded on every birth (parents/children);
//! this turns it into trees for the API, CLI and TUI.

use super::*;
use serde_json::{json, Value};

impl World {
    fn person(&self, id: AgentId) -> Value {
        let Some(a) = self.agents.get(&id) else { return json!({"id": id}) };
        json!({"id": id, "name": a.name, "gender": a.gender, "age": a.age_years, "alive": a.status != Status::Dead,
               "tier": a.tier, "generation": a.generation, "spouse": a.spouse.map(|s| self.name(s)), "partner": a.partner.map(|s| self.name(s)),
               "cause_of_death": a.cause_of_death})
    }

    fn descend(&self, id: AgentId, depth: u32) -> Value {
        let mut p = self.person(id);
        if depth < 5 {
            let kids: Vec<Value> = self.agents.get(&id).map(|a| a.children.iter().map(|c| self.descend(*c, depth + 1)).collect()).unwrap_or_default();
            p["children"] = json!(kids);
        }
        p
    }

    fn ascend(&self, id: AgentId, depth: u32) -> Value {
        let mut p = self.person(id);
        if depth < 3 {
            let ps: Vec<Value> = self.agents.get(&id).map(|a| a.parents.iter().map(|x| self.ascend(*x, depth + 1)).collect()).unwrap_or_default();
            p["parents"] = json!(ps);
        }
        p
    }

    pub fn siblings(&self, id: AgentId) -> Vec<AgentId> {
        let Some(a) = self.agents.get(&id) else { return vec![] };
        let mut v: Vec<AgentId> = a.parents.iter().filter_map(|p| self.agents.get(p)).flat_map(|p| p.children.iter().copied()).filter(|c| *c != id).collect();
        v.sort();
        v.dedup();
        v
    }

    pub fn family_tree(&self, id: AgentId) -> Value {
        json!({"person": self.person(id), "ancestors": self.ascend(id, 0)["parents"].clone(),
               "siblings": self.siblings(id).iter().map(|s| self.person(*s)).collect::<Vec<_>>(),
               "descendants": self.descend(id, 0)["children"].clone(), "lines": self.tree_lines(id)})
    }

    fn label(&self, id: AgentId) -> String {
        let Some(a) = self.agents.get(&id) else { return format!("#{id}") };
        let g = if a.gender == Gender::Female { "♀" } else { "♂" };
        let dead = if a.status == Status::Dead { " ✝" } else { "" };
        let mate = a.spouse.map(|s| format!(" ⚭ {}", self.name(s))).or_else(|| a.partner.map(|s| format!(" ♥ {}", self.name(s)))).unwrap_or_default();
        format!("{g} {} ({:.0}){dead}{mate}", a.name, a.age_years)
    }

    fn tree_down(&self, id: AgentId, prefix: &str, last: bool, out: &mut Vec<String>, depth: u32, root: bool) {
        self.tree_down_from(id, None, prefix, last, out, depth, root)
    }

    fn tree_down_from(&self, id: AgentId, from: Option<AgentId>, prefix: &str, last: bool, out: &mut Vec<String>, depth: u32, root: bool) {
        let branch = if root { "" } else if last { "└─ " } else { "├─ " };
        // Name the other parent when it isn't the parent's current partner.
        let other = from.and_then(|p| {
            let a = self.agents.get(&id)?;
            let o = a.parents.iter().copied().find(|x| *x != p)?;
            let mate = self.agents.get(&p).and_then(|pp| pp.spouse.or(pp.partner));
            (mate != Some(o)).then(|| format!("  · other parent: {}", self.name(o)))
        }).unwrap_or_default();
        out.push(format!("{prefix}{branch}{}{other}", self.label(id)));
        if depth >= 6 {
            return;
        }
        let kids = self.agents.get(&id).map(|a| a.children.clone()).unwrap_or_default();
        let next = if root { prefix.to_string() } else { format!("{prefix}{}", if last { "   " } else { "│  " }) };
        for (i, k) in kids.iter().enumerate() {
            self.tree_down_from(*k, Some(id), &next, i + 1 == kids.len(), out, depth + 1, false);
        }
    }

    /// Text tree centred on someone: grandparents → parents → them (+siblings) → descendants.
    pub fn tree_lines(&self, id: AgentId) -> Vec<String> {
        let mut out = vec![];
        let Some(a) = self.agents.get(&id) else { return out };
        let gps: Vec<AgentId> = a.parents.iter().filter_map(|p| self.agents.get(p)).flat_map(|p| p.parents.clone()).collect();
        if !gps.is_empty() {
            out.push(format!("Grandparents: {}", gps.iter().map(|g| self.label(*g)).collect::<Vec<_>>().join(", ")));
        }
        if !a.parents.is_empty() {
            out.push(format!("Parents: {}", a.parents.iter().map(|g| self.label(*g)).collect::<Vec<_>>().join(" + ")));
        }
        let sib = self.siblings(id);
        if !sib.is_empty() {
            out.push(format!("Siblings: {}", sib.iter().map(|g| self.label(*g)).collect::<Vec<_>>().join(", ")));
        }
        if !out.is_empty() {
            out.push(String::new());
        }
        self.tree_down(id, "", true, &mut out, 0, true);
        out
    }

    /// Every family line in Eden, from its founders (people with no recorded parents
    /// who have children), as text trees. Couples are shown once.
    pub fn all_families(&self) -> Vec<Vec<String>> {
        let mut seen = std::collections::BTreeSet::new();
        let mut v = vec![];
        for a in self.agents.values() {
            if !a.parents.is_empty() || a.children.is_empty() || seen.contains(&a.id) {
                continue;
            }
            seen.insert(a.id);
            for c in &a.children {
                if let Some(ch) = self.agents.get(c) {
                    seen.extend(ch.parents.iter().copied());
                }
            }
            let mut out = vec![];
            self.tree_down(a.id, "", true, &mut out, 0, true);
            v.push(out);
        }
        v
    }
}
