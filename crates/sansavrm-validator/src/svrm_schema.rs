//! 配布 .svrm の固定 Schema 検証器。外部リソース取得を許可しない。
use jsonschema::{Registry, Retrieve, Uri, ValidationOptions, Validator};
use serde_json::Value;
use std::{
    collections::BTreeMap,
    error::Error,
    fmt,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
};

const BASE: &str = "https://sansavrm.local/schema/sansavrm/v1/";
const DRAFT: &str = "https://json-schema.org/draft/2020-12/schema";
const SOURCES: [(&str, &str); 13] = [
    (
        "root.schema.json",
        include_str!("../../../schemas/root.schema.json"),
    ),
    (
        "defs.schema.json",
        include_str!("../../../schemas/defs.schema.json"),
    ),
    (
        "model.schema.json",
        include_str!("../../../schemas/model.schema.json"),
    ),
    (
        "modules.schema.json",
        include_str!("../../../schemas/modules.schema.json"),
    ),
    (
        "slots.schema.json",
        include_str!("../../../schemas/slots.schema.json"),
    ),
    (
        "states.schema.json",
        include_str!("../../../schemas/states.schema.json"),
    ),
    (
        "rights.schema.json",
        include_str!("../../../schemas/rights.schema.json"),
    ),
    (
        "revenue.schema.json",
        include_str!("../../../schemas/revenue.schema.json"),
    ),
    (
        "compatibility.schema.json",
        include_str!("../../../schemas/compatibility.schema.json"),
    ),
    (
        "diagnostics.schema.json",
        include_str!("../../../schemas/diagnostics.schema.json"),
    ),
    (
        "extension-layer.schema.json",
        include_str!("../../../schemas/extension-layer.schema.json"),
    ),
    (
        "geometry.schema.json",
        include_str!("../../../schemas/geometry.schema.json"),
    ),
    (
        "physics.schema.json",
        include_str!("../../../schemas/physics.schema.json"),
    ),
];

/// 登録外参照の要求数だけを計測し、取得は常に拒否する。
#[derive(Clone, Default)]
struct DenyRetriever(Arc<AtomicUsize>);
impl Retrieve for DenyRetriever {
    fn retrieve(&self, uri: &Uri<String>) -> Result<Value, Box<dyn Error + Send + Sync>> {
        self.0.fetch_add(1, Ordering::Relaxed);
        Err(format!("unregistered schema URI: {uri}").into())
    }
}

/// 正本の欠落、メタ検査、参照解決などの初期化異常。
#[derive(Debug)]
pub struct SvrmInitError(String);
impl fmt::Display for SvrmInitError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl Error for SvrmInitError {}
fn init_error(error: impl fmt::Display) -> SvrmInitError {
    SvrmInitError(error.to_string())
}

/// インスタンスと Schema の位置を分けた構造不一致。
#[derive(Debug)]
pub struct SchemaIssue {
    pub instance_path: String,
    pub schema_path: String,
    pub message: String,
}

/// 正本13種を固定登録して再利用する構造検証器。
pub struct SvrmSchema {
    root: Validator,
}

fn check_refs(value: &Value, schemas: &BTreeMap<&str, Value>) -> Result<(), SvrmInitError> {
    match value {
        Value::Object(object) => {
            if let Some(reference) = object.get("$ref").and_then(Value::as_str) {
                let target = reference.split('#').next().unwrap_or("");
                if !target.is_empty()
                    && !schemas.contains_key(target.strip_prefix(BASE).unwrap_or(target))
                {
                    return Err(init_error(format!("unregistered reference: {reference}")));
                }
            }
            for value in object.values() {
                check_refs(value, schemas)?;
            }
        }
        Value::Array(values) => {
            for value in values {
                check_refs(value, schemas)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// 組込み正本のJSONをパースする。ファイル読取は行わない。
fn fixed_sources() -> Result<BTreeMap<&'static str, Value>, SvrmInitError> {
    SOURCES
        .iter()
        .map(|(name, source)| {
            serde_json::from_str(source)
                .map(|value| (*name, value))
                .map_err(init_error)
        })
        .collect()
}

/// 固定inventory、識別子、Draft、meta、登録外参照を検査し、オフライン登録する。
fn prepare_registry<'a>(
    schemas: &'a BTreeMap<&str, Value>,
    retriever: &DenyRetriever,
    mut meta_passed: impl FnMut(),
) -> Result<Registry<'a>, SvrmInitError> {
    if schemas.len() != SOURCES.len() {
        return Err(init_error("incorrect schema inventory"));
    }
    for (name, _) in SOURCES {
        let schema = schemas
            .get(name)
            .ok_or_else(|| init_error(format!("missing schema: {name}")))?;
        if schema.get("$id").and_then(Value::as_str) != Some(format!("{BASE}{name}").as_str())
            || schema.get("$schema").and_then(Value::as_str) != Some(DRAFT)
        {
            return Err(init_error(format!("incorrect schema identity: {name}")));
        }
        jsonschema::draft202012::meta::validate(schema).map_err(init_error)?;
        meta_passed();
        check_refs(schema, schemas)?;
    }
    Registry::new()
        .retriever(retriever.clone())
        .extend(
            schemas
                .iter()
                .map(|(name, value)| (format!("{BASE}{name}"), value)),
        )
        .map_err(init_error)?
        .prepare()
        .map_err(init_error)
}

/// 本番と検証用で同じDraft・format方針・禁止retrieverを使用する。
fn fixed_options<'a>(
    registry: &'a Registry<'a>,
    retriever: &DenyRetriever,
) -> ValidationOptions<'a> {
    jsonschema::draft202012::options()
        .should_validate_formats(false)
        .with_registry(registry)
        .with_retriever(retriever.clone())
}

