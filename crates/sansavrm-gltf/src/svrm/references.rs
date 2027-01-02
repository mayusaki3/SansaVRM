//! glTF標準の生JSON参照、階層、バージョン、Node変換を検査する。
use super::resources::{Result, array, fail, index, object, unsupported};
use serde_json::Value;

/// 現在の標準版と必須最小版の整合を独立確認する。
pub(super) fn version(document: &Value) -> Result<()> {
    if document.pointer("/asset/version").and_then(Value::as_str) != Some("2.0") {
        return Err(fail(
            "READ_GLTF_VERSION",
            "/asset/version",
            "asset.version must be 2.0",
        ));
    }
    if let Some(minimum) = document.pointer("/asset/minVersion") {
        let path = "/asset/minVersion";
        let parse_part = |part: &str| -> Option<u32> {
            if part.is_empty()
                || !part.bytes().all(|b| b.is_ascii_digit())
                || (part.len() > 1 && part.starts_with('0'))
            {
                return None;
            }
            part.parse().ok()
        };
        let parsed = minimum
            .as_str()
            .and_then(|s| s.split_once('.'))
            .and_then(|(major, minor)| Some((parse_part(major)?, parse_part(minor)?)));
        let parsed =
            parsed.ok_or_else(|| fail("READ_GLTF_VERSION", path, "invalid minimum version"))?;
        if parsed > (2, 0) {
            return Err(unsupported(path, "minimum version is not supported"));
        }
    }
    Ok(())
}

/// optional reference: 存在する場合に限り厳密に型・範囲を検査する。
fn optional(item: &Value, key: &str, count: usize, path: &str) -> Result<()> {
    if let Some(value) = item.get(key) {
        index(value, count, &format!("{path}/{key}"))?;
    }
    Ok(())
}

/// 参照配列の各要素から、範囲検査済みのインデックスを取得する。
fn indices(item: &Value, key: &str, count: usize, path: &str) -> Result<Vec<usize>> {
    let Some(values) = item.get(key) else {
        return Ok(Vec::new());
    };
    let path = format!("{path}/{key}");
    let values = values
        .as_array()
        .ok_or_else(|| fail("READ_GLTF_STRUCTURE", &path, "expected index array"))?;
    values
        .iter()
        .enumerate()
        .map(|(i, value)| index(value, count, &format!("{path}/{i}")))
        .collect()
}

fn attribute_map(value: &Value, count: usize, path: &str) -> Result<()> {
    let map = value
        .as_object()
        .ok_or_else(|| fail("READ_GLTF_STRUCTURE", path, "expected attribute map"))?;
    for (key, value) in map {
        let escaped = key.replace('~', "~0").replace('/', "~1");
        index(value, count, &format!("{path}/{escaped}"))?;
    }
    Ok(())
}

fn texture_info(value: &Value, count: usize, path: &str) -> Result<()> {
    object(value, path)?;
    index(&value["index"], count, &format!("{path}/index"))?;
    Ok(())
}

/// TRSとmatrixの排他・配列長・有限値・回転の単位長を検査する。
fn transform(item: &Value, path: &str) -> Result<()> {
    if item.get("matrix").is_some()
        && ["translation", "rotation", "scale"]
            .iter()
            .any(|key| item.get(key).is_some())
    {
        return Err(fail(
            "READ_GLTF_VALUE",
            path,
            "matrix and TRS must be exclusive",
        ));
    }
    for (key, length) in [
        ("matrix", 16),
        ("translation", 3),
        ("rotation", 4),
        ("scale", 3),
    ] {
        let Some(value) = item.get(key) else {
            continue;
        };
        let p = format!("{path}/{key}");
        let values = value
            .as_array()
            .filter(|v| v.len() == length)
            .ok_or_else(|| fail("READ_GLTF_VALUE", &p, "incorrect transform array length"))?;
        let mut norm = 0.0;
        for value in values {
            let n = value
                .as_f64()
                .filter(|n| n.is_finite() && (*n as f32).is_finite())
                .ok_or_else(|| fail("READ_GLTF_VALUE", &p, "invalid transform number"))?;
            if key == "rotation" {
                norm += n * n;
            }
        }
        // 数値誤差を認める。ただしゼロ・非単位quaternionは拒否。
        if key == "rotation" && (norm - 1.0_f64).abs() > 0.0001 {
            return Err(fail(
                "READ_GLTF_VALUE",
                &p,
                "rotation quaternion is not unit length",
            ));
        }
    }
    Ok(())
}

