//! 固定Schemaの独立対照専用。製品の公開Validator契約ではない。
use super::*;
use jsonschema::{ValidationError, error::ValidationErrorKind};
use serde_json::json;

/// ライブラリ実診断の位置・keyword・実欠落名を平坦化する。
/// 複合診断の子も保持し、メッセージや順序への依存を避ける。
fn diagnostic(error: &ValidationError<'_>, output: &mut Vec<Value>) {
    let mut item = json!({
        "path": error.instance_path().to_string(),
        "keyword": error.kind().keyword(),
    });
    if let ValidationErrorKind::Required { property } = error.kind() {
        item["missing"] = property.clone();
    }
    output.push(item);
    match error.kind() {
        ValidationErrorKind::AnyOf { context }
        | ValidationErrorKind::OneOfNotValid { context }
        | ValidationErrorKind::OneOfMultipleValid { context } => {
            for errors in context {
                for child in errors {
                    diagnostic(child, output);
                }
            }
        }
        ValidationErrorKind::PropertyNames { error } => diagnostic(error, output),
        _ => {}
    }
}

/// 固定登録した各Schemaとローカルfragmentを実検証する。
/// 入力は対象とJSONのみ。配列順で結果を返し、期待・ケースIDを使用しない。
pub fn observe(request: &Value) -> Result<Value, SvrmInitError> {
    let cases = request["cases"]
        .as_array()
        .ok_or_else(|| init_error("cases must be array"))?;
    let sources = fixed_sources()?;
    let retriever = DenyRetriever::default();
    let mut meta_checks = 0;
    let registry = prepare_registry(&sources, &retriever, || meta_checks += 1)?;
    let options = fixed_options(&registry, &retriever);
    let mut validators = BTreeMap::new();
    let mut meta = Vec::new();
    compile_all(&sources, &options, |name, validator| {
        meta.push(name.to_owned());
        validators.insert(name.to_owned(), validator);
    })?;
    // root は通常の製品用初期化と同じ正本から再コンパイルした型を使用。
    validators.insert(
        "root.schema.json".into(),
        options
            .build(&sources["root.schema.json"])
            .map_err(init_error)?,
    );
    let mut observations = Vec::with_capacity(cases.len());
    for case in cases {
        let target = case["schema"]
            .as_str()
            .ok_or_else(|| init_error("missing schema target"))?;
        let document = case
            .get("document")
            .ok_or_else(|| init_error("missing document"))?;
        if !validators.contains_key(target) {
            let (name, fragment) = target
                .split_once('#')
                .ok_or_else(|| init_error("unknown schema target"))?;
            if !sources.contains_key(name)
                || !fragment.starts_with('/')
                || sources[name].pointer(fragment).is_none()
            {
                return Err(init_error("unknown schema fragment"));
            }
            let wrapper = json!({"$ref":format!("{BASE}{target}")});
            validators.insert(
                target.to_owned(),
                options.build(&wrapper).map_err(init_error)?,
            );
        }
        let validator = &validators[target];
        let mut diagnostics = Vec::new();
        let before = document.clone();
        for error in validator.iter_errors(document) {
            diagnostic(&error, &mut diagnostics);
        }
        let valid = validator.is_valid(document);
        if valid != diagnostics.is_empty() || *document != before {
            return Err(init_error("inconsistent validation or changed input"));
        }
        observations.push(json!({"valid":valid,"diagnostics":diagnostics,"input_unchanged":true}));
    }
    Ok(json!({"meta":meta,"meta_checks_passed":meta_checks,
        "denied_retrieval_attempts":retriever.0.load(Ordering::Relaxed),
        "observations":observations}))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// P1B02-B5-UNIT-001: 対象・入力不明は検証成功にならない。
    #[test]
    fn p1b02_b5_unit_001_bad_requests() {
        for request in [
            json!({}),
            json!({"cases":[{"schema":"other.schema.json","document":{}}]}),
            json!({"cases":[{"schema":"defs.schema.json#/$defs/MISSING","document":{}}]}),
            json!({"cases":[{"schema":"https://example.invalid/b.json#/abc","document":{}}]}),
            json!({"cases":[{"schema":"root.schema.json"}]}),
        ] {
            assert!(observe(&request).is_err(), "{request}");
        }
    }

    /// P1B02-B5-UNIT-002: 実登録および実診断を観測。
    #[test]
    fn p1b02_b5_unit_002_real_schema() {
        let output = observe(&json!({"cases":[
            {"schema":"root.schema.json","document":{}},
            {"schema":"root.schema.json","document":serde_json::from_str::<Value>(include_str!("../../../../tests/schema/valid/phase1a/root_minimal.json")).unwrap()},
        ]})).unwrap();
        assert_eq!(output["meta"].as_array().unwrap().len(), 13);
        assert_eq!(output["meta_checks_passed"], 13);
        assert_eq!(output["denied_retrieval_attempts"], 0);
        assert_eq!(output["observations"][0]["valid"], false);
        assert!(
            output["observations"][0]["diagnostics"]
                .as_array()
                .unwrap()
                .iter()
                .any(|item| item == &json!({"path":"","keyword":"required","missing":"asset"}))
        );
        assert_eq!(output["observations"][1]["valid"], true);
    }
}