/// root以外も含め全登録Schemaをコンパイルし、成功した型を観測側へ渡す。
fn compile_all(
    schemas: &BTreeMap<&str, Value>,
    options: &ValidationOptions<'_>,
    mut compiled: impl FnMut(&str, Validator),
) -> Result<(), SvrmInitError> {
    for (name, schema) in schemas {
        compiled(name, options.build(schema).map_err(init_error)?);
    }
    Ok(())
}

#[cfg(feature = "contract-probe")]
#[doc(hidden)]
pub mod differential;

impl SvrmSchema {
    /// 正本をパースし固定の Draft 2020-12 レジストリを初期化する。
    pub fn new() -> Result<Self, SvrmInitError> {
        Self::compile(&fixed_sources()?)
    }

    fn compile(schemas: &BTreeMap<&str, Value>) -> Result<Self, SvrmInitError> {
        Self::compile_observed(schemas, &DenyRetriever::default(), || {})
    }

    /// 固定登録の実処理。meta検査と全Schemaコンパイルは検証専用経路でも共用。
    fn compile_observed(
        schemas: &BTreeMap<&str, Value>,
        retriever: &DenyRetriever,
        meta_passed: impl FnMut(),
    ) -> Result<Self, SvrmInitError> {
        let registry = prepare_registry(schemas, retriever, meta_passed)?;
        let options = fixed_options(&registry, retriever);
        compile_all(schemas, &options, |_, _| {})?;
        Ok(Self {
            root: options
                .build(&schemas["root.schema.json"])
                .map_err(init_error)?,
        })
    }

    /// 検証専用: 試験入力のSchema群を実登録し、meta合格数と取得拒否要求数を返す。
    /// 通常ビルドでは利用できない。外部取得は許可しない。
    #[cfg(feature = "contract-probe")]
    #[doc(hidden)]
    pub fn contract_initialize(
        schemas: &serde_json::Map<String, Value>,
    ) -> (Result<Self, SvrmInitError>, usize, usize) {
        let sources = schemas
            .iter()
            .map(|(name, value)| (name.as_str(), value.clone()))
            .collect();
        let retriever = DenyRetriever::default();
        let mut meta_checks = 0;
        let result = Self::compile_observed(&sources, &retriever, || meta_checks += 1);
        (result, meta_checks, retriever.0.load(Ordering::Relaxed))
    }

    /// 元 JSON を変更せず構造診断を列挙する。
    pub fn issues<'a>(&'a self, document: &'a Value) -> impl Iterator<Item = SchemaIssue> + 'a {
        self.root.iter_errors(document).map(|error| SchemaIssue {
            instance_path: error.instance_path().to_string(),
            schema_path: error.schema_path().to_string(),
            message: error.to_string(),
        })
    }
    /// 完全モデル用 root Schema の構造合否。
    pub fn is_valid(&self, document: &Value) -> bool {
        self.root.is_valid(document)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// P1B02-UNIT-001〜009: 正本と試験用変異。製品の公開初期化経路は不変。
    #[test]
    fn p1b02_unit_001_to_009_fixed_registry() {
        let original: BTreeMap<_, Value> = SOURCES
            .iter()
            .map(|(name, text)| (*name, serde_json::from_str(text).unwrap()))
            .collect();
        let cases: Value =
            serde_json::from_str(include_str!("../../../tests/validator/p1b02/unit.json")).unwrap();
        for case in cases["cases"].as_array().unwrap().iter().take(9) {
            let id = case["id"].as_str().unwrap();
            let mut schemas = original.clone();
            let mutation = &case["input"]["setup"]["mutation"];
            if !mutation.is_null() {
                let name = mutation["name"].as_str().unwrap();
                if mutation["op"] == "remove_schema" {
                    schemas.remove(name).unwrap();
                } else {
                    let path = mutation["path"].as_str().unwrap();
                    let (parent, key) = path.rsplit_once('/').unwrap();
                    let object = schemas
                        .get_mut(name)
                        .unwrap()
                        .pointer_mut(parent)
                        .unwrap()
                        .as_object_mut()
                        .unwrap();
                    object.insert(key.to_owned(), mutation["value"].clone());
                }
            }
            let result = SvrmSchema::compile(&schemas);
            assert_eq!(result.is_ok(), id == "P1B02-UNIT-001", "{id}");
            if let Err(error) = result {
                assert!(!error.to_string().is_empty(), "{id}");
            }
        }
    }

    /// P1B02-B1-UNIT-001: 登録外URIの取得要求をネットワークアクセスなしで拒否。
    #[test]
    fn p1b02_b1_unit_001_retriever_denies() {
        let uri = Uri::parse("https://example.invalid/schema.json".to_string()).unwrap();
        let retriever = DenyRetriever::default();
        assert!(retriever.retrieve(&uri).is_err());
        assert_eq!(retriever.0.load(Ordering::Relaxed), 1);
    }
}

#[cfg(test)]
mod boundary_tests {
    use super::*;

    /// P1B02-B6C-UNIT-007: 同数でも固定名が不足した試験用複製を拒否。
    #[test]
    fn p1b02_b6c_unit_007_inventory_identity() {
        let mut sources = fixed_sources().unwrap();
        let removed = sources.remove("defs.schema.json").unwrap();
        sources.insert("replacement.schema.json", removed);
        assert_eq!(sources.len(), SOURCES.len());
        let retriever = DenyRetriever::default();
        let mut meta = 0;
        let result = prepare_registry(&sources, &retriever, || meta += 1);
        let error = result.err().expect("same count is not the fixed inventory");
        assert_eq!(error.to_string(), "missing schema: defs.schema.json");
        assert_eq!(meta, 1);
        assert_eq!(retriever.0.load(Ordering::Relaxed), 0);
    }
}
