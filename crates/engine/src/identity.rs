//! Who the player is: gender, face, where they come from and how they carry themselves.

use serde::{Deserialize, Serialize};

/// Also decides grammar: French agreement (resté, restée, resté·e) and gendered titles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Gender {
    #[default]
    Man,
    Woman,
    NonBinary,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Background {
    /// Born on the block: the neighbourhood already knows you.
    #[default]
    Block,
    /// Two years in juvie: the street respects you, the police know your face.
    Juvie,
    /// Came in on a Greyhound with savings: nobody knows you, but you have cash.
    Greyhound,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Temperament {
    /// Every rise in heat is one point smaller.
    #[default]
    Cool,
    /// Better odds taking corners, but every rise in heat is one point bigger.
    Hothead,
    /// Recruits cost less.
    Smooth,
    /// Laying low cools much more.
    Careful,
}

/// Player portraits, served from `/cast/{id}.webp`. The first is the default.
pub const PORTRAITS: [&str; 8] = [
    "you",
    "p-larin",
    "p-glasses",
    "p-daniel",
    "p-katrin",
    "p-helen",
    "p-daria",
    "p-dana",
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Identity {
    pub gender: Gender,
    pub portrait: String,
    pub background: Background,
    pub temperament: Temperament,
}

impl Default for Identity {
    fn default() -> Self {
        Identity {
            gender: Gender::Man,
            portrait: PORTRAITS[0].into(),
            background: Background::Block,
            temperament: Temperament::Cool,
        }
    }
}

impl Identity {
    /// Reads the four choices from the join form; `None` if any is unknown.
    pub fn parse(
        gender: &str,
        portrait: &str,
        background: &str,
        temperament: &str,
    ) -> Option<Self> {
        let gender = match gender {
            "man" => Gender::Man,
            "woman" => Gender::Woman,
            "nonbinary" => Gender::NonBinary,
            _ => return None,
        };
        let background = match background {
            "block" => Background::Block,
            "juvie" => Background::Juvie,
            "greyhound" => Background::Greyhound,
            _ => return None,
        };
        let temperament = match temperament {
            "cool" => Temperament::Cool,
            "hothead" => Temperament::Hothead,
            "smooth" => Temperament::Smooth,
            "careful" => Temperament::Careful,
            _ => return None,
        };
        PORTRAITS.contains(&portrait).then(|| Identity {
            gender,
            portrait: portrait.into(),
            background,
            temperament,
        })
    }
}

impl crate::World {
    /// The heir steps in with the gender and face the player gives them; closes the handover card.
    pub fn meet_heir(
        &mut self,
        id: &str,
        gender: &str,
        portrait: &str,
    ) -> Result<(), crate::GameError> {
        let who = Identity::parse(gender, portrait, "block", "cool")
            .ok_or(crate::GameError::ChoiceClosed)?;
        let p = self.player_mut(id)?;
        if !p.life.succession.as_ref().is_some_and(|s| s.took_over) {
            return Err(crate::GameError::ChoiceClosed);
        }
        p.identity.gender = who.gender;
        p.identity.portrait = who.portrait;
        self.clear_succession(id)
    }
}

/// Resolves gendered markers: `[m|f]` or `[m|f|n]`.
///
/// Without an explicit third form, non-binary players get an inclusive form built from the
/// other two: `resté[|e]` gives `resté·e`, `[petit|petite]` gives `petit·e`.
pub fn gendered(text: &str, gender: Gender) -> String {
    if !text.contains('[') {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find(']') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let forms: Vec<&str> = after[..close].split('|').collect();
        match forms.as_slice() {
            [m, f] | [m, f, _] => out.push_str(&match (gender, forms.get(2)) {
                (Gender::Man, _) => (*m).to_owned(),
                (Gender::Woman, _) => (*f).to_owned(),
                (Gender::NonBinary, Some(n)) => (*n).to_owned(),
                (Gender::NonBinary, None) => inclusive(m, f),
            }),
            _ => out.push_str(&rest[open..open + close + 2]),
        }
        rest = &after[close + 1..];
    }
    out.push_str(rest);
    out
}

fn inclusive(m: &str, f: &str) -> String {
    match f.strip_prefix(m) {
        Some(tail) if !tail.is_empty() => format!("{m}·{tail}"),
        _ => format!("{m}·{f}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_follow_gender() {
        let s = "Tu es resté[|e] loin, [petit|petite].";
        assert_eq!(gendered(s, Gender::Man), "Tu es resté loin, petit.");
        assert_eq!(gendered(s, Gender::Woman), "Tu es restée loin, petite.");
        assert_eq!(
            gendered(s, Gender::NonBinary),
            "Tu es resté·e loin, petit·e."
        );
    }

    #[test]
    fn explicit_third_form_wins() {
        let s = "[Coursier|Coursière|Coursier·ère]";
        assert_eq!(gendered(s, Gender::Woman), "Coursière");
        assert_eq!(gendered(s, Gender::NonBinary), "Coursier·ère");
    }

    #[test]
    fn other_brackets_are_left_alone() {
        assert_eq!(gendered("[note] and [a", Gender::Woman), "[note] and [a");
        assert_eq!(gendered("no markers", Gender::Woman), "no markers");
    }

    #[test]
    fn identity_is_checked() {
        assert!(Identity::parse("woman", "p-katrin", "juvie", "hothead").is_some());
        assert!(Identity::parse("woman", "../etc", "juvie", "hothead").is_none());
        assert!(Identity::parse("robot", "you", "block", "cool").is_none());
    }
}
