use crate::model::Gender;

const MALE: &[&str] = &[
    "Aarav", "Leo", "Kai", "Rohan", "Theo", "Omar", "Felix", "Arjun", "Milo", "Ezra", "Hugo", "Vikram",
    "Silas", "Jonah", "Ravi", "Luca", "Noah", "Kabir", "Elias", "Dev", "Otto", "Ishaan", "Rafael", "Nikhil",
];
const FEMALE: &[&str] = &[
    "Mira", "Ada", "Zara", "Ananya", "Iris", "Nora", "Leela", "Ivy", "Sana", "Clara", "Freya", "Priya",
    "Luna", "Esha", "Maya", "Talia", "Noor", "Elena", "Kiara", "Rhea", "Yara", "Aditi", "Hazel", "Juno",
];
const FAMILY: &[&str] = &[
    "Sharma", "Okafor", "Lindqvist", "Moreau", "Tanaka", "Reyes", "Kapoor", "Novak", "Haddad", "Bauer",
    "Iyer", "Costa", "Mehta", "Quinn", "Varga", "Adeyemi", "Sato", "Ferreira", "Rao", "Kowalski",
];

pub fn first(g: Gender) -> &'static str {
    let l = if g == Gender::Male { MALE } else { FEMALE };
    l[rand::random_range(0..l.len())]
}

pub fn family() -> &'static str {
    FAMILY[rand::random_range(0..FAMILY.len())]
}

pub const BACKSTORIES: &[&str] = &[
    "dreams of building something that outlives them",
    "loves quiet mornings and strong tea",
    "is fascinated by how things work and takes everything apart",
    "wants a big family more than anything",
    "is restless and hungry for adventure",
    "keeps a notebook of every conversation they have",
    "is secretly afraid of being forgotten",
    "believes the god is watching and tries to be good",
    "doubts the god exists at all",
    "is a hopeless romantic",
    "is ambitious and wants to be the richest in town",
    "loves gardening in the park",
    "wants to cure every disease at the research lab",
    "is shy but deeply loyal to friends",
    "tells terrible jokes and laughs at them first",
];

pub fn backstory() -> &'static str {
    BACKSTORIES[rand::random_range(0..BACKSTORIES.len())]
}
