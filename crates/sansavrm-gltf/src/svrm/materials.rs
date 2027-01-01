//! 標準PBR・texture・samplerの基本値を原本JSONで検査する。
use super::resources::{Result, array, fail, object, size, unsupported};
use serde_json::Value;

/// 指定値のみを有限数値として検査。既定値の挿入は行わない。
fn number(value: &Value, path: &str, min: f64, max: f64) -> Result<()> {
    if value
        .as_f64()
        .is_some_and(|n| n.is_finite() && (n as f32).is_finite() && n >= min && n <= max)
    {
        Ok(())
    } else {
        Err(fail(
            "READ_GLTF_VALUE",
            path,
            "number outside standard range",
        ))
    }
}

fn factor(item: &Value, key: &str, path: &str, min: f64, max: f64) -> Result<()> {
    if let Some(value) = item.get(key) {
        number(value, &format!("{path}/{key}"), min, max)?;
    }
    Ok(())
}
fn color(item: &Value, key: &str, path: &str, length: usize) -> Result<()> {
    let Some(value) = item.get(key) else {
        return Ok(());
    };
    let path = format!("{path}/{key}");
    let values = value
        .as_array()
        .filter(|a| a.len() == length)
        .ok_or_else(|| fail("READ_GLTF_VALUE", &path, "color factor length mismatch"))?;
    for (i, value) in values.iter().enumerate() {
        number(value, &format!("{path}/{i}"), 0.0, 1.0)?;
    }
    Ok(())
}

fn texture_info(item: &Value, path: &str) -> Result<()> {
    object(item, path)?;
    if let Some(value) = item.get("texCoord") {
        size(value, "READ_GLTF_VALUE", &format!("{path}/texCoord"))?;
        if value.as_u64().is_some_and(|v| v > u32::MAX as u64) {
            return Err(fail(
                "READ_GLTF_VALUE",
                &format!("{path}/texCoord"),
                "texCoord exceeds uint32",
            ));
        }
    }
    Ok(())
}

/// material基本制約と標準textureのfallbackを確認する。
pub(super) fn check(document: &Value) -> Result<()> {
    for (i, item) in array(document, "materials")?.iter().enumerate() {
        let path = format!("/materials/{i}");
        object(item, &path)?;
        color(item, "emissiveFactor", &path, 3)?;
        factor(item, "alphaCutoff", &path, 0.0, f64::INFINITY)?;
        if let Some(pbr) = item.get("pbrMetallicRoughness") {
            let path = format!("{path}/pbrMetallicRoughness");
            object(pbr, &path)?;
            color(pbr, "baseColorFactor", &path, 4)?;
            factor(pbr, "metallicFactor", &path, 0.0, 1.0)?;
            factor(pbr, "roughnessFactor", &path, 0.0, 1.0)?;
            for key in ["baseColorTexture", "metallicRoughnessTexture"] {
                if let Some(info) = pbr.get(key) {
                    texture_info(info, &format!("{path}/{key}"))?;
                }
            }
        }
        for key in ["normalTexture", "occlusionTexture", "emissiveTexture"] {
            if let Some(info) = item.get(key) {
                let path = format!("{path}/{key}");
                texture_info(info, &path)?;
                match key {
                    "normalTexture" => {
                        factor(info, "scale", &path, f64::NEG_INFINITY, f64::INFINITY)?
                    }
                    "occlusionTexture" => factor(info, "strength", &path, 0.0, 1.0)?,
                    _ => {}
                }
            }
        }
    }
    for (i, item) in array(document, "textures")?.iter().enumerate() {
        let path = format!("/textures/{i}");
        object(item, &path)?;
        if item.get("source").is_none() {
            return Err(unsupported(
                &format!("{path}/source"),
                "standard image fallback not present",
            ));
        }
    }
    for (i, item) in array(document, "samplers")?.iter().enumerate() {
        let path = format!("/samplers/{i}");
        object(item, &path)?;
        for (key, allowed) in [
            ("magFilter", &[9728, 9729][..]),
            ("minFilter", &[9728, 9729, 9984, 9985, 9986, 9987]),
            ("wrapS", &[33071, 33648, 10497]),
            ("wrapT", &[33071, 33648, 10497]),
        ] {
            if let Some(value) = item.get(key) {
                if !value.as_u64().is_some_and(|n| allowed.contains(&n)) {
                    return Err(fail(
                        "READ_GLTF_VALUE",
                        &format!("{path}/{key}"),
                        "invalid sampler enum",
                    ));
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// P1B02-B2-UNIT-008: PBR factor・sampler・通常image fallback。
    #[test]
    fn p1b02_b2_unit_008_materials() {
        assert!(check(&json!({"materials":[{"pbrMetallicRoughness":{"baseColorFactor":[0,0.5,1,1],"roughnessFactor":1},"normalTexture":{"index":0,"scale":-1},"occlusionTexture":{"index":0,"strength":0.5}}],"samplers":[{"magFilter":9729,"minFilter":9987,"wrapS":10497}],"textures":[{"source":0}]})).is_ok());
        for d in [
            json!({"materials":[{"pbrMetallicRoughness":{"metallicFactor":1.1}}]}),
            json!({"materials":[{"emissiveFactor":[0,0]}]}),
            json!({"materials":[{"normalTexture":{"index":0,"texCoord":4294967296_u64}}]}),
            json!({"samplers":[{"magFilter":9987}]}),
            json!({"textures":[{}]}),
        ] {
            assert!(check(&d).is_err());
        }
    }
}
