//! The slot menu: up to three lives, each saved after every move. Nothing here goes back in time;
//! a life is played on, started fresh in an empty slot, or erased for good.
//!
//! Phone first: one column of big rows, every action a full-width button, nothing to hover.

use leptos::{prelude::*, task::spawn_local};

use crate::i18n::{self, Lang};
use crate::{Lives, SaveSummary, erase_life, list_lives, pick_life};

pub fn reload() {
    #[cfg(feature = "hydrate")]
    if let Some(w) = web_sys::window() {
        let _ = w.location().reload();
    }
}

/// Other tabs still show the life left behind: this makes them load again (see dialogs.js).
fn tell_other_tabs() {
    #[cfg(feature = "hydrate")]
    if let Some(s) = web_sys::window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = s.set_item("ctc_life", &js_sys::Date::now().to_string());
    }
}

/// Marks that the next page load starts a new life on purpose: the join screen, not this menu.
fn mark_fresh() {
    #[cfg(feature = "hydrate")]
    if let Some(s) = web_sys::window().and_then(|w| w.session_storage().ok().flatten()) {
        let _ = s.set_item(FRESH, "1");
    }
}

/// The slot in play is empty now: loads the page again, at the join screen.
pub fn start_fresh() {
    tell_other_tabs();
    mark_fresh();
    reload();
}

#[cfg(feature = "hydrate")]
const FRESH: &str = "ctc_new_life";

/// True once after a new life was chosen in the menu.
pub fn take_fresh() -> bool {
    #[cfg(feature = "hydrate")]
    if let Some(s) = web_sys::window().and_then(|w| w.session_storage().ok().flatten()) {
        let fresh = s.get_item(FRESH).ok().flatten().is_some();
        let _ = s.remove_item(FRESH);
        return fresh;
    }
    false
}

