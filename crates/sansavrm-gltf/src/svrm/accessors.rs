//! 非sparse SCALAR/VEC accessorの宣言範囲・基本値・primitive参照を検査する。
use super::resources::{Resources, Result, array, fail, index, size, unsupported};
use super::{Stage, StageOutcome, SvrmReadDiagnostic, SvrmReadLimits};
use serde_json::Value;
use std::cell::Cell;

#[derive(Debug)]
struct Accessor<'a> {
    bytes: &'a [u8],
    count: usize,
    components: usize,
    kind: u64,
    component_size: usize,
    offset: usize,
    stride: usize,
    normalized: bool,
    view: usize,
    reads: Cell<usize>,
}

impl Accessor<'_> {
    /// 検査済みバイト範囲からlittle-endianの1成分を読み取る。
    fn component(&self, element: usize, component: usize) -> f64 {
        let start = self.offset + element * self.stride + component * self.component_size;
        let data = &self.bytes[start..start + self.component_size];
        self.reads.set(self.reads.get() + 1);
        match self.kind {
            5120 => i8::from_le_bytes([data[0]]) as f64,
            5121 => data[0] as f64,
            5122 => i16::from_le_bytes(data.try_into().expect("checked component size")) as f64,
            5123 => u16::from_le_bytes(data.try_into().expect("checked component size")) as f64,
            5125 => u32::from_le_bytes(data.try_into().expect("checked component size")) as f64,
            5126 => f32::from_le_bytes(data.try_into().expect("checked component size")) as f64,
            _ => unreachable!("component type validated"),
        }
    }
}

/// 全走査の累積計測。走査前に上限を確認する。
struct Budget {
    used: usize,
    max: usize,
}
impl Budget {
    fn consume(&mut self, count: usize) -> Result<()> {
        let measured = self.used.saturating_add(count);
        if measured > self.max {
            return Err((
                StageOutcome::LimitExceeded,
                SvrmReadDiagnostic::limited(
                    Stage::GltfStandard,
                    "max_binary_values_checked",
                    self.max,
                    measured,
                ),
            ));
        }
        self.used = measured;
        Ok(())
    }
}

fn accessor<'a>(
    value: &Value,
    i: usize,
    document: &Value,
    resources: &'a Resources<'_>,
) -> Result<Accessor<'a>> {
    let path = format!("/accessors/{i}");
    if value.get("sparse").is_some() {
        return Err(unsupported(
            &format!("{path}/sparse"),
            "sparse accessor not covered",
        ));
    }
    let components = match value["type"].as_str() {
        Some("SCALAR") => 1,
        Some("VEC2") => 2,
        Some("VEC3") => 3,
        Some("VEC4") => 4,
        Some("MAT2" | "MAT3" | "MAT4") => {
            return Err(unsupported(
                &format!("{path}/type"),
                "matrix accessor not covered",
            ));
        }
        _ => {
            return Err(fail(
                "READ_ACCESSOR_RANGE",
                &format!("{path}/type"),
                "invalid accessor type",
            ));
        }
    };
    let kind = value["componentType"].as_u64().ok_or_else(|| {
        fail(
            "READ_ACCESSOR_RANGE",
            &format!("{path}/componentType"),
            "invalid componentType",
        )
    })?;
    let component_size = match kind {
        5120 | 5121 => 1,
        5122 | 5123 => 2,
        5125 | 5126 => 4,
        _ => {
            return Err(fail(
                "READ_ACCESSOR_RANGE",
                &format!("{path}/componentType"),
                "invalid componentType",
            ));
        }
    };
    let normalized = value.get("normalized").map_or(Ok(false), |v| {
        v.as_bool().ok_or_else(|| {
            fail(
                "READ_ACCESSOR_RANGE",
                &format!("{path}/normalized"),
                "invalid normalized flag",
            )
        })
    })?;
    if normalized && matches!(kind, 5125 | 5126) {
        return Err(fail(
            "READ_ACCESSOR_RANGE",
            &format!("{path}/normalized"),
            "componentType cannot be normalized",
        ));
    }
    let count = size(
        &value["count"],
        "READ_ACCESSOR_RANGE",
        &format!("{path}/count"),
    )?;
    if count == 0 {
        return Err(fail(
            "READ_ACCESSOR_RANGE",
            &format!("{path}/count"),
            "accessor count must be positive",
        ));
    }
    if value.get("bufferView").is_none() {
        return Err(unsupported(
            &format!("{path}/bufferView"),
            "implicit zero or extension accessor not covered",
        ));
    }
    let view = index(
        &value["bufferView"],
        resources.views.len(),
        &format!("{path}/bufferView"),
    )?;
    let bytes = resources
        .view(view)
        .ok_or_else(|| fail("READ_ACCESSOR_RANGE", &path, "unresolved accessor view"))?;
    let offset_path = format!("{path}/byteOffset");
    let offset = value
        .get("byteOffset")
        .map_or(Ok(0), |v| size(v, "READ_ACCESSOR_RANGE", &offset_path))?;
    let absolute = resources.views[view]
        .offset
        .checked_add(offset)
        .ok_or_else(|| fail("READ_ACCESSOR_RANGE", &offset_path, "offset overflow"))?;
    if offset % component_size != 0 || absolute % component_size != 0 {
        return Err(fail(
            "READ_ACCESSOR_RANGE",
            &offset_path,
            "component alignment violation",
        ));
    }
    let element_size = component_size * components;
    let stride = document["bufferViews"][view]
        .get("byteStride")
        .map_or(Ok(element_size), |v| {
            size(
                v,
                "READ_ACCESSOR_RANGE",
                &format!("/bufferViews/{view}/byteStride"),
            )
        })?;
    if stride < element_size || stride % component_size != 0 {
        return Err(fail(
            "READ_ACCESSOR_RANGE",
            &path,
            "stride smaller than element or misaligned",
        ));
    }
    let end = (count - 1)
        .checked_mul(stride)
        .and_then(|n| n.checked_add(offset))
        .and_then(|n| n.checked_add(element_size));
    if end.is_none_or(|n| n > bytes.len()) {
        return Err(fail(
            "READ_ACCESSOR_RANGE",
            &path,
            "accessor outside bufferView",
        ));
    }
    Ok(Accessor {
        bytes,
        count,
        components,
        kind,
        component_size,
        offset,
        stride,
        normalized,
        view,
        reads: Cell::new(0),
    })
}

