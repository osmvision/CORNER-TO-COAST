//! One line above the moves, only when something is nearly finished: how close, and what to do.
//! A tap goes there; the arrow shows the next one.

use engine::{Almost, GoalKind};
use leptos::prelude::*;

use crate::PlayerView;
use crate::i18n::Lang;

/// From this share of the way, a goal earns its line on the screen.
const NEAR: i64 = 60;

#[component]
pub fn AlmostBar(
    me: RwSignal<Option<PlayerView>>,
    lang: RwSignal<Lang>,
    fill: Callback<String, String>,
    /// Opens the corner's own sheet.
    sheet: RwSignal<Option<String>>,
    /// Opens the player's file, where the rival's poster hangs.
    dossier: RwSignal<bool>,
    /// Opens the back room.
    room: RwSignal<bool>,
) -> impl IntoView {
    let all = Signal::derive(move || {
        me.with(|m| {
            m.as_ref()
                .filter(|m| m.situation.is_none() && !m.first_night)
                .map(|m| m.player.almost(m.tick))
                .unwrap_or_default()
                .into_iter()
                // The next rank has its own bar at the top, always in sight.
                .filter(|a| a.percent() >= NEAR && a.kind != GoalKind::Title)
                .collect::<Vec<_>>()
        })
    });
    let turned = RwSignal::new(0usize);
    // Something new came first: show it.
    Effect::new(move |was: Option<Option<GoalKind>>| {
        let first = all.with(|a| a.first().map(|a| a.kind));
        if was.is_some_and(|w| w != first) {
            turned.set(0);
        }
        first
    });
    move || {
        let list = all.get();
        let n = list.len();
        let a: Almost = list.into_iter().nth(turned.get().min(n.checked_sub(1)?))?;
        let l = lang.get();
        let (kind, corner, percent) = (a.kind, a.corner.clone(), a.percent());
        let say = |t: &engine::Text| fill.run(l.pick(t).to_string());
        let (name, todo) = (say(&a.name), say(&a.todo));
        let count = match kind {
            GoalKind::Front | GoalKind::Foe => {
                format!("{percent}\u{202f}%")
            }
            GoalKind::Room => crate::i18n::money(l, a.need),
            _ => format!("{}/{}", a.have.max(0), a.need),
        };
        let place = corner.is_some() || matches!(kind, GoalKind::Foe | GoalKind::Room);
        let go = move |_| match &corner {
            Some(id) if kind != GoalKind::Foe => sheet.set(Some(id.clone())),
            _ if kind == GoalKind::Foe => {
                dossier.set(true);
                crate::nemesis::show_poster();
            }
            _ if kind == GoalKind::Room => room.set(true),
            _ => {}
        };
        let inside = view! {
            <span class="almost-name">{name}</span>
            <b class="almost-count">{count}</b>
            <span class="almost-bar" aria-hidden="true"><i style=format!("width: {percent}%")></i></span>
            <span class="almost-todo">{todo}</span>
        };
        Some(view! {
            <aside class="almost" class:close={percent >= 80}
                aria-label=l.of("Almost finished", "Presque fini")>
                {if place {
                    view! { <button type="button" class="almost-main" on:click=go>{inside}</button> }.into_any()
                } else {
                    view! { <div class="almost-main">{inside}</div> }.into_any()
                }}
                {(n > 1).then(|| view! {
                    <button type="button" class="almost-next"
                        aria-label=l.of("Show the next one", "Voir le suivant")
                        on:click=move |_| turned.update(|t| *t = (*t + 1) % n)>"\u{203a}"</button>
                })}
            </aside>
        })
    }
}