#[cfg(test)]
mod coverage_tests {
    use super::*;

    /// P1B02-B6-UNIT-005: 実fragmentと複合エラーの子を観測する。
    #[test]
    fn p1b02_b6_unit_005_fragment_and_compound() {
        let base: Value = serde_json::from_str(include_str!(
            "../../../../tests/schema/valid/phase1a/property.json"
        ))
        .unwrap();
        let mut invalid = base.clone();
        invalid["value"] = json!({"type":"Bool","data":"invalid"});
        let result = observe(&json!({"cases":[
            {"schema":"defs.schema.json#/$defs/Property","document":base},
            {"schema":"defs.schema.json#/$defs/Property","document":invalid}
        ]}))
        .unwrap();
        assert_eq!(result["observations"][0]["valid"], true);
        assert_eq!(result["observations"][1]["valid"], false);
        let diagnostics = result["observations"][1]["diagnostics"].as_array().unwrap();
        assert!(
            diagnostics
                .iter()
                .any(|item| item["path"] == "/value" && item["keyword"] == "oneOf")
        );
        assert!(
            diagnostics
                .iter()
                .any(|item| item["path"] == "/value/data" && item["keyword"] == "type")
        );
        for case in [
            json!({"schema":"defs.schema.json#invalid","document":{}}),
            json!({"document":{}}),
        ] {
            assert!(observe(&json!({"cases":[case]})).is_err());
        }
    }
}

#[cfg(test)]
mod boundary_tests {
    use super::*;

    /// P1B02-B6C-UNIT-008: 固定SchemaにないpropertyNamesも実ライブラリ診断で
    /// 補助平坦化関数を検証。ここでの最小Schemaは製品固定登録と独立。
    #[test]
    fn p1b02_b6c_unit_008_property_names_diagnostic() {
        let schema = json!({"$schema":DRAFT,"type":"object","propertyNames":{"pattern":"^good"}});
        let validator = jsonschema::draft202012::options()
            .with_retriever(DenyRetriever::default())
            .build(&schema)
            .unwrap();
        let valid = json!({"goodName":1});
        assert!(validator.is_valid(&valid));
        assert_eq!(validator.iter_errors(&valid).count(), 0);
        let invalid = json!({"wrongName":1});
        assert!(!validator.is_valid(&invalid));
        let mut output = Vec::new();
        for error in validator.iter_errors(&invalid) {
            diagnostic(&error, &mut output);
        }
        assert_eq!(output.len(), 2);
        assert_eq!(output[0], json!({"path":"","keyword":"propertyNames"}));
        assert_eq!(output[1], json!({"path":"","keyword":"pattern"}));
    }
}
