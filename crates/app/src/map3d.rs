use leptos::prelude::*;
use serde::Serialize;

use engine::{Holder, Player, Power};

use crate::WorldView;
use crate::i18n::{Key, Lang, t};
use crate::shapes::{CITY_POINTS, STATES};

#[derive(Clone, Debug, PartialEq)]
pub struct Hover {
    pub kind: String,
    pub id: String,
    pub x: f64,
    pub y: f64,
}

#[derive(Serialize)]
struct StateStyle<'a> {
    abbr: &'a str,
    owner: &'a str,
    ink: &'a str,
    pattern: String,
}

fn styles(w: &WorldView) -> String {
    let list: Vec<StateStyle> = STATES
        .iter()
        .filter_map(|s| {
            let p = w.state_power(s.abbr)?;
            Some(StateStyle {
                abbr: s.abbr,
                owner: &p.id,
                ink: &p.ink,
                pattern: format!("{:?}", p.pattern),
            })
        })
        .collect();
    serde_json::to_string(&list).unwrap_or_default()
}

#[derive(Serialize)]
struct PinInk<'a> {
    id: &'a str,
    owner: &'a str,
    ink: &'a str,
    pattern: String,
    heat: u8,
    crowd: u32,
}

fn pins_json(w: &WorldView) -> String {
    let list: Vec<PinInk> = w
        .cities
        .iter()
        .filter_map(|c| {
            let p = w.power(&c.owner)?;
            Some(PinInk {
                id: &c.id,
                owner: &p.id,
                ink: &p.ink,
                pattern: format!("{:?}", p.pattern),
                heat: c.heat,
                crowd: w
                    .crowds
                    .iter()
                    .find(|(id, _)| *id == c.id)
                    .map_or(0, |(_, n)| *n),
            })
        })
        .collect();
    serde_json::to_string(&list).unwrap_or_default()
}

#[derive(Serialize)]
struct Move<'a> {
    from: &'a str,
    to: &'a str,
    ink: &'a str,
}

fn moves_json(w: &WorldView) -> String {
    let list: Vec<Move> = w
        .intents
        .iter()
        .filter_map(|i| {
            Some(Move {
                from: &i.from,
                to: &i.city,
                ink: &w.power(&i.power)?.ink,
            })
        })
        .collect();
    serde_json::to_string(&list).unwrap_or_default()
}

/// Gangs pressing on a city: whoever is moving on it, then the owners of the nearest cities.
pub fn rivals<'a>(w: &'a WorldView, city: &str) -> Vec<&'a Power> {
    let Some(c) = w.city(city) else {
        return Vec::new();
    };
    let at = |id: &str| {
        CITY_POINTS
            .iter()
            .find(|(i, _, _)| *i == id)
            .map(|(_, x, y)| (*x, *y))
    };
    let Some((x, y)) = at(city) else {
        return Vec::new();
    };
    let mut near: Vec<_> = w
        .cities
        .iter()
        .filter_map(|o| at(&o.id).map(|(ox, oy)| ((ox - x).hypot(oy - y), &o.owner)))
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<&Power> = Vec::new();
    let pressing = w
        .intents
        .iter()
        .filter(|i| i.city == city)
        .map(|i| &i.power);
    for id in pressing.chain(near.into_iter().map(|(_, o)| o)) {
        if *id != c.owner
            && !out.iter().any(|p| p.id == *id)
            && let Some(p) = w.power(id)
        {
            out.push(p);
        }
        if out.len() == 2 {
            break;
        }
    }
    out
}

#[derive(Serialize)]
struct Crew<'a> {
    owner: &'a str,
    ink: &'a str,
}

#[derive(Serialize)]
struct Place {
    id: &'static str,
    label: String,
}

#[derive(Serialize)]
struct Dive<'a> {
    id: &'a str,
    name: &'a str,
    kicker: String,
    owner: &'a str,
    ink: &'a str,
    rivals: Vec<Crew<'a>>,
    heat: u8,
    hour: u64,
    mine: u32,
    income: i64,
    places: Vec<Place>,
    corners: Vec<CornerPin>,
}

/// A named corner as the city dive draws it.
#[derive(Serialize)]
pub struct CornerPin {
    id: &'static str,
    district: &'static str,
    label: String,
    holder: &'static str,
    contested: bool,
}

