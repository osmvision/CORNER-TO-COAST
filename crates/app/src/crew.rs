//! The people of the crew on the page: who goes on a hit, one tap each, and who they are in the file.

use engine::{Approach, CrewMember, Down, Level, Player, Spend, TEAM, trade_of};
use leptos::prelude::*;

use crate::empire::table;
use crate::i18n::{Lang, money, trait_name};
use crate::{PlayerView, WorldView, cast};

/// Faces shown before "+4": one row on a phone.
const ROW: usize = 5;

/// Who the player picked, for the place they stand in.
#[derive(Clone, Copy)]
pub struct Pick {
    names: RwSignal<Vec<String>>,
    place: StoredValue<String>,
    all: RwSignal<bool>,
}

impl Pick {
    pub fn new() -> Pick {
        Pick {
            names: RwSignal::new(Vec::new()),
            place: StoredValue::new(String::new()),
            all: RwSignal::new(false),
        }
    }

    /// Walking in: a sensible team is ready. A place already open keeps the player's own pick,
    /// less whoever cannot go any more.
    pub fn open(self, p: &Player, id: &str) {
        let new = self.place.with_value(|x| x != id);
        if new {
            self.place.set_value(id.into());
            self.all.set(false);
            let team = p.team_for(Approach::Force, trade_of(id));
            self.names
                .set(team.iter().map(|m| m.name.clone()).collect());
            return;
        }
        let up = |n: &String| p.crew.iter().any(|m| &m.name == n && m.up());
        if self.names.with_untracked(|t| !t.iter().all(up)) {
            self.names.update(|t| t.retain(up));
        }
    }

    pub fn leave(self) {
        self.place.set_value(String::new());
    }

    /// The names, as the server reads them.
    pub fn sent(self) -> String {
        self.names.with_untracked(|t| t.join("|"))
    }

    /// Tapping a face. A fourth one takes the place of the first.
    fn tap(self, name: &str) {
        self.names
            .update(|t| match t.iter().position(|n| n == name) {
                Some(i) => {
                    t.remove(i);
                }
                None => {
                    if t.len() == TEAM {
                        t.remove(0);
                    }
                    t.push(name.to_owned());
                }
            });
    }

    /// The odds with the team as it is now; tracks every tap.
    pub fn odds(
        self,
        w: &WorldView,
        p: &Player,
        id: &str,
        a: Approach,
    ) -> Option<engine::StreetOdds> {
        self.names.with(|t| {
            let team: Vec<&CrewMember> = (t.iter())
                .filter_map(|n| p.crew.iter().find(|m| &m.name == n))
                .collect();
            table(w).street_odds_with(p, id, a, &team)
        })
    }
}

/// The odds of one way in, as a signal the buttons and the reasons read.
#[derive(Clone, Copy)]
pub struct Live(Memo<Option<(u8, String, bool)>>);

impl Live {
    pub fn new(
        l: Lang,
        pick: Pick,
        world: Signal<Option<WorldView>>,
        me: RwSignal<Option<PlayerView>>,
        id: &str,
        a: Approach,
    ) -> Live {
        let id = id.to_owned();
        Live(Memo::new(move |_| {
            let o =
                world.with(|w| me.with(|m| pick.odds(w.as_ref()?, &m.as_ref()?.player, &id, a)))?;
            let why: Vec<String> = (o.why.iter())
                .map(|r| {
                    let sign = if r.n < 0 { "−" } else { "+" };
                    format!("{} {sign}{}", l.pick(&r.name), r.n.abs())
                })
                .collect();
            Some((o.chance, why.join(" · "), o.block.is_some()))
        }))
    }

    pub fn chance(self) -> u8 {
        self.0.with(|o| o.as_ref().map_or(0, |o| o.0))
    }

    pub fn why(self) -> String {
        self.0
            .with(|o| o.as_ref().map(|o| o.1.clone()).unwrap_or_default())
    }

