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
        pub fn set_sound(on: bool, volume: f64);
        #[wasm_bindgen(js_name = setScene)]
        pub fn set_scene(scene: &str);
        pub fn cue(kind: &str);
    }
}

/// Commands to the sound engine. They do nothing during server rendering.
pub mod fx {
    pub fn set_sound(on: bool, volume: f64) {
        #[cfg(feature = "hydrate")]
        super::js::set_sound(on, volume);
        #[cfg(not(feature = "hydrate"))]
        let _ = (on, volume);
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

fn saved() -> (bool, f64) {
    #[cfg(feature = "hydrate")]
    {
        let s = storage();
        let get = |k: &str| s.as_ref().and_then(|s| s.get_item(k).ok().flatten());
        let on = get("ctc_sound").as_deref() == Some("on");
        let volume = get("ctc_volume")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.5);
        (on, volume)
    }
    #[cfg(not(feature = "hydrate"))]
    (false, 0.5)
}

fn save(on: bool, volume: f64) {
    #[cfg(feature = "hydrate")]
    if let Some(s) = storage() {
        let _ = s.set_item("ctc_sound", if on { "on" } else { "off" });
        let _ = s.set_item("ctc_volume", &format!("{volume:.2}"));
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = (on, volume);
}

#[component]
pub fn SoundControl(lang: RwSignal<Lang>) -> impl IntoView {
    let on = RwSignal::new(false);
    let volume = RwSignal::new(0.5);
    let open = RwSignal::new(false);
    // Started by a tap: browsers only allow audio after one, and so do we.
    let live = StoredValue::new(false);

    // Restore the preference once the page is live. A saved "on" starts on the next tap.
    Effect::new(move |_| {
        let (was_on, vol) = saved();
        volume.set(vol);
        if was_on {
            on.set(true);
            let handle = StoredValue::new(None::<WindowListenerHandle>);
            let h = window_event_listener(leptos::ev::pointerdown, move |_| {
                if !live.get_value() && on.get_untracked() {
                    live.set_value(true);
                    fx::set_sound(true, volume.get_untracked());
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
        fx::set_sound(now, volume.get_untracked());
        save(now, volume.get_untracked());
    };
    let slide = move |ev: leptos::ev::Event| {
        let v: f64 = event_target_value(&ev).parse().unwrap_or(0.5);
        volume.set(v / 100.0);
        if on.get_untracked() && live.get_value() {
            fx::set_sound(true, v / 100.0);
        }
        save(on.get_untracked(), v / 100.0);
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
                            <span>{l.of("Volume", "Volume")}</span>
                            <input
                                type="range"
                                min="0"
                                max="100"
                                step="5"
                                prop:value=move || (volume.get() * 100.0).round().to_string()
                                on:input=slide
                            />
                        </label>
                        <small>{l.of(
                            "Original music made for the game. Nothing in the game depends on sound.",
                            "Musique originale faite pour le jeu. Rien dans le jeu ne dépend du son.",
                        )}</small>
                    </div>
                }
            })}
        </div>
    }
}
