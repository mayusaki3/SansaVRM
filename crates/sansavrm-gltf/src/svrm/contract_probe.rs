//! 明示feature専用のテスト観測。期待値やケース番号を受け取らない。
//! 通常の読取API・配布コンテンツの仕様ではない。

use super::*;
use gltf_json::{Path, validation::Error};
use sansavrm_core::DiagnosticSeverity;
use serde_json::{Map, json};

type ProbeResult<T> = Result<T, Box<dyn std::error::Error>>;

/// 検査専用操作を実処理へ接続し、観測値を返す。未知操作・不正な入力は失敗。
pub fn observe(request: &Value) -> ProbeResult<Value> {
    let mut result = match request["operation"].as_str() {
        Some("metadata") => metadata(request)?,
        Some("initialize_registry" | "initialize_registry_with_private_test_copy") => {
            initialize(request)?
        }
        Some("report_aggregator") => aggregate_report(request)?,
        Some("aggregate") => aggregate_outcomes(request)?,
        Some("classify_library_diagnostic") => classify(request)?,
        Some("inject_internal_error_private_seam") => inject(request)?,
        _ => return Err("unknown contract operation".into()),
    };
    result["tool"] = json!(concat!("sansavrm-gltf/", env!("CARGO_PKG_VERSION")));
    // この経路に外部取得・完全Model構築は存在しない。取得拒否要求は別途計数。
    result["external_reads"] = json!(0);
    result["full_model_returned"] = json!(false);
    if result.get("diagnostics").is_none() {
        result["diagnostics"] = json!([]);
    }
    Ok(result)
}

/// 診断を契約の観測形式へ変換。unitの段階名と実発生段階を区別する。
fn diagnostics(report: &SvrmReadReport, unit: bool) -> ProbeResult<Vec<Value>> {
    report
        .diagnostics
        .iter()
        .map(|diagnostic| {
            let mut value = serde_json::to_value(diagnostic)?;
            value["severity"] = json!(
                value["severity"]
                    .as_str()
                    .ok_or("invalid severity")?
                    .to_lowercase()
            );
            if unit {
                value["source_stage"] = value["stage"].clone();
                value["stage"] = json!("unit");
            }
            Ok(value)
        })
        .collect()
}

/// JSON限定評価: 標準の生参照と階層、Schema、一覧・対応判定のみを実行する。
/// reportは局所的な結果の伝達に使用し、前段ゲートを作らない。
fn metadata(request: &Value) -> ProbeResult<Value> {
    let document = &request["document"];
    if !document.is_object() {
        return Err("metadata document must be an object".into());
    }
    let reader = SvrmReader::new()?;
    let mut report = SvrmReadReport::new(SvrmReadLimits::default().max_diagnostics);
    for result in [references::version(document), references::check(document)] {
        if let Err((outcome, diagnostic)) = result {
            report.issue(outcome, diagnostic);
        }
    }
    if report.outcome(Stage::GltfStandard) == StageOutcome::NotRun {
        // JSON限定の参照検査成立。資源・実バイト・ライブラリ検査は実行しない。
        report.pass(
            Stage::GltfStandard,
            vec!["metadata_raw_references", "metadata_node_hierarchy"],
        );
    }
    reader.check_schema(document, &mut report);
    extensions::check(document, &mut report);
    let encoded = diagnostics(&report, false)?;
    let legacy = if let Some((diagnostic, observed)) = report
        .diagnostics
        .iter()
        .zip(&encoded)
        .find(|(d, _)| d.severity == DiagnosticSeverity::Error)
    {
        let rule = diagnostic.rule.unwrap_or(match diagnostic.code {
            "READ_GLTF_NODE_CYCLE" => "node_cycle",
            "READ_GLTF_MULTIPLE_PARENTS" => "node_multiple_parents",
            _ => diagnostic.code,
        });
        let stage = match diagnostic.stage {
            Stage::ExtensionManifest | Stage::Capability => json!("semantic"),
            _ => observed["stage"].clone(),
        };
        json!({"stage":stage,"valid":false,"rule":rule,
            "path":diagnostic.location.json_pointer,"severity":observed["severity"]})
    } else {
        json!({"stage":"semantic","valid":true,"rule":"metadata_consistent"})
    };
    Ok(
        json!({"legacy":legacy,"glb_inspections":0,"schema_valid":reader.schema.is_valid(document),
        "diagnostics":encoded}),
    )
}

