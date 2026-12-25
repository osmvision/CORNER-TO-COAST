use std::sync::RwLock;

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
        true,
    ),
    m(
        "mom",
        ("Your mother", "Ta mère"),
        ("Knows more than she says", "En sait plus qu'elle n'en dit"),
        true,
    ),
    m(
        "robin",
        ("Robin", "Robin"),
        (
            "Your family. Watches everything.",
            "Ta famille. Observe tout.",
        ),
        true,
    ),
    m(
        "grace",
        ("Grace Kim", "Grace Kim"),
        ("Keeps Mr. Kim's books", "Tient les comptes de M. Kim"),
        true,
    ),
    m(
        "sol",
        ("Sol Herrera", "Sol Herrera"),
        (
            "Fixes engines at the cab stand",
            "Répare les moteurs à la station de taxis",
        ),
        true,
    ),
    m(
        "marcus",
        ("Marcus \u{201c}Rail\u{201d} Odell", "Marcus « Rail » Odell"),
        ("Runs the Rail Yards", "Tient les Voies ferrées"),
        true,
    ),
    m(
        "junie",
        ("Junie Odell", "Junie Odell"),
        ("The Odell name, next in line", "La relève des Odell"),
        true,
    ),
    m(
        "shaw",
        ("Leland Shaw", "Leland Shaw"),
        (
            "Kept the books for The Table",
            "Tenait les comptes de la Table",
        ),
        true,
    ),
    m(
        "marsh",
        ("Councilman Marsh", "Le conseiller Marsh"),
        (
            "City hall. Always campaigning.",
            "La mairie. Toujours en campagne.",
        ),
        true,
    ),
    m(
        "lark",
        ("Augustine Lark", "Augustine Lark"),
        (
            "Bought the Notary's house",
            "A racheté la maison du Notaire",
        ),
        false,
    ),
    m(
        "you",
        ("You", "Toi"),
        ("Sixteen, ten dollars", "Seize ans, dix dollars"),
        true,
    ),
];

/// Who has a second, grey-haired portrait (`<id>_old.webp`), and the year it takes over.
const AGED: [(&str, i32); 12] = [
    ("dutch", 1990),
    ("mom", 1990),
    ("brody", 1995),
    ("marsh", 2005),
    ("robin", 2005),
    ("grace", 2005),
    ("junie", 2005),
    ("tommy", 2005),
    ("lulu", 2005),
    ("deacon", 2005),
    ("hale", 2005),
    ("reporter", 2005),
];

pub fn find(id: &str) -> Option<&'static Member> {
    if id.starts_with("foe:") {
        return foe(id);
    }
    CAST.iter().find(|c| c.id == id)
}

