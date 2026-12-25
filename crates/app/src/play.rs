//! Playing the energy actions: the server deals a short game, js/play.js shows it, and what
//! happened goes back to the engine. "Auto" skips the game, once or always.

use engine::{Act, Approach, Game, Holder, Opening, Player, Scene, Situation};
use leptos::prelude::*;
use serde_json::{Value, json};

use crate::i18n::{self, Lang};
use crate::{WorldView, cast, heist, hood, map3d, street};

#[cfg(feature = "hydrate")]
mod js {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "/js/play.js")]
    extern "C" {
        #[wasm_bindgen(js_name = playMode)]
        pub fn play_mode() -> String;
        #[wasm_bindgen(js_name = setPlayMode)]
        pub fn set_play_mode(mode: &str);
        #[wasm_bindgen(js_name = playWarm)]
        pub fn play_warm(game: &str);
        #[wasm_bindgen(js_name = playClose)]
        pub fn play_close();
        #[wasm_bindgen(js_name = playOpen)]
        pub async fn play_open(json: &str) -> JsValue;
    }
}

/// How a game ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// Closed before anything was at stake.
    Closed,
    /// The player chose Auto, or the game could not be shown.
    Auto,
    /// What happened, for the engine.
    Played(String),
}

impl End {
    fn read(said: Option<String>) -> End {
        match said.as_deref() {
            Some("closed") => End::Closed,
            Some(json) if json.starts_with('{') => End::Played(json.to_owned()),
            _ => End::Auto,
        }
    }
}

/// Fetches the game's script while the server deals.
pub fn warm(act: Act, place: &str, how: Approach) {
    let game = match act {
        Act::Dice => "dice",
        Act::Collect => "collect",
        Act::Recruit => "recruit",
        Act::TakeCorner if engine::parse_watch(place).is_some() => "watch",
        Act::TakeCorner => match how {
            Approach::Force => "corner",
            Approach::Pay => "haggle",
            Approach::Talk => "talk",
        },
        Act::LayLow => "hide",
    };
    #[cfg(feature = "hydrate")]
    js::play_warm(game);
    #[cfg(not(feature = "hydrate"))]
    let _ = game;
}

pub async fn open(options: String) -> End {
    #[cfg(feature = "hydrate")]
    let said = js::play_open(&options).await.as_string();
    #[cfg(not(feature = "hydrate"))]
    let said = {
        let _ = options;
        None
    };
    End::read(said)
}

/// Takes the game off the screen, if one is on it.
pub fn close() {
    #[cfg(feature = "hydrate")]
    js::play_close();
}

/// Reading people beats a roll of the dice: with this much taken off, somebody who reads two moves
/// in three wins the standoff about as often as the odds the corner sheet shows (measured on
/// corner.js, 6 000 standoffs per line).
const STANDOFF_EDGE: u8 = 30;

/// What js/play.js and the games read: the engine's opening in this player's language, with the
/// portraits and the gang the page knows. `fill` puts the names in ({power}).
pub fn options(
    o: &Opening,
    act: Act,
    p: &Player,
    w: Option<&WorldView>,
    lang: Lang,
    fill: impl Fn(&str) -> String,
) -> String {
    let mut v = serde_json::to_value(o).unwrap_or_default();
    v["lang"] = json!(lang.of("en", "fr"));
    v["level"] = json!(format!("{:?}", p.difficulty).to_lowercase());
    v["title"] = json!(i18n::act_name(lang, act));
    v["you"] = json!(p.identity.portrait);
    match &o.game {
        // The table is in dollars already.
        Game::Dice { .. } => v["stake"] = json!(1),
        Game::Collect { take, .. } => v["bag"] = json!(take / 5),
        Game::Heist(job) => heist::options(&mut v, job, w, lang),
        Game::Hide { precinct, .. } => {
            if *precinct {
                v["title"] = json!(lang.of("The break-in", "Le cambriolage"));
                v["where"] = json!(lang.of("The precinct, 3 a.m.", "Le commissariat, 3 h"));
            }
        }
        Game::Recruit { .. } => {
            for who in v["people"].as_array_mut().into_iter().flatten() {
                who["face"] = json!(format!(
                    "/cast/{}.webp",
                    who["face"].as_str().unwrap_or("you")
                ));
                fill_all(who, &fill);
            }
        }
        Game::Corner {
            corner, held, odds, ..
        } => {
            v["odds"] = json!(odds.saturating_sub(STANDOFF_EDGE).max(5));
            at_place(&mut v, corner, *held, p, w, lang);
        }
        Game::Haggle { corner, held, .. } => {
            v["title"] = json!(lang.of("Make a deal", "Marchander"));
            at_place(&mut v, corner, *held, p, w, lang);
        }
        Game::Talk { corner, held, .. } => {
            v["title"] = json!(lang.of("Talk them round", "Convaincre"));
            at_place(&mut v, corner, *held, p, w, lang);
        }
        Game::Watch { corner, held } => {
            v["title"] = json!(lang.of("The stakeout", "La planque"));
            at_place(&mut v, corner, *held, p, w, lang);
        }
    }
    v.to_string()
}