/// 範囲検査済み有向グラフの循環・親重複・scene rootを検査。再帰は使用しない。
fn hierarchy(edges: &[Vec<usize>], scenes: &[Vec<usize>]) -> Result<()> {
    let mut parent = vec![false; edges.len()];
    for (node, children) in edges.iter().enumerate() {
        for &child in children {
            if parent[child] {
                return Err(fail(
                    "READ_GLTF_MULTIPLE_PARENTS",
                    &format!("/nodes/{node}/children"),
                    "node already has a parent",
                ));
            }
            parent[child] = true;
        }
    }
    let mut color = vec![0_u8; edges.len()];
    let mut stack = Vec::new();
    for start in 0..edges.len() {
        if color[start] != 0 {
            continue;
        }
        color[start] = 1;
        stack.push((start, 0));
        while let Some((node, next)) = stack.last_mut() {
            if let Some(&child) = edges[*node].get(*next) {
                *next += 1;
                match color[child] {
                    1 => {
                        return Err(fail(
                            "READ_GLTF_NODE_CYCLE",
                            &format!("/nodes/{node}/children"),
                            "node hierarchy contains a cycle",
                        ));
                    }
                    0 => {
                        color[child] = 1;
                        stack.push((child, 0));
                    }
                    _ => {}
                }
            } else {
                color[*node] = 2;
                stack.pop();
            }
        }
    }
    for (i, roots) in scenes.iter().enumerate() {
        let mut seen = std::collections::BTreeSet::new();
        for &root in roots {
            if parent[root] || !seen.insert(root) {
                return Err(fail(
                    "READ_GLTF_STRUCTURE",
                    &format!("/scenes/{i}/nodes"),
                    "scene entry must be a unique root node",
                ));
            }
        }
    }
    Ok(())
}

