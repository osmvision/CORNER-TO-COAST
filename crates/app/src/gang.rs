//! The gang's name and colour: painted on the laundromat wall during the opening, or later by a
//! player whose life began before gangs had names.

use engine::{GANG_COLORS, Gang};
use leptos::prelude::*;

use crate::i18n::Lang;

/// Names the opening itself suggests. The player can write anything else.
const IDEAS: [(&str, &str); 6] = [
    ("Dryer Four", "Sèche-Linge Quatre"),
    ("Rent Money", "Les Loyers"),
    ("The Fridays", "Les Vendredis"),
    ("Laundry Row", "Rue des Laveries"),
    ("Night Shift", "Équipe de Nuit"),
    ("The Last Three", "Les Trois Derniers"),
];

/// `on_done` gets the name and the colour. With `on_close` the wall can be left unpainted.
#[component]
pub fn Naming(
    title: Signal<String>,
    body: Signal<String>,
    lang: RwSignal<Lang>,
    on_done: Callback<(String, String)>,
    #[prop(optional)] on_close: Option<Callback<()>>,
) -> impl IntoView {
    let name = RwSignal::new(String::new());
    let color = RwSignal::new(GANG_COLORS[0]);
    let sent = RwSignal::new(false);
    let ready = Memo::new(move |_| name.with(|n| Gang::new(n, color.get()).is_some()));
    let send = move || {
        if !ready.get_untracked() || sent.get_untracked() {
            return;
        }
        sent.set(true);
        on_done.run((name.get_untracked(), color.get_untracked().to_owned()));
        // Should the answer never come, the button works again.
        set_timeout(
            move || {
                sent.try_set(false);
            },
            std::time::Duration::from_secs(4),
        );
    };
    view! {
        <div class="stage solo naming" role="dialog" aria-modal="true" aria-labelledby="naming-title">
            <div class="stage-wash"></div>
            <form class="stage-card" on:submit=move |ev| { ev.prevent_default(); send(); }>
                <h2 id="naming-title">{title}</h2>
                <p class="naming-body">{body}</p>
                <div class="wall" aria-hidden="true">
                    <b style=move || format!("--ink-of-gang: {}; --letters: {}", color.get(), name.with(|n| n.chars().count().max(8)))>
                        {move || name.with(|n| if n.trim().is_empty() { "?".to_string() } else { n.clone() })}
                    </b>
                </div>
                <label class="naming-name">
                    <span>{move || lang.get().of("Your gang's name", "Le nom de ton gang")}</span>
                    <input type="text" maxlength="22" autocomplete="off" spellcheck="false"
                        prop:value=move || name.get()
                        on:input=move |ev| name.set(event_target_value(&ev))/>
                </label>
                <div class="ideas">
                    {IDEAS.map(|(en, fr)| view! {
                        <button type="button" on:click=move |_| name.set(lang.get_untracked().of(en, fr).into())>
                            {move || lang.get().of(en, fr)}
                        </button>
                    }).collect_view()}
                </div>
                <div class="paints" role="radiogroup" aria-label=move || lang.get().of("Your colour", "Ta couleur")>
                    {GANG_COLORS.iter().enumerate().map(|(i, &c)| view! {
                        <button type="button" role="radio" style=format!("--paint: {c}")
                            aria-checked=move || (color.get() == c).to_string()
                            aria-label=move || {
                                let (en, fr) = PAINTS[i];
                                lang.get().of(en, fr)
                            }
                            on:click=move |_| color.set(c)></button>
                    }).collect_view()}
                </div>
                <button type="submit" class="primary" disabled=move || !ready.get() || sent.get()>
                    {move || lang.get().of("Paint it on the wall", "Le peindre sur le mur")}
                </button>
                {on_close.map(|close| view! {
                    <button type="button" class="link" on:click=move |_| close.run(())>
                        {move || lang.get().of("Not now", "Pas maintenant")}
                    </button>
                })}
            </form>
        </div>
    }
}

/// What a screen reader calls each of `GANG_COLORS`.
const PAINTS: [(&str, &str); GANG_COLORS.len()] = [
    ("Red", "Rouge"),
    ("Blue", "Bleu"),
    ("Green", "Vert"),
    ("Purple", "Violet"),
    ("Orange", "Orange"),
    ("Black", "Noir"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_suggested_name_is_one_the_engine_takes() {
        for (en, fr) in IDEAS {
            for name in [en, fr] {
                assert!(Gang::new(name, GANG_COLORS[0]).is_some(), "{name}");
            }
        }
    }
}