/// The energy action whose game a card's choice borrows.
pub fn borrowed(scene: Scene) -> (Act, Approach) {
    match scene {
        Scene::Round => (Act::Collect, Approach::Force),
        Scene::Standoff => (Act::TakeCorner, Approach::Force),
        Scene::Talk => (Act::TakeCorner, Approach::Talk),
    }
}

/// The options of a card's game: the action's own, under the card's title and facing whoever
/// brought the card.
pub fn scene_options(
    o: &Opening,
    scene: Scene,
    card: &Situation,
    p: &Player,
    w: Option<&WorldView>,
    lang: Lang,
    fill: impl Fn(&str) -> String,
) -> String {
    let all = options(o, borrowed(scene).0, p, w, lang, &fill);
    let mut v: Value = serde_json::from_str(&all).unwrap_or_default();
    v["title"] = json!(fill(lang.pick(&card.title)));
    if let Some(who) = card.speaker.as_deref().and_then(cast::find) {
        v["who"] = json!({ "name": who.name(lang), "face": who.src_in(p.life.year) });
        // The sign over the scene: him, not the corner's holder.
        v["name"] = json!(who.name(lang));
        v["holder"] = json!({ "name": v["title"], "logo": null, "color": "#7c2230" });
    }
    v.to_string()
}

/// Where a corner's game is played, and who is there: the place, its gang, its keeper, the crew.
fn at_place(
    v: &mut Value,
    corner: &str,
    held: Holder,
    p: &Player,
    w: Option<&WorldView>,
    lang: Lang,
) {
    // A corner of the neighbourhood, or a gang's place in some city.
    let city = engine::parse_spot(corner).map_or(&*p.city, |(city, _)| city);
    let gang = w.and_then(|w| w.gang(city));
    let name = engine::corner(corner)
        .map(|c| c.name.clone())
        .or_else(|| engine::spot_name(corner, gang))
        .map(|name| lang.pick(&name).to_string());
    v["name"] = json!(name.unwrap_or_default());
    v["who"] = match corner {
        "kim" => json!({ "name": lang.of("Mr. Kim", "M. Kim"), "face": "/cast/kim.webp" }),
        _ => match engine::parse_spot(corner) {
            Some((city, slot)) if slot < engine::BOSS_ROOM => {
                let (face, name) = street::keeper(city, slot);
                json!({ "name": name, "face": format!("/cast/{face}.webp") })
            }
            Some(_) => json!({ "name": null, "face": null }),
            None => json!({ "name": null, "face": format!("/cast/{}.webp", hood::guard(corner)) }),
        },
    };
    v["holder"] = w.map_or(Value::Null, |w| {
        let gang = match held {
            Holder::Owner => gang,
            Holder::Rival => map3d::rivals(w, &p.city).first().copied(),
            Holder::Open | Holder::You => None,
        };
        gang.map_or(
            Value::Null,
            |g| json!({ "name": lang.pick(&g.name), "logo": g.id, "color": g.ink }),
        )
    });
    for mate in v["crew"].as_array_mut().into_iter().flatten() {
        let own = mate["face"].as_str().filter(|f| !f.is_empty());
        let face = own.map(|f| format!("/cast/{f}.webp")).or_else(|| {
            let known = mate["name"].as_str().and_then(cast::crew);
            known.and_then(|m| m.src())
        });
        mate["face"] = json!(face);
    }
}

fn fill_all(v: &mut Value, fill: &impl Fn(&str) -> String) {
    match v {
        Value::String(s) if s.contains('{') => *s = fill(s),
        Value::Object(o) => o.values_mut().for_each(|v| fill_all(v, fill)),
        Value::Array(a) => a.iter_mut().for_each(|v| fill_all(v, fill)),
        _ => {}
    }
}

