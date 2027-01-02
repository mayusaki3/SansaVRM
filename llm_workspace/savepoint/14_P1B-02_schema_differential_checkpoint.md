[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [詳細設計](07_P1B-02_glb_read_validation_design.md) > Schema独立対照

# P1B-02-04-B5 Schema独立対照

- 区分: WORK。基準 develop [4b7622d](https://github.com/mayusaki3/SansaVRM/commit/4b7622dc230ea7782e06bd662599c854eadd99dd)。
- 承認済み [テスト設計](08_P1B-02_glb_read_validation_test_design.md) §5.2、[前工程](13_P1B-02_full_contract_checkpoint.md) の残件を実施。現行Schema、550ケースのID・対象・入力・期待は変更しない。
- 既存Pythonランナーの入力生成を共通にして、独立したPython Draft202012ValidatorとRust固定登録の検証器を比較する。Rust検証機能は本番と同じ固定13Schema・ローカル登録・取得拒否・Draft2020-12設定を使い、対象のSchema/fragmentとJSONのみを受け取る。期待値・ケースIDは渡さない。
- meta検証はファイルごとの実検査・登録・参照コンパイル成立を記録し、Pythonの13件と照合する。構造判定は正常129、異常421件。異常は期待するインスタンス位置、keyword、指定時の欠落プロパティ名も照合。複合エラーの子を探索し、診断順序・メッセージの異なりは失敗条件としないが、正規化診断集合の差は記録する。
- 合格条件: 両独立検証器で既存期待に一致し、合否差0、実行不能0、入力改変なし、登録外取得要求0。元Schema・ID・期待を変更して合格にしない。診断集合差があれば個別評価・記録し、未解決差は残件とする。

## テスト仕様

| 番号 | 対象・期待 |
|---|---|
| SCHEMA-META-001〜013 | 正本13ファイルのmeta・参照解決・初期化が両方成立 |
| SCHEMA-P1A-001〜550 | 同一変異済みJSONとSchema/fragmentに対する合否・既存診断条件一致 |
| P1B02-B5-UNIT-001 | 不明なSchema/fragmentと不正リクエストは実行異常を返す |
| P1B02-B5-UNIT-002 | 実固定登録の正常/異常、keyword・欠落名を実診断から取得 |
| P1B02-B5-HAR-001 | 期待合否・path・keyword・missingの照合。異なる条件は失敗 |
| P1B02-B5-HAR-002 | 診断集合の順序非依存・差異検出、重複除去 |
| P1B02-B5-HAR-003 | 結果件数・形式・妥当性不一致を実行不能または失敗として検出 |

回帰: 既存Pythonランナー、138契約、Rust workspace通常・検証feature。コードカバレッジ100%の実証は別工程で行う。

## 実装・実測結果（2027-01-02）

固定Schemaの読み込み、meta・参照検査、オフライン登録、Draft設定、全Schemaのコンパイルを共有関数に分離した。製品の `SvrmSchema::new` と検証featureの双方で使用する。既存製品API・判定・拒否retrieverの役割は変更しない。検証専用Rustプローブは正本を組み込んで使用し、各対象Validatorとローカルfragmentを同じ登録からコンパイルする。Python側は既存ランナーのケース生成・元期待検査と独立ライブラリの実診断を使用する。

Linux x86_64、Rust/Cargo 1.101.0、Rust jsonschema 0.68.0（Cargo.lock）、Python 3.12.16、Python jsonschema 4.26.0、referencing 0.37.0。

```sh
cargo build -p sansavrm-validator --example svrm_schema_differential_probe --features contract-probe --locked
python tests/schema/p1b02_schema_differential.py --probe target/debug/examples/svrm_schema_differential_probe
python tests/schema/phase1a_runner.py
python -m unittest discover -s tests/schema -p 'test*.py'
cargo test --workspace --locked
cargo test --workspace --features sansavrm-gltf/contract-probe --locked
cargo build -p sansavrm-gltf --example svrm_contract_probe --features contract-probe --locked
python tests/validator/p1b02_runner.py --probe target/debug/examples/svrm_contract_probe
python -m unittest discover -s tests/validator -p test_p1b02_runner.py
python tests/validator/test_demo1_svrm.py
```

| 対象 | Python | Rust | 差異 |
|---|---:|---:|---:|
| root | 47/47 | 47/47 | 0 |
| model | 80/80 | 80/80 | 0 |
| modules | 40/40 | 40/40 | 0 |
| slots | 54/54 | 54/54 | 0 |
| rights | 65/65 | 65/65 | 0 |
| geometry | 56/56 | 56/56 | 0 |
| physics | 159/159 | 159/159 | 0 |
| defs Property fragment | 49/49 | 49/49 | 0 |
| **構造テスト合計** | **550/550** | **550/550** | **0** |
| meta・登録・参照 | 13/13 | 13/13 | 0 |

- 正常129件・異常421件ともに双方で期待と一致。421件の期待診断条件（位置・keyword・必要時欠落名）も一致。平坦化した正規化診断集合についても550件中差異0。診断の文章・順序・Schema内部パス自体の同一性を保証するものではない。
- Rustのmeta合格13、全13ファイルの参照コンパイル成立を観測。登録外取得要求0。入力改変0。テスト期待値・IDはRustプローブへ渡さない。
- 実行ログはJSON Lines形式でID、対象、入力SHA-256、両判定、差分、環境・版を出力する。563件の結果は再実行コマンドから取得可能。

| 回帰対象 | 実測結果 |
|---|---|
| Python元Schemaランナー | 550/550・meta13/13 PASS |
| Python Schemaランナー単体（新規HAR3含む） | 13/13 PASS |
| Python既存契約ランナー単体 | 10/10 PASS |
| Rust通常workspace | 196/196 PASS |
| Rust検証featureありworkspace（B5追加単体2含む） | 200/200 PASS |
| 全138契約（二度観測） | 138/138 PASS |
| Floor/Cube原本検査 | 26/26 PASS、SVRM-FILE-008 NOT_RUN |

- 正式仕様、Schema、テストデータ・期待、先行コンテンツ、Cargo.lock、CI設定を変更していない。検証機能付きの補助APIは通常ビルドに含めない。
- B5で追加したテスト補助コードの行/分岐計測は未実施。カバレッジ100%とは扱わない。

## 残件・次工程

P1B-02-04-B5完了。P1B-02全体は未完了。

- 次は B6（候補）: Rust読取器・固定Schemaおよび新規テスト補助のカバレッジ対象と未到達の確認、行/分岐100%へ向けた番号付き追加試験の設計・検証。Python新規補助のカバレッジも測定する。
- Windows全契約・独立対照実行とCI接続、依存セキュリティ・ライセンス、Khronos glTF比較器照合、既知境界条件の確認が残る。
- P1B-03論理Model構築、P1B-04物理意味検査、SansaXR実環境、SansaSurface等の追加要求は未着手・別工程を維持。

---

[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [詳細設計](07_P1B-02_glb_read_validation_design.md) > Schema独立対照
