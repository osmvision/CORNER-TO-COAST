use leptos::prelude::*;
use serde::Serialize;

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
    ink: &'a str,
    pattern: String,
    h: f32,
}

fn styles(w: &WorldView) -> String {
    let list: Vec<StateStyle> = STATES
        .iter()
        .filter_map(|s| {
            let p = w.state_power(s.abbr)?;
            let income: i64 = w
                .cities
                .iter()
                .filter(|c| c.state == s.abbr)
                .map(|c| c.income)
                .sum();
            Some(StateStyle {
                abbr: s.abbr,
                ink: &p.ink,
                pattern: format!("{:?}", p.pattern),
                h: (6.0 + income as f32 / 320.0).min(34.0),
            })
        })
        .collect();
    serde_json::to_string(&list).unwrap_or_default()
}

#[derive(Serialize)]
struct PinInk<'a> {
    id: &'a str,
    ink: &'a str,
}

fn pins_json(w: &WorldView) -> String {
    let list: Vec<PinInk> = w
        .cities
        .iter()
        .filter_map(|c| {
            Some(PinInk {
                id: &c.id,
                ink: &w.power(&c.owner)?.ink,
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
        pub fn update(states: &str, cities: &str, moves: &str);
        #[wasm_bindgen(js_name = setPlayer)]
        pub fn set_player(city: &str);
        #[wasm_bindgen(js_name = flyToCity)]
        pub fn fly_to_city(city: &str);
        #[wasm_bindgen(js_name = resetView)]
        pub fn reset_view();
        pub fn pulse(city: &str, tone: &str);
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
            js::update(&styles(&w), &pins_json(&w), &moves_json(&w));
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = (
            styles(&w),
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