/// floatの有限性検査は全アクセサを走査して行う。位置boundsは別に実値と照合する。
fn finite(accessor: &Accessor<'_>, path: &str, budget: &mut Budget) -> Result<()> {
    if accessor.kind != 5126 {
        return Ok(());
    }
    budget.consume(accessor.count.saturating_mul(accessor.components))?;
    for element in 0..accessor.count {
        for component in 0..accessor.components {
            if !accessor.component(element, component).is_finite() {
                return Err(fail(
                    "READ_GLTF_VALUE",
                    path,
                    "non-finite float accessor value",
                ));
            }
        }
    }
    Ok(())
}

fn position_bounds(
    accessor: &Accessor<'_>,
    value: &Value,
    path: &str,
    budget: &mut Budget,
) -> Result<()> {
    budget.consume(accessor.count.saturating_mul(3))?;
    let mut min = [f64::INFINITY; 3];
    let mut max = [f64::NEG_INFINITY; 3];
    for i in 0..accessor.count {
        for k in 0..3 {
            let n = accessor.component(i, k);
            min[k] = min[k].min(n);
            max[k] = max[k].max(n);
        }
    }
    for (key, actual) in [("min", min), ("max", max)] {
        let p = format!("{path}/{key}");
        let declared = value[key]
            .as_array()
            .filter(|v| v.len() == 3)
            .ok_or_else(|| fail("READ_GLTF_VALUE", &p, "POSITION requires three bounds"))?;
        // JSON boundsは格納成分と同じf32表現で照合する。
        for (d, a) in declared.iter().zip(actual) {
            if d.as_f64().map(|n| (n as f32) as f64) != Some(a) {
                return Err(fail(
                    "READ_GLTF_VALUE",
                    &p,
                    "POSITION bounds disagree with stored values",
                ));
            }
        }
    }
    Ok(())
}