/// The player's named corners and who holds each, for their own city's dive.
pub fn corner_pins(p: &Player, lang: Lang) -> Vec<CornerPin> {
    engine::corners()
        .iter()
        .map(|c| CornerPin {
            id: &c.id,
            district: &c.district,
            label: lang.pick(&c.name).to_string(),
            holder: match p.holder(&c.id) {
                Holder::You => "you",
                Holder::Owner => "owner",
                Holder::Rival => "rival",
                Holder::Open => "open",
            },
            contested: p.contested.as_deref() == Some(c.id.as_str()),
        })
        .collect()
}

pub fn corners_json(p: &Player, lang: Lang) -> String {
    serde_json::to_string(&corner_pins(p, lang)).unwrap_or_default()
}

pub const PLACES: [&str; 6] = ["stoop", "store", "suds", "precinct", "club", "rival"];

pub fn place_label(w: &WorldView, city: &str, place: &str, lang: Lang) -> String {
    let power = |p: Option<&Power>| {
        p.map(|p| lang.pick(&p.name).to_string())
            .unwrap_or_default()
    };
    let owner = w.city(city).and_then(|c| w.power(&c.owner));
    match place {
        "stoop" => t(lang, Key::PlaceStoop).into(),
        "store" => t(lang, Key::PlaceStore).into(),
        "suds" => t(lang, Key::PlaceSuds).into(),
        "precinct" => t(lang, Key::PlacePrecinct).into(),
        "club" => t(lang, Key::PlaceClub).replace("{power}", &power(owner)),
        _ => t(lang, Key::PlaceRival).replace("{power}", &power(rivals(w, city).first().copied())),
    }
}

/// What the city dive needs: who holds the blocks, your corners, the heat, the hour, the places.
pub fn dive_json(
    w: &WorldView,
    city: &str,
    lang: Lang,
    mine: u32,
    heat: u8,
    corners: Vec<CornerPin>,
) -> Option<String> {
    let c = w.city(city)?;
    let p = w.power(&c.owner)?;
    let rivals = rivals(w, city);
    let places = PLACES
        .iter()
        .filter(|id| **id != "rival" || !rivals.is_empty())
        .map(|id| Place {
            id,
            label: place_label(w, city, id, lang),
        })
        .collect();
    serde_json::to_string(&Dive {
        id: &c.id,
        name: &c.name,
        kicker: t(lang, Key::DiveKicker).replace("{power}", lang.pick(&p.name)),
        owner: &p.id,
        ink: &p.ink,
        rivals: rivals
            .iter()
            .map(|r| Crew {
                owner: &r.id,
                ink: &r.ink,
            })
            .collect(),
        heat: heat.max(c.heat),
        hour: (w.tick * 7) % 24,
        mine,
        income: c.income,
        places,
        corners,
    })
    .ok()
}

#[derive(Serialize)]
struct Shape<'a> {
    abbr: &'a str,
    d: &'a str,
}

#[derive(Serialize)]
struct CityPin<'a> {
    id: &'a str,
    name: &'a str,
    state: &'a str,
    x: f32,
    y: f32,
    big: bool,
    income: i64,
}

fn shapes_json() -> String {
    let list: Vec<Shape> = STATES
        .iter()
        .map(|s| Shape {
            abbr: s.abbr,
            d: s.d,
        })
        .collect();
    serde_json::to_string(&list).unwrap_or_default()
}

fn cities_json(w: &WorldView) -> String {
    let list: Vec<CityPin> = w
        .cities
        .iter()
        .filter_map(|c| {
            let (_, x, y) = CITY_POINTS.iter().find(|(id, _, _)| *id == c.id)?;
            Some(CityPin {
                id: &c.id,
                name: &c.name,
                state: &c.state,
                x: *x,
                y: *y,
                big: c.income >= 2400,
                income: c.income,
            })
        })
        .collect();
    serde_json::to_string(&list).unwrap_or_default()
}

#[cfg(feature = "hydrate")]
mod js {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "/js/map3d.js")]
    extern "C" {
        pub fn mount(
            container: &web_sys::HtmlElement,
            states: &str,
            cities: &str,
            on_pick: &js_sys::Function,
            on_hover: &js_sys::Function,
        ) -> bool;
        pub fn update(states: &str, cities: &str, moves: &str, animate: bool);
        #[wasm_bindgen(js_name = setPlayer)]
        pub fn set_player(city: &str);
        #[wasm_bindgen(js_name = flyToCity)]
        pub fn fly_to_city(city: &str);
        #[wasm_bindgen(js_name = resetView)]
        pub fn reset_view();
        pub fn pulse(city: &str, tone: &str);
        #[wasm_bindgen(js_name = enterCity)]
        pub fn enter_city(json: &str);
        #[wasm_bindgen(js_name = leaveCity)]
        pub fn leave_city();
        #[wasm_bindgen(js_name = setEnterLabel)]
        pub fn set_enter_label(text: &str);
        #[wasm_bindgen(js_name = setCorners)]
        pub fn set_corners(json: &str);
        pub fn headline(city: &str, text: &str, tone: &str);
    }
}

