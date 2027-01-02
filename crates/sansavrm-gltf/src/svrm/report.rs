//! 配布 .svrm の前段検査結果と診断。既存 Model 用 ValidatorResult から独立する。

use super::extensions::ExtensionCapability;
use sansavrm_core::DiagnosticSeverity;
use serde::Serialize;

/// 検査段階。配列内の順序もこの定義に従う。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Stage {
    #[serde(rename = "container")]
    Container,
    #[serde(rename = "json")]
    Json,
    #[serde(rename = "gltf_standard")]
    GltfStandard,
    #[serde(rename = "svrm_schema")]
    SvrmSchema,
    #[serde(rename = "semantic/extension_manifest")]
    ExtensionManifest,
    #[serde(rename = "capability")]
    Capability,
    #[serde(rename = "semantic/model")]
    Model,
    #[serde(rename = "semantic/physics")]
    Physics,
}
/// 全段階の順序。
pub const STAGES: [Stage; 8] = [
    Stage::Container,
    Stage::Json,
    Stage::GltfStandard,
    Stage::SvrmSchema,
    Stage::ExtensionManifest,
    Stage::Capability,
    Stage::Model,
    Stage::Physics,
];

/// 段階単位の実行結果。NOT_RUN は検査未実行を示す。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum StageOutcome {
    Pass,
    Fail,
    NotRun,
    Unsupported,
    LimitExceeded,
    Error,
}

/// 前段の集約結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PreflightStatus {
    ReadyForSemantic,
    Invalid,
    Unsupported,
    LimitExceeded,
    Error,
}

/// 完全モデルの検査状態。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum FullModelStatus {
    NotRun,
    Blocked,
}

/// 原本バイト位置・JSON Pointer。Schema位置は別フィールドを使用する。
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct Location {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub byte_offset: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub json_pointer: Option<String>,
}
impl Location {
    /// 元バイト列のオフセットを保持する。
    pub fn byte(offset: usize) -> Self {
        Self {
            byte_offset: Some(offset),
            json_pointer: None,
        }
    }
    /// 元JSON内の位置を保持する。
    pub fn json(path: impl Into<String>) -> Self {
        Self {
            byte_offset: None,
            json_pointer: Some(path.into()),
        }
    }
}

/// リソース制限の設定値と検査時の計測値。
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LimitObservation {
    pub name: &'static str,
    pub ceiling: usize,
    pub measured: usize,
}

/// 前段専用診断。原本位置とSchema位置を分離する。
#[derive(Clone, Debug, Serialize)]
pub struct SvrmReadDiagnostic {
    pub stage: Stage,
    pub code: &'static str,
    pub severity: DiagnosticSeverity,
    pub location: Location,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub schema_path: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rule: Option<&'static str>,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<LimitObservation>,
}
impl SvrmReadDiagnostic {
    /// 指定された段階・位置の診断を作る。
    pub fn new(
        stage: Stage,
        code: &'static str,
        location: Location,
        message: impl Into<String>,
    ) -> Self {
        Self {
            stage,
            code,
            severity: DiagnosticSeverity::Error,
            location,
            schema_path: None,
            rule: None,
            message: message.into(),
            limit: None,
        }
    }
    /// 上限超過の診断を作る。
    pub fn limited(stage: Stage, name: &'static str, ceiling: usize, measured: usize) -> Self {
        let mut d = Self::new(
            stage,
            "READ_RESOURCE_LIMIT",
            Location::default(),
            format!("{name}: {measured} > {ceiling}"),
        );
        d.limit = Some(LimitObservation {
            name,
            ceiling,
            measured,
        });
        d
    }
}
/// 段階ごとの実測と範囲。
#[derive(Clone, Debug, Serialize)]
pub struct StageReport {
    pub stage: Stage,
    pub outcome: StageOutcome,
    pub reason: String,
    pub coverage: Vec<&'static str>,
}

