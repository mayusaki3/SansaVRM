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
