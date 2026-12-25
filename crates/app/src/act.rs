//! The short scene each energy action plays (js/act.js): it starts on the tap and ends with what
//! really happened, read from the player before and after.

use engine::{Act, Approach, Player, Tone};
use serde::Serialize;

use crate::cast;
use crate::i18n::{self, Key, Lang, t};

#[cfg(feature = "hydrate")]
mod js {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "/js/act.js")]
    extern "C" {
        #[wasm_bindgen(js_name = actStart)]
        pub fn act_start(json: &str);
        #[wasm_bindgen(js_name = actEnd)]
        pub fn act_end(json: &str);
        #[wasm_bindgen(js_name = actResult)]
        pub fn act_result(opening: &str, result: &str);
    }
}

#[derive(Serialize)]
struct Opening {
    act: String,
    cost: u8,
    lang: &'static str,
    heat: u8,
    /// Taking a corner: its name, and how.
    name: String,
    approach: String,
}

/// How an action went, as the scene shows it. It must agree with the Ledger's line.
#[derive(Debug, Default, PartialEq, Serialize)]
struct Outcome {
    good: bool,
    cash: i64,
    /// Heat before and after.
    was: u8,
    heat: u8,
    corners: u32,
    /// A sore loser pulled a knife over the dice.
    knife: bool,
    /// Who joined.
    #[serde(skip_serializing_if = "String::is_empty")]
    name: String,
    #[serde(rename = "trait")]
    trait_: String,
    face: Option<String>,
    label: &'static str,
    stamp: &'static str,
}

fn opening(act: Act, corner: Option<(&str, Approach)>, p: &Player, lang: Lang) -> String {
    let opening = Opening {
        act: format!("{act:?}"),
        cost: act.cost(),
        lang: lang.of("en", "fr"),
        heat: p.heat,
        name: corner
            .and_then(|(id, _)| {
                engine::corner(id)
                    .map(|c| c.name.clone())
                    .or_else(|| engine::spot_name(id, None))
            })
            .map(|name| lang.pick(&name).to_string())
            .unwrap_or_default(),
        approach: corner.map(|(_, a)| format!("{a:?}")).unwrap_or_default(),
    };
    serde_json::to_string(&opening).unwrap_or_default()
}

/// Plays the wait. `corner` is the corner's id and the approach, when taking one.
pub fn start(act: Act, corner: Option<(&str, Approach)>, p: &Player, lang: Lang) {
    let json = opening(act, corner, p, lang);
    #[cfg(feature = "hydrate")]
    js::act_start(&json);
    #[cfg(not(feature = "hydrate"))]
    let _ = json;
}

/// Ends it with the result, or with a shake of the head when the action was refused.
pub fn end(act: Act, players: Option<(&Player, &Player)>, lang: Lang) {
    let json = players
        .and_then(|(before, after)| outcome(act, before, after, lang))
        .and_then(|o| serde_json::to_string(&o).ok())
        .unwrap_or_default();
    #[cfg(feature = "hydrate")]
    js::act_end(&json);
    #[cfg(not(feature = "hydrate"))]
    let _ = json;
}

/// The result alone, right after a game that was played. Nothing won and nothing lost shows nothing.
pub fn result(
    act: Act,
    corner: Option<(&str, Approach)>,
    before: &Player,
    after: &Player,
    lang: Lang,
) {
    // A robbery ends on its own card, and plants no flag.
    let robbery = corner
        .and_then(|(id, _)| engine::parse_spot(id))
        .is_some_and(|(city, _)| (before.empire.war.as_ref()).is_none_or(|w| w.city != city));
    let Some(end) = outcome(act, before, after, lang).filter(|_| !robbery) else {
        return;
    };
    let idle = match act {
        Act::Dice | Act::Collect => end.good && end.cash == 0,
        Act::Recruit => end.name.is_empty(),
        // The Ledger's line says it: a corner left alone is neither a flag nor a cross.
        Act::TakeCorner => !end.good && after.cash == before.cash,
        Act::LayLow => false,
    };
    if idle {
        return;
    }
    let (start, end) = (
        opening(act, corner, before, lang),
        serde_json::to_string(&end).unwrap_or_default(),
    );
    #[cfg(feature = "hydrate")]
    js::act_result(&start, &end);
    #[cfg(not(feature = "hydrate"))]
    let _ = (start, end);
}

