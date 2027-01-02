//! gltf-jsonの型・参照検査を補助として使用。原本JSONの検査が成立した後にのみ実行。
use super::{Location, Stage, StageOutcome, SvrmReadDiagnostic, SvrmReadReport};
use gltf_json::{
    Path, Root,
    validation::{Error, Validate},
};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeSet;

/// 元JSONから必須拡張の厳密なPath候補を求める。任意のprefix一致は禁止。
pub(super) fn required_paths(document: &Value) -> BTreeSet<String> {
    document
        .get("extensionsRequired")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
        .filter_map(|(i, name)| {
            name.as_str().map(|name| {
                Path::new()
                    .field("extensionsRequired")
                    .index(i)
                    .value_str(name)
                    .0
            })
        })
        .collect()
}

/// 必須拡張のUnsupportedのみ後段の対応判定へ引き渡す。
pub(super) fn deferred(paths: &BTreeSet<String>, path: &Path, error: Error) -> bool {
    error == Error::Unsupported && paths.contains(path.as_str())
}

/// 原本を正規化せず型へ変換し、Validateを実行する。
pub(super) fn check(document: &Value, report: &mut SvrmReadReport) {
    let root = match Root::deserialize(document) {
        Ok(root) => root,
        Err(error) => {
            report.issue(
                StageOutcome::Fail,
                SvrmReadDiagnostic::new(
                    Stage::GltfStandard,
                    "READ_GLTF_STRUCTURE",
                    Location::default(),
                    format!("gltf-json deserialize: {error}"),
                ),
            );
            return;
        }
    };
    let paths = required_paths(document);
    root.validate(&root, Path::new, &mut |where_, error| {
        let path = where_();
        if deferred(&paths, &path, error) {
            return;
        }
        let (outcome, code) = match error {
            Error::Unsupported => (StageOutcome::Unsupported, "READ_PROFILE_UNSUPPORTED"),
            Error::IndexOutOfBounds => (StageOutcome::Fail, "READ_GLTF_INDEX"),
            Error::Missing => (StageOutcome::Fail, "READ_GLTF_STRUCTURE"),
            Error::Invalid => (StageOutcome::Fail, "READ_GLTF_VALUE"),
            Error::Oversize => (StageOutcome::Fail, "READ_BUFFER_RANGE"),
        };
        // Library独自PathはJSON Pointerに偽変換せず、補足メッセージで保持。
        report.issue(
            outcome,
            SvrmReadDiagnostic::new(
                Stage::GltfStandard,
                code,
                Location::default(),
                format!("gltf-json {error:?}: {path}"),
            ),
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// P1B02-UNIT-012: 同一の未対応診断でも、必須拡張だけを引き継ぐ。
    #[test]
    fn p1b02_unit_012_required_unsupported() {
        let paths = required_paths(&json!({"extensionsRequired":["SansaVRM_model"]}));
        let correct = Path::new()
            .field("extensionsRequired")
            .index(0)
            .value_str("SansaVRM_model");
        let other = Path::new()
            .field("textures")
            .index(0)
            .field("extensions")
            .value_str("OTHER");
        assert!(deferred(&paths, &correct, Error::Unsupported));
        assert!(!deferred(&paths, &other, Error::Unsupported));
        assert!(!deferred(
            &paths,
            &Path::new()
                .field("extensionsRequired")
                .index(1)
                .value_str("SansaVRM_model"),
            Error::Unsupported
        ));
    }

    /// P1B02-UNIT-013: 同じ必須拡張のPathでも、Invalidは除外しない。
    #[test]
    fn p1b02_unit_013_invalid_not_deferred() {
        let paths = required_paths(&json!({"extensionsRequired":["SansaVRM_model"]}));
        let path = Path::new()
            .field("extensionsRequired")
            .index(0)
            .value_str("SansaVRM_model");
        assert!(!deferred(&paths, &path, Error::Invalid));
    }

    /// P1B02-B2-UNIT-001: 実Rootで実際に生成されたrequired診断を確認。
    #[test]
    fn p1b02_b2_unit_001_library_actual_required() {
        let original = json!({"asset":{"version":"2.0"}, "extensionsRequired":["SansaVRM_model"],
            "extensionsUsed":["SansaVRM_model"]});
        let root = Root::deserialize(&original).unwrap();
        let mut actual = Vec::new();
        root.validate(&root, Path::new, &mut |p, e| actual.push((p(), e)));
        assert_eq!(
            actual,
            vec![(
                Path::new()
                    .field("extensionsRequired")
                    .index(0)
                    .value_str("SansaVRM_model"),
                Error::Unsupported
            )]
        );
        let mut report = SvrmReadReport::new(8);
        check(&original, &mut report);
        assert!(report.diagnostics.is_empty());
    }
}

#[cfg(test)]
mod boundary_tests {
    use super::*;
    use serde_json::json;

    /// P1B02-B6C-UNIT-001: 実デシリアライズと実Validate診断の変換。
    /// 先行参照検査とは別の段階単体。全体のglTF合格を意味しない。
    #[test]
    fn p1b02_b6c_unit_001_library_diagnostics() {
        for (document, code, message) in [
            (
                json!({"asset":false}),
                "READ_GLTF_STRUCTURE",
                "gltf-json deserialize:",
            ),
            (
                json!({"asset":{"version":"2.0"},"cameras":[{"type":"perspective"}]}),
                "READ_GLTF_STRUCTURE",
                "gltf-json Missing: cameras[0]",
            ),
            (
                json!({"asset":{"version":"2.0"},"cameras":[{"type":"unknown",
                "perspective":{"yfov":1,"znear":0.1}}]}),
                "READ_GLTF_VALUE",
                "gltf-json Invalid: cameras[0]",
            ),
            (
                json!({"asset":{"version":"2.0"},"scene":1,"scenes":[{"nodes":[]}]}),
                "READ_GLTF_INDEX",
                "gltf-json IndexOutOfBounds: scene",
            ),
        ] {
            let before = document.clone();
            let mut report = SvrmReadReport::new(8);
            check(&document, &mut report);
            assert_eq!(document, before);
            assert_eq!(report.outcome(Stage::GltfStandard), StageOutcome::Fail);
            assert_eq!(
                report.diagnostics.len(),
                1,
                "{document}: {:?}",
                report.diagnostics
            );
            let d = &report.diagnostics[0];
            assert_eq!((d.stage, d.code), (Stage::GltfStandard, code));
            assert!(d.message.starts_with(message), "{d:?}");
            assert_eq!(d.location, Location::default());
        }
        // 必須未知拡張だけを引き渡す。同時発生した実Missingは保持する。
        let document = json!({"asset":{"version":"2.0"},
            "extensionsRequired":["TEST_unknown"],"extensionsUsed":["TEST_unknown"],
            "cameras":[{"type":"orthographic"}]});
        let mut report = SvrmReadReport::new(8);
        check(&document, &mut report);
        assert_eq!(report.diagnostics.len(), 1);
        assert_eq!(report.diagnostics[0].code, "READ_GLTF_STRUCTURE");
        assert!(
            report.diagnostics[0]
                .message
                .starts_with("gltf-json Missing: cameras[0]")
        );
        // USize64の実検査。64bitではu64値が表現可能、32bitではOversize。
        let document = json!({"asset":{"version":"2.0"},"buffers":[{"byteLength":u64::MAX}]});
        let mut report = SvrmReadReport::new(8);
        check(&document, &mut report);
        if usize::try_from(u64::MAX).is_ok() {
            assert!(report.diagnostics.is_empty());
            assert_eq!(report.outcome(Stage::GltfStandard), StageOutcome::NotRun);
        } else {
            assert_eq!(report.diagnostics.len(), 1);
            assert_eq!(report.diagnostics[0].code, "READ_BUFFER_RANGE");
            assert!(
                report.diagnostics[0]
                    .message
                    .starts_with("gltf-json Oversize: buffers[0]")
            );
            assert_eq!(report.outcome(Stage::GltfStandard), StageOutcome::Fail);
        }
    }
}
