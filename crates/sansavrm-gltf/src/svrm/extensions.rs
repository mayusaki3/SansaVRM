//! glTF objectに限定した拡張一覧検査と固定Capability判定。
//! 未知拡張の内部・extrasを解析、実行しない。意味検査は後続工程の責務。
use super::{Location, Stage, StageOutcome, SvrmReadDiagnostic, SvrmReadReport};
use sansavrm_core::DiagnosticSeverity;
use serde::Serialize;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

type ManifestResult<T> = Result<T, SvrmReadDiagnostic>;

/// 既知拡張のroot Schemaによる構造検査状態。nestedはこのSchemaの対象外。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExtensionStructure {
    RootSchemaChecked,
    NotChecked,
}

/// 前段プロファイルで使用可能か、原本保持のみかの判定。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExtensionPreflight {
    Supported,
    Preserved,
    Unsupported,
}

/// 意味検証の実装状態。P1B-02内では意味検査済みを返さない。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ExtensionSemanticReadiness {
    PendingModel,
    PendingPhysics,
    NotImplemented,
}

/// 拡張単位の判定結果。入力から任意の拡張を対応済みに変更するAPIを持たない。
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ExtensionCapability {
    pub name: String,
    pub required: bool,
    pub recognized: bool,
    pub root_payload: bool,
    pub nested_payload: bool,
    pub structure: ExtensionStructure,
    pub preflight: ExtensionPreflight,
    pub semantic_readiness: ExtensionSemanticReadiness,
}

use ExtensionSemanticReadiness::{NotImplemented, PendingModel, PendingPhysics};

/// 承認済み設計§6.2と固定root Schemaに一致する既知名。
/// 意味未対応の5拡張は、root Schemaで構造が成立しても必須なら利用不可。
const KNOWN: [(&str, ExtensionSemanticReadiness); 11] = [
    ("SansaVRM_model", PendingModel),
    ("SansaVRM_modules", PendingModel),
    ("SansaVRM_slots", PendingModel),
    ("SansaVRM_geometry", PendingModel),
    ("SansaVRM_rights", PendingModel),
    ("SansaVRM_physics", PendingPhysics),
    ("SansaVRM_states", NotImplemented),
    ("SansaVRM_revenue", NotImplemented),
    ("SansaVRM_compatibility", NotImplemented),
    ("SansaVRM_diagnostics", NotImplemented),
    ("SansaVRM_extension_layer", NotImplemented),
];

fn known(name: &str) -> Option<ExtensionSemanticReadiness> {
    KNOWN
        .iter()
        .find_map(|(key, status)| (*key == name).then_some(*status))
}

#[derive(Clone, Copy, Debug, Default)]
struct Occurrence {
    root: bool,
    nested: bool,
}

/// 検査成立した拡張一覧。原本JSONを借用し、書き換えない。
struct Manifest<'a> {
    used: BTreeSet<&'a str>,
    required: BTreeSet<&'a str>,
    occurrences: BTreeMap<&'a str, Occurrence>,
}

fn manifest_error(
    code: &'static str,
    rule: Option<&'static str>,
    path: &str,
    message: impl Into<String>,
) -> SvrmReadDiagnostic {
    let mut diagnostic = SvrmReadDiagnostic::new(
        Stage::ExtensionManifest,
        code,
        Location::json(path),
        message,
    );
    diagnostic.rule = rule;
    diagnostic
}

fn malformed(path: &str) -> SvrmReadDiagnostic {
    manifest_error(
        "READ_GLTF_STRUCTURE",
        None,
        path,
        "invalid extension manifest object or array",
    )
}

/// glTFの拡張名リストを厳密に読み、決定的な順序で保持。
fn names<'a>(document: &'a Value, key: &str) -> ManifestResult<BTreeSet<&'a str>> {
    let path = format!("/{key}");
    let values = document
        .get(key)
        .and_then(Value::as_array)
        .ok_or_else(|| malformed(&path))?;
    let mut result = BTreeSet::new();
    for value in values {
        let name = value
            .as_str()
            .filter(|name| !name.is_empty())
            .ok_or_else(|| malformed(&path))?;
        if !result.insert(name) {
            return Err(malformed(&path));
        }
    }
    Ok(result)
}

