use leptos::prelude::*;
use serde::Serialize;

use engine::{Player, Power};

use crate::WorldView;
use crate::i18n::{Key, Lang, t};
use crate::shapes::{CITY_POINTS, STATES};
use crate::street::Place;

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
    /// The gang's name, written across its territory on the political map.
    name: &'a str,
}

fn pins_json(w: &WorldView, l: Lang) -> String {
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
                name: l.pick(&p.name),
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
    /// The gang moving and the gang holding the target: the front runs between them.
    power: &'a str,
    holder: &'a str,
}

fn moves_json(w: &WorldView) -> String {
    let war = w.war.iter().filter_map(|(from, to)| {
        Some(Move {
            from,
            to,
            ink: "#c8201a",
            power: engine::YOU,
            holder: &w.city(to)?.owner,
        })
    });
    let list: Vec<Move> = w
        .intents
        .iter()
        .filter_map(|i| {
            Some(Move {
                from: &i.from,
                to: &i.city,
                ink: &w.power(&i.power)?.ink,
                power: &i.power,
                holder: &w.city(&i.city)?.owner,
            })
        })
        .chain(war)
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
    // The player's own rival stays the one next door, whoever else moves.
    for id in (w.foe.iter())
        .chain(pressing)
        .chain(near.into_iter().map(|(_, o)| o))
    {
        if *id != c.owner
            && *id != engine::YOU
            && w.ousted.as_ref() != Some(id)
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
struct Dive<'a> {
    id: &'a str,
    name: &'a str,
    kicker: String,
    owner: &'a str,
    ink: &'a str,
    /// The gang the city was taken from, when it is the player's: it may still hold corners.
    old_ink: &'a str,
    rivals: Vec<Crew<'a>>,
    heat: u8,
    hour: u64,
    income: i64,
    places: Vec<Place>,
}

/// What the city dive needs: who holds the blocks, the heat, the hour, the places.
pub fn dive_json(
    w: &WorldView,
    city: &str,
    lang: Lang,
    heat: u8,
    places: Vec<Place>,
) -> Option<String> {
    let c = w.city(city)?;
    let (p, old) = (w.power(&c.owner)?, w.gang(city)?);
    let rivals = rivals(w, city);
    serde_json::to_string(&Dive {
        id: &c.id,
        name: &c.name,
        kicker: t(lang, Key::DiveKicker).replace("{power}", lang.pick(&p.name)),
        owner: &p.id,
        ink: &p.ink,
        old_ink: &old.ink,
        rivals: rivals
            .iter()
            .map(|r| Crew {
                owner: &r.id,
                ink: &r.ink,
            })
            .collect(),
        heat: heat.max(c.heat),
        hour: (w.tick * 7) % 24,
        income: c.income,
        places,
    })
    .ok()
}

/// Required credit for the relief (Copernicus DEM licence) and the borders.
pub const ATLAS_CREDIT: &str = "Relief: Copernicus DEM GLO-90 © DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European Union and ESA; all rights reserved. Borders: Natural Earth.";

#[derive(Serialize)]
struct WorldLabels<'a> {
    lang: &'a str,
    us: &'a str,
    playable: &'a str,
    soon: &'a str,
}

/// What the world view writes on the sheet.
pub fn world_json(lang: Lang) -> String {
    serde_json::to_string(&WorldLabels {
        lang: if lang == Lang::Fr { "fr" } else { "en" },
        us: lang.of("United States", "États-Unis"),
        playable: lang.of("Your campaign", "Ta campagne"),
        soon: lang.of("Coming soon", "Bientôt"),
    })
    .unwrap_or_default()
}

/// What the map shows on top of the same table: who holds what, where the danger is, or where the money is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum MapMode {
    #[default]
    Control,
    Pressure,
    Money,
}

impl MapMode {
    pub const ALL: [MapMode; 3] = [MapMode::Control, MapMode::Pressure, MapMode::Money];

    pub fn id(self) -> &'static str {
        match self {
            MapMode::Control => "control",
            MapMode::Pressure => "pressure",
            MapMode::Money => "money",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.id() == s)
    }
}

/// The roads, rail lines and ports that make a city worth holding. Approximate 1980 corridors,
/// drawn city to city in the Money mode and named in the city inspector.
#[derive(Serialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum RouteKind {
    Road,
    Rail,
}

#[derive(Serialize)]
pub struct Route {
    pub kind: RouteKind,
    pub name: &'static str,
    pub cities: &'static [&'static str],
}

