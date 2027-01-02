[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [詳細設計](07_P1B-02_glb_read_validation_design.md) > 拡張・対応判定

# P1B-02-04-B3 拡張一覧・Capability検査

- 区分: WORK。基準 develop [2e97f13](https://github.com/mayusaki3/SansaVRM/commit/2e97f138acdc2421560f5164165b7ee0f405335f)。
- 承認済み要件・詳細設計 §3・§6.2・§7、既存138契約を適用する。正式仕様、Schema、既存期待値を変更しない。
- 元JSON上の規定されたglTF objectのみを走査する。extras、未知拡張payload、source_rawは不透明なまま保持する。拡張名は完全一致。
- 既知SansaVRMの必須拡張のroot payload不足は一覧不正。宣言型の未知拡張にroot payloadを一律要求しない。
- 固定対応表により認識、root Schemaの構造確認、前段対応、意味検査待ちを独立して記録する。未知/未対応の必須はUNSUPPORTED、任意で標準の先行profileが成立しているものは原本保持・情報診断とする。既知root拡張のnested使用の意味は推測しない。
- Schema合格後に一覧を確認し、Capabilityは一覧と標準先行profileがともにPASSの場合に検査する。前段六段階がPASSの場合のみ非公開生成条件を持つPrevalidatedSvrmを返す。完全Model生成・意味検査・許諾判定は実施しない。

## 単体テスト仕様

既存 P1B02-EXTENSION-001〜010 および P1B02-GLB-001/002 を全契約ランナーへ接続する。既存期待値は不変。次の番号付き単体試験を追加する。

| 番号 | 対象・期待 |
|---|---|
| P1B02-B3-UNIT-001 | rootおよび各規定glTF objectのextensionsの収集、extras・未知拡張内部の無視 |
| P1B02-B3-UNIT-002 | 未列挙・required-not-used・既知必須payload不足、宣言型未知拡張の区別 |
| P1B02-B3-UNIT-003 | 固定対応表全11既知名、未知名、optional/required、root有無・nested使用の区別 |
| P1B02-B3-UNIT-004 | 必須未対応診断/旧rule、任意のInfo、診断予算超過時のゲート閉鎖 |
| P1B02-B3-UNIT-005 | 既存GLB118ケースの直接接続・原本・ゲート確認（B2-UNIT-009の継続） |

## 実装と実測結果（2027-01-02）

- `extensions.rs`: 規定objectへの固定経路、拡張名一覧とroot payload確認、固定11名の対応表を実装。既知rootのSchema確認とnestedの有無も別々に記録する。
- `SvrmReadReport.extension_capabilities`: name/required/recognized/root_payload/nested_payload/structure/preflight/semantic_readinessを返す。PENDING_MODEL・PENDING_PHYSICSは後工程待ちであり意味検査合格ではない。
- 一覧異常・必須未対応・任意保持のrule/diagnosticを接続。任意保持はInfo、必須未対応はUNSUPPORTED、診断上限超過はゲート不可。
- 既知root拡張に同名nested payloadがある場合、root Schemaのみではその意味・安全性を確認できないため、必須なら未対応、任意なら保持と判定する（先行profileの保守的な実装判断。正式仕様値ではない）。
- 外部取得・未知拡張の実行・完全Model生成の経路は読取器に存在しない。probeは未実行数0を観測形式で返す。取得/実行試行の独立計数は別途残件。

実行環境: Linux x86_64、Rust/Cargo 1.101.0、Python 3.12.16。

```sh
cargo test --workspace --locked
cargo build -p sansavrm-gltf --example svrm_contract_probe --locked
python tests/validator/p1b02_b3_verify.py target/debug/examples/svrm_contract_probe
```

| 対象 | 結果 |
|---|---|
| GLB / JSON / glTF / Schema / EXTENSION / LIMIT | 23/23、12/12、55/55、8/8、10/10、10/10 PASS |
| 契約138件（全inspect 118件、同一の期待・二度観測） | 118 PASS、20 NOT_RUN、0 FAIL |
| READY_FOR_SEMANTIC | 24件（ゲート開、完全ModelはNOT_RUN） |
| INVALID / LIMIT_EXCEEDED / UNSUPPORTED | 82 / 7 / 5件、全件ゲート閉 |
| Rust workspace | 196/196 PASS（B3追加4テスト、B2-UNIT-009を118件へ拡張） |
| 拡張検査モジュール LLVM行 | 489/489（100%）、region 635/637（99.69%） |
| 読取・Schema関連11ファイル LLVM行 | 2371/2677（88.57%）、分岐未計測 |

LLVM行は `RUSTFLAGS="-C instrument-coverage"` で2crateのlib testを実行し、llvm-profdataとllvm-covで計測。専用テストファイルtests.rsは集計から除外。Rust単体カバレッジ100%は全体として未達。分岐・Windows CIも未実証。

## 実コンテンツ先行検証

| ファイル | 前段6段階 | ゲート | 完全Model |
|---|---|---|---|
| examples/sansaxr/demo1/floor.svrm | 全PASS | READY_FOR_SEMANTIC | NOT_RUN |
| examples/sansaxr/demo1/cube.svrm | 全PASS | READY_FOR_SEMANTIC | NOT_RUN |

両ファイルの原本SHA-256・JSON・chunk範囲は既存契約で一致。model/modules/slots/geometry/rightsは前段SUPPORTED、意味検査は PENDING_MODEL。EXTENSION-010のphysicsは前段SUPPORTED、PENDING_PHYSICS。EXTENSION-005の未知必須はUNSUPPORTED、旧semantic ruleを保持。EXTENSION-007の未知任意はInfoと原本保持で前段通過。

## 残件と次工程

- P1B-02-04-B4: metadata6件および内部単体14件のプローブ操作接続（既存13単体ケースはRust直接テスト済み、UNIT-014の内部異常注入は未接続）。全138件の契約ランナー合格を確認。
- Schema全550件・メタ13件のPythonとの独立対照、単体行・分岐カバレッジ100%、Windows検証、依存セキュリティ・ライセンス、B2で記録した境界条件・暫定quaternion許容差の比較器照合。
- P1B-02の完了判定は上記の残件を完了するまで行わない。P1B-03の論理Model構築・P1B-04の物理意味検査はまだ開始しない。
- SansaXR実機統合、SansaSurface格納要求、その他追加要求は別工程として保持。既存のFloor/Cube自体、正式仕様、Schema、既存期待値は無変更。

---

[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [詳細設計](07_P1B-02_glb_read_validation_design.md) > 拡張・対応判定