/// Commands to the 3D map. They do nothing during server rendering.
pub mod fx {
    pub fn set_player(city: &str) {
        #[cfg(feature = "hydrate")]
        super::js::set_player(city);
        #[cfg(not(feature = "hydrate"))]
        let _ = city;
    }

    pub fn fly_to_city(city: &str) {
        #[cfg(feature = "hydrate")]
        super::js::fly_to_city(city);
        #[cfg(not(feature = "hydrate"))]
        let _ = city;
    }

    pub fn reset_view() {
        #[cfg(feature = "hydrate")]
        super::js::reset_view();
    }

    pub fn enter_city(json: &str) {
        #[cfg(feature = "hydrate")]
        super::js::enter_city(json);
        #[cfg(not(feature = "hydrate"))]
        let _ = json;
    }

    pub fn leave_city() {
        #[cfg(feature = "hydrate")]
        super::js::leave_city();
    }

    pub fn set_corners(json: &str) {
        #[cfg(feature = "hydrate")]
        super::js::set_corners(json);
        #[cfg(not(feature = "hydrate"))]
        let _ = json;
    }

    pub fn set_enter_label(text: &str) {
        #[cfg(feature = "hydrate")]
        super::js::set_enter_label(text);
        #[cfg(not(feature = "hydrate"))]
        let _ = text;
    }

    pub fn headline(city: &str, text: &str, tone: engine::Tone) {
        #[cfg(feature = "hydrate")]
        super::js::headline(city, text, &format!("{tone:?}"));
        #[cfg(not(feature = "hydrate"))]
        let _ = (city, text, tone);
    }

    pub fn pulse(city: &str, tone: engine::Tone) {
        #[cfg(feature = "hydrate")]
        super::js::pulse(city, &format!("{tone:?}"));
        #[cfg(not(feature = "hydrate"))]
        let _ = (city, tone);
    }
}

#[component]
pub fn Map3D(
    world: Signal<Option<WorldView>>,
    animate: Signal<bool>,
    lang: RwSignal<Lang>,
    on_pick: Callback<(String, String)>,
    hover: RwSignal<Option<Hover>>,
    mounted: RwSignal<bool>,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Div>::new();
    let failed = RwSignal::new(false);

    Effect::new(move |_| {
        let (Some(_el), Some(w)) = (node.get(), world.get()) else {
            return;
        };
        #[cfg(feature = "hydrate")]
        {
            use wasm_bindgen::{JsCast, closure::Closure};
            if !mounted.get_untracked() && !failed.get_untracked() {
                let pick = Closure::<dyn FnMut(String, String)>::new(move |kind, id| {
                    on_pick.run((kind, id))
                });
                let over = Closure::<dyn FnMut(String, String, f64, f64)>::new(
                    move |kind: String, id, x, y| {
                        hover.set((!kind.is_empty()).then_some(Hover { kind, id, x, y }));
                    },
                );
                let ok = js::mount(
                    &_el,
                    &shapes_json(),
                    &cities_json(&w),
                    pick.as_ref().unchecked_ref(),
                    over.as_ref().unchecked_ref(),
                );
                pick.forget();
                over.forget();
                if ok {
                    mounted.set(true);
                } else {
                    failed.set(true);
                }
            }
            js::update(&styles(&w), &pins_json(&w), &moves_json(&w), animate.get());
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = (
            styles(&w),
            animate,
            pins_json(&w),
            moves_json(&w),
            shapes_json(),
            cities_json(&w),
            on_pick,
            hover,
            mounted,
        );
    });

    view! {
        <div class="map3d">
            <div class="map3d-canvas" node_ref=node></div>
            {move || (!mounted.get() && !failed.get()).then(|| view! { <p class="map-status">{move || t(lang.get(), Key::Loading)}</p> })}
            {move || failed.get().then(|| view! { <p class="map-status failed">{move || t(lang.get(), Key::MapFailed)}</p> })}
        </div>
    }
}