pub static ROUTES: &[Route] = &[
    Route {
        kind: RouteKind::Road,
        name: "I-95",
        cities: &[
            "boston",
            "providence",
            "nyc",
            "newark",
            "philly",
            "baltimore",
            "dc",
            "miami",
        ],
    },
    Route {
        kind: RouteKind::Road,
        name: "I-10",
        cities: &[
            "la",
            "phoenix",
            "elpaso",
            "sanantonio",
            "houston",
            "neworleans",
        ],
    },
    Route {
        kind: RouteKind::Road,
        name: "I-80",
        cities: &["oakland", "saltlake", "chicago", "cleveland", "newark"],
    },
    Route {
        kind: RouteKind::Road,
        name: "I-90",
        cities: &["seattle", "chicago", "cleveland", "buffalo", "boston"],
    },
    Route {
        kind: RouteKind::Road,
        name: "I-5",
        cities: &["seattle", "portland", "oakland", "la", "sandiego"],
    },
    Route {
        kind: RouteKind::Road,
        name: "I-35",
        cities: &["sanantonio", "dallas", "okc", "kansascity", "minneapolis"],
    },
    Route {
        kind: RouteKind::Road,
        name: "I-40",
        cities: &["albuquerque", "okc", "memphis", "nashville", "charlotte"],
    },
    Route {
        kind: RouteKind::Road,
        name: "I-75",
        cities: &["detroit", "cincinnati", "atlanta", "tampa", "miami"],
    },
    Route {
        kind: RouteKind::Road,
        name: "I-70",
        cities: &[
            "denver",
            "kansascity",
            "stlouis",
            "indianapolis",
            "pittsburgh",
            "baltimore",
        ],
    },
    Route {
        kind: RouteKind::Road,
        name: "I-15",
        cities: &["sandiego", "vegas", "saltlake"],
    },
    Route {
        kind: RouteKind::Road,
        name: "I-25",
        cities: &["albuquerque", "denver"],
    },
    Route {
        kind: RouteKind::Road,
        name: "I-65",
        cities: &[
            "chicago",
            "indianapolis",
            "louisville",
            "nashville",
            "birmingham",
        ],
    },
    Route {
        kind: RouteKind::Road,
        name: "I-94",
        cities: &["minneapolis", "milwaukee", "chicago", "detroit"],
    },
    Route {
        kind: RouteKind::Road,
        name: "I-20",
        cities: &["dallas", "birmingham", "atlanta"],
    },
    Route {
        kind: RouteKind::Road,
        name: "I-55",
        cities: &["chicago", "stlouis", "memphis", "neworleans"],
    },
    Route {
        kind: RouteKind::Road,
        name: "I-64",
        cities: &["stlouis", "louisville", "charleston_wv"],
    },
    Route {
        kind: RouteKind::Rail,
        name: "Northeast Corridor",
        cities: &["boston", "providence", "nyc", "philly", "baltimore", "dc"],
    },
    Route {
        kind: RouteKind::Rail,
        name: "Overland Route",
        cities: &["oakland", "saltlake", "denver", "chicago"],
    },
    Route {
        kind: RouteKind::Rail,
        name: "Santa Fe",
        cities: &["la", "albuquerque", "kansascity", "chicago"],
    },
    Route {
        kind: RouteKind::Rail,
        name: "Sunset Route",
        cities: &["la", "elpaso", "sanantonio", "houston", "neworleans"],
    },
    Route {
        kind: RouteKind::Rail,
        name: "Empire Builder",
        cities: &["seattle", "minneapolis", "milwaukee", "chicago"],
    },
    Route {
        kind: RouteKind::Rail,
        name: "Lake Shore",
        cities: &["chicago", "cleveland", "buffalo", "nyc"],
    },
    Route {
        kind: RouteKind::Rail,
        name: "Crescent",
        cities: &[
            "nyc",
            "dc",
            "charlotte",
            "atlanta",
            "birmingham",
            "neworleans",
        ],
    },
    Route {
        kind: RouteKind::Rail,
        name: "City of New Orleans",
        cities: &["chicago", "memphis", "neworleans"],
    },
    Route {
        kind: RouteKind::Rail,
        name: "Coast Starlight",
        cities: &["seattle", "portland", "oakland", "la"],
    },
];

/// Cities with a working port: the sea, the Gulf or the Great Lakes.
pub static PORTS: &[&str] = &[
    "boston",
    "newark",
    "philly",
    "baltimore",
    "miami",
    "tampa",
    "neworleans",
    "houston",
    "la",
    "oakland",
    "seattle",
    "portland",
    "sandiego",
    "chicago",
    "detroit",
    "cleveland",
    "buffalo",
];

/// The routes through a city, and whether it has a port.
pub fn city_routes(id: &str) -> (Vec<&'static Route>, bool) {
    (
        ROUTES.iter().filter(|r| r.cities.contains(&id)).collect(),
        PORTS.contains(&id),
    )
}

