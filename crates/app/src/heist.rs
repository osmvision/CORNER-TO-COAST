//! What js/play/heist.js reads on top of the engine's deal: the name on the door, the gang behind
//! it and the faces of the crew.

use engine::HeistJob;
use serde_json::{Value, json};

use crate::i18n::Lang;
use crate::{WorldView, cast};

pub fn options(v: &mut Value, job: &HeistJob, w: Option<&WorldView>, lang: Lang) {
    let gang = engine::parse_spot(&job.spot).and_then(|(city, _)| w?.gang(city));
    let name = engine::spot_name(&job.spot, gang).map(|n| lang.pick(&n).to_string());
    v["name"] = json!(name.unwrap_or_default());
    v["title"] = json!(lang.of("Rob the place", "Braquer la planque"));
    v["trade"] = json!(job.trade.id());
    v["holder"] = gang.map_or(
        Value::Null,
        |g| json!({ "name": lang.pick(&g.name), "logo": g.id, "color": g.ink }),
    );
    for mate in v["crew"].as_array_mut().into_iter().flatten() {
        let face = mate["name"].as_str().and_then(cast::crew);
        mate["face"] = json!(face.and_then(|m| m.src()));
    }
}