/// `None` when nothing was done: the Ledger has no new line.
fn outcome(act: Act, before: &Player, after: &Player, lang: Lang) -> Option<Outcome> {
    if before.ledger == after.ledger {
        return None;
    }
    let line = after.ledger.last()?;
    let new = after
        .crew
        .iter()
        .find(|c| act == Act::Recruit && before.crew.iter().all(|b| b.name != c.name));
    Some(Outcome {
        good: match act {
            // A plain "no" to a good talk is no flag in the ground either.
            Act::TakeCorner => {
                after.corners > before.corners
                    || (after.empire != before.empire && line.tone == Tone::Good)
            }
            _ => line.tone != Tone::Bad,
        },
        cash: match act {
            // A finished job pays too, and says so itself: show only what the line says.
            Act::Dice | Act::Collect => amount(&line.text.en),
            _ => (after.cash - before.cash).min(0),
        },
        was: before.heat,
        heat: after.heat,
        corners: after.corners,
        knife: act == Act::Dice && line.text.en.contains("knife"),
        name: new.map(|c| c.name.clone()).unwrap_or_default(),
        trait_: new
            .map(|c| i18n::trait_name(lang, c.trait_).to_string())
            .unwrap_or_default(),
        // A newcomer who shares a first name with someone from the story is not that person.
        face: new
            .and_then(|c| cast::crew(&c.name).filter(|m| m.name.0 == c.name))
            .and_then(|m| m.src()),
        label: t(lang, Key::Heat),
        stamp: lang.of("In", "Recrue"),
    })
}

/// The dollars a line of the Ledger names first.
fn amount(line: &str) -> i64 {
    line.split_once('$')
        .map(|(_, rest)| {
            rest.chars()
                .take_while(|c| c.is_ascii_digit() || *c == ',')
                .filter(char::is_ascii_digit)
                .collect::<String>()
        })
        .and_then(|n| n.parse().ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "act-test-0001";

    fn player(w: &engine::World) -> Player {
        w.players[0].clone()
    }

    /// Plays one action in many lives and hands over each result with its line.
    fn plays(act: Act) -> Vec<(Outcome, String, i64)> {
        (0..60u64)
            .filter_map(|seed| {
                let mut w = engine::starting_world(seed).unwrap();
                let city = w.cities[0].id.clone();
                w.join(ID, "Rosa Vance", "", &city).unwrap();
                for id in engine::FIRST_NIGHT {
                    w.choose(ID, id, 0).unwrap();
                }
                let p = &mut w.players[0];
                (p.cash, p.situation) = (5000, None);
                let before = player(&w);
                w.act(ID, act).ok()?;
                let after = player(&w);
                let o = outcome(act, &before, &after, Lang::En)?;
                // The action's own line: a finished job or a new level adds one beside it.
                let line = (after.ledger[before.ledger.len()..].iter())
                    .map(|e| e.text.en.clone())
                    .find(|t| !t.contains(": done.") && !t.starts_with("Level "))?;
                Some((o, line, after.cash - before.cash))
            })
            .collect()
    }

    #[test]
    fn the_dice_scene_agrees_with_the_ledger() {
        let all = plays(Act::Dice);
        assert!(all.iter().any(|(o, ..)| o.good && !o.knife));
        assert!(all.iter().any(|(o, ..)| !o.good && o.knife));
        for (o, line, gained) in all {
            assert_eq!(o.good, !line.contains("went bad"), "{line}");
            assert!(line.contains(&format!("${}", o.cash)), "{line}");
            assert!(o.cash <= gained, "{line}");
        }
    }

    #[test]
    fn a_recruit_is_the_one_who_joined() {
        for (o, line, _) in plays(Act::Recruit) {
            assert!(!o.name.is_empty() && line.starts_with(&o.name), "{line}");
            assert_eq!(o.face, None, "{line}");
        }
    }

    #[test]
    fn laying_low_shows_the_heat_going_down() {
        let all = plays(Act::LayLow);
        assert!(!all.is_empty() && all.iter().all(|(o, ..)| o.good && o.heat <= o.was));
    }

    #[test]
    fn money_is_read_from_the_line() {
        assert_eq!(amount("Made the rounds. $1,240 in envelopes."), 1240);
        assert_eq!(amount("Nothing."), 0);
    }
}
