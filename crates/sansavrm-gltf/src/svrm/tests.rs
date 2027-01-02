//! P1B-02の承認済みGLBデータをRust単体ハーネスからも読取器へ直接接続する。
use super::*;
use base64::{Engine as _, engine::general_purpose::STANDARD};
use sha2::{Digest, Sha256};
use std::path::Path;

/// P1B02-B3-UNIT-005（B2-UNIT-009継続）: 既存GLB118件を実APIで確認。
/// 全フィールドの契約照合・二度観測はPythonランナーを正とする。
#[test]
fn p1b02_b3_unit_005_native_reader_cases() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let reader = SvrmReader::new().unwrap();
    let mut count = 0;
    for name in [
        "glb",
        "json",
        "gltf_01",
        "gltf_02",
        "gltf_03",
        "gltf_04",
        "gltf_05",
        "gltf_06",
        "gltf_07",
        "schema",
        "limit",
        "extension",
    ] {
        let file = root.join(format!("tests/validator/p1b02/{name}.json"));
        let group: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
        for case in group["cases"].as_array().unwrap() {
            let id = case["id"].as_str().unwrap();
            let expected = &case["expected"];
            let input = &case["input"];
            let (data, source) = if input["kind"] == "repository_file" {
                (
                    std::fs::read(root.join(input["path"].as_str().unwrap())).unwrap(),
                    input,
                )
            } else {
                let vector = &group["vectors"][input["vector_id"].as_str().unwrap()];
                (
                    STANDARD.decode(vector["data"].as_str().unwrap()).unwrap(),
                    vector,
                )
            };
            assert_eq!(
                data.len(),
                source["byte_count"].as_u64().unwrap() as usize,
                "{id}"
            );
            assert_eq!(
                format!("{:x}", Sha256::digest(&data)),
                source["sha256"].as_str().unwrap(),
                "{id}"
            );
            let limits: SvrmReadLimits = serde_json::from_value(
                case.get("limits_override")
                    .cloned()
                    .unwrap_or_else(|| serde_json::json!({})),
            )
            .unwrap();
            let inspection = reader.inspect(&data, &limits);
            let report = inspection.report();
            if expected["stage"].is_string() {
                let stage = report
                    .stages
                    .iter()
                    .find(|s| serde_json::to_value(s.stage).unwrap() == expected["stage"])
                    .unwrap();
                assert_eq!(
                    serde_json::to_value(stage.outcome).unwrap(),
                    expected["outcome"],
                    "{id}"
                );
                assert_eq!(
                    serde_json::to_value(report.preflight_status).unwrap(),
                    expected["preflight_status"],
                    "{id}"
                );
                assert!(
                    report
                        .diagnostics
                        .iter()
                        .any(|d| d.code == expected["code"].as_str().unwrap()),
                    "{id}"
                );
            } else {
                assert_eq!(
                    report.outcome(Stage::GltfStandard),
                    StageOutcome::Pass,
                    "{id}"
                );
                assert_eq!(
                    report.outcome(Stage::SvrmSchema),
                    StageOutcome::Pass,
                    "{id}"
                );
            }
            if let Some(parsed) = inspection.parsed() {
                assert_eq!(parsed.source(), data.as_slice(), "{id}");
                assert!(!parsed.chunks().is_empty(), "{id}");
            }
            assert_eq!(
                serde_json::to_value(report.full_model_status).unwrap(),
                expected["full_model_status"],
                "{id}"
            );
            assert_eq!(report.outcome(Stage::Model), StageOutcome::NotRun, "{id}");
            assert_eq!(report.outcome(Stage::Physics), StageOutcome::NotRun, "{id}");
            let actual = inspection.into_prevalidated();
            assert_eq!(actual.is_ok(), expected["gate"].as_bool().unwrap(), "{id}");
            if let Ok(validated) = actual {
                assert_eq!(validated.parsed().source(), data.as_slice(), "{id}");
            }
            count += 1;
        }
    }
    assert_eq!(count, 118);
}