    pub fn blocked(self) -> bool {
        self.0.with(|o| o.as_ref().is_none_or(|o| o.2))
    }
}

/// The portrait of somebody in the crew.
fn face(m: &CrewMember) -> Option<String> {
    if m.face.is_empty() {
        cast::crew(&m.name).and_then(|c| c.src())
    } else {
        Some(format!("/cast/{}.webp", m.face))
    }
}

fn portrait(m: &CrewMember) -> AnyView {
    match face(m) {
        Some(src) => view! { <img src=src alt=""/> }.into_any(),
        None => {
            let letter = m.name.chars().next().unwrap_or('?').to_string();
            view! { <span class="initial">{letter}</span> }.into_any()
        }
    }
}

fn state(l: Lang, m: &CrewMember) -> Option<String> {
    Some(match m.down()? {
        Down::Jail(1) => l
            .of("in a cell, 1 week left", "en cellule, encore 1 semaine")
            .into(),
        Down::Jail(n) => l
            .of(
                "in a cell, {n} weeks left",
                "en cellule, encore {n} semaines",
            )
            .replace("{n}", &n.to_string()),
        Down::Road => l.of("on the road", "sur la route").into(),
        Down::Hurt => l.of("in hospital", "à l'hôpital").into(),
        Down::Weak => l.of("still weak", "encore faible").into(),
    })
}

/// "Who goes?": the faces, why the odds are what they are, and what they risk.
pub fn team_row(l: Lang, p: &Player, id: &str, pick: Pick, force: Live) -> Option<AnyView> {
    let place = trade_of(id);
    let mut crew: Vec<CrewMember> = p.crew.iter().filter(|m| m.up()).cloned().collect();
    if crew.is_empty() {
        return None;
    }
    // The sensible ones first, then the ones who know the place, the weak last.
    let first: Vec<String> = (p.team_for(Approach::Force, place).iter())
        .map(|m| m.name.clone())
        .collect();
    crew.sort_by_key(|m| {
        (
            first
                .iter()
                .position(|n| *n == m.name)
                .unwrap_or(usize::MAX),
            m.weak > 0,
            !m.knows(place),
            std::cmp::Reverse(m.level()),
        )
    });
    let more = crew.len().saturating_sub(ROW);
    let weak: Vec<(String, String)> = (crew.iter().filter(|m| m.weak > 0))
        .map(|m| (m.name.clone(), m.first_name().to_owned()))
        .collect();
    let tiles = (crew.into_iter().enumerate())
        .map(|(i, m)| {
            let knows = m.knows(place);
            let level = m.level();
            let mut label = format!(
                "{}, {}, {}",
                m.name,
                trait_name(l, m.trait_),
                l.pick(&level.name())
            );
            if let Some(s) = state(l, &m) {
                label.push_str(&format!(", {s}"));
            }
            let (on, tap) = (m.name.clone(), m.name.clone());
            let picked = Memo::new(move |_| pick.names.with(|t| t.contains(&on)));
            // Past the first row, a face shows once it is picked or the rest is open.
            let tucked = move || i >= ROW && !pick.all.get() && !picked.get();
            view! {
                <button type="button" class="team-face" class:knows=knows class:weak={m.weak > 0}
                    aria-pressed=move || picked.get().to_string() aria-label=label
                    hidden=tucked
                    on:click=move |_| pick.tap(&tap)>
                    {portrait(&m)}
                    <b>{m.first_name().to_owned()}</b>
                    <i class=format!("team-level l{}", level as u8)><u></u><u></u><u></u></i>
                </button>
            }
        })
        .collect_view();
    let count = move || pick.names.with(Vec::len);
    let warn = move || {
        pick.names.with(|t| {
            (weak.iter().filter(|(n, _)| t.contains(n)))
                .map(|(_, first)| {
                    let line = l
                        .of(
                            "{who} is still weak. Hurt again, they may never come back.",
                            "{who} tient à peine debout. Un autre mauvais coup, et c'est peut-être la fin.",
                        )
                        .replace("{who}", first);
                    view! { <p class="team-warn">{line}</p> }
                })
                .collect_view()
        })
    };
    let risk = l
        .of(
            "If it fails: {h}% one of them is hurt, {j}% one is arrested.",
            "Si ça rate : {h} % un blessé, {j} % une arrestation.",
        )
        .replace("{h}", &engine::TEAM_HURT.to_string())
        .replace("{j}", &engine::TEAM_JAIL.to_string());
    Some(
        view! {
            <div class="team" role="group" aria-label=l.of("Who goes with you?", "Qui vient avec toi ?")>
                <div class="team-head">
                    <b>{l.of("Who goes with you?", "Qui vient avec toi ?")}</b>
                    <span>{count}"/"{TEAM}</span>
                    {(more > 0).then(|| view! {
                        <button type="button" class="team-more" hidden=move || pick.all.get() on:click=move |_| pick.all.set(true)
                            aria-label=l.of("See the {n} others", "Voir les {n} autres").replace("{n}", &more.to_string())>
                            "+"{more}
                        </button>
                    })}
                </div>
                <div class="team-faces">
                    {tiles}
                </div>
                <p class="team-why" aria-live="polite">{move || force.why()}</p>
                {warn}
                <p class="team-risk">{risk}</p>
            </div>
        }
        .into_any(),
    )
}

