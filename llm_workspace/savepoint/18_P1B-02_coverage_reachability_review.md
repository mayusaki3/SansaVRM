[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [カバレッジ](15_P1B-02_coverage_checkpoint.md) > 未到達経路評価

# P1B-02-04-B6-D 未到達経路・計測差異の評価

- WORK / 方針案。基準 [develop 3fd183d](https://github.com/mayusaki3/SansaVRM/commit/3fd183df16069e9131da70cd1eeffcec481ae76f)。[06 要件](06_P1B-02_glb_read_validation.md)、[07 設計](07_P1B-02_glb_read_validation_design.md)、[08 試験](08_P1B-02_glb_read_validation_test_design.md)、[15 B6-A](15_P1B-02_coverage_checkpoint.md)、[16 B6-B](16_P1B-02_boundary_coverage_checkpoint.md)、[17 B6-C](17_P1B-02_remaining_coverage_checkpoint.md) と照合。
- 08 §4 の新規/変更行・分岐100%条件は継続する。本工程では未到達箇所の検査・分類と扱いの候補を作成する。除外、対応プラットフォーム範囲の確定、判定式の変更、製品・試験コードの変更、B6全体の合格宣言は行わない。
- B6-Cの9出力のSHA-256は17記載値すべてと一致。最新HEAD/FETCH_HEAD一致、作業ツリー無差異で開始。Rust 1.101.0、LLVM 23.1.8の保存済みB6-Cプロファイルから追加表示・集計した。今回は新しいテスト実行ではない。

## 1. 固定実装範囲の全未到達箇所

番号はB6-Dのレビュー識別子。位置は基準コミットの行・列。分岐はLLVM exportの同一ソースspanのtrue/false結果。行と分岐結果は独立の指標であり加算して「経路数」としない。

| ID | 位置 | 未到達行 | 未到達分岐結果 | 分類 |
|---|---|---:|---:|---|
| P1B02-B6D-R01 | accessors.rs L34 | 1 | 0 | I: 内部不変条件 |
| P1B02-B6D-R02 | accessors.rs L155 | 1 | 0 | I |
| P1B02-B6D-R03 | accessors.rs L181:33–61 true | 0 | 1 | I |
| P1B02-B6D-R04 | resources.rs L392 | 1 | 0 | I |
| P1B02-B6D-R05 | extensions.rs L381:69–86 false | 0 | 1 | I |
| P1B02-B6D-R06 | contract_probe.rs L154:12–L157:54 false | 0 | 1 | I |
| P1B02-B6D-R07 | svrm_schema/differential.rs L87:47–66 true | 0 | 1 | I |
| P1B02-B6D-R08 | resources.rs L209:8–28 true / L210 | 1 | 1 | D: 固定依存契約 |
| P1B02-B6D-R09 | references.rs L110:29–42 false | 0 | 1 | D |
| P1B02-B6D-R10 | materials.rs L9:26–39 false | 0 | 1 | D |
| P1B02-B6D-R11 | library.rs L60 | 1 | 0 | D |
| P1B02-B6D-R12 | library.rs L64 | 1 | 0 | T: 対象環境依存 |
| P1B02-B6D-R13 | contract_probe.rs L135 | 1 | 0 | T |
| P1B02-B6D-R14 | svrm_schema/differential.rs L87:12–43 true / L88 | 1 | 1 | F: 異常検知 |
| 合計 | | 8 | 8 | |

### 1.1 I: 内部不変条件（3行・4分岐結果）

- R01: `Accessor` の生成は accessor() L67–201。kindとcomponent_sizeはL91–110で限定され、成功時だけ保持。component() L24–35のmatch外は生成契約に反する。製品側に別生成・kind変更の経路なし。未知型はB6-B-UNIT-001で拒否確認済み。
- R02/R04: `resources::resolve()` L411–437は全bufferを成立させてからbuffer_view() L267–307でbuffer index、offset+length checked_add、宣言範囲を検証しviewを構築する。その後imageを解決する。view() L40–43の借用範囲は同じ情報を参照。mod.rs L234–249で同じ文書の解決成功時のみaccessors::check()が呼ばれ、変更なし。両利用側でview indexの範囲も直前に検証。未解決viewを含む内部構造を手作業で捏造することは、入力経路の到達とは別。B6-B-UNIT-001/008/009の型・範囲・画像正常/異常試験と照合。
- R03: buffer_view()で明示strideは4..=252かつ4の倍数に限定。component_sizeは1/2/4、既定strideはcomponent_size×components（1..=4）。よってstride % component_sizeは0。stride < element_sizeは別条件で実到達済み。文書と解決済み資源を組み替えない限り残りの枝は成立しない。
- R05: extensions::check() L362でtruncatedならreturn。manifest(document)はreportを受けず、唯一挟まるreport.pass()はL204–209でstage/outcome/reason/coverageのみ変更。L381における !report.truncated はtrueのみ。
- R06: aggregate_report()はnewからissue()を通してレポートを生成し、finish()で集約。report.issue() L220–238の切り詰め初回にREAD_RESOURCE_LIMITを最後に必ず格納し、以降の発行でもその診断を交換しない。truncated=trueかつ当該診断なしはこの経路では成立しない。B6-C-UNIT-005/006で実打切りと後続発行を照合済み。
- R07: differential::observe()は同じ不変借用Valueをcloneして実validatorのiter_errors/is_validへ渡す。safeなValueと不変借用で入力内容は変更されない。共有のL88はR14でも使用するので、**L88全体をIに分類しない**。ライブラリの規約違反や破損を検知する防御は保持する。

### 1.2 D: 固定依存契約（2行・3分岐結果）

- R08: Cargo.lockのbase64 0.22.1。engine/general_purpose/mod.rsのSTANDARD=PAD、GeneralPurposeConfig::newでRequireCanonical、trailing bits非許容。decode_suffix.rsの末尾pad数とmorsels数の検証、復号出力長計算を照合。長さ4kで成功するcanonical入力はpad数p（0..=2）、出力長3k-pである。空入力も0。resources L185–210のcountと一致する。異常pad/bit/長さはB6B-UNIT-007で拒否。これは固定実装の契約を前提にした防御であり、依存のバグまで数学的に不存在とはしない。
- R09/R10: serde_json 1.0.149のnumber.rs L28–34、L162–199。arbitrary_precisionなしのNumberには有限Floatのみを保持可能、整数からf64への変換も有限。今回はcargo treeにdefault/float_roundtrip/raw_value/stdのみ。実JSON parserのoverflow、有限f64のf32変換overflowは既存番号付き試験で拒否を確認。Value::as_f64()成功時の非有限f64のみ成立しない。
- R11: gltf-json 1.4.1のsrcでError::Unsupportedを発行する製品箇所はroot.rs L155–173の必須拡張のみ。library::required_paths()は原本配列の同一name/indexから同じPath builderを使用、型変換が不成立ならdeserialize分岐で拒否し、成立後のUnsupportedはdeferred()で引き渡す。この固定crate/featureと組合せで別Unsupported pathなし。B2-UNIT-001、B6C-UNIT-001で実Required診断を確認。新しい発行箇所を持つ依存更新時は再評価必須。

### 1.3 T: 対象環境依存（2行・分岐結果0）

- R12: gltf-json 1.4.1 validation.rs L138–147のUSize64::validate()はusize::try_from(u64)失敗でOversizeを発行。64bitではu64全域が表現可能。32bitの単体library検査でu32::MAX超が対象になる。製品readerの前段resources::size()はusize上限で先に拒否するので、library段階単体と製品経路を区別する。
- R13: contract_probe::aggregate_report()のmax_diagnosticsのu64→usize変換。64bitでは失敗しない。32bitではu32::MAX超のprobe入力で変換不成立。
- B6C-UNIT-001/006にusize幅の期待分岐あり。Linux x86_64のRust toolchainにi686-unknown-linux-gnu標準ライブラリは未登録。32bit実行/計測はNOT_RUN。32bitの対応/非対応を明示した先行決定は確認できなかったため、64bitの結果で32bitの合格を宣言しない。コンテンツ形式自体の互換性とは分離する。

### 1.4 F: 異常検知（1行・1分岐結果）

- R14: 同一validatorでもiter_errorsとis_validは別のAPI。現行550件の独立対照と既存単体に矛盾の反例はないが、実装不具合が絶対にない根拠とはしない。R14を単なる到達不能として除外することは推奨しない。
- 検証専用differentialの結果整合判定を局所的に切り出し、二つの実観測結果が矛盾する場合を明示的な試験用入力で確認する候補。正常経路は実観測のままとし、入力値の変更検知も必要なら検査用の正当な別入力の比較として試験する。これは依存ライブラリ自体の障害発生を実測したことにはならない。設計→試験仕様→実装の順序を維持し、今回変更しない。

## 2. LLVM公式値と固定実装範囲の差異

同じ2バイナリ・unit.profdataを使い、llvm-cov showに `-show-line-counts -show-instantiations=false -show-expansions=false` を指定して再表示。前回と同じ最初の `#[cfg(test)]` より前の範囲と、exportの重複span合算で照合した。

| 指標 | 到達/総数 | 到達率 |
|---|---:|---:|
| LLVM公式行 | 4343/4375 | 99.27% |
| LLVM公式分岐 | 463/478 | 96.86% |
| 非instantiation表示の全ソース行 | 4270/4286 | 99.63% |
| 同表示内テスト行 | 1899/1907 | 99.58% |
| 固定実装範囲の行 | 2371/2379 | 99.66% |
| 固定実装範囲の分岐結果 | 430/438 | 98.17% |

公式行未到達32に対し、非instantiation表示の0カウント16（実装8、テスト8）。追加テストの32bit用期待分岐（library 7行、probe 1行）がテスト側未到達8行を占める。公式集計とソース表示の集計単位は異なり、残りの16を新規未到達ソース行とみなさない。
公式分岐未到達15は固定実装8、テストに由来する6（extensionsのassert条件3、library/probe各1、differentialのassert条件1）、mod.rsの通常inspect_stages instantiationのエラー注入分岐1。mod.rs L275は通常のschema_check closureが常にOkを返す一方、別の試験用closureによるErrは実測済み。exportの同一span合算では両側が到達している。公式mod.rsの185/194行に対して非instantiation表示では193/193行。-show-functionsによる通常instantiateのinspect_stagesは89/98行・15/16分岐、異常注入側のinstantiateは76/98行・8/16分岐。固定Schema側のprepare_registryも正常/異常登録・複数closureによるinstantiationが別計測される。各instantiationの全入力が独立して到達したとは主張しない。

### region / function（補助情報、承認済み100%指標は行・分岐）

- LLVM公式region 6054/6187（97.85%、133未到達）、function 302/306（98.69%、4未到達）、instantiation 347/382（90.84%、35未到達）。
- function未到達4はaccessors L155、resources L112・L122・L392のエラーclosure。L112はu32上限確認後のusize変換（32/64bitでは成功）、L122はusize上限確認後のusize変換で成功、残り2件はR02/R04。
- exportの同一コードregion span合算で確認した0カウントは126（固定範囲113、テスト13）。このうち実装側には `?` の早期return部分だけが0の箇所が多数ある。これらは通常の不正入力で到達し得る（例: references::check()の配列型不一致、materials::check()のobject型不一致、contract_probeの入力項目欠落）。当該箇所の行全体は実行されているが、異常の伝搬経路は未試験のものがある。行・分岐の固定範囲100%でも全制御フローを保証しない。実際の異常伝搬を追加確認する候補として別記し、一律に不変条件扱いしない。region 100%を今回の新しい必須条件として追加しない。

## 3. 扱いの方針案（要承認）

I/D/T/Fの集計: I 3行/4分岐、D 2行/3分岐、T 2行/0分岐、F 1行/1分岐。

- A: 従来指標上の100%の厳密維持。任意の環境・依存故障を問わず残存値を全て実測で到達させるまでB6を閉じない。通常の入力経路ではI/Dが成立しないため、内部構造の改竄や製品コードの再設計が必要になり得る。
- B（推奨）: 生の測定値を保存し、対象環境と到達不能条件を明示した根拠付き評価を別に扱う。I/Dの個別証明・実診断の対応テストを確認し、条件が崩れれば再審査。Tは64bitの計測対象外候補とし32bitはNOT_RUNのまま別管理し、対応要求がある場合は実環境で試す。Fは除外せず局所的な検証用整合判定の単体試験案を先に作る。実際に到達可能なregion側の異常伝搬も確認する。除外候補・対象プラットフォームの定義はユーザーの採否確認後に確定し、無条件の100%実測と書かない。
- C: 実装上の不変条件を型や専用構造に置き換え、冗長な防御分岐を削除/統合する設計変更を検討。安全性・障害検知・既存API・契約診断への影響評価を先に実施。カバレッジ数値だけを上げる目的の変更は行わない。

Bを推奨する理由: 100%条件の目的を試験漏れの防止とし、実行可能な処理の未試験を見逃さない一方で、到達不能な防御を壊さない。Fの試験仕様と、I/D/Tの個別扱いをユーザーが承認した後に次工程を確定する。

## 4. 今回の状態

B6-Dの照合・分類完了。B6全体は100%未達、除外0。Windows、CI、Khronos比較、32bit、後段Model/Physics、SVRM-FILE-008は従前の未完了/未着手状態。製品コード、テスト、Schema、正式仕様、データ、依存は無変更。ユーザーはB案を承認。個別扱い・異常検知と伝搬の試験設計は [B6-E-A](19_P1B-02_coverage_completion_design.md) に記録した。個別設計・試験仕様の確認後、テストコード作成・実装・再計測へ進む。

---

[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [カバレッジ](15_P1B-02_coverage_checkpoint.md) > 未到達経路評価
