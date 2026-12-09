//! Which quarter of town every place stands in. The server works this out
//! once and sends it with each place, so the terminal map and the web city
//! always agree on where things go; each then draws its own plan from it.

/// The quarters, by number. Buda is the west bank, Pest the east.
pub const NAMES: [&str; 19] = [
    "FOUNDERS' SQUARE", "PEST TENEMENTS", "UNIVERSITY QUARTER", "BUDA VILLAS", "CITY PARK", "CIVIC QUARTER", "AIRPORT FIELDS",
    "ÓBUDA WORKS", "PEST WORKS", "CANAL YARDS", "BUDA HILLS", "CASTLE HILL", "MARGARET ISLAND", "TECH PARK", "PUBLIC WORKS",
    "MARKET HALLS", "CSEPEL WORKS", "PRINTERS' ROW", "BUSINESS PARK",
];
pub const TECH_PARK: usize = 13;
/// The power station, the waterworks and the sewage works stand outside the town.
pub const PUBLIC_WORKS: usize = 14;
/// Companies stand in the works quarter of their trade.
pub const MARKET_HALLS: usize = 15;
pub const CSEPEL_WORKS: usize = 16;
pub const PRINTERS_ROW: usize = 17;
/// Out of town by the highway: companies that sell to other businesses, on cheap land.
pub const BUSINESS_PARK: usize = 18;

/// Which works quarter a company's trade puts it in, read from its name:
/// food in the market halls, light and power at Csepel, print and games on
/// Printers' Row, medicine in the Pest works, and the rest (wheels, metal,
/// anything else) in the Óbuda works.
pub fn trade_of(name: &str) -> usize {
    let n = name.to_lowercase();
    let has = |ws: &[&str]| ws.iter().any(|w| n.contains(w));
    if has(&["pantry", "bakery", "kitchen", "food", "farm", "brew", "grocer", "dairy", "orchard", "fish", "butcher", "tea", "coffee"]) {
        MARKET_HALLS
    } else if has(&["light", "candle", "lamp", "energy", "power", "battery", "solar", "peat", "gas", "electric"]) {
        CSEPEL_WORKS
    } else if has(&["press", "games", "print", "book", "paper", "studio", "media", "art", "music", "toy"]) {
        PRINTERS_ROW
    } else if has(&["apothecary", "clinic", "pharma", "medic", "health", "remed", "herb"]) {
        8
    } else {
        7
    }
}

/// The quarter a kind of place belongs to. Buda: the castle hill, the
/// university, villas, the hills; Pest: the square on the riverbank, the civic
/// quarter, tenements, City Park, the tech park, the works and the airport out
/// on the edge; parks on Margaret Island in the river. Anything else is a
/// company (7), shared later between the Óbuda and Pest works.
pub fn district_of(role: &str) -> usize {
    match role {
        "town_hall" | "court" | "exchange" | "bank" | "metro" => 0,
        "shop" | "cafe" | "pub" | "restaurant" | "store" | "showroom" => 0, // shops and cafés line the square
        "palace" | "chapel" | "hotel" => 11,
        "school" | "university" | "lab" => 2,
        // Tech companies have a park of their own, out past the works.
        "tech_works" | "tech_lab" => TECH_PARK,
        "home" => 3,
        "park" | "sports" | "cruise" => 12, // the cruise pier is on Margaret Island
        "cemetery" | "estate" | "hut" | "cablecar" | "ski" => 10,
        "baths" => 4,
        "market" => 0,
        "museum" => 11,
        "attraction" => 4,
        "police" | "jail" | "rehab" | "hospital" | "office" | "venture" | "fire" => 5,
        "depot" | "mill" => 9,
        "power" | "water" | "sewer" | "waste" => PUBLIC_WORKS, // the power station stands out by the canal
        "airport" | "railway" | "port" => 6, // out on the edge of town, with room for runways
        "factory" | "transit" | "carworks" => 8,
        _ => 7,
    }
}

/// Hands every place its quarter, in the order given (the town's own order).
/// Each place is (role, what a building site is for, name).
pub fn assign<'a>(places: impl Iterator<Item = (&'a str, &'a str, &'a str)>) -> Vec<usize> {
    let mut homes = 0usize;
    places
        .map(|(role, site_for, name)| {
            // A building site stands where the finished building will go.
            let target = if role == "construction" { site_for } else { role };
            let mut d = district_of(target);
            if d == 7 && target == "company" {
                d = trade_of(name);
            }
            // The park with the lake is City Park, out at the end of the avenue.
            if target == "park" && name.contains("Lake") {
                d = 4;
            }
            // Homes take turns: villas on the Buda hillside, tenements in Pest, houses up in the Buda hills.
            if d == 3 {
                d = [3, 1, 10][homes % 3];
                homes += 1;
            }
            d
        })
        .collect()
}