/// glTF仕様でextensionsを持てるobjectと、規定の子objectへの経路。
/// 任意objectを再帰探索しないことが重要。
#[derive(Clone, Copy)]
enum Kind {
    Root,
    Accessor,
    Sparse,
    Animation,
    Channel,
    Camera,
    Material,
    Pbr,
    Mesh,
    Leaf,
}
impl Kind {
    /// 規定の単一objectプロパティ。
    fn objects(self) -> &'static [(&'static str, Kind)] {
        use Kind::*;
        match self {
            Root => &[("asset", Leaf)],
            Accessor => &[("sparse", Sparse)],
            Sparse => &[("indices", Leaf), ("values", Leaf)],
            Channel => &[("target", Leaf)],
            Camera => &[("orthographic", Leaf), ("perspective", Leaf)],
            Material => &[
                ("pbrMetallicRoughness", Pbr),
                ("normalTexture", Leaf),
                ("occlusionTexture", Leaf),
                ("emissiveTexture", Leaf),
            ],
            Pbr => &[
                ("baseColorTexture", Leaf),
                ("metallicRoughnessTexture", Leaf),
            ],
            _ => &[],
        }
    }

    /// 規定のobject配列。mesh attributes/targetsは単なるindex mapなので含めない。
    fn arrays(self) -> &'static [(&'static str, Kind)] {
        use Kind::*;
        match self {
            Root => &[
                ("accessors", Accessor),
                ("animations", Animation),
                ("buffers", Leaf),
                ("bufferViews", Leaf),
                ("cameras", Camera),
                ("images", Leaf),
                ("materials", Material),
                ("meshes", Mesh),
                ("nodes", Leaf),
                ("samplers", Leaf),
                ("scenes", Leaf),
                ("skins", Leaf),
                ("textures", Leaf),
            ],
            Animation => &[("channels", Channel), ("samplers", Leaf)],
            Mesh => &[("primitives", Leaf)],
            _ => &[],
        }
    }
}

/// 構造を限定した走査。拡張payloadの値を再帰的に読まない。
fn visit<'a>(
    value: &'a Value,
    path: &str,
    kind: Kind,
    found: &mut BTreeMap<&'a str, Occurrence>,
) -> ManifestResult<()> {
    let object = value.as_object().ok_or_else(|| malformed(path))?;
    if let Some(extensions) = object.get("extensions") {
        let extension_path = format!("{path}/extensions");
        let extensions = extensions
            .as_object()
            .ok_or_else(|| malformed(&extension_path))?;
        for (name, payload) in extensions {
            if name.is_empty() || !payload.is_object() {
                return Err(malformed(&extension_path));
            }
            let occurrence = found.entry(name.as_str()).or_default();
            if matches!(kind, Kind::Root) {
                occurrence.root = true;
            } else {
                occurrence.nested = true;
            }
        }
    }
    for &(key, child_kind) in kind.objects() {
        if let Some(child) = object.get(key) {
            visit(child, &format!("{path}/{key}"), child_kind, found)?;
        }
    }
    for &(key, child_kind) in kind.arrays() {
        if let Some(children) = object.get(key) {
            let child_path = format!("{path}/{key}");
            let children = children.as_array().ok_or_else(|| malformed(&child_path))?;
            for (i, child) in children.iter().enumerate() {
                visit(child, &format!("{child_path}/{i}"), child_kind, found)?;
            }
        }
    }
    Ok(())
}

/// 必須の既知root payload、使用一覧と必須一覧を確認する。
fn manifest(document: &Value) -> ManifestResult<Manifest<'_>> {
    let used = names(document, "extensionsUsed")?;
    let required = names(document, "extensionsRequired")?;
    let mut occurrences = BTreeMap::new();
    visit(document, "", Kind::Root, &mut occurrences)?;
    if let Some(name) = occurrences.keys().find(|&&name| !used.contains(name)) {
        return Err(manifest_error(
            "READ_EXTENSION_NOT_LISTED",
            Some("extension_not_listed"),
            "/extensionsUsed",
            format!("extension used but not listed: {name}"),
        ));
    }
    if let Some(name) = required.difference(&used).next() {
        return Err(manifest_error(
            "READ_REQUIRED_NOT_USED",
            Some("required_not_used"),
            "/extensionsRequired",
            format!("required extension not listed as used: {name}"),
        ));
    }
    if let Some(name) = required.iter().find(|&&name| {
        known(name).is_some() && !occurrences.get(name).is_some_and(|entry| entry.root)
    }) {
        return Err(manifest_error(
            "READ_REQUIRED_PAYLOAD_MISSING",
            Some("required_payload_missing"),
            "/extensionsRequired",
            format!("required SansaVRM root payload missing: {name}"),
        ));
    }
    Ok(Manifest {
        used,
        required,
        occurrences,
    })
}

