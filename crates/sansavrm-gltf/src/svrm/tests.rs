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

/// Test-only: 既存ベクトルから番号指定で原本を取得する。
fn coverage_vector(id: &str, group: &str) -> Vec<u8> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let file = root.join(format!("tests/validator/p1b02/{group}.json"));
    let group: Value = serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap();
    let case = group["cases"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == id)
        .unwrap();
    let vector = &group["vectors"][case["input"]["vector_id"].as_str().unwrap()];
    let bytes = STANDARD.decode(vector["data"].as_str().unwrap()).unwrap();
    assert_eq!(
        format!("{:x}", Sha256::digest(&bytes)),
        vector["sha256"].as_str().unwrap()
    );
    bytes
}

/// P1B02-B6-UNIT-001: 原本・解決済みデータ・失敗時の取得境界。
#[test]
fn p1b02_b6_unit_001_parsed_access() {
    let floor = include_bytes!("../../../../examples/sansaxr/demo1/floor.svrm");
    let reader = SvrmReader::new().unwrap();
    let limits = SvrmReadLimits::default();
    let checked = reader.inspect(floor, &limits).into_prevalidated().unwrap();
    let parsed = checked.parsed();
    assert_eq!(parsed.source(), floor);
    assert_eq!(parsed.document()["asset"]["version"], "2.0");
    assert_eq!(parsed.resolved_buffer_count(), Some(1));
    assert_eq!(parsed.bin_chunk().unwrap().len(), 648);
    assert_eq!(parsed.resolved_buffer(0), parsed.bin_chunk());
    assert_eq!(parsed.resolved_buffer(1), None);
    assert_eq!(parsed.resolved_image_bytes(0), None);
    assert!(parsed.binary_values_read(0) >= 72);
    assert_eq!(parsed.binary_values_read(usize::MAX), 0);

    // 既存の画像内包方式2種と無資源の実検証ベクトル。
    for (id, group) in [("P1B02-GLTF-004", "gltf_01"), ("P1B02-GLTF-005", "gltf_01")] {
        let bytes = coverage_vector(id, group);
        let checked = reader.inspect(&bytes, &limits).into_prevalidated().unwrap();
        assert_eq!(checked.parsed().resolved_image_bytes(0).unwrap().len(), 70);
        assert_eq!(checked.parsed().resolved_image_bytes(1), None);
    }
    let bytes = coverage_vector("P1B02-GLB-003", "glb");
    let checked = reader.inspect(&bytes, &limits).into_prevalidated().unwrap();
    assert_eq!(checked.parsed().bin_chunk(), None);
    assert_eq!(checked.parsed().resolved_buffer_count(), Some(0));

    let bytes = coverage_vector("P1B02-GLTF-006", "gltf_01");
    let inspection = reader.inspect(&bytes, &limits);
    assert_eq!(
        inspection.report().preflight_status,
        PreflightStatus::Invalid
    );
    let parsed = inspection.parsed().unwrap();
    assert_eq!(parsed.resolved_buffer(0), None);
    assert_eq!(parsed.resolved_image_bytes(0), None);
    assert_eq!(parsed.resolved_buffer_count(), None);
    assert!(inspection.into_prevalidated().is_err());
}

/// P1B02-B6-UNIT-002: 不正設定およびSchema診断の打切り。
#[test]
fn p1b02_b6_unit_002_reader_limits() {
    let reader = SvrmReader::new().unwrap();
    let floor = include_bytes!("../../../../examples/sansaxr/demo1/floor.svrm");
    for limits in [
        SvrmReadLimits {
            max_json_depth: 97,
            ..Default::default()
        },
        SvrmReadLimits {
            max_diagnostics: 0,
            ..Default::default()
        },
    ] {
        let inspection = reader.inspect(floor, &limits);
        assert_eq!(inspection.report().preflight_status, PreflightStatus::Error);
        assert_eq!(
            inspection.report().diagnostics[0].code,
            "READ_INTERNAL_ERROR"
        );
        assert!(inspection.parsed().is_none());
        assert!(inspection.into_prevalidated().is_err());
    }
    let mut report = SvrmReadReport::new(1);
    reader.check_schema(&serde_json::json!({}), &mut report);
    report.finish();
    assert!(report.truncated);
    assert_eq!(report.preflight_status, PreflightStatus::Invalid);
    assert_eq!(report.diagnostics[0].code, "READ_RESOURCE_LIMIT");
    assert_eq!(report.outcome(Stage::SvrmSchema), StageOutcome::Fail);
}
