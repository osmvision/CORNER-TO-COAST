//! The map's information modes: Control, Pressure, Money. Three big chips and a short legend that
//! says what the marks mean and what they mean for the player right now.
//!
//! Phone first: the chips are full-height touch targets, the legend is two or three short lines,
//! and switching never moves the camera or drops the selection.

use engine::ThreatKind;
use leptos::prelude::*;

use crate::i18n::Lang;
use crate::map3d::MapMode;
use crate::{PlayerView, WorldView};

fn name(l: Lang, m: MapMode) -> &'static str {
    match m {
        MapMode::Control => l.of("Control", "Contrôle"),
        MapMode::Pressure => l.of("Pressure", "Pression"),
        MapMode::Money => l.of("Money", "Argent"),
    }
}

/// One legend line: a swatch class and its text.
type Line = (&'static str, String);

fn legend(l: Lang, m: MapMode, p: Option<&PlayerView>, inside: bool) -> Vec<Line> {
    let s = |t: &str| t.to_string();
    let mut out: Vec<Line> = match (m, inside) {
        (MapMode::Control, false) => vec![
            (
                "sw-ground",
                s(l.of(
                    "Colour: the gang that holds the ground",
                    "Couleur : le gang qui tient le terrain",
                )),
            ),
            (
                "sw-you",
                s(l.of("Red flag: your corner", "Drapeau rouge : ton coin")),
            ),
            (
                "sw-arrow",
                s(l.of(
                    "Arrow: a move announced on a city",
                    "Flèche : une attaque annoncée sur une ville",
                )),
            ),
            (
                "sw-stripe",
                s(l.of(
                    "Striped ring: a contested city",
                    "Anneau rayé : une ville disputée",
                )),
            ),
        ],
        (MapMode::Control, true) => vec![
            (
                "sw-you",
                s(l.of(
                    "Your gang's colour: yours",
                    "La couleur de ton gang : à toi",
                )),
            ),
            (
                "sw-open",
                s(l.of("Pale: nobody holds it", "Pâle : personne ne le tient")),
            ),
            (
                "sw-ground",
                s(l.of("Gang colour: theirs", "Couleur d'un gang : à eux")),
            ),
        ],
        (MapMode::Pressure, false) => vec![
            (
                "sw-heat",
                s(l.of(
                    "Red glow: police heat on a city",
                    "Halo rouge : la pression policière sur une ville",
                )),
            ),
            (
                "sw-arrow",
                s(l.of(
                    "Arrow: a move announced. Known.",
                    "Flèche : une attaque annoncée. C'est sûr.",
                )),
            ),
            (
                "sw-probe",
                s(l.of(
                    "File tag: the Law has an investigation open",
                    "Étiquette dossier : la police a ouvert une enquête",
                )),
            ),
            (
                "sw-watch",
                s(l.of(
                    "Dotted ring: a rival close by. Nothing announced.",
                    "Cercle pointillé : un rival tout près. Rien d'annoncé.",
                )),
            ),
        ],
        (MapMode::Pressure, true) => vec![
            (
                "sw-heat",
                s(l.of(
                    "Pulsing: a corner someone is coming for",
                    "Clignote : un coin qu'on vient te prendre",
                )),
            ),
            (
                "sw-open",
                s(l.of("Grey: quiet for now", "Gris : calme pour l'instant")),
            ),
        ],
        (MapMode::Money, false) => vec![
            (
                "sw-coin",
                s(l.of(
                    "Gold stack: what a city is worth",
                    "Pile d'or : ce que vaut une ville",
                )),
            ),
            (
                "sw-road",
                s(l.of(
                    "Dashed road: a gang's supply route",
                    "Route pointillée : l'approvisionnement d'un gang",
                )),
            ),
            (
                "sw-highway",
                s(l.of(
                    "Highway, rail line (ties), ⚓ port",
                    "Autoroute, voie ferrée (traverses), ⚓ port",
                )),
            ),
        ],
        (MapMode::Money, true) => vec![
            (
                "sw-coin",
                s(l.of(
                    "Brighter gold: a corner that pays more",
                    "Or plus vif : un coin qui rapporte plus",
                )),
            ),
            (
                "sw-take",
                s(l.of(
                    "The figure on each corner: its weekly take",
                    "Le chiffre sur chaque coin : ce qu'il rapporte par semaine",
                )),
            ),
        ],
    };
    let Some(p) = p.map(|v| &v.player) else {
        return out;
    };
    match m {
        MapMode::Control => {}
        MapMode::Pressure => {
            let threat = match p.threat.map(|t| t.kind) {
                Some(ThreatKind::Raid) => l.of(" · a raid is coming", " · une descente se prépare"),
                Some(ThreatKind::Rivals) => l.of(" · rivals are coming", " · des rivaux arrivent"),
                None => "",
            };
            out.push((
                "sw-me",
                format!("{} {}{threat}", l.of("Your heat:", "Ta pression :"), p.heat),
            ));
        }
        MapMode::Money => out.push((
            "sw-me",
            l.of(
                "Your corners bring you ${n} a week, the crew's cut taken",
                "Tes coins te rapportent {n} $ par semaine, part de l'équipe déduite",
            )
            .replace("{n}", &p.weekly_net().to_string()),
        )),
    }
    out
}

#[component]
pub fn MapModes(
    mode: RwSignal<MapMode>,
    me: RwSignal<Option<PlayerView>>,
    dive: RwSignal<Option<String>>,
    world: Signal<Option<WorldView>>,
    on_pick: Callback<(String, String)>,
    lang: RwSignal<Lang>,
    before: RwSignal<bool>,
    has_before: Signal<bool>,
) -> impl IntoView {
    // Once the changes are read, the toggle goes away with them.
    Effect::new(move |_| {
        if !has_before.get() {
            before.set(false);
        }
    });
    let past = move || {
        (has_before.get() && dive.with(Option::is_none)).then(|| {
            view! {
                <button
                    type="button"
                    class="mode-before"
                    aria-pressed=move || before.get().to_string()
                    on:click=move |_| before.update(|b| *b = !*b)
                >
                    {move || match (before.get(), lang.get()) {
                        (true, l) => l.of("Showing: before · back to now", "Avant · revenir à maintenant"),
                        (false, l) => l.of("See the map before the latest changes", "Voir la carte avant les derniers changements"),
                    }}
                </button>
            }
        })
    };
    // One button until it is wanted: the modes, what the marks mean, and the list of cities.
    let open = RwSignal::new(false);
    let chips = move || {
        let l = lang.get();
        MapMode::ALL
            .into_iter()
            .map(|m| {
                view! {
                    <button
                        type="button"
                        class=format!("mode-{}", m.id())
                        aria-pressed=move || (mode.get() == m).to_string()
                        on:click=move |_| {
                            mode.set(m);
                        }
                    >
                        {name(l, m)}
                    </button>
                }
            })
            .collect_view()
    };
    let lines = move || {
        let l = lang.get();
        let m = mode.get();
        me.with(|p| {
            let inside = dive.with(|d| {
                d.as_ref()
                    .zip(p.as_ref())
                    .is_some_and(|(d, p)| *d == p.player.city)
            });
            legend(l, m, p.as_ref(), inside)
        })
        .into_iter()
        .map(|(class, text)| view! { <li><i class=class></i>{text}</li> })
        .collect_view()
    };
    view! {
        <section class="map-modes" class:open=move || open.get() aria-label=move || lang.get().of("Map", "Carte")>
            {move || open.get().then_some(past)}
            <div class="mode-chips" role="group">
                {move || open.get().then_some(chips)}
                <button
                    type="button"
                    class="mode-key"
                    aria-expanded=move || open.get().to_string()
                    aria-label=move || lang.get().of("Map views, legend and cities", "Vues de la carte, légende et villes")
                    on:click=move |_| open.update(|o| *o = !*o)
                >
                    {move || {
                        let l = lang.get();
                        match (open.get(), mode.get()) {
                            (true, _) => "×".to_string(),
                            (_, MapMode::Control) => l.of("Map", "Carte").to_string(),
                            (_, m) => format!("{} · {}", l.of("Map", "Carte"), name(l, m)),
                        }
                    }}
                </button>
            </div>
            <Show when=move || open.get()>
                <div class="mode-legend">
                    <ul>{lines}</ul>
                    // Every city without aiming at the map: for the keyboard, and for small screens.
                    <select aria-label=move || lang.get().of("Look at a city", "Voir une ville")
                        on:change=move |ev| {
                            let id = event_target_value(&ev);
                            if !id.is_empty() {
                                on_pick.run(("city".into(), id));
                            }
                        }>
                        <option value="">{move || lang.get().of("Look at a city…", "Voir une ville…")}</option>
                        {move || world.with(|w| {
                            let mut all: Vec<_> = w.iter().flat_map(|w| &w.cities).map(|c| (c.name.clone(), c.state.clone(), c.id.clone())).collect();
                            all.sort();
                            all.into_iter().map(|(name, state, id)| view! { <option value=id>{format!("{name}, {state}")}</option> }).collect_view()
                        })}
                    </select>
                </div>
            </Show>
        </section>
    }
}