/// 前段の固定対応表と、root Schemaで検証済みの実payloadから独立判定する。
fn capability(name: &str, required: bool, occurrence: Occurrence) -> ExtensionCapability {
    let known = known(name);
    let supported = known.is_some_and(|status| status != NotImplemented)
        && occurrence.root
        && !occurrence.nested;
    ExtensionCapability {
        name: name.to_owned(),
        required,
        recognized: known.is_some(),
        root_payload: occurrence.root,
        nested_payload: occurrence.nested,
        structure: if known.is_some() && occurrence.root {
            ExtensionStructure::RootSchemaChecked
        } else {
            ExtensionStructure::NotChecked
        },
        preflight: if supported {
            ExtensionPreflight::Supported
        } else if required {
            ExtensionPreflight::Unsupported
        } else {
            ExtensionPreflight::Preserved
        },
        semantic_readiness: if supported {
            known.expect("known supported")
        } else {
            NotImplemented
        },
    }
}

/// 一覧成立・標準先行profile成立後、対応判定と診断を記録。
/// 任意拡張のInfoも診断予算を消費するが、入力不正とは扱わない。
fn capabilities(manifest: Manifest<'_>, report: &mut SvrmReadReport) {
    for name in manifest.used {
        let result = capability(
            name,
            manifest.required.contains(name),
            manifest.occurrences.get(name).copied().unwrap_or_default(),
        );
        match result.preflight {
            ExtensionPreflight::Supported => {}
            ExtensionPreflight::Unsupported => {
                let mut diagnostic = SvrmReadDiagnostic::new(
                    Stage::Capability,
                    "READ_REQUIRED_EXTENSION_UNSUPPORTED",
                    Location::json("/extensionsRequired"),
                    format!("required extension outside preflight profile: {name}"),
                );
                diagnostic.rule = Some("required_extension_unsupported");
                report.issue(StageOutcome::Unsupported, diagnostic);
            }
            ExtensionPreflight::Preserved => {
                let mut diagnostic = SvrmReadDiagnostic::new(
                    Stage::Capability,
                    "READ_OPTIONAL_EXTENSION_PRESERVED",
                    Location::json("/extensionsUsed"),
                    format!("optional extension preserved without interpretation: {name}"),
                );
                diagnostic.severity = DiagnosticSeverity::Info;
                report.issue(StageOutcome::Pass, diagnostic);
            }
        }
        report.extension_capabilities.push(result);
    }
    // 診断の打切りや必須未対応をPASSで上書きしない。
    if matches!(
        report.outcome(Stage::Capability),
        StageOutcome::NotRun | StageOutcome::Pass
    ) {
        report.pass(
            Stage::Capability,
            vec![
                "fixed_extension_table",
                "required_preflight_support",
                "opaque_optional_preservation",
            ],
        );
    }
}