/// 試験用Schema入力を実登録し、成功した場合にのみ実読取器を生成する。
fn initialize(request: &Value) -> ProbeResult<Value> {
    let schemas = request["schemas"].as_object().ok_or("missing schema map")?;
    let (schema, meta_checks, denied) = SvrmSchema::contract_initialize(schemas);
    let result = schema.map(|schema| SvrmReader { schema });
    let mut observation = json!({"reader_created":result.is_ok(),"meta_checks_passed":meta_checks,
        "denied_retrieval_attempts":denied});
    match result {
        Ok(_reader) => {
            // 全登録Schemaのコンパイルが成立した時点で未解決参照はない。
            observation["unresolved_refs"] = json!(0);
            observation["outcome"] = json!("PASS");
        }
        Err(error) => {
            observation["outcome"] = json!("ERROR");
            observation["diagnostics"] = json!([{"stage":"unit","code":"READ_SCHEMA_INIT_ERROR",
                "severity":"error","message":error.to_string()}]);
        }
    }
    observation["scenario_status"] = observation["outcome"].clone();
    Ok(observation)
}

/// 実診断集約器へ入力イベントを供給し、診断予算と優先順位を観測。
fn aggregate_report(request: &Value) -> ProbeResult<Value> {
    let max = usize::try_from(
        request["max_diagnostics"]
            .as_u64()
            .ok_or("missing diagnostic limit")?,
    )?;
    let mut report = SvrmReadReport::new(max);
    for event in request["emitted"].as_array().ok_or("missing events")? {
        if event["code"] != "READ_GLTF_INDEX" || event["severity"] != "Error" {
            return Err("unsupported diagnostic event".into());
        }
        let path = event["path"].as_str().ok_or("missing diagnostic path")?;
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
    report.finish();
    let outcome = if report.truncated
        && report
            .diagnostics
            .iter()
            .any(|d| d.code == "READ_RESOURCE_LIMIT")
    {
        "LIMIT_EXCEEDED"
    } else {
        "PASS"
    };
    Ok(json!({"outcome":outcome,"scenario_status":outcome,
        "preflight_status":report.preflight_status,"truncated":report.truncated,"diagnostics":diagnostics(&report,true)?}))
}

/// 契約の入力文字列を段階結果へ写像し、実優先順位処理の結果を返す。
fn aggregate_outcomes(request: &Value) -> ProbeResult<Value> {
    let mut results = Vec::new();
    for list in request["outcome_lists"].as_array().ok_or("missing lists")? {
        let outcomes = list
            .as_array()
            .ok_or("missing outcome list")?
            .iter()
            .map(|value| match value.as_str() {
                Some("UNSUPPORTED") => Ok(StageOutcome::Unsupported),
                Some("LIMIT_EXCEEDED") => Ok(StageOutcome::LimitExceeded),
                Some("INVALID") => Ok(StageOutcome::Fail),
                Some("ERROR") => Ok(StageOutcome::Error),
                Some("READY_FOR_SEMANTIC") => Ok(StageOutcome::Pass),
                _ => Err("unknown outcome"),
            })
            .collect::<Result<Vec<_>, _>>()?;
        results.push(report::aggregate(&outcomes, false, false));
    }
    Ok(json!({"outcome":"PASS","scenario_status":"PASS","results":results}))
}

/// 提供されたpath builderをライブラリのPathで組立て、同じ実分類器へ渡す。
fn classify(request: &Value) -> ProbeResult<Value> {
    let required = request["required"]
        .as_array()
        .ok_or("missing required names")?;
    let paths = library::required_paths(&json!({"extensionsRequired":required}));
    let mut results = Vec::new();
    for diagnostic in request["diagnostics"]
        .as_array()
        .ok_or("missing library diagnostics")?
    {
        let error = match diagnostic["kind"].as_str() {
            Some("Unsupported") => Error::Unsupported,
            Some("Invalid") => Error::Invalid,
            _ => return Err("unknown library diagnostic".into()),
        };
        let parts = diagnostic["path_builder"]
            .as_array()
            .ok_or("missing path parts")?;
        let (last, prefix) = parts.split_last().ok_or("empty path")?;
        let mut path = Path::new();
        for part in prefix {
            path = if let Some(field) = part.as_str() {
                path.field(field)
            } else {
                path.index(usize::try_from(part.as_u64().ok_or("invalid path index")?)?)
            };
        }
        path = path.value_str(last.as_str().ok_or("missing path value")?);
        results.push(if library::deferred(&paths, &path, error) {
            "handoff_to_capability"
        } else {
            "retain_standard_issue"
        });
    }
    Ok(json!({"outcome":"PASS","scenario_status":"PASS","results":results}))
}

const FLOOR: &[u8] = include_bytes!("../../../../examples/sansaxr/demo1/floor.svrm");

/// 正常入力でSchema段階に到達し、試験用エラーを共通読取処理へ返す。
fn inject(request: &Value) -> ProbeResult<Value> {
    if request["stage"] != "svrm_schema" {
        return Err("unsupported injection stage".into());
    }
    let message = request["message"].as_str().ok_or("missing error message")?;
    let reader = SvrmReader::new()?;
    let inspection = reader.inspect_with_schema_check(FLOOR, &SvrmReadLimits::default(), |_, _| {
        Err(message.to_owned())
    });
    let report = inspection.report();
    let mut stages = Map::new();
    for stage in &report.stages {
        let name = serde_json::to_value(stage.stage)?;
        stages.insert(
            name.as_str().ok_or("invalid stage")?.to_owned(),
            serde_json::to_value(stage.outcome)?,
        );
    }
    let mut result = json!({"outcome":report.preflight_status,"scenario_status":report.preflight_status,
        "preflight_status":report.preflight_status,"full_model_status":report.full_model_status,
        "diagnostics":diagnostics(report,true)?,"stages":stages});
    result["gate"] = json!(inspection.into_prevalidated().is_ok());
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// P1B02-B4-UNIT-001: 不明操作・不正入力は観測成功としない。
    #[test]
    fn p1b02_b4_unit_001_bad_requests() {
        for input in [
            json!({"operation":"unknown"}),
            json!({"operation":"metadata","document":[]}),
            json!({"operation":"initialize_registry"}),
            json!({"operation":"aggregate","outcome_lists":[["unknown"]]}),
            json!({"operation":"report_aggregator","max_diagnostics":2,"emitted":[{"code":"unknown"}]}),
            json!({"operation":"classify_library_diagnostic","required":[],"diagnostics":[{"kind":"Invalid","path_builder":[]}]}),
            json!({"operation":"inject_internal_error_private_seam","stage":"json","message":"error"}),
        ] {
            assert!(observe(&input).is_err(), "{input}");
        }
    }

    /// P1B02-B4-UNIT-002: 同一原本で正常・内部異常の実ゲートを区別する。
    #[test]
    fn p1b02_b4_unit_002_internal_error() {
        let reader = SvrmReader::new().unwrap();
        let original = FLOOR.to_vec();
        let limits = SvrmReadLimits::default();
        assert!(
            reader
                .inspect(&original, &limits)
                .into_prevalidated()
                .is_ok()
        );
        let inspection =
            reader.inspect_with_schema_check(&original, &limits, |_, _| Err("test".into()));
        assert_eq!(inspection.report().preflight_status, PreflightStatus::Error);
        assert_eq!(
            inspection.report().outcome(Stage::SvrmSchema),
            StageOutcome::Error
        );
        assert_eq!(
            inspection.report().outcome(Stage::ExtensionManifest),
            StageOutcome::NotRun
        );
        assert_eq!(
            inspection.report().outcome(Stage::Capability),
            StageOutcome::NotRun
        );
        assert_eq!(inspection.parsed().unwrap().source(), FLOOR);
        assert!(inspection.into_prevalidated().is_err());
        assert_eq!(original, FLOOR);
    }
}

#[cfg(test)]
mod coverage_tests {
    use super::*;

    /// P1B02-B6-UNIT-003: 固定Schema登録とJSON限定の実観測。
    #[test]
    fn p1b02_b6_unit_003_registry_metadata() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let mut schemas = Map::new();
        for entry in std::fs::read_dir(root.join("schemas")).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_str().unwrap();
            if name.ends_with(".schema.json") {
                schemas.insert(
                    name.to_owned(),
                    serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap(),
                );
            }
        }
        let observed =
            observe(&json!({"operation":"initialize_registry","schemas":schemas})).unwrap();
        assert_eq!(observed["meta_checks_passed"], 13);
        assert_eq!(observed["reader_created"], true);
        assert_eq!(observed["denied_retrieval_attempts"], 0);
        schemas.remove("defs.schema.json");
        let observed = observe(
            &json!({"operation":"initialize_registry_with_private_test_copy","schemas":schemas}),
        )
        .unwrap();
        assert_eq!(observed["reader_created"], false);
        assert_eq!(observed["outcome"], "ERROR");

        let base: Value = serde_json::from_slice(include_bytes!(
            "../../../../tests/schema/valid/phase1a/root_visual.json"
        ))
        .unwrap();
        let check = |document: Value, rule: &str, valid: bool| {
            let observed = observe(&json!({"operation":"metadata","document":document})).unwrap();
            assert_eq!(observed["legacy"]["rule"], rule);
            assert_eq!(observed["legacy"]["valid"], valid);
            assert_eq!(observed["glb_inspections"], 0);
        };
        check(base.clone(), "metadata_consistent", true);
        for (node, rule) in [(0, "node_cycle"), (2, "node_multiple_parents")] {
            let mut bad = base.clone();
            bad["nodes"][1]["children"] = json!([node]);
            check(bad, rule, false);
        }
        let mut bad = base.clone();
        bad["extensionsUsed"].as_array_mut().unwrap().pop();
        check(bad, "extension_not_listed", false);
        let mut bad = base.clone();
        bad["extensionsRequired"]
            .as_array_mut()
            .unwrap()
            .push(json!("TEST_missing"));
        check(bad, "required_not_used", false);
        let mut bad = base;
        bad["extensions"]["TEST_required"] = json!({});
        for key in ["extensionsUsed", "extensionsRequired"] {
            bad[key]
                .as_array_mut()
                .unwrap()
                .push(json!("TEST_required"));
        }
        check(bad, "required_extension_unsupported", false);
    }

    /// P1B02-B6-UNIT-004: 実集約と分類・内部エラー、試験入力境界。
    #[test]
    fn p1b02_b6_unit_004_unit_operations() {
        let events =
            vec![json!({"code":"READ_GLTF_INDEX","severity":"Error","path":"/nodes/0/mesh"}); 3];
        for (limit, expected) in [(2, "LIMIT_EXCEEDED"), (4, "PASS")] {
            let result = observe(
                &json!({"operation":"report_aggregator","max_diagnostics":limit,"emitted":events}),
            )
            .unwrap();
            assert_eq!(result["outcome"], expected);
            assert_eq!(result["preflight_status"], "INVALID");
            assert_eq!(result["truncated"], limit == 2);
        }
        let result=observe(&json!({"operation":"aggregate","outcome_lists":[["READY_FOR_SEMANTIC"],["UNSUPPORTED"],["INVALID","LIMIT_EXCEEDED"],["ERROR"]]})).unwrap();
        assert_eq!(
            result["results"],
            json!(["READY_FOR_SEMANTIC", "UNSUPPORTED", "INVALID", "ERROR"])
        );
        let result=observe(&json!({"operation":"classify_library_diagnostic","required":["SansaVRM_model"],"diagnostics":[
            {"kind":"Unsupported","path_builder":["extensionsRequired",0,"SansaVRM_model"]},
            {"kind":"Invalid","path_builder":["extensionsRequired",0,"SansaVRM_model"]},
            {"kind":"Unsupported","path_builder":["textures",1,"extensions","OTHER"]}
        ]})).unwrap();
        assert_eq!(
            result["results"],
            json!([
                "handoff_to_capability",
                "retain_standard_issue",
                "retain_standard_issue"
            ])
        );
        let result=observe(&json!({"operation":"inject_internal_error_private_seam","stage":"svrm_schema","message":"test"})).unwrap();
        assert_eq!(result["gate"], false);
        assert_eq!(result["stages"]["semantic/model"], "NOT_RUN");
        assert_eq!(result["preflight_status"], "ERROR");
        assert_eq!(result["diagnostics"][0]["code"], "READ_INTERNAL_ERROR");
        for request in [
            json!({"operation":"classify_library_diagnostic","required":[],"diagnostics":[{"kind":"Unsupported","path_builder":[false,"x"]}]}),
            json!({"operation":"classify_library_diagnostic","required":[],"diagnostics":[{"kind":"OTHER","path_builder":["x"]}]}),
            json!({"operation":"inject_internal_error_private_seam","stage":"svrm_schema"}),
            json!({"operation":"report_aggregator","max_diagnostics":2,"emitted":[{"code":"READ_GLTF_INDEX","severity":"Info"}]}),
        ] {
            assert!(observe(&request).is_err());
        }
    }
}

