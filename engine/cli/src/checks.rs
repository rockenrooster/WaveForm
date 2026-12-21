//! What must hold before anything is published, one sentence each; empty when all is well (stviz.api.checks). No GPU and no
//! songs needed: every scene's meta, and config.toml's own quality, default look and presets (an installed copy gets this
//! config.toml, and with an unknown one no setting could be saved).

use std::path::Path;

use serde_json::Value;
use waveform_core::{config, looks, scenes};

pub fn checks(root: &Path) -> Result<Vec<String>, String> {
    let mut bad = scenes::check_scenes(root)?;
    let cfg = config::load(root, None, false)?;
    let presets = cfg["quality"].as_object().ok_or("config.toml: no [quality]")?;
    let quality = cfg["video"]["quality"].as_str().unwrap_or("");
    if !presets.contains_key(quality) {
        bad.push(format!("config.toml: [video] quality \"{quality}\" is not one of [quality]: {}", presets.keys().cloned().collect::<Vec<_>>().join(", ")));
    }
    let look = looks::default_look(&cfg);
    if !looks::visuals(&scenes::manifest(root)?).contains(&look) {
        bad.push(format!("config.toml: [look] default \"{look}\" is not a visual"));
    }
    for (name, q) in presets {
        // the graphics card's quantizer, measured per preset
        let qp = q.get("gpu_qp").and_then(Value::as_i64).is_some_and(|v| (0..=51).contains(&v));
        let size = q.get("gpu_size").and_then(Value::as_f64).is_some_and(|v| v > 0.0);
        if !(qp && size) {
            bad.push(format!("config.toml: [quality.{name}] needs gpu_qp (0..51) and gpu_size (its videos' size against x264's)"));
        }
    }
    Ok(bad)
}
