//! 配布 .svrm バイト列の前段検査。従来の import_gltf と独立する。
mod accessors;
mod container;
#[cfg(feature = "contract-probe")]
#[doc(hidden)]
pub mod contract_probe;
mod extensions;
mod json;
mod library;
mod materials;
mod references;
mod report;
mod resources;

pub use extensions::{
    ExtensionCapability, ExtensionPreflight, ExtensionSemanticReadiness, ExtensionStructure,
};
pub use report::*;
pub use sansavrm_validator::svrm_schema::SvrmInitError;
use sansavrm_validator::svrm_schema::SvrmSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// 呼出しごとに設定できる検査予算。形式固有限界は変更しない。
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SvrmReadLimits {
    pub max_file_bytes: usize,
    pub max_json_bytes: usize,
    pub max_json_depth: usize,
    pub max_json_entries: usize,
    pub max_chunks: usize,
    pub max_decoded_data_uri_bytes: usize,
    pub max_binary_values_checked: usize,
    pub max_diagnostics: usize,
}
impl Default for SvrmReadLimits {
    fn default() -> Self {
        Self {
            max_file_bytes: 256 * 1024 * 1024,
            max_json_bytes: 32 * 1024 * 1024,
            max_json_depth: 64,
            max_json_entries: 1_000_000,
            max_chunks: 1024,
            max_decoded_data_uri_bytes: 128 * 1024 * 1024,
            max_binary_values_checked: 32_000_000,
            max_diagnostics: 256,
        }
    }
}

/// GLB chunk の原本 payload 範囲。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Chunk {
    pub tag: [u8; 4],
    pub offset: usize,
    pub length: usize,
}

/// コンテナとJSONが成立した原本。完全モデルではない。
#[derive(Debug)]
pub struct ParsedSvrm<'a> {
    source: &'a [u8],
    document: Value,
    chunks: Vec<Chunk>,
    resources: Option<resources::Resources<'a>>,
    binary_reads: Vec<usize>,
}
impl<'a> ParsedSvrm<'a> {
    /// 入力と同一のバイト列。
    pub fn source(&self) -> &'a [u8] {
        self.source
    }
    /// 変更していないJSON。
    pub fn document(&self) -> &Value {
        &self.document
    }
    /// 未知chunkを含む元の順序と範囲。
    pub fn chunks(&self) -> &[Chunk] {
        &self.chunks
    }
    /// 埋込資源検査が成立した場合のみ、宣言範囲内のバッファを返す。
    pub fn resolved_buffer(&self, index: usize) -> Option<&[u8]> {
        self.resources.as_ref()?.buffer(index)
    }
    /// 検査済みに限り、画像の原圧縮バイト列を返す。画像デコード済みではない。
    pub fn resolved_image_bytes(&self, index: usize) -> Option<&[u8]> {
        self.resources.as_ref()?.image(index)
    }
    /// 各accessorで実際に走査した成分数。未走査は0。
    pub fn binary_values_read(&self, index: usize) -> usize {
        self.binary_reads.get(index).copied().unwrap_or(0)
    }
    /// 解決済みbuffer数。資源検査未成立ならNone。
    pub fn resolved_buffer_count(&self) -> Option<usize> {
        Some(self.resources.as_ref()?.buffers.len())
    }
    /// paddingを含むBIN chunk。解決済みbufferとは区別する。
    pub fn bin_chunk(&self) -> Option<&'a [u8]> {
        self.chunks
            .iter()
            .find(|chunk| &chunk.tag == b"BIN\0")
            .map(|chunk| &self.source[chunk.offset..chunk.offset + chunk.length])
    }
}

/// 前段を実施した結果。ゲート判定にのみ使用する。
#[derive(Debug)]
pub struct SvrmInspection<'a> {
    report: SvrmReadReport,
    parsed: Option<ParsedSvrm<'a>>,
}
impl<'a> SvrmInspection<'a> {
    /// 各段階の検査結果。
    pub fn report(&self) -> &SvrmReadReport {
        &self.report
    }
    /// 構造取得が成功した場合の原本。
    pub fn parsed(&self) -> Option<&ParsedSvrm<'a>> {
        self.parsed.as_ref()
    }
    /// 六段階の全検査が成立した場合のみ、後段用の型へ変換する。
    pub fn into_prevalidated(self) -> Result<PrevalidatedSvrm<'a>, SvrmReadReport> {
        match (self.report.preflight_status, self.parsed) {
            (PreflightStatus::ReadyForSemantic, Some(parsed)) => Ok(PrevalidatedSvrm { parsed }),
            _ => Err(self.report),
        }
    }
}

/// 後段の論理モデル構築に渡せる原本。公開の生成手段を持たない。
#[derive(Debug)]
pub struct PrevalidatedSvrm<'a> {
    parsed: ParsedSvrm<'a>,
}
impl<'a> PrevalidatedSvrm<'a> {
    /// 前段検査済みの原本。
    pub fn parsed(&self) -> &ParsedSvrm<'a> {
        &self.parsed
    }
}

/// 固定 Schema を再利用する .svrm 前段検査器。
pub struct SvrmReader {
    schema: SvrmSchema,
}
impl SvrmReader {
    /// Schema初期化エラーは入力不正と区別する。
    pub fn new() -> Result<Self, SvrmInitError> {
        Ok(Self {
            schema: SvrmSchema::new()?,
        })
    }