#[cfg(test)]
mod boundary_tests {
    use super::*;

    /// P1B02-B6C-UNIT-006: 実集約の予算変換境界と打切り後イベント。
    #[test]
    fn p1b02_b6c_unit_006_probe_budget() {
        let events =
            vec![json!({"code":"READ_GLTF_INDEX","severity":"Error","path":"/nodes/0/mesh"}); 4];
        let output =
            observe(&json!({"operation":"report_aggregator","max_diagnostics":1,"emitted":events}))
                .unwrap();
        assert_eq!(output["outcome"], "LIMIT_EXCEEDED");
        assert_eq!(output["preflight_status"], "INVALID");
        assert_eq!(output["truncated"], true);
        assert_eq!(output["diagnostics"].as_array().unwrap().len(), 1);
        assert_eq!(output["diagnostics"][0]["code"], "READ_RESOURCE_LIMIT");
        assert_eq!(output["diagnostics"][0]["limit"]["measured"], 2);
        let result = observe(
            &json!({"operation":"report_aggregator","max_diagnostics":u64::MAX,"emitted":[]}),
        );
        if usize::try_from(u64::MAX).is_ok() {
            let output = result.unwrap();
            assert_eq!(output["outcome"], "PASS");
            assert_eq!(output["truncated"], false);
            assert_eq!(output["diagnostics"], json!([]));
        } else {
            assert!(result.is_err());
        }
    }
}