#[component]
pub fn LivesMenu(
    open: RwSignal<bool>,
    lives: RwSignal<Option<Lives>>,
    pid: RwSignal<Option<String>>,
    /// A life is in play: the menu can be closed without choosing.
    playing: Signal<bool>,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    // The slot whose erase button was pressed once and now asks to be sure.
    let confirm = RwSignal::new(None::<u8>);
    let busy = RwSignal::new(false);
    // Read the lives again each time the menu opens: the one in play has moved on since.
    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        confirm.set(None);
        if let Some(id) = pid.get_untracked() {
            spawn_local(async move {
                if let Ok(l) = list_lives(id).await {
                    lives.set(Some(l));
                }
            });
        }
    });

    let play = move |slot: u8| {
        if busy.get_untracked() {
            return;
        }
        let empty = lives.with_untracked(|l| {
            l.as_ref()
                .is_none_or(|l| l.lives.iter().all(|s| s.slot != slot))
        });
        let Some(id) = pid.get_untracked() else {
            // No life yet anywhere: the first one goes in this slot at the join screen.
            open.set(false);
            return;
        };
        busy.set(true);
        spawn_local(async move {
            if pick_life(id, slot).await.is_ok() {
                tell_other_tabs();
                if empty {
                    mark_fresh();
                }
                reload();
            }
            busy.set(false);
        });
    };
    let erase = move |slot: u8| {
        if confirm.get_untracked() != Some(slot) {
            confirm.set(Some(slot));
            return;
        }
        let Some(id) = pid.get_untracked() else {
            return;
        };
        let chosen = lives.with_untracked(|l| l.as_ref().map(|l| l.chosen));
        busy.set(true);
        spawn_local(async move {
            if erase_life(id.clone(), slot).await.is_ok() {
                tell_other_tabs();
                if chosen == Some(slot) {
                    reload();
                } else if let Ok(l) = list_lives(id).await {
                    lives.set(Some(l));
                }
            }
            confirm.set(None);
            busy.set(false);
        });
    };

    let row = move |slot: u8, life: Option<SaveSummary>, chosen: bool| {
        let l = lang.get();
        match life {
            Some(s) => {
                let who = if s.nickname.is_empty() {
                    s.name.clone()
                } else {
                    format!("{} “{}”", s.name, s.nickname)
                };
                let place = match &s.ending {
                    Some(title) => l.of("Finished: ", "Terminée : ").to_string() + l.pick(title),
                    None => l.pick(&s.title).to_string(),
                };
                // A life saved before levels had names has no title yet.
                let place = if place.is_empty() {
                    place
                } else {
                    format!(" · {place}")
                };
                let where_ = match s.age {
                    0 => format!("{}{place}", s.city),
                    n => format!("{} · {n} {}{place}", s.city, l.of("y/o", "ans")),
                };
                let when = format!(
                    "{} · {} · {} · {} {}",
                    l.of("Week {n}", "Semaine {n}").replace("{n}", &s.week.to_string()),
                    i18n::month_year(l, s.month, s.year),
                    i18n::money(l, s.cash),
                    s.corners,
                    l.of("corners", "coins"),
                ) + " · "
                    + l.pick(&s.difficulty.name());
                let asking = move || confirm.get() == Some(slot);
                view! {
                    <li class="life" class:chosen=chosen>
                        <img class="life-face" src=format!("/cast/{}.webp", s.portrait) alt="" width="56" height="62"/>
                        <div class="life-text">
                            <b>{who}</b>
                            <span>{where_}</span>
                            <span>{when}</span>
                        </div>
                        <div class="life-acts">
                            <button type="button" class="life-play" disabled=move || busy.get()
                                on:click=move |_| if chosen && playing.get_untracked() { open.set(false) } else { play(slot) }>
                                {if chosen { l.of("Keep playing", "Continuer") } else { l.of("Play this life", "Jouer cette vie") }}
                            </button>
                            <button type="button" class="life-erase" class:asking=asking disabled=move || busy.get()
                                on:click=move |_| erase(slot)>
                                {move || if asking() {
                                    lang.get().of("Sure? Erase for good", "Sûr ? Effacer pour toujours")
                                } else {
                                    lang.get().of("Erase", "Effacer")
                                }}
                            </button>
                        </div>
                    </li>
                }
                .into_any()
            }
            None => view! {
                <li class="life empty">
                    <div class="life-text">
                        <b>{l.of("Life {n}", "Vie {n}").replace("{n}", &slot.to_string())}</b>
                        <span>{l.of("Free. A new name, a new corner.", "Libre. Un nouveau nom, un nouveau coin.")}</span>
                    </div>
                    <div class="life-acts">
                        <button type="button" class="life-play" disabled=move || busy.get() on:click=move |_| play(slot)>
                            {l.of("New life", "Nouvelle vie")}
                        </button>
                    </div>
                </li>
            }
            .into_any(),
        }
    };

    move || {
        if !open.get() {
            return None;
        }
        let l = lang.get();
        let (kept, chosen) = lives.with(|x| {
            x.as_ref()
                .map_or((Vec::new(), 1), |x| (x.lives.clone(), x.chosen))
        });
        let rows = (1..=crate::LIFE_SLOTS)
            .map(|slot| {
                let life = kept.iter().find(|s| s.slot == slot).cloned();
                let is_chosen = slot == chosen && life.is_some();
                row(slot, life, is_chosen)
            })
            .collect_view();
        Some(view! {
            <div class="lives-backdrop">
                <section class="lives" role="dialog" aria-modal="true" aria-labelledby="lives-title">
                    <h2 id="lives-title">{l.of("Your lives", "Tes vies")}</h2>
                    <p class="lives-rule">{l.of(
                        "Up to three lives. Each one saves itself after every move, and there is no going back: what you choose stays chosen.",
                        "Jusqu'à trois vies. Chacune se sauvegarde après chaque coup, et on ne revient jamais en arrière : ce que tu choisis reste choisi.",
                    )}</p>
                    <ol class="lives-list">{rows}</ol>
                    <crate::wall::WallButton lang/>
                    <Show when=move || playing.get()>
                        <button type="button" class="back-ink" on:click=move |_| open.set(false)>
                            {move || lang.get().of("Close", "Fermer")}
                        </button>
                    </Show>
                </section>
            </div>
        })
    }
}
