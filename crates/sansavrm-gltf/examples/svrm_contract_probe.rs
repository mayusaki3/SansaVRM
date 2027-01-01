//! テスト用観測プログラム。期待値を受け取らず、製品APIの戻り値を出力する。
use base64::{Engine as _, engine::general_purpose::STANDARD};
use sansavrm_gltf::svrm::{SvrmReadLimits, SvrmReader};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::{self, Read};

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// inspect 操作を観測。未接続の操作を実測と偽らない。
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut request = String::new();
    io::stdin().read_to_string(&mut request)?;
    let request: Value = serde_json::from_str(&request)?;
    if request["operation"] != "inspect" {
        return Err("operation not connected".into());
    }
    let data = STANDARD.decode(request["data"].as_str().ok_or("missing data")?)?;
    let limits: SvrmReadLimits = serde_json::from_value(request["limits"].clone())?;
    let reader = SvrmReader::new()?;
    let inspection = reader.inspect(&data, &limits);
    let report = inspection.report();
    let mut diagnostics = serde_json::to_value(&report.diagnostics)?;
    for d in diagnostics
        .as_array_mut()
        .ok_or("invalid diagnostic encoding")?
    {
        d["severity"] = json!(
            d["severity"]
                .as_str()
                .ok_or("invalid severity")?
                .to_lowercase()
        );
    }
    let mut stages = serde_json::Map::new();
    for stage in &report.stages {
        let name = serde_json::to_value(stage.stage)?;
        stages.insert(
            name.as_str().ok_or("invalid stage")?.into(),
            serde_json::to_value(stage.outcome)?,
        );
    }
    // APIは外部取得・完全モデル生成の経路を持たない。この値は契約の未実施範囲を示す。
    let mut observation = json!({
        "tool": concat!("sansavrm-gltf/", env!("CARGO_PKG_VERSION")),
        "diagnostics": diagnostics, "external_reads": 0, "full_model_returned": false,
        "preflight_status": report.preflight_status, "full_model_status": report.full_model_status,
        "stages": stages, "truncated": report.truncated, "parsed": inspection.parsed().is_some(),
        "input_after_sha256": digest(&data)
    });
    if let Some(limit) = report.diagnostics.iter().find_map(|d| d.limit.as_ref()) {
        observation["limit_name"] = json!(limit.name);
        observation["limit_value"] = json!(limit.ceiling);
        observation["measured_value"] = json!(limit.measured);
    }
    if let Some(parsed) = inspection.parsed() {
        observation["source_json"] = parsed.document().clone();
        observation["source_sha256"] = json!(digest(parsed.source()));
        observation["bin_bytes"] = json!(parsed.bin_chunk().map_or(0, |b| b.len()));
        observation["chunks"] = json!(parsed.chunks().iter().map(|chunk| json!({
            "type_hex": chunk.tag.iter().map(|byte| format!("{byte:02x}")).collect::<String>(),
            "offset": chunk.offset, "length": chunk.length,
            "sha256": digest(&parsed.source()[chunk.offset..chunk.offset + chunk.length])
        })).collect::<Vec<_>>());
    }
    observation["gate"] = json!(inspection.into_prevalidated().is_ok());
    println!("{}", serde_json::to_string(&observation)?);
    Ok(())
}