    /// 供給された原本だけを検査し、正規化・ファイル読取・完全モデル生成をしない。
    ///
    /// 先行profileの六段階がPASSの場合のみ後段ゲートが成立する。
    pub fn inspect<'a>(&self, input: &'a [u8], limits: &SvrmReadLimits) -> SvrmInspection<'a> {
        self.inspect_with_schema_check(input, limits, |document, report| {
            self.check_schema(document, report);
            Ok(())
        })
    }

    /// 共通読取経路。Schema段階の内部異常を診断へ変換し、後段を実行しない。
    fn inspect_with_schema_check<'a>(
        &self,
        input: &'a [u8],
        limits: &SvrmReadLimits,
        schema_check: impl FnOnce(&Value, &mut SvrmReadReport) -> Result<(), String>,
    ) -> SvrmInspection<'a> {
        let mut report = SvrmReadReport::new(limits.max_diagnostics);
        let parsed = self.inspect_stages(input, limits, &mut report, schema_check);
        report.finish();
        SvrmInspection { report, parsed }
    }

    fn inspect_stages<'a>(
        &self,
        input: &'a [u8],
        limits: &SvrmReadLimits,
        report: &mut SvrmReadReport,
        schema_check: impl FnOnce(&Value, &mut SvrmReadReport) -> Result<(), String>,
    ) -> Option<ParsedSvrm<'a>> {
        // serde の既定再帰制限より手前で予算超過を検出する。
        if limits.max_json_depth > 96 || limits.max_diagnostics == 0 {
            report.issue(
                StageOutcome::Error,
                SvrmReadDiagnostic::new(
                    Stage::Container,
                    "READ_INTERNAL_ERROR",
                    Location::default(),
                    "invalid read limits",
                ),
            );
            return None;
        }
        let chunks = match container::chunks(input, limits) {
            Ok(value) => value,
            Err((outcome, diagnostic)) => {
                report.issue(outcome, diagnostic);
                return None;
            }
        };
        report.pass(
            Stage::Container,
            vec!["header", "chunk_range", "chunk_order"],
        );
        let first = &chunks[0];
        let document = match json::parse(&input[first.offset..first.offset + first.length], limits)
        {
            Ok(value) => value,
            Err((outcome, diagnostic)) => {
                report.issue(outcome, diagnostic);
                return None;
            }
        };
        report.pass(
            Stage::Json,
            vec!["utf8", "syntax", "duplicate_key", "root", "budget"],
        );

        for result in [
            references::version(&document),
            references::check(&document),
            materials::check(&document),
        ] {
            if let Err((outcome, diagnostic)) = result {
                report.issue(outcome, diagnostic);
            }
        }
        let bin = chunks
            .iter()
            .find(|chunk| &chunk.tag == b"BIN\0")
            .map(|chunk| &input[chunk.offset..chunk.offset + chunk.length]);
        let resources = match resources::resolve(&document, bin, limits) {
            Ok(resources) => Some(resources),
            Err((outcome, diagnostic)) => {
                report.issue(outcome, diagnostic);
                None
            }
        };
        let mut binary_reads = Vec::new();
        if let Some(resolved) = &resources {
            if let Err((outcome, diagnostic)) =
                accessors::check(&document, resolved, limits, &mut binary_reads)
            {
                report.issue(outcome, diagnostic);
            }
        }
        // 生参照検査を通過していない入力ではlibraryのindex変換・hookを呼ばない。
        if report.outcome(Stage::GltfStandard) == StageOutcome::NotRun {
            library::check(&document, report);
        }
        if report.outcome(Stage::GltfStandard) == StageOutcome::NotRun {
            // 静的先行profileについてのみPASS。拡張・完全画像decodeは別検査。
            report.pass(
                Stage::GltfStandard,
                vec![
                    "asset_version",
                    "raw_references",
                    "node_hierarchy",
                    "transforms",
                    "embedded_resources",
                    "image_signature",
                    "accessor_ranges",
                    "binary_finite",
                    "primitive_values",
                    "material_values",
                    "gltf_json_validate",
                ],
            );
        }
        // 標準検査の結果と独立し元JSONを固定Schemaで検証。
        if let Err(message) = schema_check(&document, report) {
            report.issue(
                StageOutcome::Error,
                SvrmReadDiagnostic::new(
                    Stage::SvrmSchema,
                    "READ_INTERNAL_ERROR",
                    Location::default(),
                    message,
                ),
            );
        }
        extensions::check(&document, report);
        Some(ParsedSvrm {
            source: input,
            document,
            chunks,
            resources,
            binary_reads,
        })
    }

    /// 元JSONの固定Schema検査。診断予算を超えた場合は打切る。
    fn check_schema(&self, document: &Value, report: &mut SvrmReadReport) {
        let mut errors = self.schema.issues(document);
        if let Some(first_error) = errors.next() {
            for issue in std::iter::once(first_error).chain(errors) {
                let code = if issue.instance_path == "/extensions/SansaVRM_model/format_version" {
                    "READ_SVRM_VERSION"
                } else {
                    "READ_SVRM_SCHEMA"
                };
                let mut diagnostic = SvrmReadDiagnostic::new(
                    Stage::SvrmSchema,
                    code,
                    Location::json(issue.instance_path),
                    issue.message,
                );
                diagnostic.schema_path = Some(issue.schema_path);
                report.issue(StageOutcome::Fail, diagnostic);
                if report.truncated {
                    break;
                }
            }
        } else {
            report.pass(Stage::SvrmSchema, vec!["fixed_draft2020_12_root"]);
        }
    }
}

#[cfg(test)]
mod tests;
