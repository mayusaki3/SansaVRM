[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [詳細設計](07_P1B-02_glb_read_validation_design.md) > 読取器実装チェックポイント

# P1B-02-04-B1 読取器実装チェックポイント

- 区分: WORK、実装途中。P1B-02-04 の完了・製品利用可否の承認ではない。
- 2027-01-02、基準 [develop a2e08cc](https://github.com/mayusaki3/SansaVRM/commit/a2e08cc3932a46ff719181b574516393c34a1a5d)。
- 前回の未コミット作業コピーは実行環境整理で消失したため、承認済み設計・テストから復元し、検証済み範囲を先に保存する。

## 実装範囲

- sansavrm-gltf::svrm: GLB 2.0ヘッダーとchunk境界・順序・長さ、原本範囲、UTF-8、JSON構文・重複キー・有限数値・ルート・深さ・要素予算、段階別結果、診断上限、後段へのゲートを追加。
- sansavrm-validator::svrm_schema: 正本13 Schemaの固定登録、Draft 2020-12メタ検査・参照解決・コンパイル、登録外取得拒否、root Schema検証を追加。依存はjsonschema 0.68.0、default-features=false。Cargo.lock はCargoで解決。
- 原本を変更せず、未知chunkを含む範囲・元JSON・BIN実体を保持。完全Modelを返さない。既存API・Schema・正式仕様には変更を加えない。
- 設計の報告型は現時点では読取器内のreportモジュールに置いた。ゲートやreport更新の内部可視性を維持するための実装上の配置であり、確定した公開配置の変更ではない。
- serdeの再帰制限より前での検査のため、max_json_depth > 96、および診断枠0の設定はERRORとして拒否する。既定値は詳細設計どおり。
- 標準glTF検査はasset.versionの独立診断のみ。全標準検査が未接続であることをUNSUPPORTEDとして示し、必ずゲートを閉じる。拡張一覧・対応判定・BIN解決・意味検証は未接続。

## 既存テストとの接続

テスト用exampleは製品の戻り値から観測JSONを作成し、期待結果を受け取らない。現在はinspectのみ実装。外部取得・完全Model生成は製品APIに経路がなく、観測では0/false。取得試行の独立計数は後続のテストで補う。

P1B02-UNIT-001〜009の試験変異と集約器 UNIT-010〜011 をRust側テストで評価した。全契約ランナーでのこれらの単体ケース観測接続は未実施。登録外URIの取得拒否の直接試験 P1B02-B1-UNIT-001 を追加。

```sh
cargo test --workspace --locked
cargo build -p sansavrm-gltf --example svrm_contract_probe --locked
python tests/validator/p1b02_b1_verify.py target/debug/examples/svrm_contract_probe
```

Linux x86_64、rustc/cargo 1.101.0、Python 3.12.16 で実測。

| 範囲 | 結果 |
|---|---|
| P1B02-GLB-010〜023 | 14/14 PASS |
| P1B02-JSON-002〜012 | 11/11 PASS |
| P1B02-LIMIT-001〜005 | 5/5 PASS |
| 上記3群の完全契約 | 30 PASS / 108 NOT_RUN / 0 FAIL |
| 残りのGLB部分契約（原本・初期2段階・指定Schema判定・ゲート閉鎖、二度観測の一致） | 88/88 PASS（全契約としてはNOT_RUN） |
| 上記88件のSchema実測 | PASS 80、FAIL 8（期待された構造異常） |
| Workspace Rustテスト | 181/181 PASS |
| Rust新規読取・Schemaモジュール（単体＋契約観測の合算、LLVM行） | 627/664 行（94.43%）、分岐未計測。単体100%未達、工程完了不可 |

LLVM coverageは `RUSTFLAGS="-C instrument-coverage"` でテスト2crateとprobeをビルドし、同じ入力を実行、llvm-profdataで集約してllvm-cov reportを取得。container.rs 89/89、json.rs 151/161、mod.rs 115/131、report.rs 166/171、svrm_schema.rs 106/112行。これは単体テストだけのカバレッジではない。

## 残工程

標準glTF検査の型変換・診断分類・参照・BIN/data URI・数値検証、拡張manifest/capability、テスト全操作接続、Schema全550件およびメタ13件の独立対照、依存ライセンス・セキュリティとWindows CI確認、単体行・分岐カバレッジ100%実測。従来の138件を変更せず全件接続する。正式仕様化は保留のまま。SansaXRデモの実利用検証およびSansaSurface格納要求は別工程とする。

---

[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [詳細設計](07_P1B-02_glb_read_validation_design.md) > 読取器実装チェックポイント