/// "Always play" or "always Auto", remembered on the device.
#[component]
pub fn ModeSwitch(auto: RwSignal<bool>, lang: RwSignal<Lang>) -> impl IntoView {
    Effect::new(move |_| {
        #[cfg(feature = "hydrate")]
        auto.set(js::play_mode() == "auto");
    });
    let flip = move |_| {
        auto.update(|a| *a = !*a);
        #[cfg(feature = "hydrate")]
        js::set_play_mode(if auto.get_untracked() { "auto" } else { "play" });
    };
    view! {
        <button type="button" class="play-mode" role="switch" on:click=flip
            aria-checked=move || (!auto.get()).to_string()
            aria-label=move || lang.get().of("Play the actions yourself", "Jouer les actions toi-même")>
            <b>"Actions"</b>
            <span class:on=move || !auto.get()>{move || lang.get().of("Play", "Jouer")}</span>
            <span class:on=move || auto.get()>"Auto"</span>
        </button>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::Approach;

    const ID: &str = "play-test-0001";

    fn world() -> engine::World {
        let mut w = engine::starting_world(4).unwrap();
        let city = w.cities[0].id.clone();
        w.join(ID, "Rosa", "", &city).unwrap();
        let p = w.players.iter_mut().find(|p| p.id == ID).unwrap();
        p.situation = None;
        p.cash = 500;
        p.hustle = 6;
        p.crew.push(engine::CrewMember::new(
            "Tommy Vance",
            engine::Trait::Muscle,
            60,
        ));
        w
    }

    fn sent(act: Act, corner: &str) -> Value {
        let w = world();
        let o = w
            .play_open(ID, act, corner, Approach::Force)
            .unwrap()
            .unwrap();
        // The opening crosses the network between the two.
        let o: Opening = serde_json::from_str(&serde_json::to_string(&o).unwrap()).unwrap();
        let p = w.player(ID).unwrap();
        let view = crate::view_of(&w);
        let fill = |s: &str| s.replace("{power}", "the Table");
        serde_json::from_str(&options(&o, act, p, Some(&view), Lang::Fr, fill)).unwrap()
    }

    #[test]
    fn each_game_gets_the_options_of_the_contract() {
        let dice = sent(Act::Dice, "");
        assert_eq!(dice["game"], "dice");
        assert_eq!(
            (&dice["lang"], &dice["level"]),
            (&json!("fr"), &json!("medium"))
        );
        assert_eq!(dice["pays"].as_array().unwrap().len(), 6);
        assert_eq!((&dice["stake"], &dice["muscle"]), (&json!(1), &json!(true)));
        assert!(dice["seed"].is_u64() && dice["cost"] == 1);

        let hide = sent(Act::LayLow, "");
        assert_eq!(hide["game"], "hide");
        assert!(hide["heat"].is_u64());

        let c = engine::corners().iter().find(|c| c.guard > 0).unwrap();
        let corner = sent(Act::TakeCorner, &c.id);
        assert_eq!(corner["name"], c.name.fr.as_str());
        assert_eq!(corner["approach"], "Force");
        assert_eq!(corner["crew"][0]["trait"], "Muscle");
        assert_eq!(corner["crew"][0]["face"], "/cast/tommy.webp");
        assert!(corner["odds"].is_u64() && corner.get("holder").is_some());
    }

    #[test]
    fn friday_night_is_played_against_marcus() {
        let mut w = world();
        w.players[0].situation = Some("op_friday".into());
        let card = engine::situation("op_friday").unwrap();
        let mut played = 0;
        for (i, c) in card.choices.iter().enumerate() {
            let Some(scene) = c.play else { continue };
            played += 1;
            let o = w.scene_open(ID, "op_friday", i).unwrap().unwrap();
            let o: Opening = serde_json::from_str(&serde_json::to_string(&o).unwrap()).unwrap();
            let view = crate::view_of(&w);
            let (p, all) = (&w.players[0], str::to_owned);
            let all = scene_options(&o, scene, card, p, Some(&view), Lang::Fr, all);
            let v: Value = serde_json::from_str(&all).unwrap();
            assert_eq!(v["who"]["face"], "/cast/marcus.webp");
            assert_eq!(
                (&v["title"], &v["cost"]),
                (&json!("Vendredi soir"), &json!(0))
            );
            assert!(v["seed"].is_u64() && v["crew"].is_array());
        }
        assert_eq!(played, 2);
    }

    #[test]
    fn a_robbery_arrives_with_its_place_its_gang_and_its_crew() {
        let mut w = world();
        w.players[0].life.stage = engine::Stage::CornerKid;
        let spot = format!("{}#0", w.players[0].city);
        let o = (w
            .play_open(ID, Act::TakeCorner, &spot, Approach::Force)
            .unwrap())
        .unwrap();
        let o: Opening = serde_json::from_str(&serde_json::to_string(&o).unwrap()).unwrap();
        let view = crate::view_of(&w);
        let p = &w.players[0];
        let all = options(&o, Act::TakeCorner, p, Some(&view), Lang::Fr, str::to_owned);
        let v: Value = serde_json::from_str(&all).unwrap();
        assert_eq!((&v["game"], &v["cost"]), (&json!("heist"), &json!(2)));
        assert_eq!(v["trade"], engine::spots(&p.city)[0].0.id());
        assert_eq!(v["name"], engine::spots(&p.city)[0].1);
        assert!(v["holder"]["color"].is_string() && v["take"].as_i64().unwrap() > 0);
        assert_eq!((&v["year"], v["seed"].is_u64()), (&json!(1980), true));
        assert_eq!(v["crew"][0]["face"], "/cast/tommy.webp");
    }

    #[test]
    fn the_three_who_want_in_arrive_with_faces_and_no_secret() {
        let r = sent(Act::Recruit, "");
        let people = r["people"].as_array().unwrap();
        assert_eq!(people.len(), 3);
        for who in people {
            let mut keys: Vec<_> = who.as_object().unwrap().keys().cloned().collect();
            keys.sort();
            assert_eq!(keys, ["answers", "claim", "face", "name", "trait"]);
            assert!(who["face"].as_str().unwrap().starts_with("/cast/p-"));
            for q in ["who", "why", "money"] {
                let said = &who["answers"][q];
                assert!(said["en"].is_string() && said["fr"].is_string());
                assert!(!said["en"].as_str().unwrap().contains('{'));
            }
        }
    }

    #[test]
    fn what_the_screen_says_is_read_safely() {
        assert_eq!(End::read(Some("closed".into())), End::Closed);
        assert_eq!(End::read(Some("auto".into())), End::Auto);
        assert_eq!(End::read(Some("failed".into())), End::Auto);
        assert_eq!(End::read(None), End::Auto);
        let r = r#"{"rounds":3,"bust":false,"seed":7}"#;
        assert_eq!(End::read(Some(r.into())), End::Played(r.into()));
        let played: engine::Played = serde_json::from_str(r).unwrap();
        assert_eq!((played.rounds, played.seed), (3, 7));
    }

    #[test]
    fn every_result_of_the_contract_is_understood() {
        for json in [
            r#"{"rounds":5,"bust":false,"knife":true,"seed":1}"#,
            r#"{"outcome":"won","edge":3,"seed":1}"#,
            r#"{"outcome":"backed","edge":0,"seed":1}"#,
            r#"{"outcome":"lost","edge":0,"seed":1}"#,
            r#"{"bags":10,"caught":true,"seed":1}"#,
            r#"{"pick":null,"asked":"who","seed":1}"#,
            r#"{"pick":2,"asked":null,"seed":1}"#,
            r#"{"seen":3,"seed":1}"#,
            r#"{"bag":120,"seen":2,"caught":false,"seed":1}"#,
        ] {
            assert!(
                serde_json::from_str::<engine::Played>(json).is_ok(),
                "{json}"
            );
        }
    }

    /// A life saved before the crew's levels, the case file and the goods runs still opens and plays on.
    #[test]
    fn an_older_save_still_opens() {
        let mut w = world();
        let p = w.players.iter_mut().find(|p| p.id == ID).unwrap();
        (p.crew).push(engine::CrewMember::new("Ox", engine::Trait::Muscle, 60));
        let mut old = serde_json::to_value(&w).unwrap();
        let p = old["players"][0].as_object_mut().unwrap();
        assert!(p.remove("law").is_some() && p.remove("runs").is_some());
        for m in p["crew"].as_array_mut().unwrap() {
            m.as_object_mut()
                .unwrap()
                .retain(|k, _| ["name", "trait_", "loyalty", "hurt"].contains(&k.as_str()));
        }
        let mut w: engine::World = serde_json::from_value(old).unwrap();
        for _ in 0..24 * 8 {
            w.tick();
        }
        assert_eq!(w.players[0].id, ID);
    }
}