/// Above this heat the Law has a file open on a city: an investigation the Pressure mode shows.
pub const PROBE_HEAT: u8 = 40;

#[derive(Serialize)]
struct ModeExtras<'a> {
    home: &'a str,
    threat: bool,
    watch: Vec<&'a str>,
    /// Cities where the Law has opened a file, the player's own when a raid is announced.
    probes: Vec<&'a str>,
    /// The word on an investigation tag.
    probe: &'static str,
    routes: &'static [Route],
    ports: &'static [&'static str],
}

/// The player's side of the Pressure mode: their city, whether a threat stands, and the rival
/// cities nearby that could move on them without having announced anything.
pub fn mode_json(w: &WorldView, p: Option<&Player>, lang: Lang) -> String {
    let probe = lang.of("File", "Dossier");
    let probes = |home: Option<&str>| -> Vec<&str> {
        w.cities
            .iter()
            .filter(|c| c.heat >= PROBE_HEAT || Some(c.id.as_str()) == home)
            .map(|c| c.id.as_str())
            .collect()
    };
    let Some(p) = p else {
        return serde_json::to_string(&ModeExtras {
            home: "",
            threat: false,
            watch: Vec::new(),
            probes: probes(None),
            probe,
            routes: ROUTES,
            ports: PORTS,
        })
        .unwrap_or_default();
    };
    let raid = p.threat.is_some_and(|t| t.kind == engine::ThreatKind::Raid);
    let watch = rivals(w, &p.city)
        .iter()
        .filter_map(|r| {
            w.cities
                .iter()
                .filter(|c| c.owner == r.id && c.id != p.city)
                .min_by_key(|c| gap(&p.city, &c.id))
                .map(|c| c.id.as_str())
        })
        .collect();
    serde_json::to_string(&ModeExtras {
        home: &p.city,
        threat: p.threat.is_some(),
        watch,
        probes: probes(raid.then_some(p.city.as_str())),
        probe,
        routes: ROUTES,
        ports: PORTS,
    })
    .unwrap_or_default()
}

/// Squared distance between two cities on the map, for "nearest" questions.
fn gap(a: &str, b: &str) -> i64 {
    let at = |id: &str| {
        CITY_POINTS
            .iter()
            .find(|(i, _, _)| *i == id)
            .map_or((0.0, 0.0), |(_, x, y)| (*x, *y))
    };
    let (ax, ay) = at(a);
    let (bx, by) = at(b);
    ((ax - bx).powi(2) + (ay - by).powi(2)) as i64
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
    /// The city on the board's texture (us-atlas pixels).
    x: f32,
    y: f32,
    /// The city on the globe: where its pin stands on the world map.
    lat: f64,
    lon: f64,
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
                lat: c.lat,
                lon: c.lon,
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
        pub fn set_player(city: &str, crew: u32, label: &str, face: &str, color: &str);
        #[wasm_bindgen(js_name = flyToCity)]
        pub fn fly_to_city(city: &str);
        pub fn pulse(city: &str, tone: &str);
        #[wasm_bindgen(js_name = enterCity)]
        pub fn enter_city(json: &str);
        #[wasm_bindgen(js_name = leaveCity)]
        pub fn leave_city();
        #[wasm_bindgen(js_name = setEnterLabel)]
        pub fn set_enter_label(text: &str);
        #[wasm_bindgen(js_name = setPlaces)]
        pub fn set_places(json: &str);
        #[wasm_bindgen(js_name = setTruck)]
        pub fn set_truck(json: &str);
        pub fn headline(city: &str, text: &str, tone: &str);
        #[wasm_bindgen(js_name = setMode)]
        pub fn set_mode(mode: &str, extras: &str);
        #[wasm_bindgen(js_name = setWorld)]
        pub fn set_world(json: &str);
        #[wasm_bindgen(js_name = leaveWorld)]
        pub fn leave_world();
        #[wasm_bindgen(js_name = selectCountry)]
        pub fn select_country(id: &str);
        // The home view, see homemap.rs.
        #[wasm_bindgen(js_name = hold)]
        pub fn hold_map(on: bool);
        #[wasm_bindgen(js_name = setHome)]
        pub fn set_home(json: &str, level: u8);
        #[wasm_bindgen(js_name = myStreets)]
        pub fn my_streets(level: &str);
        #[wasm_bindgen(js_name = zoomMap)]
        pub fn zoom_map(by: i32);
        #[wasm_bindgen(js_name = cornerNews)]
        pub fn corner_news(id: &str, how: &str);
        #[wasm_bindgen(js_name = openUp)]
        pub fn open_up(level: u8);
    }
}