/// The crew in the player's file: what they are, how good, how they are doing, the last thing they did.
#[component]
pub fn CrewList(crew: Memo<Vec<CrewMember>>, lang: RwSignal<Lang>) -> impl IntoView {
    move || {
        let l = lang.get();
        let rows = crew
            .get()
            .into_iter()
            .map(|m| {
                let level = m.level();
                let state = state(l, &m);
                let bad = state.is_some();
                let what = trait_name(l, m.trait_);
                view! {
                    <li class:hurt=bad>
                        {portrait(&m)}
                        <span class="crew-name">{m.name.clone()}</span>
                        <span class="crew-level" class:legend={level == Level::Legend}>{l.pick(&level.name()).to_string()}</span>
                        <span class="crew-trait">{state.map_or_else(|| what.to_string(), |s| format!("{what} · {s}"))}</span>
                        {m.last.as_ref().map(|t| view! { <span class="crew-last">{l.pick(t).to_string()}</span> })}
                        <span class="loyalty" role="img" aria-label=format!("{} {}", l.of("loyalty", "loyauté"), m.loyalty)>
                            <span style=format!("width: {}%", m.loyalty)></span>
                        </span>
                    </li>
                }
            })
            .collect_view();
        view! { <ul class="crew">{rows}</ul> }
    }
}

/// At the precinct: the bail for whoever is inside. Nothing when nobody is.
pub fn bail_door(
    l: Lang,
    me: RwSignal<Option<PlayerView>>,
    on_spend: Callback<(Spend, String)>,
) -> Option<impl IntoView> {
    let (who, cost, off) = me.with(|m| {
        let m = m.as_ref()?;
        let cost = m.player.bail_cost()?;
        let who: Vec<String> = (m.player.crew.iter().filter(|c| c.away > 0))
            .map(|c| format!("{} ({})", c.first_name(), c.away))
            .collect();
        let off = m.player.cash < cost || m.situation.is_some();
        Some((who.join(", "), cost, off))
    })?;
    let hint = l
        .of(
            "{who}: weeks left in a cell. Out tonight if you pay.",
            "{who} : semaines de cellule restantes. Dehors ce soir si tu paies.",
        )
        .replace("{who}", &who);
    Some(view! {
        <div class="scene-acts">
            <button disabled=off on:click=move |_| on_spend.run((Spend::Bail, String::new()))>
                <b>{l.of("Pay the bail", "Payer la caution")}</b>
                <small>{hint}</small>
                <span class="price">{money(l, cost)}</span>
            </button>
        </div>
    })
}
