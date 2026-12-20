//! Music controls: off by default, one obvious button, a volume slider, remembered on the device.
//!
//! The game never needs sound: everything it plays is also shown. A saved "on" waits for the
//! player's next tap before anything plays, so the page is never loud on its own.

use leptos::prelude::*;

use crate::i18n::Lang;

#[cfg(feature = "hydrate")]
mod js {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(module = "/js/sound.js")]
    extern "C" {
        #[wasm_bindgen(js_name = setSound)]
        pub fn set_sound(on: bool, music: f64, ambience: f64);
        #[wasm_bindgen(js_name = setEra)]
        pub fn set_era(era: &str);
        #[wasm_bindgen(js_name = setPlace)]
        pub fn set_place(place: &str);
        #[wasm_bindgen(js_name = setScene)]
        pub fn set_scene(scene: &str);
        pub fn cue(kind: &str);
    }
}

/// Commands to the sound engine. They do nothing during server rendering.
pub mod fx {
    pub fn set_sound(on: bool, music: f64, ambience: f64) {
        #[cfg(feature = "hydrate")]
        super::js::set_sound(on, music, ambience);
        #[cfg(not(feature = "hydrate"))]
        let _ = (on, music, ambience);
    }

    /// The campaign's era: the palette of the groove follows it.
    pub fn set_era(era: engine::Era) {
        #[cfg(feature = "hydrate")]
        super::js::set_era(&format!("{era:?}"));
        #[cfg(not(feature = "hydrate"))]
        let _ = era;
    }

    /// '' on the map, or street, store, precinct, suds.
    pub fn set_place(place: &str) {
        #[cfg(feature = "hydrate")]
        super::js::set_place(place);
        #[cfg(not(feature = "hydrate"))]
        let _ = place;
    }

    /// table, street or world.
    pub fn set_scene(scene: &str) {
        #[cfg(feature = "hydrate")]
        super::js::set_scene(scene);
        #[cfg(not(feature = "hydrate"))]
        let _ = scene;
    }

    /// A subtle cue for a real story moment.
    pub fn cue(kind: &str) {
        #[cfg(feature = "hydrate")]
        super::js::cue(kind);
        #[cfg(not(feature = "hydrate"))]
        let _ = kind;
    }
}

#[cfg(feature = "hydrate")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn saved() -> (bool, f64, f64) {
    #[cfg(feature = "hydrate")]
    {
        let s = storage();
        let get = |k: &str| s.as_ref().and_then(|s| s.get_item(k).ok().flatten());
        let level = |k: &str| get(k).and_then(|v| v.parse().ok()).unwrap_or(0.5);
        let on = get("ctc_sound").as_deref() == Some("on");
        (on, level("ctc_volume"), level("ctc_ambience"))
    }
    #[cfg(not(feature = "hydrate"))]
    (false, 0.5, 0.5)
}

fn save(on: bool, music: f64, ambience: f64) {
    #[cfg(feature = "hydrate")]
    if let Some(s) = storage() {
        let _ = s.set_item("ctc_sound", if on { "on" } else { "off" });
        let _ = s.set_item("ctc_volume", &format!("{music:.2}"));
        let _ = s.set_item("ctc_ambience", &format!("{ambience:.2}"));
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = (on, music, ambience);
}

#[component]
pub fn SoundControl(lang: RwSignal<Lang>) -> impl IntoView {
    let on = RwSignal::new(false);
    let volume = RwSignal::new(0.5);
    let ambience = RwSignal::new(0.5);
    let open = RwSignal::new(false);
    // Started by a tap: browsers only allow audio after one, and so do we.
    let live = StoredValue::new(false);

    // Restore the preference once the page is live. A saved "on" starts on the next tap.
    Effect::new(move |_| {
        let (was_on, vol, amb) = saved();
        volume.set(vol);
        ambience.set(amb);
        if was_on {
            on.set(true);
            let handle = StoredValue::new(None::<WindowListenerHandle>);
            let h = window_event_listener(leptos::ev::pointerdown, move |_| {
                if !live.get_value() && on.get_untracked() {
                    live.set_value(true);
                    fx::set_sound(true, volume.get_untracked(), ambience.get_untracked());
                }
                if let Some(h) = handle.try_update_value(Option::take).flatten() {
                    h.remove();
                }
            });
            handle.set_value(Some(h));
        }
    });

    let toggle = move |_| {
        let now = !on.get_untracked();
        on.set(now);
        live.set_value(true);
        fx::set_sound(now, volume.get_untracked(), ambience.get_untracked());
        save(now, volume.get_untracked(), ambience.get_untracked());
    };
    let apply = move || {
        let (m, a) = (volume.get_untracked(), ambience.get_untracked());
        if on.get_untracked() && live.get_value() {
            fx::set_sound(true, m, a);
        }
        save(on.get_untracked(), m, a);
    };
    let level =
        move |ev: &leptos::ev::Event| event_target_value(ev).parse::<f64>().unwrap_or(50.0) / 100.0;
    let slide = move |ev: leptos::ev::Event| {
        volume.set(level(&ev));
        apply();
    };
    let slide_amb = move |ev: leptos::ev::Event| {
        ambience.set(level(&ev));
        apply();
    };

    view! {
        <div class="sound">
            <button
                type="button"
                class="sound-btn"
                class:on=move || on.get()
                aria-expanded=move || open.get().to_string()
                aria-label=move || lang.get().of("Music", "Musique")
                on:click=move |_| open.update(|o| *o = !*o)
            >
                <span aria-hidden="true">"♪"</span>
            </button>
            {move || open.get().then(|| {
                let l = lang.get();
                view! {
                    <div class="sound-panel" role="group" aria-label=l.of("Music", "Musique")>
                        <button type="button" class="sound-toggle" aria-pressed=move || on.get().to_string() on:click=toggle>
                            {move || match (on.get(), lang.get()) {
                                (true, l) => l.of("Music: on", "Musique : activée"),
                                (false, l) => l.of("Music: off", "Musique : coupée"),
                            }}
                        </button>
                        <label class="sound-volume">
                            <span>{l.of("Music", "Musique")}</span>
                            <input
                                type="range"
                                min="0"
                                max="100"
                                step="5"
                                prop:value=move || (volume.get() * 100.0).round().to_string()
                                on:input=slide
                            />
                        </label>
                        <label class="sound-volume">
                            <span>{l.of("Street sounds", "Bruits de la rue")}</span>
                            <input
                                type="range"
                                min="0"
                                max="100"
                                step="5"
                                prop:value=move || (ambience.get() * 100.0).round().to_string()
                                on:input=slide_amb
                            />
                        </label>
                        <small>{l.of(
                            "Original music made for the game; the street sounds follow where you are. Nothing in the game depends on sound.",
                            "Musique originale faite pour le jeu ; les bruits suivent l'endroit où tu es. Rien dans le jeu ne dépend du son.",
                        )}</small>
                    </div>
                }
            })}
        </div>
    }
}