/// Commands to the 3D map. They do nothing during server rendering.
pub mod fx {
    /// The player's counter on the map: their city, the crew's size (the player included).
    pub fn set_player(city: &str, crew: u32, label: &str, face: &str, color: &str) {
        #[cfg(feature = "hydrate")]
        super::js::set_player(city, crew, label, face, color);
        #[cfg(not(feature = "hydrate"))]
        let _ = (city, crew, label, face, color);
    }

    pub fn fly_to_city(city: &str) {
        #[cfg(feature = "hydrate")]
        super::js::fly_to_city(city);
        #[cfg(not(feature = "hydrate"))]
        let _ = city;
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

    pub fn set_places(json: &str) {
        #[cfg(feature = "hydrate")]
        super::js::set_places(json);
        #[cfg(not(feature = "hydrate"))]
        let _ = json;
    }

    /// The curtain waits until the page knows which life is in play.
    pub fn hold_map(on: bool) {
        #[cfg(feature = "hydrate")]
        super::js::hold_map(on);
        #[cfg(not(feature = "hydrate"))]
        let _ = on;
    }

    /// The player's streets; `level` is where the map opens the first time.
    pub fn set_home(json: &str, level: u8) {
        #[cfg(feature = "hydrate")]
        super::js::set_home(json, level);
        #[cfg(not(feature = "hydrate"))]
        let _ = (json, level);
    }

    /// Back to the player's own "streets" (or "city"), from anywhere.
    pub fn my_streets(level: &str) {
        #[cfg(feature = "hydrate")]
        super::js::my_streets(level);
        #[cfg(not(feature = "hydrate"))]
        let _ = level;
    }

    /// One step closer (1) or further away (-1).
    pub fn zoom_map(by: i32) {
        #[cfg(feature = "hydrate")]
        super::js::zoom_map(by);
        #[cfg(not(feature = "hydrate"))]
        let _ = by;
    }

    /// A corner of the player's changed hands: "lost" or "won".
    pub fn corner_news(id: &str, how: &str) {
        #[cfg(feature = "hydrate")]
        super::js::corner_news(id, how);
        #[cfg(not(feature = "hydrate"))]
        let _ = (id, how);
    }

    /// The map opens up: 1 the city, 2 the region, 3 the country.
    pub fn open_up(level: u8) {
        #[cfg(feature = "hydrate")]
        super::js::open_up(level);
        #[cfg(not(feature = "hydrate"))]
        let _ = level;
    }

    /// The player's load on the road; nothing takes it off the map.
    pub fn set_truck(json: &str) {
        #[cfg(feature = "hydrate")]
        super::js::set_truck(json);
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

    pub fn leave_world() {
        #[cfg(feature = "hydrate")]
        super::js::leave_world();
    }

    /// The world's words (country names, "Coming soon") in the player's language.
    pub fn set_world(json: &str) {
        #[cfg(feature = "hydrate")]
        super::js::set_world(json);
        #[cfg(not(feature = "hydrate"))]
        let _ = json;
    }

    pub fn select_country(id: &str) {
        #[cfg(feature = "hydrate")]
        super::js::select_country(id);
        #[cfg(not(feature = "hydrate"))]
        let _ = id;
    }

    pub fn set_mode(mode: super::MapMode, extras: &str) {
        #[cfg(feature = "hydrate")]
        super::js::set_mode(mode.id(), extras);
        #[cfg(not(feature = "hydrate"))]
        let _ = (mode, extras);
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
                let pick =
                    Closure::<dyn FnMut(String, String)>::new(move |kind: String, id: String| {
                        match kind.as_str() {
                            "lost" => failed.set(!id.is_empty()),
                            _ => on_pick.run((kind, id)),
                        }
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
            js::update(
                &styles(&w),
                &pins_json(&w, lang.get()),
                &moves_json(&w),
                animate.get(),
            );
        }
        #[cfg(not(feature = "hydrate"))]
        let _ = (
            styles(&w),
            animate,
            pins_json(&w, lang.get()),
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
            // The style hides it when the script opens the curtain (`.up` on the canvas).
            {move || (!failed.get()).then(|| view! { <p class="map-status">{move || t(lang.get(), Key::Loading)}</p> })}
            {move || failed.get().then(|| view! {
                <div class="map-status failed" role="alert">
                    <p>{move || t(lang.get(), Key::MapFailed)}</p>
                    <button type="button" class="primary" on:click=move |_| crate::lives::reload()>
                        {move || t(lang.get(), Key::MapAgain)}
                    </button>
                </div>
            })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::MapMode;

    #[test]
    fn map_modes_round_trip_through_their_ids() {
        for m in MapMode::ALL {
            assert_eq!(MapMode::parse(m.id()), Some(m));
        }
        assert_eq!(MapMode::parse("lens"), None);
    }
}
