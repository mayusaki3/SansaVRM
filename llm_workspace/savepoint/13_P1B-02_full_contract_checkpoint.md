[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [詳細設計](07_P1B-02_glb_read_validation_design.md) > 全契約接続

# P1B-02-04-B4 全契約接続

- 区分: WORK。基準 develop [c3da48c](https://github.com/mayusaki3/SansaVRM/commit/c3da48cd5d6cb4a623476efb23c95d8fadbace30)。
- 承認済み [テスト設計](08_P1B-02_glb_read_validation_test_design.md)、[前工程](12_P1B-02_extension_capability_checkpoint.md) の残り20件。期待値・テスト入力は変更しない。
- JSON限定のmetadataは実Schemaと生参照・階層・拡張一覧／対応判定を用い、従来rule・位置を観測する。GLB・完全Model・物理の検査合格を示さない。
- 内部単体操作は既存製品内の実処理に接続し、変更Schema登録・異常注入を開発検証専用の明示featureに限定する。通常の公開初期化・読取APIには注入操作を追加しない。
- 診断数制限、優先順位、ライブラリ診断分類およびSchema段階での内部異常は、実処理の診断とゲートを観測する。期待値・ケースIDを渡さない。

## テスト仕様

| 番号 | 対象・期待 |
|---|---|
| P1B02-META-001〜006 | JSON限定の既存階層・拡張一覧・対応判定、Schema独立合否 |
| P1B02-UNIT-001〜009 | 正本13件と試験用変異の実登録、読取器生成の成否、外部取得禁止 |
| P1B02-UNIT-010〜013 | 実診断集約・優先順位・ライブラリ診断の厳密な引渡し |
| P1B02-UNIT-014 | 実読取フローのSchema段階で内部ERROR、後段NOT_RUN、ゲート閉鎖 |
| P1B02-B4-UNIT-001 | プローブ操作名・入力誤りを合格としない |
| P1B02-B4-UNIT-002 | 正常なGLBで通常読取と異常注入を区別し、原本を変更しない |

全138件の二度観測と照合、通常featureなし・検証featureありのRust workspace回帰を確認する。カバレッジ・Windows等の完了条件は後続。

## 実測結果（2027-01-02）

Linux x86_64、Rust/Cargo 1.101.0、Python 3.12.16。以下は実行したコマンド。

```sh
cargo build -p sansavrm-gltf --example svrm_contract_probe --features contract-probe --locked
python tests/validator/p1b02_runner.py --probe target/debug/examples/svrm_contract_probe
cargo test --workspace --locked
cargo test --workspace --features sansavrm-gltf/contract-probe --locked
```

| 対象 | 結果 |
|---|---|
| GLB / JSON / glTF / Schema / EXTENSION / LIMIT | 23/23、12/12、55/55、8/8、10/10、10/10 PASS |
| メタデータ / 内部単体 | 6/6、14/14 PASS |
| 全契約（各ケース二度観測） | 138/138 PASS、FAIL 0、ERROR 0、NOT_RUN 0 |
| 通常featureのRust workspace | 196/196 PASS |
| 検証featureのRust workspace | 198/198 PASS |

- UNIT-001: 実固定13Schema登録、meta合格13、未解決ref 0、取得拒否要求0。UNIT-002〜009: 全件reader生成なし、ERROR、取得拒否要求0。登録処理内に外部取得をするretrieverは存在しない。
- UNIT-010: 診断数2、打切りあり、既確認入力違反により全体INVALID。UNIT-011〜013: 実集約・ライブラリ分類結果が期待と一致。UNIT-014: 正常Floor原本でSchema段階の内部ERRORを注入、後段4段階NOT_RUN、ゲート閉、完全Model BLOCKED。
- META-001〜006: 既存のrule・診断位置・Schema合否を保持した。実GLB検査0件（JSON限定）、前段ゲート・完全Model生成なし。JSON限定処理は製品のGLB読取完了判定に用いない。
- 検証専用操作の受付と変更Schemaの登録APIは `contract-probe` feature有効時のみに存在。正常読取と異常注入は同じ段階処理・結果集約を用いる。固定Schemaの取得要求は拒否retriever内で実計数した。外部読取0と完全Modelなしは該当実行経路が存在しないことによる。
- 既存138件の入力・期待、既存Schema、正式仕様、コンテンツ、Cargo.lock、CI定義は無変更。既存50ケースの分類も維持。

## 残件・次工程

P1B-02-04-B4の実契約接続を完了。P1B-02全体は未完了。

- 次: Schema全550件とメタ13件のPython/Rust独立対照（B5候補）。
- 読取・Schemaの行/分岐カバレッジ100%の実証。今回新規カバレッジ測定は未実施（前回B3の行88.57%は今回の数値ではない）。
- Windowsでの全契約実行、CI接続、依存セキュリティ・ライセンス、glTF比較器照合とB2境界条件の確認。
- 上記を満たすまでP1B-03の論理Model構築およびP1B-04の物理意味検査を開始しない。
- SansaXR実デモ、SansaSurface、その他の追加要求は別工程のまま。

---

[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [詳細設計](07_P1B-02_glb_read_validation_design.md) > 全契約接続
