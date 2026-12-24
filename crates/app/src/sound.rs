//! Sound controls: off by default, one obvious button, a slider for the music and one for the
//! effects, remembered on the device.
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
        pub fn set_sound(on: bool, music: f64, effects: f64);
        #[wasm_bindgen(js_name = setEra)]
        pub fn set_era(era: &str);
        #[wasm_bindgen(js_name = setPlace)]
        pub fn set_place(place: &str);
        #[wasm_bindgen(js_name = setScene)]
        pub fn set_scene(scene: &str);
        pub fn cue(kind: &str);
        #[wasm_bindgen(js_name = trackName)]
        pub fn track_name() -> String;
        #[wasm_bindgen(js_name = nextTrack)]
        pub fn next_track();
    }

    #[wasm_bindgen(module = "/js/play.js")]
    extern "C" {
        pub fn payoff(kind: &str, amount: f64, lang: &str);
    }
}

/// Commands to the sound engine. They do nothing during server rendering.
pub mod fx {
    pub fn set_sound(on: bool, music: f64, effects: f64) {
        #[cfg(feature = "hydrate")]
        super::js::set_sound(on, music, effects);
        #[cfg(not(feature = "hydrate"))]
        let _ = (on, music, effects);
    }

    /// The campaign's era: the hard years bring the dark tracks to the street.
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

    /// table, street, world, or tension when trouble is close: which tracks are played.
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

    /// Something arrived: 'cash' with its amount, or corner, city, rank, respect, energy, police,
    /// pay. One sound, and a burst for the good ones.
    pub fn payoff(kind: &str, amount: i64, lang: super::Lang) {
        #[cfg(feature = "hydrate")]
        super::js::payoff(kind, amount as f64, lang.of("en", "fr"));
        #[cfg(not(feature = "hydrate"))]
        let _ = (kind, amount, lang);
    }

    /// What changed between two looks at the player. Only the biggest thing is played.
    pub fn gains(before: &engine::Player, after: &engine::Player, lang: super::Lang) {
        if let Some((kind, amount)) = super::biggest(before, after) {
            payoff(kind, amount, lang);
        }
    }
}

fn biggest(before: &engine::Player, after: &engine::Player) -> Option<(&'static str, i64)> {
    const HOT: u8 = 60;
    let cash = after.cash - before.cash;
    Some(if after.empire.holds.len() > before.empire.holds.len() {
        ("city", 0)
    } else if after.corners > before.corners {
        ("corner", 0)
    } else if before.heat < HOT && after.heat >= HOT {
        ("police", 0)
    } else if cash > 0 {
        ("cash", cash)
    } else if after.respect > before.respect {
        ("respect", 0)
    } else if after.hustle > before.hustle {
        ("energy", 0)
    } else if cash < 0 {
        ("pay", 0)
    } else {
        return None;
    })
}

#[cfg(feature = "hydrate")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

/// Volumes before the player touches anything.
const MUSIC: f64 = 0.5;
const EFFECTS: f64 = 0.7;

fn saved() -> (bool, f64, f64) {
    #[cfg(feature = "hydrate")]
    {
        let s = storage();
        let get = |k: &str| s.as_ref().and_then(|s| s.get_item(k).ok().flatten());
        let level = |k: &str, new: f64| get(k).and_then(|v| v.parse().ok()).unwrap_or(new);
        let on = get("ctc_sound").as_deref() == Some("on");
        // The effects keep the key of the street sounds, which are now part of them.
        (
            on,
            level("ctc_volume", MUSIC),
            level("ctc_ambience", EFFECTS),
        )
    }
    #[cfg(not(feature = "hydrate"))]
    (false, MUSIC, EFFECTS)
}

fn save(on: bool, music: f64, effects: f64) {
    #[cfg(feature = "hydrate")]
    if let Some(s) = storage() {
        let _ = s.set_item("ctc_sound", if on { "on" } else { "off" });
        let _ = s.set_item("ctc_volume", &format!("{music:.2}"));
        let _ = s.set_item("ctc_ambience", &format!("{effects:.2}"));
    }
    #[cfg(not(feature = "hydrate"))]
    let _ = (on, music, effects);
}