/// Schema合格後は元JSON上の一覧検査を行い、標準profileも合格した場合のみCapabilityへ進む。
pub(super) fn check(document: &Value, report: &mut SvrmReadReport) {
    if report.outcome(Stage::SvrmSchema) != StageOutcome::Pass || report.truncated {
        return;
    }
    let manifest = match manifest(document) {
        Ok(value) => value,
        Err(diagnostic) => {
            report.issue(StageOutcome::Fail, diagnostic);
            return;
        }
    };
    report.pass(
        Stage::ExtensionManifest,
        vec![
            "standard_object_extensions",
            "listed_usage",
            "required_subset",
            "known_required_root_payload",
        ],
    );
    if report.outcome(Stage::GltfStandard) == StageOutcome::Pass && !report.truncated {
        capabilities(manifest, report);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svrm::{FullModelStatus, PreflightStatus, STAGES};
    use serde_json::json;

    /// P1B02-B3-UNIT-001: 規定のglTF objectだけを走査する。
    #[test]
    fn p1b02_b3_unit_001_scoped_walk() {
        let doc = json!({
            "extensions":{"at_root":{"extensions":{"inside_unknown":{}}}},
            "asset":{"extensions":{"at_asset":{}}},
            "accessors":[{"extensions":{"at_accessor":{}},"sparse":{
                "extensions":{"at_sparse":{}},"indices":{"extensions":{"at_sparse_indices":{}}},
                "values":{"extensions":{"at_sparse_values":{}}}}}],
            "animations":[{"extensions":{"at_animation":{}},"channels":[{"extensions":{"at_channel":{}},
                "target":{"extensions":{"at_channel_target":{}}}}],"samplers":[{"extensions":{"at_animation_sampler":{}}}]}],
            "buffers":[{"extensions":{"at_buffer":{}}}],"bufferViews":[{"extensions":{"at_view":{}}}],
            "cameras":[{"extensions":{"at_camera":{}},"orthographic":{"extensions":{"at_ortho":{}}},
                "perspective":{"extensions":{"at_perspective":{}}}}],
            "images":[{"extensions":{"at_image":{}}}],
            "materials":[{"extensions":{"at_material":{}},"pbrMetallicRoughness":{
                "extensions":{"at_pbr":{}},"baseColorTexture":{"extensions":{"at_base":{}}},
                "metallicRoughnessTexture":{"extensions":{"at_metal":{}}}},
                "normalTexture":{"extensions":{"at_normal":{}}},"occlusionTexture":{"extensions":{"at_occlusion":{}}},
                "emissiveTexture":{"extensions":{"at_emissive":{}}}}],
            "meshes":[{"extensions":{"at_mesh":{}},"primitives":[{"extensions":{"at_primitive":{}},
                "attributes":{"extensions":0},"targets":[{"extensions":1}]}]}],
            "nodes":[{"extensions":{"at_node":{}},"extras":{"extensions":{"inside_node_extras":{}}}}],
            "samplers":[{"extensions":{"at_sampler":{}}}],"scenes":[{"extensions":{"at_scene":{}}}],
            "skins":[{"extensions":{"at_skin":{}}}],"textures":[{"extensions":{"at_texture":{}}}],
            "extras":{"extensions":{"inside_extras":{}}},"source_raw":{"extensions":{"inside_raw":{}}}
        });
        let mut found = BTreeMap::new();
        visit(&doc, "", Kind::Root, &mut found).unwrap();
        let expected = [
            "at_root",
            "at_asset",
            "at_accessor",
            "at_sparse",
            "at_sparse_indices",
            "at_sparse_values",
            "at_animation",
            "at_channel",
            "at_channel_target",
            "at_animation_sampler",
            "at_buffer",
            "at_view",
            "at_camera",
            "at_ortho",
            "at_perspective",
            "at_image",
            "at_material",
            "at_pbr",
            "at_base",
            "at_metal",
            "at_normal",
            "at_occlusion",
            "at_emissive",
            "at_mesh",
            "at_primitive",
            "at_node",
            "at_sampler",
            "at_scene",
            "at_skin",
            "at_texture",
        ]
        .into_iter()
        .collect::<BTreeSet<_>>();
        assert_eq!(found.keys().copied().collect::<BTreeSet<_>>(), expected);
        assert!(found["at_root"].root && !found["at_root"].nested);
        assert!(
            found
                .iter()
                .filter(|(key, _)| **key != "at_root")
                .all(|(_, entry)| entry.nested && !entry.root)
        );
    }

    /// P1B02-B3-UNIT-002: 一覧・必須payloadの不成立と宣言型拡張。
    #[test]
    fn p1b02_b3_unit_002_manifest() {
        for (document, code, path) in [
            (
                json!({"extensionsUsed":[],"extensionsRequired":[],"nodes":[{"extensions":{"X":{}}}]}),
                "READ_EXTENSION_NOT_LISTED",
                "/extensionsUsed",
            ),
            (
                json!({"extensionsUsed":[],"extensionsRequired":["X"]}),
                "READ_REQUIRED_NOT_USED",
                "/extensionsRequired",
            ),
            (
                json!({"extensionsUsed":["SansaVRM_rights"],"extensionsRequired":["SansaVRM_rights"]}),
                "READ_REQUIRED_PAYLOAD_MISSING",
                "/extensionsRequired",
            ),
            (
                json!({"extensionsUsed":["X","X"],"extensionsRequired":[]}),
                "READ_GLTF_STRUCTURE",
                "/extensionsUsed",
            ),
            (
                json!({"extensionsUsed":[null],"extensionsRequired":[]}),
                "READ_GLTF_STRUCTURE",
                "/extensionsUsed",
            ),
            (
                json!({"extensionsUsed":[],"extensionsRequired":[],"nodes":null}),
                "READ_GLTF_STRUCTURE",
                "/nodes",
            ),
            (
                json!({"extensionsUsed":[],"extensionsRequired":[],"nodes":[null]}),
                "READ_GLTF_STRUCTURE",
                "/nodes/0",
            ),
            (
                json!({"extensionsUsed":[],"extensionsRequired":[],"extensions":[]}),
                "READ_GLTF_STRUCTURE",
                "/extensions",
            ),
            (
                json!({"extensionsUsed":["X"],"extensionsRequired":[],"extensions":{"X":false}}),
                "READ_GLTF_STRUCTURE",
                "/extensions",
            ),
            (
                json!({"extensionsRequired":[]}),
                "READ_GLTF_STRUCTURE",
                "/extensionsUsed",
            ),
        ] {
            let diagnostic = manifest(&document).err().expect("invalid manifest");
            assert_eq!(diagnostic.code, code);
            assert_eq!(diagnostic.location.json_pointer.as_deref(), Some(path));
        }
        let document =
            json!({"extensionsUsed":["KHR_declarative"],"extensionsRequired":["KHR_declarative"]});
        let actual = manifest(&document).unwrap();
        assert!(actual.required.contains("KHR_declarative"));
        assert!(actual.occurrences.is_empty());
    }

    /// P1B02-B3-UNIT-003: 固定表が正本root Schemaと一致し、意味対応を先行主張しない。
    #[test]
    fn p1b02_b3_unit_003_capability_table() {
        let root_schema: Value =
            serde_json::from_str(include_str!("../../../../schemas/root.schema.json")).unwrap();
        let names = root_schema["properties"]["extensions"]["properties"]
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>();
        assert_eq!(
            KNOWN.iter().map(|(name, _)| *name).collect::<BTreeSet<_>>(),
            names
        );
        for (name, status) in KNOWN {
            let root = Occurrence {
                root: true,
                nested: false,
            };
            for required in [false, true] {
                let value = capability(name, required, root);
                assert!(value.recognized);
                assert_eq!(value.required, required);
                assert_eq!(value.structure, ExtensionStructure::RootSchemaChecked);
                assert_eq!(value.semantic_readiness, status);
                assert_eq!(
                    value.preflight,
                    if status != NotImplemented {
                        ExtensionPreflight::Supported
                    } else if required {
                        ExtensionPreflight::Unsupported
                    } else {
                        ExtensionPreflight::Preserved
                    }
                );
            }
            let nested = capability(
                name,
                true,
                Occurrence {
                    root: true,
                    nested: true,
                },
            );
            assert_eq!(nested.preflight, ExtensionPreflight::Unsupported);
            assert_eq!(nested.semantic_readiness, NotImplemented);
            let absent = capability(name, false, Occurrence::default());
            assert_eq!(absent.structure, ExtensionStructure::NotChecked);
            assert_eq!(absent.preflight, ExtensionPreflight::Preserved);
        }
        for name in ["SansaVRM_surface", "KHR_unknown", "sansavrm_model"] {
            for required in [false, true] {
                let value = capability(
                    name,
                    required,
                    Occurrence {
                        root: true,
                        nested: false,
                    },
                );
                assert!(!value.recognized);
                assert_eq!(value.structure, ExtensionStructure::NotChecked);
                assert_eq!(value.semantic_readiness, NotImplemented);
                assert_eq!(
                    value.preflight,
                    if required {
                        ExtensionPreflight::Unsupported
                    } else {
                        ExtensionPreflight::Preserved
                    }
                );
            }
        }
    }

    /// P1B02-B3-UNIT-004: 前提条件・Info/必須未対応・診断打切りとゲート条件。
    #[test]
    fn p1b02_b3_unit_004_stage_and_budget() {
        let doc = json!({"extensionsUsed":["X","Y"],"extensionsRequired":[]});
        let mut report = SvrmReadReport::new(4);
        check(&doc, &mut report);
        assert_eq!(
            report.outcome(Stage::ExtensionManifest),
            StageOutcome::NotRun
        );
        report.pass(Stage::SvrmSchema, vec![]);
        check(&doc, &mut report);
        assert_eq!(report.outcome(Stage::ExtensionManifest), StageOutcome::Pass);
        assert_eq!(report.outcome(Stage::Capability), StageOutcome::NotRun);

        let preflight = |capacity: usize| {
            let mut report = SvrmReadReport::new(capacity);
            for stage in &STAGES[..4] {
                report.pass(*stage, vec![]);
            }
            report
        };
        let mut report = preflight(2);
        check(&doc, &mut report);
        report.finish();
        assert_eq!(report.preflight_status, PreflightStatus::ReadyForSemantic);
        assert_eq!(report.full_model_status, FullModelStatus::NotRun);
        assert!(
            report
                .diagnostics
                .iter()
                .all(|d| d.severity == DiagnosticSeverity::Info)
        );
        assert_eq!(report.extension_capabilities.len(), 2);

        let mut report = preflight(1);
        check(&doc, &mut report);
        report.finish();
        assert!(report.truncated);
        assert_eq!(report.preflight_status, PreflightStatus::LimitExceeded);
        assert_eq!(report.full_model_status, FullModelStatus::Blocked);

        let required = json!({"extensionsUsed":["X"],"extensionsRequired":["X"]});
        let mut report = preflight(4);
        check(&required, &mut report);
        report.finish();
        assert_eq!(report.outcome(Stage::Capability), StageOutcome::Unsupported);
        assert_eq!(report.preflight_status, PreflightStatus::Unsupported);
        assert_eq!(
            report.diagnostics[0].rule,
            Some("required_extension_unsupported")
        );

        let mut report = preflight(4);
        check(
            &json!({"extensionsUsed":[],"extensionsRequired":["X"]}),
            &mut report,
        );
        report.finish();
        assert_eq!(report.preflight_status, PreflightStatus::Invalid);
        assert_eq!(report.outcome(Stage::Capability), StageOutcome::NotRun);
    }
}

#[cfg(test)]
mod boundary_tests {
    use super::*;
    use crate::svrm::PreflightStatus;
    use serde_json::json;

    /// P1B02-B6C-UNIT-004: 空拡張名と、正規の診断打切り経由での前提条件。
    #[test]
    fn p1b02_b6c_unit_004_manifest_preconditions() {
        let malformed = json!({"extensionsUsed":[],"extensionsRequired":[],"extensions":{"":{}}});
        let d = manifest(&malformed)
            .err()
            .expect("empty extension name must fail");
        assert_eq!(d.stage, Stage::ExtensionManifest);
        assert_eq!(d.code, "READ_GLTF_STRUCTURE");
        assert_eq!(d.location.json_pointer.as_deref(), Some("/extensions"));
        let document = json!({"extensionsUsed":["TEST_optional"],"extensionsRequired":[],
            "extensions":{"TEST_optional":{}}});
        let mut report = SvrmReadReport::new(1);
        // 先行glTF検査が診断を複数発行し、独立Schemaが合格する場合。
        for path in ["/nodes/0/mesh", "/nodes/1/mesh"] {
            report.issue(
                StageOutcome::Fail,
                SvrmReadDiagnostic::new(
                    Stage::GltfStandard,
                    "READ_GLTF_INDEX",
                    Location::json(path),
                    "invalid index",
                ),
            );
        }
        report.pass(Stage::SvrmSchema, vec![]);
        assert!(report.truncated);
        check(&document, &mut report);
        report.finish();
        assert_eq!(
            report.outcome(Stage::ExtensionManifest),
            StageOutcome::NotRun
        );
        assert_eq!(report.outcome(Stage::Capability), StageOutcome::NotRun);
        assert!(report.extension_capabilities.is_empty());
        assert_eq!(report.preflight_status, PreflightStatus::Invalid);
        assert_eq!(report.diagnostics[0].code, "READ_RESOURCE_LIMIT");
        // 同じ拡張入力の通常経路は任意拡張を保持する。
        let mut report = SvrmReadReport::new(1);
        report.pass(Stage::SvrmSchema, vec![]);
        report.pass(Stage::GltfStandard, vec![]);
        check(&document, &mut report);
        assert_eq!(report.outcome(Stage::ExtensionManifest), StageOutcome::Pass);
        assert_eq!(report.outcome(Stage::Capability), StageOutcome::Pass);
        assert_eq!(
            report.extension_capabilities[0].preflight,
            ExtensionPreflight::Preserved
        );
    }
}
