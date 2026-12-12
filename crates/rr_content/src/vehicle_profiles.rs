//! Opt-in collision authoring derived from original, registered traffic visuals.
//! Separate from the visual-only prop contract; contains no dynamics settings.
use serde::Deserialize;
use std::collections::HashSet;

#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub schema_version: u32,
    pub authoring_source_sha256: String,
    pub records: Vec<Profile>,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub prop_id: String,
    pub model_path: String,
    pub model_sha256: String,
    pub hulls: Vec<Hull>,
}
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Hull {
    pub semantic: String,
    /// Same normalized frame as PropArt::fitted: X/Z centered, Y bottom zero.
    pub points: Vec<[f32; 3]>,
}
impl Catalog {
    pub fn from_json(json: &str) -> Result<Self, String> {
        let data: Self = serde_json::from_str(json).map_err(|e| e.to_string())?;
        let sha = |s: &str| s.len() == 64 && s.bytes().all(|v| v.is_ascii_hexdigit());
        if data.schema_version != 1
            || data.records.is_empty()
            || data.records.len() > 128
            || !sha(&data.authoring_source_sha256)
        {
            return Err("invalid vehicle profile catalog".into());
        }
        let mut ids = HashSet::new();
        for p in &data.records {
            if !ids.insert(&p.prop_id)
                || !p.prop_id.starts_with("PROP-")
                || !sha(&p.model_sha256)
                || !p.model_path.starts_with("models/PROP-")
                || !p.model_path.ends_with("_lod0.glb")
                || p.model_path.contains("..")
                || p.model_path.contains([':', '\\'])
                || p.hulls.is_empty()
                || p.hulls.len() > 32
            {
                return Err(format!("invalid vehicle profile {}", p.prop_id));
            }
            for hull in &p.hulls {
                if hull.semantic.is_empty()
                    || hull.points.len() < 4
                    || hull.points.len() > 2048
                    || hull.points.iter().any(|p| {
                        p.iter().any(|v| !v.is_finite())
                            || p[0].abs() > 0.50001
                            || p[2].abs() > 0.50001
                            || p[1] < -0.00001
                            || p[1] > 1.00001
                    })
                {
                    return Err(format!("invalid collision hull {}", p.prop_id));
                }
                // Authoring must provide a volume, not a coplanar visual face.
                let origin = hull.points[0];
                let sub = |p: [f32; 3]| [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]];
                let mut volume = false;
                'outer: for a in hull.points.iter().skip(1).copied().map(sub) {
                    for b in hull.points.iter().skip(1).copied().map(sub) {
                        let n = [
                            a[1] * b[2] - a[2] * b[1],
                            a[2] * b[0] - a[0] * b[2],
                            a[0] * b[1] - a[1] * b[0],
                        ];
                        if hull
                            .points
                            .iter()
                            .copied()
                            .map(sub)
                            .any(|c| (n[0] * c[0] + n[1] * c[1] + n[2] * c[2]).abs() > 1e-9)
                        {
                            volume = true;
                            break 'outer;
                        }
                    }
                }
                if !volume {
                    return Err(format!("flat collision hull {}", p.prop_id));
                }
            }
        }
        Ok(data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independently_authored_solid_hull_rejects_flat_and_unsafe_data() {
        let mut value = serde_json::json!({"schema_version":1,
            "authoring_source_sha256":"a".repeat(64), "records":[{
            "prop_id":"PROP-TEST", "model_path":"models/PROP-TEST_lod0.glb",
            "model_sha256":"b".repeat(64), "hulls":[{"semantic":"functional_tetrahedron",
            "points":[[0.,0.,0.],[0.2,0.,0.],[0.,0.2,0.],[0.,0.,0.2]]}]}]});
        assert!(Catalog::from_json(&value.to_string()).is_ok());
        value["records"][0]["hulls"][0]["points"][3] = serde_json::json!([0.1, 0.1, 0.]);
        assert!(Catalog::from_json(&value.to_string()).is_err());
        value["records"][0]["hulls"][0]["points"][3] = serde_json::json!([0., 0., 0.2]);
        value["records"][0]["mass"] = serde_json::json!(1000.);
        assert!(Catalog::from_json(&value.to_string()).is_err());
        value["records"][0].as_object_mut().unwrap().remove("mass");
        value["records"][0]["model_path"] = serde_json::json!("models/../PROP-TEST_lod0.glb");
        assert!(Catalog::from_json(&value.to_string()).is_err());
    }
}