#[component]
pub fn SoundControl(lang: RwSignal<Lang>) -> impl IntoView {
    let on = RwSignal::new(false);
    let volume = RwSignal::new(MUSIC);
    let effects = RwSignal::new(EFFECTS);
    let open = RwSignal::new(false);
    let track = RwSignal::new(String::new());
    // Started by a tap: browsers only allow audio after one, and so do we.
    let live = StoredValue::new(false);

    // Restore the preference once the page is live. A saved "on" starts on the next tap.
    Effect::new(move |_| {
        let (was_on, vol, fxs) = saved();
        volume.set(vol);
        effects.set(fxs);
        #[cfg(feature = "hydrate")]
        {
            let h = window_event_listener_untyped("ctc-track", move |_| {
                track.try_set(js::track_name());
            });
            on_cleanup(move || h.remove());
        }
        if was_on {
            on.set(true);
            let handle = StoredValue::new(None::<WindowListenerHandle>);
            let h = window_event_listener(leptos::ev::pointerdown, move |_| {
                if !live.get_value() && on.get_untracked() {
                    live.set_value(true);
                    fx::set_sound(true, volume.get_untracked(), effects.get_untracked());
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
        fx::set_sound(now, volume.get_untracked(), effects.get_untracked());
        save(now, volume.get_untracked(), effects.get_untracked());
    };
    let apply = move || {
        let (m, a) = (volume.get_untracked(), effects.get_untracked());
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
    let slide_fx = move |ev: leptos::ev::Event| {
        effects.set(level(&ev));
        apply();
    };
    // Letting go of the slider plays a sample of what it changed.
    let sample = move |_| fx::cue("cash");
    let skip = move |_| {
        #[cfg(feature = "hydrate")]
        js::next_track();
    };

    view! {
        <div class="sound">
            <button
                type="button"
                class="sound-btn"
                class:on=move || on.get()
                aria-expanded=move || open.get().to_string()
                aria-label=move || lang.get().of("Sound", "Son")
                on:click=move |_| open.update(|o| *o = !*o)
            >
                <span aria-hidden="true">"♪"</span>
            </button>
            {move || open.get().then(|| {
                let l = lang.get();
                view! {
                    <div class="sound-panel" role="group" aria-label=l.of("Sound", "Son")>
                        <button type="button" class="sound-toggle" aria-pressed=move || on.get().to_string() on:click=toggle>
                            {move || match (on.get(), lang.get()) {
                                (true, l) => l.of("Sound: on", "Son : activé"),
                                (false, l) => l.of("Sound: off", "Son : coupé"),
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
                        {move || Some(track.get()).filter(|t| on.get() && !t.is_empty()).map(|t| view! {
                            <div class="sound-track">
                                <span>{t}</span>
                                <button type="button" on:click=skip>{l.of("Next track", "Morceau suivant")}</button>
                            </div>
                        })}
                        <label class="sound-volume">
                            <span>{l.of("Effects", "Effets")}</span>
                            <input
                                type="range"
                                min="0"
                                max="100"
                                step="5"
                                prop:value=move || (effects.get() * 100.0).round().to_string()
                                on:input=slide_fx
                                on:change=sample
                            />
                        </label>
                        <small>{l.of(
                            "The music and the street follow where you are. Nothing in the game depends on sound.",
                            "La musique et la rue suivent l'endroit où tu es. Rien dans le jeu ne dépend du son.",
                        )}</small>
                    </div>
                }
            })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_biggest_gain_is_played() {
        let old = engine::Player::default();
        let with = |f: fn(&mut engine::Player)| {
            let mut p = old.clone();
            f(&mut p);
            biggest(&old, &p)
        };
        assert_eq!(with(|_| ()), None);
        assert_eq!(with(|p| p.cash += 80), Some(("cash", 80)));
        assert_eq!(with(|p| p.cash -= 80), Some(("pay", 0)));
        assert_eq!(
            with(|p| {
                p.cash += 80;
                p.corners += 1;
                p.respect += 2;
            }),
            Some(("corner", 0))
        );
        assert_eq!(with(|p| p.heat = 75), Some(("police", 0)));
    }
}
