[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [P1B-02 要件](06_P1B-02_glb_read_validation.md) > [詳細設計](07_P1B-02_glb_read_validation_design.md) > GLB 読取・検証 テスト設計

# P1B-02-03 GLB 読取・前段検証 テスト仕様案

- 日付: 2026-12-31
- 区分: WORK（テスト仕様案・入力データ・差分案）。正式仕様への反映、製品に対するテスト実施は未了。
- 参照基準: [develop 7b45ea7](https://github.com/mayusaki3/SansaVRM/commit/7b45ea74a1158bbc7fdbc1081c3620da30b4bac0)。承認済み [要件 R01〜R11](06_P1B-02_glb_read_validation.md)、[詳細設計](07_P1B-02_glb_read_validation_design.md) に基づく。
- 目的: 床・キューブを含む静的モデルの共通 .svrm 読取を早期に利用可能にするため、安全な前段読取の検査を成立させる。完全 Model・実描画・物理・出力・権利判断の試験ではない。
- 状態: テスト仕様・入力データ承認済み（2026-12-31）。[P1B-02-04-A 契約ランナー](09_P1B-02_contract_runner.md) で138件の準備と未接続時のNOT_RUNを確認。

## 1. テスト対象と区分

| 区分 | 番号範囲（共通接頭辞 P1B02-） | 件数 | 主な観点 |
|---|---|---:|---|
| GLB | GLB-001〜023 | 23 | 実 Floor/Cube、BINなし、未知chunk、padding 0〜3、header/chunk異常 |
| JSON | JSON-001〜012 | 12 | UTF-8、構文、root、重複キー、有限数、末尾空白 |
| glTF | GLTF-001〜055 | 55 | 内包Data URI、実PNG、標準階層・参照・型・範囲、補完検査、プロファイル外 |
| Schema | SCHEMA-001〜008 | 8 | 形式バージョン、必須payload、型、完全 .svrm 制約 |
| 拡張 | EXTENSION-001〜010 | 10 | Used/Required、局所/未知任意の保持、必須機能の対応判定 |
| 制限 | LIMIT-001〜010 | 10 | 上限未満/一致/超過、段階と診断、外部取得なし |
| メタデータ回帰 | META-001〜006 | 6 | VALIDATOR-P1A-012〜017 の既存期待 |
| 内部単体 | UNIT-001〜014 | 14 | Schema固定初期化、取得拒否、集約・診断打切り、ライブラリ診断分類、内部障害 |
| 合計 | | 138 | GLB 118件＋メタデータ6件＋単体14件 |

GLB 結合ケース118件の予定結果は READY_FOR_SEMANTIC 24、INVALID 82、UNSUPPORTED 5、LIMIT_EXCEEDED 7。内部 ERROR は UNIT で検査する。すべて期待値であり製品の実行結果ではない。

## 2. ケース・具体入力の正本

[tests/validator/p1b02/](../../tests/validator/p1b02/) の各 JSON をケース定義と入力の組として管理する。既存の tests/validator/phase1a_cases.json、Schema 550件、先行コンテンツを置き換えない。本 WORK 内の ID を正式 HLDocS 識別子と同一視しない。

| データファイル | 番号 |
|---|---|
| [glb.json](../../tests/validator/p1b02/glb.json) | GLB-001〜023 |
| [json.json](../../tests/validator/p1b02/json.json) | JSON-001〜012 |
| [gltf_01.json](../../tests/validator/p1b02/gltf_01.json) | GLTF-001〜008 |
| [gltf_02.json](../../tests/validator/p1b02/gltf_02.json) | GLTF-009〜016 |
| [gltf_03.json](../../tests/validator/p1b02/gltf_03.json) | GLTF-017〜024 |
| [gltf_04.json](../../tests/validator/p1b02/gltf_04.json) | GLTF-025〜032 |
| [gltf_05.json](../../tests/validator/p1b02/gltf_05.json) | GLTF-033〜040 |
| [gltf_06.json](../../tests/validator/p1b02/gltf_06.json) | GLTF-041〜048 |
| [gltf_07.json](../../tests/validator/p1b02/gltf_07.json) | GLTF-049〜055 |
| [schema.json](../../tests/validator/p1b02/schema.json) | SCHEMA-001〜008 |
| [extension.json](../../tests/validator/p1b02/extension.json) | EXTENSION-001〜010 |
| [limit.json](../../tests/validator/p1b02/limit.json) | LIMIT-001〜010 |
| [meta.json](../../tests/validator/p1b02/meta.json) | META-001〜006 |
| [unit.json](../../tests/validator/p1b02/unit.json) | UNIT-001〜014 |

ファイル構造: format_version（テストデータの形式、製品バージョンとは別）、group、source_commit、cases、必要時 vectors。各ケースの id、title、requirements、input、expected、必要時 limits_override / prior_cases / notes を使う。

- embedded_glb: vectors[input.vector_id] の data を厳格 base64 復号し、byte_count と SHA-256 の両方が一致することを確認してそのまま読取 API に渡す。116件。異常 GLB を修正してから渡さない。巨大データを作成せず、小さな入力と小さな設定上限で境界を試験する。
- repository_file: path の現物を読み、サイズと SHA-256 を確認。GLB-001/002 の元 Floor/Cube を一切変更しない。相違時は試験入力不一致として報告し、期待や hash を自動更新しない。ファイル取得はテスト側。
- existing_metadata_case: 既存 phase1a_cases.json の対象ID、fixture、mutation、expected を解決する。BINがない単なる JSON を完成 GLB に偽装せず、対象の標準階層・拡張一覧・必須対応診断だけをメタデータ検査方法で照合する。
- unit_scenario: setup と assertions の記述から番号付き単体テストを構成する。Schema異常は実13種のテスト内コピーを指定変異させる。テスト時の非公開注入境界のみを使用し、製品には schema 差替え、外部依存許可、ゲート迂回を追加しない。
- 画像リソースの正例は実PNG 1x1 を内包し、画像の完全復号や描画成功は期待に含めない。未知任意拡張の URL 文字列は実際に取得しない。生成用一時スクリプトは登録せず、確定バイト列そのものを data と hash で再現可能にした。

## 3. 試験手順・期待比較

1. 固定入力の同一性を確認し、SvrmReader::new を実行する。初期化異常用 UNIT は個別に実行。通常の結合ケースでは詳細設計 §7.2 の初期値を用い、LIMIT のみ指定項目を上書きする。
2. inspect(input, limits) の report と parsed を取得する。検証後に input の hash が変化していないことを確認。panic、予期しない I/O、範囲外アクセス、暗黙の補完は失敗。
3. expected.stage/outcome/code/location と実際の当該段階、診断、位置を比較する。追加段階指定 additional_stage_checks も検査する。複数原因が存在する場合、期待する一次診断を必ず含み、他の正当な診断の存在を失敗としない。標準と Schema を独立に検査可能な SCHEMA-008 では両方の不一致を報告する。JSON Pointer は元入力を指す。必要時 schema_path・chunk範囲・reason・coverage も確認し、ライブラリのメッセージ完全一致には依存しない。
4. expected.preflight_status / gate / full_model_status を照合。stage_outcomes、downstream_not_run、parsed、assertions の明示条件すべてを照合する。安全な container/JSON が成立する場合、parsed は調査用に参照可能。標準や Schema の FAIL と原本読取失敗を区別する。
5. into_prevalidated() は READY_FOR_SEMANTIC のときだけ成功。その他は失敗レポート。本工程で論理 Model を返す経路は存在しない。model/physics は全 GLB で NOT_RUN。full_model_status の BLOCKED と後段の NOT_RUN は別。
6. severity は設計 §7.1 と照合。入力不正 error、未知任意保持 info、未対応／上限／内部異常を outcome で区別。META の legacy は既存 severity/rule/path/valid/必要時 resolved と一致させる。UNIT の scenario_status は当該操作の PASS/ERROR/LIMIT_EXCEEDED であり、実ファイルの preflight_status ではない。集約テストの期待入力/出力は setup で指定。
7. 診断上限は打切りの理由を必ず残し、確認済み違反の存在を隠さない。全体優先順位 ERROR > INVALID > LIMIT_EXCEEDED > UNSUPPORTED > READY_FOR_SEMANTIC。診断列の決定性を同じ入力の再実行で検査する。
8. テスト実行結果には ID、実行環境、Git SHA、入力 hash、実測判定、差分（失敗時）、使用ツール/版を出す。PASS/FAIL/NOT_RUN/ERROR の実行結果と製品 StageOutcome を別管理。意図した UNSUPPORTED を返す試験はテストとして PASS になり得る。

## 4. 要件追跡と追加単体カバレッジ

各ケースの requirements が対応表の正本。集計は重複を含む。

| ID | 主な試験対象 | 対応件数 |
|---|---|---:|
| P1B02-R01 | バイト列、正常原本、BINなし | 3 |
| P1B02-R02 | コンテナ/JSON/安全予算 | 46 |
| P1B02-R03 | GLB/asset/SVRM version の分離 | 10 |
| P1B02-R04 | 自己完結、resource 範囲・画像 | 60 |
| P1B02-R05 | 実Schema、初期化、外部ref拒否 | 18 |
| P1B02-R06 | glTF標準・階層・範囲・プロファイル | 68 |
| P1B02-R07 | 拡張列挙 | 15 |
| P1B02-R08 | 拡張対応・未知情報 | 21 |
| P1B02-R09 | 段階・診断・ゲート | 111 |
| P1B02-R10 | 現行のメタデータ/原本回帰 | 8 |
| P1B02-R11 | 原本・chunk・未知拡張保持 | 9 |

138件は仕様から導出した先行契約テストであり、実装の全分岐到達を保証する数ではない。既存 API 回帰は別途全体を実行する。P1B-02 新規/変更コードについて Rust 単体テストの行・分岐100% を必須とする。テストハーネス作成時にコード単位の番号付きテストを先に作成し、coverage で発見された不足は追加番号で管理する。未実測、ツール未対応、到達不能の根拠なしの除外を100% とみなさない。依存 crate 自体のソースは対象外。巨大な割当なしの checked arithmetic、境界極値、JSON visitor、失敗分類、診断順序・上限、各対応済み参照の分岐、並行利用時の共有初期化等を必要に応じて単体検査する。

## 5. 独立確認・試験完了区分

### 5.1 今回の実測（入力作成と既存回帰）

正本基準 commit の該当ファイルは Git blob SHA を照合して取得。Python jsonschema 4.26.0 の Draft202012Validator、固定ローカル registry で independent_schema_oracle が定義された92件（GLB 86＋META 6）の構造期待値を直接照合した。Schema 合格期待84件、不合格期待8件、計92/92で期待一致。GLB破損、JSON異常、予算超過などはこの照合の対象外。標準 glTF の製品判定とは別。

| 確認 | 実測 |
|---|---|
| テストID重複、R01〜R11追跡 | 138件重複なし、全11要件対応あり |
| 原本・埋込GLBの長さ/ SHA-256 | 118/118 一致 |
| READY 期待24件の GLB header/chunk 境界・順序基本確認 | 24/24 一致 |
| 現行 Schema meta・構造回帰 | 13/13・550/550 PASS |
| 既存 Python runner 単体 | 10/10 PASS |
| 既存 Floor/Cube 専用実ファイル試験 | 26/26 PASS、SVRM-FILE-008 NOT_RUN |
| 新規 Rust 製品テスト・単体coverage | NOT_RUN |
| Khronos 独立検証器での標準適合比較 | NOT_RUN |

再実行した既存コマンドは python3 tests/schema/phase1a_runner.py、python3 -m unittest discover -s tests/schema -p 'test*.py'、python3 tests/validator/test_demo1_svrm.py。これらは現行の Python 確認であり、新規 Rust 検証器の合格ではない。全50件の既存意味ケースは期待定義を維持し、P1B-03/04 の該当検査で実行する。

### 5.2 製品採用・完了条件

- 既存 Rust テスト、Python runner 10件、Meta 13件、Schema 550件、実ファイル26件を回帰として実施。Rust 側の固定実Schema初期化・550件の合否対照を別に行う。既存 ID と期待の削除禁止。
- 138件と追加単体テストを実行。Windows CI と必要な Linux 環境で Rust の依存解決、feature tree、ライセンス、バージョン、Cargo.lock、行・分岐coverage を検証。現環境は cargo/rustc が利用できず未実施。
- [Khronos glTF-Validator release 2.0.0-dev.3.10](https://github.com/KhronosGroup/glTF-Validator/releases/tag/2.0.0-dev.3.10) を比較用の第一固定候補とする（公開リリース一覧で prerelease と確認。安定版・実機動作は未確認）。バイナリの取得元・hash・版を記録して実行環境で固定する。外部取得なしの独立オフライン検査として、少なくとも正常 GLB、代表的標準異常、sparse 等の合法だが未対応のケースを比較する。元ファイルを変更せず未知独自拡張診断は別記録。独立検証器の診断と製品の前段プロファイルの差は個別に説明し、不一致の無条件除外は行わない。
- 既存 CI の strict trace CHECK-004 9件/CHECK-005 1件の基準既知指摘を消したとは扱わない。新規検査・既存指摘を区別する。実コンテンツの完全モデル・Godot/O3DE 結合確認は後続。
- 不成立の場合、製品適用可と返さず仕様上の矛盾・ライブラリ差異・実装不正・入力不正を区別して記録、採否判断する。テスト期待を実装に合わせて勝手に変更しない。

## 6. 正式仕様・テスト仕様の差分案

対象は上記基準コミットの現行文書。以下は追加位置と追記すべき内容の案。今回は正式文書自体を変更しない。既存識別子、旧共通文書と Layer 文書の移行関係、HLDocS 正式生成条件を維持する。

| 対象 / 位置 | 追記内容（案） |
|---|---|
| [03_glTF拡張仕様](../../docs/ja-JP/02_仕様/01_共通/03_glTF拡張仕様.md) §2.1 の直後（§2.2 前） | 配布 .svrm は自己完結 GLB 2.0。必要時BINおよび内包Data URIを使用でき、標準参照範囲を検査する。外部ファイル/URLを取得しない。BINを必要としないモデルのBINを強制しない。未知chunk/未知任意拡張の原情報保持と完全利用可否を分離する。§4.2の必須拡張条件は維持する。 |
| [04_JSONスキーマ仕様](../../docs/ja-JP/02_仕様/01_共通/04_JSONスキーマ仕様.md) §18.3 末尾 | 実Schema 13種を Draft 2020-12 固定ローカルregistryで初期化し root を元JSONに適用する。外部 $ref 取得、schema default の追加、入力変更を行わない。初期化失敗と入力不一致を別報告。Schemaそのものの変更は不要。 |
| [05_Validator実装仕様](../../docs/ja-JP/02_仕様/01_共通/05_Validator実装仕様.md) §8.10 末尾、§11.3 後、§12.4 後 | 専用前段検査の段階、StageOutcome 6種、前段ゲート、原本/診断/coverage、独立する標準とSchema、capabilityと意味検証の責任を詳細設計§3〜7に従って追加。専用SvrmReadLimitsを追加し、既存Modelのstrict/allow_partial等で安全境界を解除しない。Layer側5002との対応を正式化時に照合する。 |
| [06_CoreAPI仕様](../../docs/ja-JP/02_仕様/01_共通/06_CoreAPI仕様.md) §14.8 後に専用 .svrm 読取の節 | 詳細設計§2.2 の SvrmReader::new/inspect、report/parsed/into_prevalidated、SvrmInitError/PrevalidatedSvrm を追記。APIはバイト列・不変原本・前段成功、完全Modelは後工程。§14.1 import_gltf〜14.8の既存契約を置換しない。 |
| [13_Validation Error Code体系仕様](../../docs/ja-JP/02_仕様/01_共通/13_Validation%20Error%20Code体系仕様.md) §16.9 後 | 前段 READ_ 診断分類・個別code（詳細設計§7.1 全表）を新設する候補。既存 code・severity・rule を維持。location の JSON Pointer / byte offset / schema path を別項目とし、未対応/制限/環境異常を入力不正と混同しない。 |
| [03_Validatorテスト仕様](../../docs/ja-JP/03_テスト仕様/01_共通/03_Validatorテスト仕様.md) §14.2.3 後 | 専用前段検証のケース138件の manifest、番号・追跡・期待・判定・回帰を追加。実File-008 と意味テストは別。WORKから正式採用後に正本位置/IDを対応づける。 |
| [02_JSONスキーマテスト仕様](../../docs/ja-JP/03_テスト仕様/01_共通/02_JSONスキーマテスト仕様.md) §14.7 後 | 現行550件とMeta13件の Rust固定registryとの合否対照、初期化異常の番号付き検査を追加。過去結果は改変しない。 |

正式追記の文言・ID・Layer両側の取扱いは本案承認後、実装着手前に最新正本とHLDocSの正式生成条件を再照合して決定する。設計段階の値・診断コード候補を未承認の正式仕様として展開しない。

## 7. 次工程

- P1B-02-03 のテスト仕様・ケースデータを承認。正式差分の反映候補は §6 に保持する。
- [P1B-02-04-A](09_P1B-02_contract_runner.md) で番号付き自動テストハーネスと契約テストを作成した。次はテスト専用プローブを通して実装した製品 API の戻り値を照合する。
- 製品実装による試験結果・coverage・依存成立を記録する。P1B-03/04/05、SansaXRのSVRM-FILE-008、REQ-SURFACE-001 は従来どおり別管理。

---

[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [P1B-02 要件](06_P1B-02_glb_read_validation.md) > [詳細設計](07_P1B-02_glb_read_validation_design.md) > GLB 読取・検証 テスト設計
