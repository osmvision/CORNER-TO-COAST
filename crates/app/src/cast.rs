use crate::i18n::Lang;

pub struct Member {
    pub id: &'static str,
    pub name: (&'static str, &'static str),
    pub role: (&'static str, &'static str),
    pub face: bool,
}

const fn m(
    id: &'static str,
    name: (&'static str, &'static str),
    role: (&'static str, &'static str),
    face: bool,
) -> Member {
    Member {
        id,
        name,
        role,
        face,
    }
}

pub const CAST: &[Member] = &[
    m(
        "pops",
        ("Pops Ellery", "Pops Ellery"),
        ("Runs numbers since Truman", "Tient les paris depuis Truman"),
        true,
    ),
    m(
        "dutch",
        ("Dutch Mahler", "Dutch Mahler"),
        (
            "Ran Laundry Row for eleven years",
            "A tenu la rue des Laveries onze ans",
        ),
        true,
    ),
    m(
        "brody",
        ("Officer Hal Brody", "L'agent Hal Brody"),
        (
            "Walks the beat. Counts envelopes.",
            "Fait sa ronde. Compte les enveloppes.",
        ),
        true,
    ),
    m(
        "hale",
        ("Margaret Hale", "Margaret Hale"),
        ("Assistant U.S. Attorney", "Procureure fédérale adjointe"),
        true,
    ),
    m(
        "deacon",
        ("Deacon", "Deacon"),
        (
            "Careful. Smart. Never loud.",
            "Prudent. Malin. Jamais un mot plus haut que l'autre.",
        ),
        true,
    ),
    m(
        "lulu",
        ("Lulu Reyes", "Lulu Reyes"),
        ("Drives like the devil", "Conduit comme le diable"),
        true,
    ),
    m(
        "tommy",
        ("Tommy Vance", "Tommy Vance"),
        (
            "Huge. Loyal. Short fuse.",
            "Immense. Fidèle. La mèche courte.",
        ),
        true,
    ),
    m(
        "earl",
        ("Earl Duncan", "Earl Duncan"),
        ("Nineteen years on the line", "Dix-neuf ans à la chaîne"),
        true,
    ),
    m(
        "soldier",
        ("A soldier", "Un soldat"),
        ("Works for {power}", "Travaille pour {power}"),
        true,
    ),
    m(
        "reporter",
        ("Iris Calder", "Iris Calder"),
        (
            "Reporter, The Daily Ledger",
            "Journaliste, The Daily Ledger",
        ),
        true,
    ),
    m(
        "kim",
        ("Mr. Kim", "M. Kim"),
        (
            "Runs the grocery on your corner",
            "Tient l'épicerie de ton coin",
        ),
        false,
    ),
    m(
        "mom",
        ("Your mother", "Ta mère"),
        ("Knows more than she says", "En sait plus qu'elle n'en dit"),
        false,
    ),
    m(
        "robin",
        ("Robin", "Robin"),
        (
            "Your family. Watches everything.",
            "Ta famille. Observe tout.",
        ),
        false,
    ),
    m(
        "grace",
        ("Grace Kim", "Grace Kim"),
        ("Keeps Mr. Kim's books", "Tient les comptes de M. Kim"),
        false,
    ),
    m(
        "sol",
        ("Sol Herrera", "Sol Herrera"),
        (
            "Fixes engines at the cab stand",
            "Répare les moteurs à la station de taxis",
        ),
        false,
    ),
    m(
        "marcus",
        ("Marcus \u{201c}Rail\u{201d} Odell", "Marcus « Rail » Odell"),
        ("Runs the Rail Yards", "Tient les Voies ferrées"),
        false,
    ),
    m(
        "junie",
        ("Junie Odell", "Junie Odell"),
        ("The Odell name, next in line", "La relève des Odell"),
        false,
    ),
    m(
        "shaw",
        ("Leland Shaw", "Leland Shaw"),
        (
            "Kept the books for The Table",
            "Tenait les comptes de la Table",
        ),
        false,
    ),
    m(
        "marsh",
        ("Councilman Marsh", "Le conseiller Marsh"),
        (
            "City hall. Always campaigning.",
            "La mairie. Toujours en campagne.",
        ),
        false,
    ),
    m(
        "you",
        ("You", "Toi"),
        ("Sixteen, forty dollars", "Seize ans, quarante dollars"),
        true,
    ),
];

pub fn find(id: &str) -> Option<&'static Member> {
    CAST.iter().find(|c| c.id == id)
}

impl Member {
    pub fn name(&self, lang: Lang) -> &'static str {
        lang.of(self.name.0, self.name.1)
    }

    pub fn role(&self, lang: Lang) -> &'static str {
        lang.of(self.role.0, self.role.1)
    }

    pub fn src(&self) -> Option<String> {
        self.face.then(|| format!("/cast/{}.webp", self.id))
    }
}

/// A crew member's cast entry, matched on their first name.
pub fn crew(name: &str) -> Option<&'static Member> {
    find(&name.split_whitespace().next()?.to_lowercase())
}

/// The first crew member with a portrait, as a cast id.
pub fn crew_face(members: &[engine::CrewMember]) -> Option<&'static str> {
    members
        .iter()
        .filter_map(|c| crew(&c.name))
        .find(|m| m.face)
        .map(|m| m.id)
}
