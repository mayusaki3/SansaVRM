[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [カバレッジ](15_P1B-02_coverage_checkpoint.md) > 残存単体試験

# P1B-02-04-B6-C 残存単体試験

- WORK。基準 [develop 4ad3b46](https://github.com/mayusaki3/SansaVRM/commit/4ad3b4608f6d17f10632fcd5d4d293ef45272a64)。[要件06](06_P1B-02_glb_read_validation.md) R02、R05〜R11、[設計07](07_P1B-02_glb_read_validation_design.md)、[試験08](08_P1B-02_glb_read_validation_test_design.md)、[B6-B](16_P1B-02_boundary_coverage_checkpoint.md) に基づく。
- 未到達のlibrary/json/materials/extensions/report/contract_probe/固定Schema/differentialを照合する。各段階単体の試験境界を明示する。製品実装・正式仕様・Schema・既存契約入力と期待値・先行コンテンツは不変。
- 実ライブラリ観測と単体trait入口での試験を区別する。公開読取経路の成立しない内部状態・レポート手動改竄・固定Schemaの差し替えで防御分岐を強制到達させない。実際の依存ライブラリ入力を使う。到達困難な箇所は根拠を記録し、除外・分母変更を行わない。

## 追加テスト仕様（実装前）

| 番号 | 対象・期待 |
|---|---|
| P1B02-B6C-UNIT-001 | gltf-jsonのdeserialize失敗、実Missing/Invalid/IndexOutOfBounds、必須Unsupportedの厳密引渡し、アーキテクチャに応じたUSize64境界。ライブラリ段階単体で、原本不変・診断code/段階/独自Path保持 |
| P1B02-B6C-UNIT-002 | JSON実パーサの値・数値overflow、UTF8/escape漏れ・重複・予算境界。Visitorの独立Serde入口（所有文字列/option None/不適合型/非有限値）はtraitの単体契約として検査し、配布JSONでの到達とは区別する |
| P1B02-B6C-UNIT-003 | PBR factor/有限f32範囲、texCoord上限、emissiveTexture、sampler列挙の境界、型異常 |
| P1B02-B6C-UNIT-004 | 拡張空名・payload、前段診断打切り済み時のmanifest/capability未実行、正常任意拡張との区別 |
| P1B02-B6C-UNIT-005 | 診断容量1の打切り後に不正・内部異常が発生しても集約へ反映し、打切り診断を保持する |
| P1B02-B6C-UNIT-006 | 契約集約器の診断上限のusize範囲と打切り後の証拠保持。通常64bitと32bit等での期待を明示する |
| P1B02-B6C-UNIT-007 | 固定Schema inventoryの総数が一致しても必要名欠落を拒否する（試験用複製） |
| P1B02-B6C-UNIT-008 | 実jsonschemaのPropertyNames診断の平坦化、正常ケース。固定Schemaには当keywordがないため独立の最小テスト用Schemaで補助関数を単体検査し、製品登録には混入させない |

回帰: Rust通常・featureあり、全138契約、Schema独立550/meta13、Floor/Cube原本。カバレッジはB6-A/Bと同一計測・固定範囲を維持する。


## 実装・回帰結果（2027-01-02）

当該8件を試験専用 `#[cfg(test)]` モジュールに追加。Linux x86_64、Rust/Cargo 1.101.0、LLVM 23.1.8、B6-A/Bと同じ固定実装範囲・手順で再測定した。最初のlibrary試験でindex異常を与えるsceneに必須のnodes配列を省略していたため、期待値を変更せず試験入力を修正し、実IndexOutOfBoundsの報告を確認した。

| 対象 | 結果 |
|---|---:|
| B6-C追加単体 | 8/8 PASS |
| 通常Rust Workspace | 213/213 PASS、警告0 |
| 検証featureありRust Workspace | 222/222 PASS、警告0 |
| 実138契約 | 138/138 PASS |
| Schema独立対照・meta | 550/550・13/13 PASS、合否・診断集合差異0、登録外取得要求0 |
| Floor/Cube原本 | 26/26 PASS、SVRM-FILE-008 NOT_RUN |

STAGE単体検査の範囲を明記する。Library IndexOutOfBoundsは参照検査と独立して実ライブラリへ入力したもの。JSON Visitorの非有限値・所有文字列・optional None・bytes入口はserde value deserializerで試験したもので、配布GLBのJSONパーサで到達したとの主張ではない。PropertyNamesは製品固定Schemaに存在せず、独立ローカルSchemaの実診断で正規化補助を試験。32bit向け期待条件は単体内に明記したが、今回の環境では64bit側のみ実行した。

### カバレッジ

| 指標 | B6-B後 | B6-C後 |
|---|---:|---:|
| LLVM公式ファイル行（同一ファイル内テスト含む） | 4009/4072 (98.45%) | 4343/4375 (99.27%) |
| LLVM公式ファイル分岐（同一ファイル内テスト含む） | 452/472 (95.76%) | 463/478 (96.86%) |
| 固定実装範囲の行（補助集計） | 2332/2379 (98.02%) | 2371/2379 (99.66%) |
| 固定実装範囲の分岐結果（補助集計） | 423/438 (96.58%) | 430/438 (98.17%) |

| 対象 | 行 | 分岐結果 |
|---|---:|---:|
| library | 54/56 | 4/4 |
| json | 156/156 | 12/12 |
| materials | 98/98 | 27/28 |
| extensions | 237/237 | 41/42 |
| report | 129/129 | 24/24 |
| contract_probe | 188/189 | 25/26 |
| svrm_schema | 119/119 | 12/12 |
| differential | 70/71 | 12/14 |

実装固定範囲の追加到達39行・7分岐結果、残り8行・8分岐結果。LLVM公式集計の分母は同一ファイル内の追加試験も含む。100%は未達。補助集計上の100%を他指標の100%に読み替えない。

### 固定実装範囲の全未到達経路（B6-Dへ）

| モジュール | 位置・実装行 | 根拠候補・確認状態 |
|---|---|---|
| accessors | 行34、155、分岐181 | B6-B記録のcomponentType・解決済みview・stride不変条件 |
| resources | 行210、392、分岐209 | B6-B記録のcanonical base64、解決済みview |
| references / materials | references分岐110、materials分岐9 | serde_json 1.0系のNumberは有限値のみ。今回のcargo featureはdefault/float_roundtrip/raw_value/std（arbitrary_precisionなし）。Number::from_f64は非有限値を拒否。f32 overflowの枝は到達済み。 |
| library | 行60、64 | gltf-json 1.4.1の実Unsupported発行はroot.extensions_requiredのpath、同じPathを元JSONから構築して引渡す。USize64::validateはusize変換失敗時のみOversize、64bitではu64全域を表現可能。32bit経路は未実行。 |
| contract_probe | 行135、分岐154〜157 | max_diagnosticsのu64→usize変換失敗は64bitでは成立しない。集約器はtruncated設定時にREAD_RESOURCE_LIMITを必ず保持し、その後の診断も証跡を変更しない。 |
| extensions | 分岐381 | 先行ifによりtruncateなしの場合のみ到達し、その後manifestはreportに触れず、passはtruncatedを変更しない。 |
| differential | 行88、分岐87の2条件 | 実同一validatorのiter_errorsとis_validの矛盾検出、および不変借用Valueの事前複製との比較。依存の不具合検知と不変条件であり、通常入力から成立する反例は今回の550件および単体に未発見。 |

依存の検証では固定Cargo.lockに対応するローカルの実crateソース（gltf-jsonのroot.rs/validation.rs、serde_jsonのnumber.rs、base64のengine/general_purpose/mod.rs）を参照した。正規入力で到達困難との候補であり、未到達だからといって削除・除外・100%達成判定は行わない。残るLLVM region/function等、同一ソース差異、依存・対象アーキテクチャの条件の確認は次工程。

### 計測・回帰証跡

B6-Aの手順で生成した今回のローカル出力のSHA-256（内容を再検証するための照合値。出力本体はこのコミットに含めない）。

| ローカル出力名 | SHA-256 |
|---|---|
| unit.txt | `e9be709bd96c5d7c5663117d3df03dc3ef38952bf765caa9d2ebd0e4717e6247` |
| unit.json | `c9a94169e3b202697024a0eb2df9ed4e51c1c2b171986968bb0cc903dade71a8` |
| show.txt | `da22dec7b8db7e1811d4252ab969c51c83adc8ac75ebd87667c8df4ce04af615` |
| unit.log | `c213ff78d2b8788e82bb74f12c285ca49b8dbae75c2260787468f8987c207d2a` |
| default-test.log | `8e2007457b81693d12c4f56e997e16836804c669bb4d5fc52222132a000ee7fc` |
| feature-test.log | `e861ae6f24e41e27f02c51d8767affbe4aa33adb400264c29bba32ea2495d28f` |
| contract.log | `dbbe131dc4d47205cdd05df97ca907f2b45a730e7f13b35831695dd6a12cbff6` |
| schema.log | `0e0c90af4c3da63a26c4bb75ce7877eac0e129c76bb762c79b6c2b5693d05499` |
| content.log | `dea58afde0fd68dab9dc2b55441d3c7d9266df6ee5cc9e409f0c6a9a07c116fa` |

## 次工程

B6-Cは実行可能な境界試験の追加および再測定を完了。B6全体の条件は未完了。B6-Dで残る8行/8分岐結果と、公式LLVM集計で残る対象を、到達可能、対象環境依存、実装不変条件、依存契約・破損検知、計測上の差異に分類する。ユーザーが100%条件との扱いを承認する前に除外・製品変更・最終完了判定をしない。Windows、CI、Khronos比較、後段Model/Physicsは未完了。

---

[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [カバレッジ](15_P1B-02_coverage_checkpoint.md) > 残存単体試験
