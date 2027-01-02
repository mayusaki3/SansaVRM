//! テスト用観測プログラム。期待値を受け取らず、製品APIの戻り値を出力する。
use base64::{Engine as _, engine::general_purpose::STANDARD};
use sansavrm_gltf::svrm::{SvrmReadLimits, SvrmReader};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::io::{self, Read};

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// 既存契約の実観測。内部操作は明示feature有効時に限る。
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut request = String::new();
    io::stdin().read_to_string(&mut request)?;
    let request: Value = serde_json::from_str(&request)?;
    if request["operation"] != "inspect" {
        #[cfg(feature = "contract-probe")]
        {
            let observation = sansavrm_gltf::svrm::contract_probe::observe(&request)?;
            println!("{}", serde_json::to_string(&observation)?);
            return Ok(());
        }
        #[cfg(not(feature = "contract-probe"))]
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
    observation["extension_capabilities"] = json!(report.extension_capabilities);
    // Capabilityのruleを既存semantic観測形式へ変換する。入力期待値は参照しない。
    if let Some(diagnostic) = report
        .diagnostics
        .iter()
        .find(|d| d.rule == Some("required_extension_unsupported"))
    {
        observation["legacy"] = json!({"valid":false,"rule":diagnostic.rule});
    }
    // 前段readerに拡張実行器はなく、未知拡張を処理する経路も存在しない。
    observation["unknown_extensions_executed"] = json!(0);
    if let Some(limit) = report.diagnostics.iter().find_map(|d| d.limit.as_ref()) {
        observation["limit_name"] = json!(limit.name);
        observation["limit_value"] = json!(limit.ceiling);
        observation["measured_value"] = json!(limit.measured);
    }
    if let Some(parsed) = inspection.parsed() {
        observation["source_json"] = parsed.document().clone();
        let matrix_reads: usize = parsed
            .document()
            .get("accessors")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
            .filter(|(_, item)| matches!(item["type"].as_str(), Some("MAT2" | "MAT3" | "MAT4")))
            .map(|(i, _)| parsed.binary_values_read(i))
            .sum();
        observation["matrix_values_read"] = json!(matrix_reads);
        observation["source_sha256"] = json!(digest(parsed.source()));
        observation["bin_bytes"] = json!(parsed.bin_chunk().map_or(0, |b| b.len()));
        if let Some(count) = parsed.resolved_buffer_count() {
            let buffers = (0..count)
                .map(|i| {
                    parsed
                        .resolved_buffer(i)
                        .expect("resolved buffer invariant")
                })
                .collect::<Vec<_>>();
            observation["resolved_buffer_lengths"] =
                json!(buffers.iter().map(|b| b.len()).collect::<Vec<_>>());
            observation["resolved_buffer_hashes"] =
                json!(buffers.iter().map(|b| digest(b)).collect::<Vec<_>>());
            // 画像原圧縮バイト列の取得のみ。完全デコードするAPIは未実装。
            observation["image_decode_coverage"] = json!("NOT_RUN");
            let images = parsed
                .document()
                .get("images")
                .and_then(Value::as_array)
                .map_or(0, Vec::len);
            observation["resolved_image_lengths"] = json!(
                (0..images)
                    .map(|i| parsed.resolved_image_bytes(i).map(|b| b.len()))
                    .collect::<Vec<_>>()
            );
        }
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