/// 前段検査レポート。検査器が段階と診断の集合を更新する。
#[derive(Clone, Debug, Serialize)]
pub struct SvrmReadReport {
    pub stages: [StageReport; 8],
    pub diagnostics: Vec<SvrmReadDiagnostic>,
    /// 固定対応判定の内訳。未検査時は空。
    pub extension_capabilities: Vec<ExtensionCapability>,
    pub truncated: bool,
    pub preflight_status: PreflightStatus,
    pub full_model_status: FullModelStatus,
    #[serde(skip)]
    max_diagnostics: usize,
    #[serde(skip)]
    issued: usize,
    #[serde(skip)]
    confirmed_invalid: bool,
}
impl SvrmReadReport {
    /// 未実施状態を初期化。打切り診断用に最低1枠を確保する。
    pub(crate) fn new(max_diagnostics: usize) -> Self {
        Self {
            stages: STAGES.map(|stage| StageReport {
                stage,
                outcome: StageOutcome::NotRun,
                reason: "not executed".into(),
                coverage: vec![],
            }),
            diagnostics: vec![],
            extension_capabilities: vec![],
            truncated: false,
            preflight_status: PreflightStatus::Unsupported,
            full_model_status: FullModelStatus::Blocked,
            max_diagnostics: max_diagnostics.max(1),
            issued: 0,
            confirmed_invalid: false,
        }
    }
    /// 段階の結果を参照する。
    pub fn outcome(&self, stage: Stage) -> StageOutcome {
        self.stages[stage as usize].outcome
    }
    /// 成立した検査・対象範囲を記録する。
    pub(crate) fn pass(&mut self, stage: Stage, coverage: Vec<&'static str>) {
        let item = &mut self.stages[stage as usize];
        item.outcome = StageOutcome::Pass;
        item.reason = "checked profile".into();
        item.coverage = coverage;
    }
    /// 問題を記録する。打切り後の入力不正・環境エラーも集約に反映する。
    pub(crate) fn issue(&mut self, outcome: StageOutcome, diagnostic: SvrmReadDiagnostic) {
        let stage = diagnostic.stage;
        let item = &mut self.stages[stage as usize];
        if outcome == StageOutcome::Fail {
            self.confirmed_invalid = true;
        }
        if rank(outcome) > rank(item.outcome) {
            item.outcome = outcome;
            item.reason = diagnostic.message.clone();
        }
        self.issued = self.issued.saturating_add(1);
        if self.diagnostics.len() < self.max_diagnostics {
            self.diagnostics.push(diagnostic);
        } else if !self.truncated {
            self.truncated = true;
            let last = SvrmReadDiagnostic::limited(
                stage,
                "max_diagnostics",
                self.max_diagnostics,
                self.issued,
            );
            self.diagnostics.pop();
            self.diagnostics.push(last);
            if rank(item.outcome) < rank(StageOutcome::LimitExceeded) {
                item.outcome = StageOutcome::LimitExceeded;
            }
        }
    }
    /// 六段階の集約。全段階のPASSでのみREADYになる。
    pub(crate) fn finish(&mut self) {
        let outcomes: Vec<_> = self.stages[..6].iter().map(|s| s.outcome).collect();
        self.preflight_status = aggregate(&outcomes, self.confirmed_invalid, self.truncated);
        self.full_model_status = if self.preflight_status == PreflightStatus::ReadyForSemantic {
            FullModelStatus::NotRun
        } else {
            FullModelStatus::Blocked
        };
    }
}
fn rank(outcome: StageOutcome) -> u8 {
    match outcome {
        StageOutcome::Error => 5,
        StageOutcome::Fail => 4,
        StageOutcome::LimitExceeded => 3,
        StageOutcome::Unsupported => 2,
        StageOutcome::Pass => 1,
        StageOutcome::NotRun => 0,
    }
}
/// ERROR、INVALID、LIMIT_EXCEEDED、UNSUPPORTED、READY の優先順位を適用する。
pub(crate) fn aggregate(
    outcomes: &[StageOutcome],
    confirmed_invalid: bool,
    truncated: bool,
) -> PreflightStatus {
    if outcomes.contains(&StageOutcome::Error) {
        PreflightStatus::Error
    } else if confirmed_invalid || outcomes.contains(&StageOutcome::Fail) {
        PreflightStatus::Invalid
    } else if truncated || outcomes.contains(&StageOutcome::LimitExceeded) {
        PreflightStatus::LimitExceeded
    } else if outcomes
        .iter()
        .all(|outcome| *outcome == StageOutcome::Pass)
    {
        PreflightStatus::ReadyForSemantic
    } else {
        PreflightStatus::Unsupported
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// P1B02-UNIT-010: 診断の打切りと既確認不正の保持。
    #[test]
    fn p1b02_unit_010_truncation() {
        let mut report = SvrmReadReport::new(2);
        for index in 0..3 {
            report.issue(
                StageOutcome::Fail,
                SvrmReadDiagnostic::new(
                    Stage::GltfStandard,
                    "READ_GLTF_INDEX",
                    Location::json(format!("/nodes/{index}/mesh")),
                    "invalid index",
                ),
            );
        }
        report.finish();
        assert_eq!(report.diagnostics.len(), 2);
        assert_eq!(report.diagnostics[0].code, "READ_GLTF_INDEX");
        assert_eq!(report.diagnostics[1].code, "READ_RESOURCE_LIMIT");
        assert!(report.truncated);
        assert_eq!(report.preflight_status, PreflightStatus::Invalid);
        assert_eq!(report.full_model_status, FullModelStatus::Blocked);
        assert_eq!(report.outcome(Stage::GltfStandard), StageOutcome::Fail);
    }

    /// P1B02-UNIT-011: 入力順に依存しない結果優先順位。
    #[test]
    fn p1b02_unit_011_priority() {
        use StageOutcome::*;
        for (input, expected) in [
            ([Unsupported, LimitExceeded], PreflightStatus::LimitExceeded),
            ([Fail, LimitExceeded], PreflightStatus::Invalid),
            ([Fail, Error], PreflightStatus::Error),
            ([Pass, Unsupported], PreflightStatus::Unsupported),
            ([Pass, NotRun], PreflightStatus::Unsupported),
            ([Pass, Pass], PreflightStatus::ReadyForSemantic),
        ] {
            assert_eq!(aggregate(&input, false, false), expected);
            assert_eq!(aggregate(&[input[1], input[0]], false, false), expected);
        }
        assert_eq!(aggregate(&[Pass], true, true), PreflightStatus::Invalid);
        assert_eq!(
            aggregate(&[Pass], false, true),
            PreflightStatus::LimitExceeded
        );
        let mut report = SvrmReadReport::new(2);
        for stage in STAGES[..6].iter().copied() {
            report.pass(stage, vec![]);
        }
        report.finish();
        assert_eq!(report.full_model_status, FullModelStatus::NotRun);
    }
}

#[cfg(test)]
mod boundary_tests {
    use super::*;

    /// P1B02-B6C-UNIT-005: 打切り済みでも追加診断の優先度を集約し、
    /// 既存の打切り証跡を上書きしない。
    #[test]
    fn p1b02_b6c_unit_005_after_truncation() {
        let mut report = SvrmReadReport::new(1);
        for _ in 0..2 {
            let mut diagnostic = SvrmReadDiagnostic::new(
                Stage::Capability,
                "READ_OPTIONAL_EXTENSION_PRESERVED",
                Location::json("/extensionsUsed"),
                "optional",
            );
            diagnostic.severity = DiagnosticSeverity::Info;
            report.issue(StageOutcome::Pass, diagnostic);
        }
        assert!(report.truncated);
        report.finish();
        assert_eq!(report.preflight_status, PreflightStatus::LimitExceeded);
        assert_eq!(report.diagnostics[0].limit.as_ref().unwrap().measured, 2);
        let actual = serde_json::to_value(&report.diagnostics).unwrap();
        for (outcome, stage, code, expected) in [
            (
                StageOutcome::Fail,
                Stage::GltfStandard,
                "READ_GLTF_INDEX",
                PreflightStatus::Invalid,
            ),
            (
                StageOutcome::Error,
                Stage::SvrmSchema,
                "READ_INTERNAL_ERROR",
                PreflightStatus::Error,
            ),
        ] {
            report.issue(
                outcome,
                SvrmReadDiagnostic::new(stage, code, Location::default(), "late diagnostic"),
            );
            report.finish();
            assert_eq!(report.outcome(stage), outcome);
            assert_eq!(report.preflight_status, expected);
            assert_eq!(report.full_model_status, FullModelStatus::Blocked);
            assert_eq!(serde_json::to_value(&report.diagnostics).unwrap(), actual);
        }
    }
}