/// Who somebody is, said once, the first time they speak: what a newcomer needs and no more.
pub fn introduction(id: &str) -> Option<(&'static str, &'static str)> {
    Some(match id {
        "pops" => (
            "Owns the corner store. Has seen every boss come and go.",
            "Tient l'épicerie du coin. A vu passer tous les chefs.",
        ),
        "dutch" => (
            "He runs this corner. You run his errands.",
            "Il tient ce coin. Tu fais ses courses.",
        ),
        "mom" => (
            "Raised you on her own. Never talks about before.",
            "T'a élevé[|e] seule. Ne parle jamais d'avant.",
        ),
        "robin" => (
            "Eleven years old. Your family. Shares your room.",
            "Onze ans. Ta famille. Dort dans ta chambre.",
        ),
        "marcus" => (
            "Runs the rail yards. Wants your street next.",
            "Tient les voies ferrées. Ta rue est la prochaine sur sa liste.",
        ),
        "junie" => (
            "Marcus Odell's kid, and heir to the yards.",
            "L'enfant de Marcus Odell, à qui les voies reviendront.",
        ),
        "brody" => (
            "The cop on your street. He can be paid.",
            "Le flic de ta rue. Il s'achète.",
        ),
        "hale" => (
            "A federal prosecutor. She can't be paid.",
            "Procureure fédérale. Elle ne s'achète pas.",
        ),
        "kim" => (
            "Runs the grocery on your street.",
            "Tient l'épicerie de ta rue.",
        ),
        "grace" => (
            "Mr. Kim's daughter. She counts everything.",
            "La fille de M. Kim. Elle compte tout.",
        ),
        "sol" => (
            "Fixes engines at the cab stand. Owes nobody.",
            "Répare des moteurs à la station de taxis. Ne doit rien à personne.",
        ),
        "deacon" => (
            "One of yours. He thinks before he talks.",
            "Il est des tiens. Il réfléchit avant de parler.",
        ),
        "lulu" => (
            "One of yours. She drives, fast.",
            "Elle est des tiens. Elle conduit, et vite.",
        ),
        "tommy" => (
            "One of yours. Big, loyal, quick to hit.",
            "Il est des tiens. Grand, loyal, prompt à cogner.",
        ),
        "earl" => (
            "Works the line at the plant. Speaks for the others.",
            "Travaille à l'usine. Parle pour les autres.",
        ),
        "reporter" => (
            "Writes for The Daily Ledger. She prints names.",
            "Écrit pour The Daily Ledger. Elle publie des noms.",
        ),
        "shaw" => (
            "Kept the books for America's biggest gangs.",
            "A tenu les comptes des plus grands gangs du pays.",
        ),
        "marsh" => (
            "A politician. Every favour has a price.",
            "Un politicien. Chaque service a son prix.",
        ),
        "lark" => (
            "Rich, polite, and he knew your name before you said it.",
            "Riche, poli, et il connaissait ton nom avant que tu le dises.",
        ),
        _ => return None,
    })
}

/// The rival, whose id spells out the gang they run and the face they wear: `foe:harbor:p-larin`.
/// Made once and kept: there are only so many bosses and faces.
fn foe(id: &str) -> Option<&'static Member> {
    static FOES: RwLock<Vec<&'static Member>> = RwLock::new(Vec::new());
    let known = |all: &[&'static Member]| all.iter().find(|m| m.id == id).copied();
    if let Some(m) = known(&FOES.read().ok()?) {
        return Some(m);
    }
    let mut parts = id.split(':').skip(1);
    let boss = engine::foe_boss(parts.next()?)?;
    let face = parts.next()?;
    if !engine::PORTRAITS.contains(&face) {
        return None;
    }
    let mut all = FOES.write().ok()?;
    if let Some(m) = known(&all) {
        return Some(m);
    }
    let made: &'static Member = Box::leak(Box::new(m(
        Box::leak(id.to_owned().into_boxed_str()),
        (&boss.name, &boss.name),
        ("Runs {rival}", "À la tête de {rival}"),
        true,
    )));
    all.push(made);
    Some(made)
}

impl Member {
    pub fn name(&self, lang: Lang) -> &'static str {
        lang.of(self.name.0, self.name.1)
    }

    pub fn role(&self, lang: Lang) -> &'static str {
        lang.of(self.role.0, self.role.1)
    }

    pub fn src(&self) -> Option<String> {
        self.face.then(|| format!("/cast/{}.webp", self.file()))
    }

    /// The file name of the portrait: the rival's is the last part of their id.
    fn file(&self) -> &'static str {
        self.id.rsplit(':').next().unwrap_or(self.id)
    }

    /// The portrait for that year: Robin starts as a child, and those who last grow old.
    pub fn src_in(&self, year: i32) -> Option<String> {
        let age = if self.id == "robin" && year <= 1986 {
            "_kid"
        } else if AGED.iter().any(|&(id, from)| id == self.id && year >= from) {
            "_old"
        } else {
            ""
        };
        self.face
            .then(|| format!("/cast/{}{age}.webp", self.file()))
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