fn attribute_format(name: &str, a: &Accessor<'_>, path: &str) -> Result<()> {
    let float = a.kind == 5126 && !a.normalized;
    let unsigned = matches!(a.kind, 5121 | 5123);
    let normalized_unsigned = unsigned && a.normalized;
    let numbered = |prefix: &str| {
        name.strip_prefix(prefix)
            .is_some_and(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
    };
    let valid = match name {
        "POSITION" | "NORMAL" => a.components == 3 && float,
        "TANGENT" => a.components == 4 && float,
        _ if numbered("TEXCOORD_") => a.components == 2 && (float || normalized_unsigned),
        _ if numbered("COLOR_") => matches!(a.components, 3 | 4) && (float || normalized_unsigned),
        _ if numbered("JOINTS_") => a.components == 4 && unsigned && !a.normalized,
        _ if numbered("WEIGHTS_") => a.components == 4 && (float || normalized_unsigned),
        name if name.starts_with('_') => a.kind != 5125,
        _ => return Err(unsupported(path, "attribute semantic not covered")),
    };
    if !valid {
        return Err(fail(
            "READ_GLTF_VALUE",
            path,
            "invalid attribute component or type",
        ));
    }
    if a.offset % 4 != 0 || a.stride % 4 != 0 {
        return Err(fail(
            "READ_ACCESSOR_RANGE",
            path,
            "vertex attribute requires four-byte alignment",
        ));
    }
    Ok(())
}

fn primitive_count(mode: u64, count: usize, path: &str) -> Result<()> {
    let ok = match mode {
        0 => count > 0,
        1 => count >= 2 && count % 2 == 0,
        2 | 3 => count >= 2,
        4 => count >= 3 && count % 3 == 0,
        5 | 6 => count >= 3,
        _ => false,
    };
    if !ok {
        return Err(fail(
            "READ_GLTF_VALUE",
            path,
            "primitive mode and element count disagree",
        ));
    }
    Ok(())
}

/// 配列・原本参照チェックとは独立し、全解決済み範囲を検査する。
pub(super) fn check(
    document: &Value,
    resources: &Resources<'_>,
    limits: &SvrmReadLimits,
    reads: &mut Vec<usize>,
) -> Result<()> {
    let raw = array(document, "accessors")?;
    reads.resize(raw.len(), 0);
    // 先に全accessorの形状を成立させ、matrix等の未対応時はバイナリ走査しない。
    let accessors = raw
        .iter()
        .enumerate()
        .map(|(i, v)| accessor(v, i, document, resources))
        .collect::<Result<Vec<_>>>()?;
    let result = scan(document, &accessors, raw, limits);
    for (count, accessor) in reads.iter_mut().zip(&accessors) {
        *count = accessor.reads.get();
    }
    result
}

fn scan(
    document: &Value,
    accessors: &[Accessor<'_>],
    raw: &[Value],
    limits: &SvrmReadLimits,
) -> Result<()> {
    if !array(document, "skins")?.is_empty() || !array(document, "animations")?.is_empty() {
        let path = if !array(document, "skins")?.is_empty() {
            "/skins"
        } else {
            "/animations"
        };
        return Err(unsupported(
            path,
            "skin or animation outside static profile",
        ));
    }
    let mut budget = Budget {
        used: 0,
        max: limits.max_binary_values_checked,
    };
    for (i, a) in accessors.iter().enumerate() {
        finite(a, &format!("/accessors/{i}"), &mut budget)?;
    }
    for (i, mesh) in array(document, "meshes")?.iter().enumerate() {
        let primitives = mesh["primitives"].as_array().ok_or_else(|| {
            fail(
                "READ_GLTF_STRUCTURE",
                &format!("/meshes/{i}/primitives"),
                "primitives missing",
            )
        })?;
        for (j, p) in primitives.iter().enumerate() {
            let path = format!("/meshes/{i}/primitives/{j}");
            if p.get("targets").is_some() {
                return Err(unsupported(
                    &format!("{path}/targets"),
                    "morph target not covered",
                ));
            }
            let attributes = p["attributes"].as_object().ok_or_else(|| {
                fail(
                    "READ_GLTF_STRUCTURE",
                    &format!("{path}/attributes"),
                    "attributes missing",
                )
            })?;
            let position = attributes.get("POSITION").ok_or_else(|| {
                unsupported(
                    &format!("{path}/attributes"),
                    "POSITION fallback not present",
                )
            })?;
            let position = index(
                position,
                accessors.len(),
                &format!("{path}/attributes/POSITION"),
            )?;
            let vertex_count = accessors[position].count;
            for (name, value) in attributes {
                let attr_path = format!(
                    "{path}/attributes/{}",
                    name.replace('~', "~0").replace('/', "~1")
                );
                let idx = index(value, accessors.len(), &attr_path)?;
                let a = &accessors[idx];
                if a.count != vertex_count {
                    return Err(fail(
                        "READ_GLTF_VALUE",
                        &attr_path,
                        "attribute vertex counts differ",
                    ));
                }
                attribute_format(name, a, &attr_path)?;
                if document["bufferViews"][a.view]["target"].as_u64() == Some(34963) {
                    return Err(fail(
                        "READ_GLTF_VALUE",
                        &attr_path,
                        "vertex attribute references index bufferView",
                    ));
                }
            }
            position_bounds(
                &accessors[position],
                &raw[position],
                &format!("/accessors/{position}"),
                &mut budget,
            )?;
            let mode = p.get("mode").map_or(Ok(4), |v| {
                v.as_u64().ok_or_else(|| {
                    fail(
                        "READ_GLTF_VALUE",
                        &format!("{path}/mode"),
                        "invalid primitive mode",
                    )
                })
            })?;
            if let Some(v) = p.get("indices") {
                let idx_path = format!("{path}/indices");
                let idx = index(v, accessors.len(), &idx_path)?;
                let a = &accessors[idx];
                let forbidden = match a.kind {
                    5121 => u8::MAX as f64,
                    5123 => u16::MAX as f64,
                    5125 => u32::MAX as f64,
                    _ => {
                        return Err(fail(
                            "READ_GLTF_VALUE",
                            &idx_path,
                            "indices must be unsigned scalar values",
                        ));
                    }
                };
                if a.components != 1
                    || a.normalized
                    || document["bufferViews"][a.view].get("byteStride").is_some()
                    || document["bufferViews"][a.view]["target"].as_u64() == Some(34962)
                {
                    return Err(fail(
                        "READ_GLTF_VALUE",
                        &idx_path,
                        "invalid index accessor format or bufferView",
                    ));
                }
                primitive_count(mode, a.count, &idx_path)?;
                budget.consume(a.count)?;
                for k in 0..a.count {
                    let value = a.component(k, 0);
                    if value == forbidden || value >= vertex_count as f64 {
                        return Err(fail(
                            "READ_GLTF_VALUE",
                            &idx_path,
                            "index forbidden or outside vertex count",
                        ));
                    }
                }
            } else {
                primitive_count(mode, vertex_count, &format!("{path}/attributes/POSITION"))?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svrm::resources;
    use serde_json::json;

    /// P1B02-B2-UNIT-006: 異なる格納型と実際の範囲・走査予算。
    #[test]
    fn p1b02_b2_unit_006_accessor_bounds() {
        let limits = SvrmReadLimits::default();
        for (kind, bytes, expected) in [
            (5120, vec![0xff], -1.0),
            (5121, vec![0xff], 255.0),
            (5122, vec![0xff, 0xff], -1.0),
            (5123, vec![1, 0], 1.0),
            (5125, vec![1, 0, 0, 0], 1.0),
            (5126, 1.0f32.to_le_bytes().to_vec(), 1.0),
        ] {
            let data = json!({"buffers":[{"byteLength":bytes.len()}],"bufferViews":[{"buffer":0,"byteLength":bytes.len()}],"accessors":[{"bufferView":0,"componentType":kind,"count":1,"type":"SCALAR"}]});
            let mut bin = bytes;
            while bin.len() % 4 != 0 {
                bin.push(0);
            }
            let r = resources::resolve(&data, Some(&bin), &limits).unwrap();
            let a = accessor(&data["accessors"][0], 0, &data, &r).unwrap();
            assert_eq!(a.component(0, 0), expected);
            assert_eq!(a.reads.get(), 1);
            let mut outside = data["accessors"][0].clone();
            outside["count"] = json!(2);
            assert!(accessor(&outside, 0, &data, &r).is_err());
        }
        let mut budget = Budget { used: 0, max: 1 };
        budget.consume(1).unwrap();
        assert_eq!(
            budget.consume(1).unwrap_err().0,
            StageOutcome::LimitExceeded
        );
    }

    /// P1B02-B2-UNIT-007: モード別の頂点・index数条件。
    #[test]
    fn p1b02_b2_unit_007_modes() {
        for (mode, count, ok) in [
            (0, 1, true),
            (0, 0, false),
            (1, 2, true),
            (1, 3, false),
            (2, 2, true),
            (3, 1, false),
            (4, 3, true),
            (4, 4, false),
            (5, 3, true),
            (6, 2, false),
            (7, 3, false),
        ] {
            assert_eq!(primitive_count(mode, count, "/indices").is_ok(), ok);
        }
    }
}

#[cfg(test)]
mod boundary_tests {
    use super::*;
    use crate::svrm::resources;
    use serde_json::json;

    /// 実際の資源解決から単体検査へ渡す小規模静的profile入力。
    fn fixture() -> Value {
        json!({"buffers":[{"byteLength":64}],"bufferViews":[{"buffer":0,"byteLength":64}],
            "accessors":[{"bufferView":0,"componentType":5126,"count":1,"type":"VEC3"}]})
    }

    /// 同じ診断契約（段階結果・code・入力位置）を全ケースで確認する。
    fn assert_failure<T: std::fmt::Debug>(
        result: Result<T>,
        outcome: StageOutcome,
        code: &str,
        path: &str,
    ) {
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

    /// P1B02-B6B-UNIT-001: 宣言範囲、alignment、未対応と整数演算境界。
    #[test]
    fn p1b02_b6b_unit_001_accessor_declarations() {
        let limits = SvrmReadLimits::default();
        let bytes = [0; 64];
        for (key, value, outcome, suffix) in [
            ("type", json!("BAD"), StageOutcome::Fail, "/type"),
            ("type", json!("MAT2"), StageOutcome::Unsupported, "/type"),
            ("type", json!("MAT3"), StageOutcome::Unsupported, "/type"),
            ("type", json!("MAT4"), StageOutcome::Unsupported, "/type"),
            (
                "componentType",
                json!(null),
                StageOutcome::Fail,
                "/componentType",
            ),
            (
                "componentType",
                json!(5124),
                StageOutcome::Fail,
                "/componentType",
            ),
            (
                "normalized",
                json!("true"),
                StageOutcome::Fail,
                "/normalized",
            ),
            ("normalized", json!(true), StageOutcome::Fail, "/normalized"),
            ("count", json!(0), StageOutcome::Fail, "/count"),
            ("count", json!(-1), StageOutcome::Fail, "/count"),
            ("count", json!(usize::MAX), StageOutcome::Fail, ""),
            ("byteOffset", json!(1), StageOutcome::Fail, "/byteOffset"),
            ("sparse", json!({}), StageOutcome::Unsupported, "/sparse"),
        ] {
            let mut d = fixture();
            d["accessors"][0][key] = value;
            let r = resources::resolve(&d, Some(&bytes), &limits).unwrap();
            let mut reads = vec![];
            assert_failure(
                check(&d, &r, &limits, &mut reads),
                outcome,
                if outcome == StageOutcome::Unsupported {
                    "READ_PROFILE_UNSUPPORTED"
                } else {
                    "READ_ACCESSOR_RANGE"
                },
                &format!("/accessors/0{suffix}"),
            );
            assert_eq!(reads, [0]);
        }
        let mut d = fixture();
        d["accessors"][0]
            .as_object_mut()
            .unwrap()
            .remove("bufferView");
        let r = resources::resolve(&d, Some(&bytes), &limits).unwrap();
        assert_failure(
            check(&d, &r, &limits, &mut vec![]),
            StageOutcome::Unsupported,
            "READ_PROFILE_UNSUPPORTED",
            "/accessors/0/bufferView",
        );
        for (view_offset, length, accessor_offset) in [(1, 63, 0), (4, 60, usize::MAX)] {
            let mut d = fixture();
            d["bufferViews"][0]["byteOffset"] = json!(view_offset);
            d["bufferViews"][0]["byteLength"] = json!(length);
            d["accessors"][0]["byteOffset"] = json!(accessor_offset);
            let r = resources::resolve(&d, Some(&bytes), &limits).unwrap();
            assert_failure(
                check(&d, &r, &limits, &mut vec![]),
                StageOutcome::Fail,
                "READ_ACCESSOR_RANGE",
                "/accessors/0/byteOffset",
            );
        }
        for (stride, count, ok) in [(4, 1, false), (16, 2, true), (16, 3, false)] {
            let mut d = fixture();
            d["bufferViews"][0]["byteLength"] = json!(28);
            d["bufferViews"][0]["byteStride"] = json!(stride);
            d["accessors"][0]["count"] = json!(count);
            let r = resources::resolve(&d, Some(&bytes), &limits).unwrap();
            let mut reads = vec![];
            let result = check(&d, &r, &limits, &mut reads);
            if ok {
                result.unwrap();
                assert_eq!(reads, [6]);
            } else {
                assert_failure(
                    result,
                    StageOutcome::Fail,
                    "READ_ACCESSOR_RANGE",
                    "/accessors/0",
                );
                assert_eq!(reads, [0]);
            }
        }
    }

    /// P1B02-B6B-UNIT-002: 実資源から得たaccessorの属性別格納条件。
    #[test]
    fn p1b02_b6b_unit_002_attribute_formats() {
        let bytes = [0; 64];
        let limits = SvrmReadLimits::default();
        use StageOutcome::{Fail, Pass, Unsupported};
        for (name, kind, ty, normalized, expected) in [
            ("POSITION", 5126, "VEC3", false, Pass),
            ("POSITION", 5126, "VEC2", false, Fail),
            ("NORMAL", 5123, "VEC3", true, Fail),
            ("NORMAL", 5126, "VEC3", false, Pass),
            ("TANGENT", 5126, "VEC4", false, Pass),
            ("TANGENT", 5126, "VEC3", false, Fail),
            ("TANGENT", 5123, "VEC4", true, Fail),
            ("TEXCOORD_0", 5126, "VEC2", false, Pass),
            ("TEXCOORD_1", 5121, "VEC2", true, Pass),
            ("TEXCOORD_12", 5123, "VEC2", true, Pass),
            ("TEXCOORD_0", 5123, "VEC2", false, Fail),
            ("TEXCOORD_0", 5122, "VEC2", true, Fail),
            ("TEXCOORD_0", 5126, "VEC3", false, Fail),
            ("COLOR_0", 5126, "VEC3", false, Pass),
            ("COLOR_1", 5123, "VEC4", true, Pass),
            ("COLOR_0", 5121, "VEC4", false, Fail),
            ("COLOR_0", 5126, "VEC2", false, Fail),
            ("JOINTS_0", 5121, "VEC4", false, Pass),
            ("JOINTS_0", 5123, "VEC4", true, Fail),
            ("JOINTS_0", 5126, "VEC4", false, Fail),
            ("JOINTS_0", 5121, "VEC3", false, Fail),
            ("WEIGHTS_0", 5126, "VEC4", false, Pass),
            ("WEIGHTS_0", 5121, "VEC4", true, Pass),
            ("WEIGHTS_0", 5121, "VEC4", false, Fail),
            ("WEIGHTS_0", 5126, "VEC3", false, Fail),
            ("_CUSTOM", 5122, "VEC2", false, Pass),
            ("_CUSTOM", 5125, "SCALAR", false, Fail),
            ("TEXCOORD_", 5126, "VEC2", false, Unsupported),
            ("TEXCOORD_X", 5126, "VEC2", false, Unsupported),
            ("TEXCOORD_12x", 5126, "VEC2", false, Unsupported),
            ("UNKNOWN", 5126, "VEC3", false, Unsupported),
        ] {
            let mut d = fixture();
            d["bufferViews"][0]["byteStride"] = json!(16);
            d["accessors"][0] = json!({"bufferView":0,"componentType":kind,"type":ty,"count":1,"normalized":normalized});
            let r = resources::resolve(&d, Some(&bytes), &limits).unwrap();
            let a = accessor(&d["accessors"][0], 0, &d, &r).unwrap();
            let result = attribute_format(name, &a, "/attribute");
            if expected == Pass {
                result.unwrap();
            } else {
                assert_failure(
                    result,
                    expected,
                    if expected == Unsupported {
                        "READ_PROFILE_UNSUPPORTED"
                    } else {
                        "READ_GLTF_VALUE"
                    },
                    "/attribute",
                );
            }
            assert_eq!(a.reads.get(), 0, "{name}");
        }
        // component単位の整列を満たしても頂点属性の4-byte整列は別条件。
        for (kind, ty, offset) in [(5123, "VEC2", 2), (5121, "VEC3", 0)] {
            let mut d = fixture();
            d["accessors"][0] = json!({"bufferView":0,"componentType":kind,"type":ty,"count":1,"byteOffset":offset});
            let r = resources::resolve(&d, Some(&bytes), &limits).unwrap();
            let a = accessor(&d["accessors"][0], 0, &d, &r).unwrap();
            assert_failure(
                attribute_format("_CUSTOM", &a, "/attribute"),
                Fail,
                "READ_ACCESSOR_RANGE",
                "/attribute",
            );
        }
    }

    /// 正常な3頂点と独立index用viewを持つ。両viewは同一BINの範囲内。
    fn primitive_fixture() -> Value {
        json!({"buffers":[{"byteLength":64}],
          "bufferViews":[{"buffer":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":12}],
          "accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[0,0,0]},
            {"bufferView":1,"componentType":5121,"count":3,"type":"SCALAR"}],
          "meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}]})
    }

    /// P1B02-B6B-UNIT-003: primitive構造・profile・位置値・finite・参照の診断。
    #[test]
    fn p1b02_b6b_unit_003_primitive_boundaries() {
        use StageOutcome::{Fail, Unsupported};
        let limits = SvrmReadLimits::default();
        let bytes = [0; 64];
        for (pointer, value, outcome, code, path) in [
            (
                "/skins",
                json!([{}]),
                Unsupported,
                "READ_PROFILE_UNSUPPORTED",
                "/skins",
            ),
            (
                "/animations",
                json!([{}]),
                Unsupported,
                "READ_PROFILE_UNSUPPORTED",
                "/animations",
            ),
            (
                "/meshes/0/primitives",
                json!(null),
                Fail,
                "READ_GLTF_STRUCTURE",
                "/meshes/0/primitives",
            ),
            (
                "/meshes/0/primitives/0/targets",
                json!([]),
                Unsupported,
                "READ_PROFILE_UNSUPPORTED",
                "/meshes/0/primitives/0/targets",
            ),
            (
                "/meshes/0/primitives/0/attributes",
                json!(null),
                Fail,
                "READ_GLTF_STRUCTURE",
                "/meshes/0/primitives/0/attributes",
            ),
            (
                "/meshes/0/primitives/0/attributes",
                json!({}),
                Unsupported,
                "READ_PROFILE_UNSUPPORTED",
                "/meshes/0/primitives/0/attributes",
            ),
            (
                "/meshes/0/primitives/0/attributes/POSITION",
                json!(3),
                Fail,
                "READ_GLTF_INDEX",
                "/meshes/0/primitives/0/attributes/POSITION",
            ),
            (
                "/meshes/0/primitives/0/attributes",
                json!({"POSITION":0,"_A~/":2}),
                Fail,
                "READ_GLTF_INDEX",
                "/meshes/0/primitives/0/attributes/_A~0~1",
            ),
            (
                "/bufferViews/0/target",
                json!(34963),
                Fail,
                "READ_GLTF_VALUE",
                "/meshes/0/primitives/0/attributes/POSITION",
            ),
            (
                "/accessors/0/min",
                json!([0, 0]),
                Fail,
                "READ_GLTF_VALUE",
                "/accessors/0/min",
            ),
            (
                "/accessors/0/max",
                json!([1, 0, 0]),
                Fail,
                "READ_GLTF_VALUE",
                "/accessors/0/max",
            ),
            (
                "/meshes/0/primitives/0/mode",
                json!("4"),
                Fail,
                "READ_GLTF_VALUE",
                "/meshes/0/primitives/0/mode",
            ),
            (
                "/meshes/0/primitives/0/mode",
                json!(1),
                Fail,
                "READ_GLTF_VALUE",
                "/meshes/0/primitives/0/attributes/POSITION",
            ),
        ] {
            let mut d = primitive_fixture();
            // 既存キーを更新、または親objectに新しいキーを追加する。
            let (parent, key) = pointer.rsplit_once('/').unwrap();
            let item = d.pointer_mut(parent).unwrap();
            item[key] = value;
            let r = resources::resolve(&d, Some(&bytes), &limits).unwrap();
            assert_failure(check(&d, &r, &limits, &mut vec![]), outcome, code, path);
        }
        let mut d = primitive_fixture();
        d["accessors"][1]["count"] = json!(1);
        d["meshes"][0]["primitives"][0]["attributes"]["_A"] = json!(1);
        let r = resources::resolve(&d, Some(&bytes), &limits).unwrap();
        assert_failure(
            check(&d, &r, &limits, &mut vec![]),
            Fail,
            "READ_GLTF_VALUE",
            "/meshes/0/primitives/0/attributes/_A",
        );
        let d = primitive_fixture();
        let mut bad = bytes;
        bad[..4].copy_from_slice(&f32::NAN.to_le_bytes());
        let r = resources::resolve(&d, Some(&bad), &limits).unwrap();
        let mut reads = vec![];
        assert_failure(
            check(&d, &r, &limits, &mut reads),
            Fail,
            "READ_GLTF_VALUE",
            "/accessors/0",
        );
        assert_eq!(reads, [1, 0]);
        let r = resources::resolve(&d, Some(&bytes), &limits).unwrap();
        check(&d, &r, &limits, &mut reads).unwrap();
        assert_eq!(reads, [18, 0]);
        let budget = SvrmReadLimits {
            max_binary_values_checked: 9,
            ..Default::default()
        };
        let (outcome, diagnostic) = check(&d, &r, &budget, &mut reads).unwrap_err();
        assert_eq!(outcome, StageOutcome::LimitExceeded);
        assert_eq!(diagnostic.limit.unwrap().measured, 18);
        assert_eq!(reads, [9, 0]);
    }

    /// P1B02-B6B-UNIT-004: indexの実バイトと禁止値、宣言・mode・予算。
    #[test]
    fn p1b02_b6b_unit_004_index_boundaries() {
        // LINESでは2未満を偶数性判定より先に拒否する。
        assert_failure(
            primitive_count(1, 1, "/indices"),
            StageOutcome::Fail,
            "READ_GLTF_VALUE",
            "/indices",
        );
        let limits = SvrmReadLimits::default();
        let path = "/meshes/0/primitives/0/indices";
        for kind in [5121, 5123, 5125] {
            let mut d = primitive_fixture();
            d["meshes"][0]["primitives"][0]["indices"] = json!(1);
            d["accessors"][1]["componentType"] = json!(kind);
            let size = match kind {
                5121 => 1,
                5123 => 2,
                _ => 4,
            };
            let mut bytes = [0; 64];
            for (i, value) in [0u32, 1, 2].iter().enumerate() {
                bytes[36 + i * size..36 + (i + 1) * size]
                    .copy_from_slice(&value.to_le_bytes()[..size]);
            }
            let r = resources::resolve(&d, Some(&bytes), &limits).unwrap();
            let mut reads = vec![];
            check(&d, &r, &limits, &mut reads).unwrap();
            assert_eq!(reads, [18, 3]);
            let budget = SvrmReadLimits {
                max_binary_values_checked: 20,
                ..Default::default()
            };
            let (outcome, diagnostic) = check(&d, &r, &budget, &mut reads).unwrap_err();
            assert_eq!(outcome, StageOutcome::LimitExceeded);
            assert_eq!(diagnostic.limit.unwrap().measured, 21);
            assert_eq!(reads, [18, 0]);
            for last in [3u32, u32::MAX] {
                let mut invalid = bytes;
                invalid[36 + 2 * size..36 + 3 * size].copy_from_slice(&last.to_le_bytes()[..size]);
                let r = resources::resolve(&d, Some(&invalid), &limits).unwrap();
                assert_failure(
                    check(&d, &r, &limits, &mut reads),
                    StageOutcome::Fail,
                    "READ_GLTF_VALUE",
                    path,
                );
                assert_eq!(reads, [18, 3]);
            }
        }
        for (pointer, value, code) in [
            ("/accessors/1/componentType", json!(5120), "READ_GLTF_VALUE"),
            ("/accessors/1/type", json!("VEC2"), "READ_GLTF_VALUE"),
            ("/accessors/1/normalized", json!(true), "READ_GLTF_VALUE"),
            ("/bufferViews/1/byteStride", json!(4), "READ_GLTF_VALUE"),
            ("/bufferViews/1/target", json!(34962), "READ_GLTF_VALUE"),
            ("/accessors/1/count", json!(2), "READ_GLTF_VALUE"),
            (
                "/meshes/0/primitives/0/indices",
                json!(2),
                "READ_GLTF_INDEX",
            ),
        ] {
            let mut d = primitive_fixture();
            d["meshes"][0]["primitives"][0]["indices"] = json!(1);
            let (parent, key) = pointer.rsplit_once('/').unwrap();
            d.pointer_mut(parent).unwrap()[key] = value;
            let r = resources::resolve(&d, Some(&[0; 64]), &limits).unwrap();
            assert_failure(
                check(&d, &r, &limits, &mut vec![]),
                StageOutcome::Fail,
                code,
                path,
            );
        }
    }
}