/// 生JSON上の標準参照を検査する。任意拡張の内部payloadは推測しない。
pub(super) fn check(document: &Value) -> Result<()> {
    let nodes = array(document, "nodes")?;
    let scenes = array(document, "scenes")?;
    let meshes = array(document, "meshes")?;
    let materials = array(document, "materials")?;
    let textures = array(document, "textures")?;
    let samplers = array(document, "samplers")?;
    let images = array(document, "images")?;
    let cameras = array(document, "cameras")?;
    let accessors = array(document, "accessors")?;
    let views = array(document, "bufferViews")?;
    let skins = array(document, "skins")?;
    let animations = array(document, "animations")?;
    optional(document, "scene", scenes.len(), "")?;

    let mut edges = Vec::with_capacity(nodes.len());
    let mut roots = Vec::with_capacity(scenes.len());
    for (i, item) in nodes.iter().enumerate() {
        let path = format!("/nodes/{i}");
        object(item, &path)?;
        optional(item, "mesh", meshes.len(), &path)?;
        optional(item, "camera", cameras.len(), &path)?;
        optional(item, "skin", skins.len(), &path)?;
        edges.push(indices(item, "children", nodes.len(), &path)?);
        transform(item, &path)?;
    }
    for (i, item) in scenes.iter().enumerate() {
        let path = format!("/scenes/{i}");
        object(item, &path)?;
        roots.push(indices(item, "nodes", nodes.len(), &path)?);
    }
    hierarchy(&edges, &roots)?;

    for (i, item) in accessors.iter().enumerate() {
        let path = format!("/accessors/{i}");
        object(item, &path)?;
        optional(item, "bufferView", views.len(), &path)?;
        if let Some(sparse) = item.get("sparse") {
            for key in ["indices", "values"] {
                index(
                    &sparse[key]["bufferView"],
                    views.len(),
                    &format!("{path}/sparse/{key}/bufferView"),
                )?;
            }
        }
    }
    for (i, item) in meshes.iter().enumerate() {
        let path = format!("/meshes/{i}");
        object(item, &path)?;
        let primitives = item
            .get("primitives")
            .and_then(Value::as_array)
            .ok_or_else(|| {
                fail(
                    "READ_GLTF_STRUCTURE",
                    &format!("{path}/primitives"),
                    "primitives array required",
                )
            })?;
        for (j, primitive) in primitives.iter().enumerate() {
            let path = format!("{path}/primitives/{j}");
            object(primitive, &path)?;
            attribute_map(
                &primitive["attributes"],
                accessors.len(),
                &format!("{path}/attributes"),
            )?;
            optional(primitive, "indices", accessors.len(), &path)?;
            optional(primitive, "material", materials.len(), &path)?;
            if let Some(targets) = primitive.get("targets") {
                let targets = targets.as_array().ok_or_else(|| {
                    fail(
                        "READ_GLTF_STRUCTURE",
                        &format!("{path}/targets"),
                        "expected morph target array",
                    )
                })?;
                for (k, target) in targets.iter().enumerate() {
                    attribute_map(target, accessors.len(), &format!("{path}/targets/{k}"))?;
                }
            }
        }
    }
    for (i, item) in textures.iter().enumerate() {
        let path = format!("/textures/{i}");
        object(item, &path)?;
        optional(item, "source", images.len(), &path)?;
        optional(item, "sampler", samplers.len(), &path)?;
    }
    for (i, item) in materials.iter().enumerate() {
        let path = format!("/materials/{i}");
        object(item, &path)?;
        for key in ["normalTexture", "occlusionTexture", "emissiveTexture"] {
            if let Some(value) = item.get(key) {
                texture_info(value, textures.len(), &format!("{path}/{key}"))?;
            }
        }
        if let Some(pbr) = item.get("pbrMetallicRoughness") {
            let path = format!("{path}/pbrMetallicRoughness");
            object(pbr, &path)?;
            for key in ["baseColorTexture", "metallicRoughnessTexture"] {
                if let Some(value) = pbr.get(key) {
                    texture_info(value, textures.len(), &format!("{path}/{key}"))?;
                }
            }
        }
    }
    for (i, item) in skins.iter().enumerate() {
        let path = format!("/skins/{i}");
        object(item, &path)?;
        optional(item, "inverseBindMatrices", accessors.len(), &path)?;
        optional(item, "skeleton", nodes.len(), &path)?;
        indices(item, "joints", nodes.len(), &path)?;
    }
    for (i, item) in animations.iter().enumerate() {
        let path = format!("/animations/{i}");
        object(item, &path)?;
        let samplers = array(item, "samplers")?;
        for (j, sampler) in samplers.iter().enumerate() {
            let path = format!("{path}/samplers/{j}");
            index(&sampler["input"], accessors.len(), &format!("{path}/input"))?;
            index(
                &sampler["output"],
                accessors.len(),
                &format!("{path}/output"),
            )?;
        }
        for (j, channel) in array(item, "channels")?.iter().enumerate() {
            let path = format!("{path}/channels/{j}");
            index(
                &channel["sampler"],
                samplers.len(),
                &format!("{path}/sampler"),
            )?;
            optional(
                &channel["target"],
                "node",
                nodes.len(),
                &format!("{path}/target"),
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svrm::StageOutcome;
    use serde_json::json;

    /// P1B02-B2-UNIT-004: 元indexと明示stackによる階層検査。
    #[test]
    fn p1b02_b2_unit_004_indices_and_hierarchy() {
        assert_eq!(index(&json!(0), 1, "/mesh").unwrap(), 0);
        for value in [
            json!(-1),
            json!(1.5),
            json!(4294967296_u64),
            json!(1),
            json!(null),
        ] {
            assert!(index(&value, 1, "/mesh").is_err());
        }
        assert_eq!(
            index(&json!(0.0), 1, "/mesh").unwrap_err().0,
            StageOutcome::Unsupported
        );
        assert!(hierarchy(&[vec![1], vec![]], &[vec![0], vec![0]]).is_ok());
        assert_eq!(
            hierarchy(&[vec![1], vec![0]], &[]).unwrap_err().1.code,
            "READ_GLTF_NODE_CYCLE"
        );
        assert_eq!(
            hierarchy(&[vec![2], vec![2], vec![]], &[])
                .unwrap_err()
                .1
                .code,
            "READ_GLTF_MULTIPLE_PARENTS"
        );
        assert!(hierarchy(&[vec![1], vec![]], &[vec![1]]).is_err());
        assert!(hierarchy(&[vec![]], &[vec![0, 0]]).is_err());
    }

    /// P1B02-B2-UNIT-005: バージョン・Node変換と参照型。
    #[test]
    fn p1b02_b2_unit_005_version_transform_refs() {
        assert!(version(&json!({"asset":{"version":"2.0","minVersion":"2.0"}})).is_ok());
        assert_eq!(
            version(&json!({"asset":{"version":"2.0","minVersion":"2.1"}}))
                .unwrap_err()
                .0,
            StageOutcome::Unsupported
        );
        assert!(version(&json!({"asset":{"version":"2.0","minVersion":"bad"}})).is_err());
        assert!(version(&json!({})).is_err());
        assert!(
            transform(
                &json!({"rotation":[0,0,0,1],"translation":[1,2,3]}),
                "/node"
            )
            .is_ok()
        );
        assert!(transform(&json!({"rotation":[0,0,0,0]}), "/node").is_err());
        assert!(transform(&json!({"translation":[1,2]}), "/node").is_err());
        assert!(transform(&json!({"matrix":[],"scale":[1,1,1]}), "/node").is_err());
        assert!(check(&json!({"nodes":[{"mesh":1}],"meshes":[]})).is_err());
        assert!(check(&json!({"textures":[{"source":0}],"images":[{}]})).is_ok());
        assert!(check(&json!({"textures":[{"source":1}],"images":[{}]})).is_err());
    }
}

#[cfg(test)]
mod boundary_tests {
    use super::*;
    use crate::svrm::{Stage, StageOutcome};
    use serde_json::json;

    /// 生JSON参照段階の診断位置・分類を照合する。
    fn assert_failure(result: Result<()>, outcome: StageOutcome, code: &str, path: &str) {
        let (actual, diagnostic) = result.unwrap_err();
        assert_eq!(
            (
                actual,
                diagnostic.code,
                diagnostic.location.json_pointer.as_deref()
            ),
            (outcome, code, Some(path)),
            "{diagnostic:?}"
        );
        assert_eq!(diagnostic.stage, Stage::GltfStandard);
    }

    /// P1B02-B6B-UNIT-005: versionの厳密形式・変換型・階層。
    #[test]
    fn p1b02_b6b_unit_005_versions_transforms() {
        use StageOutcome::{Fail, Unsupported};
        for value in [
            json!(".0"),
            json!("2."),
            json!("2.x"),
            json!("02.0"),
            json!("2.01"),
            json!("4294967296.0"),
            json!("2.0.0"),
            json!(2),
        ] {
            assert_failure(
                version(&json!({"asset":{"version":"2.0","minVersion":value}})),
                Fail,
                "READ_GLTF_VERSION",
                "/asset/minVersion",
            );
        }
        for value in ["0.0", "1.9", "2.0"] {
            version(&json!({"asset":{"version":"2.0","minVersion":value}})).unwrap();
        }
        assert_failure(
            version(&json!({"asset":{"version":"2.0","minVersion":"3.0"}})),
            Unsupported,
            "READ_PROFILE_UNSUPPORTED",
            "/asset/minVersion",
        );
        transform(
            &json!({"matrix":[1,0,0,0,0,1,0,0,0,0,1,0,0,0,0,1]}),
            "/node",
        )
        .unwrap();
        transform(
            &json!({"translation":[1,2,3],"rotation":[0,0,0,1],"scale":[1,1,1]}),
            "/node",
        )
        .unwrap();
        for (value, path) in [
            (json!({"matrix":[],"rotation":[0,0,0,1]}), "/node"),
            (json!({"matrix":{}}), "/node/matrix"),
            (json!({"translation":[1,2,"NaN"]}), "/node/translation"),
            (json!({"translation":[1,2,1e40]}), "/node/translation"),
            (json!({"rotation":[0,0,0,2]}), "/node/rotation"),
            (json!({"scale":[1,2]}), "/node/scale"),
        ] {
            assert_failure(transform(&value, "/node"), Fail, "READ_GLTF_VALUE", path);
        }
        // 後から検査する親が既に終了済みの子を参照する正当な順序。
        check(&json!({"nodes":[{},{"children":[0]}],"scenes":[{"nodes":[1]}]})).unwrap();
    }

    /// P1B02-B6B-UNIT-006: 生JSON参照段階の全参照種別。静的profileの
    /// skin/animation/sparse等の実値対応を意味しない。
    #[test]
    fn p1b02_b6b_unit_006_reference_boundaries() {
        let valid = json!({
          "scene":0,"scenes":[{"nodes":[1]}],
          "nodes":[{},{"children":[0],"mesh":0,"camera":0,"skin":0}],
          "cameras":[{}],"bufferViews":[{}],
          "accessors":[{"bufferView":0,"sparse":{"indices":{"bufferView":0},"values":{"bufferView":0}}}],
          "meshes":[{"primitives":[{"attributes":{"POSITION":0},"indices":0,"material":0,"targets":[{"POSITION":0}]}]}],
          "images":[{}],"samplers":[{}],"textures":[{"source":0,"sampler":0}],
          "materials":[{"normalTexture":{"index":0},"occlusionTexture":{"index":0},"emissiveTexture":{"index":0},
            "pbrMetallicRoughness":{"baseColorTexture":{"index":0},"metallicRoughnessTexture":{"index":0}}}],
          "skins":[{"inverseBindMatrices":0,"skeleton":1,"joints":[0]}],
          "animations":[{"samplers":[{"input":0,"output":0}],"channels":[{"sampler":0,"target":{"node":0}}]}]
        });
        check(&valid).unwrap();
        let mut without_pbr = valid.clone();
        without_pbr["materials"][0]
            .as_object_mut()
            .unwrap()
            .remove("pbrMetallicRoughness");
        check(&without_pbr).unwrap();
        for (path, value) in [
            ("/nodes/1/children", json!("0")),
            ("/meshes/0/primitives", json!({})),
            ("/meshes/0/primitives/0/attributes", json!([])),
            ("/meshes/0/primitives/0/targets", json!({})),
            ("/meshes/0/primitives/0/targets/0", json!([])),
            ("/materials/0/normalTexture", json!([])),
            ("/materials/0/pbrMetallicRoughness", json!([])),
            ("/skins/0/joints", json!({})),
        ] {
            let mut d = valid.clone();
            *d.pointer_mut(path).unwrap() = value;
            assert_failure(check(&d), StageOutcome::Fail, "READ_GLTF_STRUCTURE", path);
        }
        for path in [
            "/scene",
            "/scenes/0/nodes/0",
            "/nodes/1/children/0",
            "/nodes/1/mesh",
            "/nodes/1/camera",
            "/nodes/1/skin",
            "/accessors/0/bufferView",
            "/accessors/0/sparse/indices/bufferView",
            "/accessors/0/sparse/values/bufferView",
            "/meshes/0/primitives/0/attributes/POSITION",
            "/meshes/0/primitives/0/indices",
            "/meshes/0/primitives/0/material",
            "/meshes/0/primitives/0/targets/0/POSITION",
            "/textures/0/source",
            "/textures/0/sampler",
            "/materials/0/normalTexture/index",
            "/materials/0/occlusionTexture/index",
            "/materials/0/emissiveTexture/index",
            "/materials/0/pbrMetallicRoughness/baseColorTexture/index",
            "/materials/0/pbrMetallicRoughness/metallicRoughnessTexture/index",
            "/skins/0/inverseBindMatrices",
            "/skins/0/skeleton",
            "/skins/0/joints/0",
            "/animations/0/samplers/0/input",
            "/animations/0/samplers/0/output",
            "/animations/0/channels/0/sampler",
            "/animations/0/channels/0/target/node",
        ] {
            let mut d = valid.clone();
            *d.pointer_mut(path).unwrap() = json!(9);
            assert_failure(check(&d), StageOutcome::Fail, "READ_GLTF_INDEX", path);
        }
        let mut d = valid.clone();
        d["meshes"][0]["primitives"][0]["attributes"]["_A~/"] = json!(9);
        assert_failure(
            check(&d),
            StageOutcome::Fail,
            "READ_GLTF_INDEX",
            "/meshes/0/primitives/0/attributes/_A~0~1",
        );
        let mut d = valid;
        d["animations"][0]["channels"][0]["target"] = json!({});
        check(&d).unwrap();
    }
}
