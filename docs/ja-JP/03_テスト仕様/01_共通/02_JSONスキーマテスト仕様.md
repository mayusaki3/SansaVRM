<!--
HLDocS:LLM-MANAGED
doc_id: doc-20260504-000402Z-SV0P
lang: ja-JP
canonical_title: JSONスキーマテスト仕様
document_type: testspec
canonical_document: true
-->

[目次](../../目次.md) > テスト仕様 > 共通 > JSONスキーマテスト仕様

# JSONスキーマテスト仕様

## 1. 目的

本仕様は、[JSONスキーマ仕様](../../02_仕様/01_共通/04_JSONスキーマ仕様.md) に基づく JSON Schema の検証テスト仕様を定義する。

本仕様の目的は以下とする。

- SansaVRM Format の構造が正しく定義されていることを検証する
- JSON Schema による型・必須項目・制約が正しく機能することを確認する
- 不正データが適切に検出されることを保証する

---

## 2. テスト対象

以下の JSON Schema を対象とする。

- ルートスキーマ
- 各拡張スキーマ
- 共通定義（defs）
- Phase 1A の完成配布 Model と個別拡張の構造制約（§14）

---

## 3. テスト分類

テストは以下の分類で実施する。

### 3.1 構造検証

対象：

- 必須プロパティ
- ネスト構造
- 配列構造

---

### 3.2 型検証

対象：

- string / number / boolean / object / array
- enum
- null許容
- property_type の enum 検証
- context の enum 検証

---

### 3.3 制約検証

対象：

- required
- additionalProperties
- oneOf / anyOf / allOf
- if / then / else
- Property の required（property_type / context）検証

---

### 3.4 参照検証

対象：

- $ref の解決
- defs.schema.json との整合
- 循環参照が発生しないこと
- 存在しない参照が検出されること

---

### 3.5 境界値検証

対象：

- 空配列
- 空オブジェクト
- null
- 最小 / 最大値
- 0 / 負数

---

## 4. テスト方針

### 4.1 正常系

- 正しい構造の JSON が検証を通過すること

---

### 4.2 異常系

- 不正な JSON が必ず検出されること
- エラー位置が正しく特定されること

---

### 4.3 網羅性

以下を必ずカバーする。

- 全必須フィールド
- 全型パターン
- 全制約条件

---

## 5. テストケース設計

各テストケースは以下を持つ。

- テストID
- テスト分類
- 対象スキーマ
- 入力JSON
- 期待結果（pass / fail）
- エラー内容（fail時）

---

## 6. テストケース

---

### SCHEMA-STRUCT-001

sec_id: sec_a8k3m2q1

- テストID：SCHEMA-STRUCT-001
- 分類：構造検証
- 内容：実際のJSONを1つ載せること
- 期待結果：pass

---

### SCHEMA-TYPE-002

sec_id: sec_b7n4p9r2

- テストID：SCHEMA-TYPE-002
- 分類：型検証
- 内容：string に number を指定
- 期待結果：fail

---

### SCHEMA-CONSTRAINT-003

sec_id: sec_c6t5v8s3

- テストID：SCHEMA-CONSTRAINT-003
- 分類：制約検証
- 内容：additionalProperties 禁止違反
- 期待結果：fail

---

### SCHEMA-REF-004

sec_id: sec_d5w6x7u4

- テストID：SCHEMA-REF-004
- 分類：参照検証
- 内容：無効な $ref
- 期待結果：fail

---

### SCHEMA-PROPERTY-005

sec_id: sec_e4y7z6v5

- テストID：SCHEMA-PROPERTY-005
- 分類：型検証
- 内容：property_type に無効値を指定
- 期待結果：fail

---

### SCHEMA-PROPERTY-006

sec_id: sec_f3a8b5w6

- テストID：SCHEMA-PROPERTY-006
- 分類：制約検証
- 内容：context が欠落
- 期待結果：fail

---

## 7. 成功条件

以下を満たすこと。

- 正常系テストがすべて pass
- 異常系テストがすべて fail
- エラー内容が期待と一致する
- エラー位置（JSONパス）が正しく特定されること
- エラー種別（type / keyword）が期待と一致すること

---

## 8. 失敗条件

以下の場合は失敗とする。

- 不正データが通過する
- 正常データが失敗する
- エラー内容が不正確

---

## 9. テストデータ管理

- JSON ファイルとして管理
- 正常 / 異常でディレクトリ分離

例：

```text
tests/schema/valid/
tests/schema/invalid/
```

---

## 10. 実行環境

- JSON Schema Validator（AJV等）
- テストランナー
- CI 環境

---

## 11. 自動化

- すべてのテストは自動実行
- CI で毎回実行
- スキーマ変更時は必ず再実行

---

## 12. 将来拡張

- スキーマ差分テスト
- 自動ケース生成
- fuzzテスト

---

## 13. 結論

本テスト仕様により、JSON Schema の正当性と完全性を検証する。

---

## 14. Phase 1A の構造検証

### 14.1 対象・境界

完成配布用 .svrm の GLB JSON chunk と個別拡張の Schema を対象とし、既存の SCHEMA-STRUCT-001〜SCHEMA-PROPERTY-006 および既存の静的なスキーマ検査を置き換えない。Phase 1A のモデル・スロット・権利・Geometry・Physics および当該部分で利用する既存共通定義を検証する。実体バイナリ、glTF 標準全体、参照先の実在性、物理的妥当性・auto 算出、実許諾・Runtime 対応は構造検証の合格に含めない。

### 14.2 ケース一覧（計 550 件）

| 分類 | テストID範囲 | 正常 | 異常 | 番号付き入力・期待結果 |
|---|---|---:|---:|---|
| 完成配布 root（Core必須、拡張一覧、Geometry/Physics条件） | SCHEMA-P1A-001〜SCHEMA-P1A-047 | 6 | 41 | [root.json](../../../../tests/schema/phase1a_cases/root.json) |
| Model / Node / Module | SCHEMA-P1A-048〜SCHEMA-P1A-146 | 18 | 81 | [model_modules.json](../../../../tests/schema/phase1a_cases/model_modules.json) |
| Slot / 接続規則 | SCHEMA-P1A-147〜SCHEMA-P1A-200 | 17 | 37 | [slots.json](../../../../tests/schema/phase1a_cases/slots.json) |
| Rights 正規化・テスト情報 | SCHEMA-P1A-201〜SCHEMA-P1A-261 | 11 | 50 | [rights.json](../../../../tests/schema/phase1a_cases/rights.json) |
| Geometry / Mesh / Primitive / Material / Texture | SCHEMA-P1A-262〜SCHEMA-P1A-317 | 8 | 48 | [geometry.json](../../../../tests/schema/phase1a_cases/geometry.json) |
| Physics / Body / Collider / Physics Material | SCHEMA-P1A-318〜SCHEMA-P1A-476 | 25 | 134 | [physics.json](../../../../tests/schema/phase1a_cases/physics.json) |
| Property の型・分類・context | SCHEMA-P1A-477〜SCHEMA-P1A-525 | 29 | 20 | [property.json](../../../../tests/schema/phase1a_cases/property.json) |
| Conditions / SourceRaw の再利用 | SCHEMA-P1A-526〜SCHEMA-P1A-550 | 15 | 10 | [existing_common.json](../../../../tests/schema/phase1a_cases/existing_common.json) |
| 合計 | SCHEMA-P1A-001〜SCHEMA-P1A-550 | 129 | 421 | 8ファイル |

個々のテストID、目的、対象スキーマ、入力データ、変更手順、期待結果および追跡 ID はリンク先の JSON の各ケースに定義する。行の集約番号ではなく各ケース ID で独立して判定・報告する。テストデータに実際のテストルームの寸法・オブジェクトや実権利を定義しない。

### 14.3 検証単位と仕様追跡

#### 14.3.1 完成 Model root
<!-- hldocs:sec_id=sec_mkpmwikadu86 -->

既存 root.schema.json を唯一の完成配布 JSON 構造検証入口とする。型・必須項目・バージョン・非負 scene・空配列制約、Core 拡張、条件付き Geometry / Physics、extensionsUsed / extensionsRequired の列挙と配列重複を検証する。外部任意拡張や標準領域を独自 Schema で不要に拒絶しない。

#### 14.3.2 Model / Node
<!-- hldocs:sec_id=sec_jr8qh37w8bp7 -->

Model 個別断片と完成 root を区別し、ID・参照配列・Node 対応・Connection・Model 直下 Property の構造を検証する。Node の標準変換を拡張側に重複保持しない。既存 Conditions は Connection の構造検証に含める。

#### 14.3.3 Module
<!-- hldocs:sec_id=sec_vzlp63cs6ijf -->

Module ID と type の必須性、既存列挙、任意参照・Property・glTF_binding を検証する。Node 所有一覧を Module に重複定義しない。Module 実体一覧の空配列は個別検証と完成 root で区別する。

#### 14.3.4 Slot
<!-- hldocs:sec_id=sec_0fpvgz6ijt6v -->

slot_type、connection_rules および既存分類・制約に整合すること。旧実ファイルの type / connection_rule といった別名を許容しない。Slot 不使用の空配列は合格。

#### 14.3.5 Rights
<!-- hldocs:sec_id=sec_icplvysl7diw -->

rights_id / owner_id / normalized / source_raw / diagnostics の構造、必須・任意項目、旧 rule 形式の拒否を検証する。既存 SourceRaw の型・拡張保持も検証する。全ての権利データは技術検証専用であり、許諾判定を行わない。

#### 14.3.6 Geometry
<!-- hldocs:sec_id=sec_3epahm6f5ekm -->

Mesh / Primitive の論理 ID と glTF index、usage、任意 Material / Texture / Material Slot 対応、禁止される重複正本の項目を検証する。配列間の対応の存在・完全性は後段検証へ分ける。

#### 14.3.7 Physics
<!-- hldocs:sec_id=sec_g92wmch96f7u -->

Body 3 種の条件、dynamic の必須値・auto 指定、基本形状6種の個別パラメータ、正値・非負値・ベクトル長・0/1 の境界、Collider の局所姿勢および Physics Material を検証する。既定値は注釈であり、検証時に入力へ自動挿入しない。

Property の既存検証観点・追跡 ID は §6 の既存ケースを維持し、新しい入力ケースからも利用する。

### 14.4 テストデータと実行手順

- 基準フィクスチャ: [tests/schema/valid/phase1a](../../../../tests/schema/valid/phase1a/) の独立した11個の JSON。root_minimal は空の描画・物理なしの完成 Model、root_visual は形状・材質あり、root_physics は物理あり。その他は個別スキーマの入力。root の標準 glTF 配列は対応表検証のための合成例で、BIN chunk を伴わないため実 .svrm ではない。実デモの寸法や実際の許諾とは無関係。
- ケースファイルは JSON 配列。id / group / title / schema / fixture / changes / expected / sec_id を持つ。fixture はリポジトリルート相対パス。schema は schemas 配下のファイル名（必要時は #/$defs/Property のような定義への参照を含む）。
- 各ケースは基準を深く複製し、changes に列挙された JSON Pointer の add / remove / replace 操作を順に適用する。空配列なら無変更。配列の add は指定位置へ挿入し、末尾は "-" を使用する。オブジェクトの add は未存在キー、remove / replace は存在するキー・要素のみを対象とする。変更手順自体が失敗した場合はテストエラーとし、検証失敗（正常な異常系判定）と混同しない。これはテストデータの差分管理方法であり、配布形式や Core API の追加ではない。
- Draft 2020-12 対応 Validator に実スキーマの $id をローカル登録する。ネットワーク取得、設計文書から抽出した Schema の自動代用、独自の値補正を行わない。JSON Schema 自体のメタスキーマ検証と参照解決も実施し、既存の静的テストを新規ファイルまで拡張する。
- expected.valid=true なら検証エラーなし、false なら少なくとも1つの検証エラーが必要。異常系は expected.path（JSON Pointer、ルートは空文字列）と expected.keyword を満たすエラーを検出する。oneOf / anyOf 等の複合エラーは子エラーも確認する。expected.missing がある required エラーは当該キーが実際に欠落していることを機械的に照合し、メッセージの言語・完全一致へ依存しない。全ケースで検証前後の入力値が変化しないことを確認する。
- 期待との不一致、対象スキーマ欠落、参照解決失敗、変更操作失敗はテスト失敗として個別 ID と原因を報告する。実スキーマとの自動テストの実行方法と判定は §14.6 に定める。

### 14.5 設計段階の確認結果・完了条件

2026-12-25: 仕様書の設計 Schema（root / model / modules / slots / rights / geometry / physics）と既存の残る実スキーマを一時的に組み合わせ、独立した Python jsonschema Draft 2020-12 検証器でメタスキーマ検証13件、SCHEMA-P1A-001〜550 の全てが期待結果（異常時 path / keyword / missing を含む）と一致することを確認した。これは設計を根拠とする検証データの確認であり、現行 schemas の合格、製品検証コードの完了、コードカバレッジ100%を示さない。

実スキーマの整合後、実ファイルに対し全ケースの期待一致・既存テストの回帰を確認する。単体テストのコードカバレッジ100%は実装工程で測定し、未達分は確認して補完する。既存の未整合領域の網羅性を本 Phase 1A の結果から推定しない。


### 14.6 自動テストランナーの設計・単体テスト仕様

構造検証専用の開発用テストとして、Python 3.12 と Draft 2020-12 対応の jsonschema / referencing を使用する。MuJoCo PoC の subset Validator と製品 Validator は変更しない。直接依存バージョンを固定し、参照先を実スキーマだけで登録する。

- 実ファイル13種（Geometry / Physics を含む）を SCHEMA-META-001〜013 として検査する。既存13種の固定順序はランナーの SCHEMA_FILES に定め、実在する追加の共通スキーマは後続番号で検査する。メタスキーマと $id・$schema の整合および非アクティブな分岐を含む $ref 解決を検査する。
- SCHEMA-P1A-001〜550 を各1回、番号順に実行する。ID 欠落・重複・宣言された件数の不一致があれば実行前エラーとする。
- 正常・異常の期待と一致した場合は PASS、期待と不一致なら FAIL、入力・Schema・参照解決・変更操作などの問題で判定できない場合は ERROR。FAIL と ERROR はどちらもコマンドの失敗を意味し、異常系の成功には含めない。
- 変更操作は既存の §14.4 に従う。空パスは結果のルート位置としてのみ使用し、基準 JSON のルート全体を置換する差分は使用しない。対象の fixture は基準データのディレクトリ内に限定する。
- 各テストを ID と結果で出力し、結果件数を集計する。製品の診断コードとは別とする。実行時に入力やスキーマを補正しない。
- 実行・設定エラーも検出するため、ランナー自身の単体テストを別に実施し、行・分岐カバレッジ100%を確認する。構造ケース550件とは別の件数として扱う。

| テスト番号 | 検証内容 |
|---|---|
| RUNNER-001 | JSON Pointer のエスケープ、ルート位置、無効な構文 |
| RUNNER-002 | オブジェクトの add/remove/replace、既存・欠落キー、非破壊性 |
| RUNNER-003 | 配列の挿入・末尾追加・置換・削除、境界外・不正 index |
| RUNNER-004 | 不正な操作、存在しない親、JSON 入力の読み込み不備、非標準の NaN / Infinity |
| RUNNER-005 | ケース ID の全件一致・欠落・重複、不正なケース一覧 |
| RUNNER-006 | Schema 読込、欠落、$id/$schema、メタスキーマ、非活性分岐の参照解決、追加ファイル |
| RUNNER-007 | 正常／異常一致・不一致、複合子エラー、required 欠落キー照合 |
| RUNNER-008 | 実行エラーと期待不一致の区別、Fixture パス、入力非破壊性 |
| RUNNER-009 | 結果表示と終了コード（全合格／不一致／実行エラー）、複数ケースの継続 |
| RUNNER-010 | CLI の実行と実行起点に依存しない既定のリポジトリパス |

CI は既存の Rust テストおよび HLDocS 検査を維持し、独立したジョブでランナー自身の単体テストおよび構造検証を実行する。実スキーマ未整合の段階では、構造検証が失敗することを想定するが、エラーを隠して成功扱いにしない。

実装: [phase1a_runner.py](../../../../tests/schema/phase1a_runner.py)、[test_phase1a_runner.py](../../../../tests/schema/test_phase1a_runner.py)、[requirements-phase1a.txt](../../../../tests/schema/requirements-phase1a.txt)。リポジトリルートから以下を実行する。

```text
python -m pip install -r tests/schema/requirements-phase1a.txt
python -m coverage run --branch --include="*/tests/schema/phase1a_runner.py" -m unittest discover -s tests/schema -p test_phase1a_runner.py
python -m coverage report --fail-under=100 -m
python tests/schema/phase1a_runner.py
```

`--root` により検証対象のリポジトリルートを明示できる。引数省略時はランナーファイルの位置を基準とする。戻り値は全合格 0、FAIL/ERROR を含む場合 1、実行前の設定・ケース一覧エラー 2。CI の通常実行では `--root` を指定せず、現行 schemas/ のみを検証する。

### 14.7 Phase 1A 実スキーマ整合時の構造検証結果（2026-12-27）

対象は変更後の schemas/ 実ファイルである。前回の基準測定（develop [46b6941](https://github.com/mayusaki3/SansaVRM/commit/46b6941050db1ae010c44ec7bef50a56c2a6e50f)）から、4ファイル（root / model / slots / rights）の修正、2ファイル（geometry / physics）の追加を実施する。modules は §10 の設計と JSON 構造上で既に等価であるため、整形差分を作らず維持する。既存 Rust の静的検査対象は13種に拡張する。

| 検証対象 | 基準測定 PASS / FAIL / ERROR | 整合後 PASS / FAIL / ERROR |
|---|---|---|
| SCHEMA-META-001〜013 | 11 / 0 / 2 | 13 / 0 / 0 |
| SCHEMA-P1A-001〜550 | 146 / 189 / 215 | 550 / 0 / 0 |
| RUNNER-001〜010 | 10 / 0 / 0 | 10 / 0 / 0 |

開発環境の実スキーマに対するランナー終了コードは0。正常系129件・異常系421件はすべて期待状態と一致した。ランナー単体テストの行・分岐カバレッジは双方100%（183 statements、80 branches、未実行0、部分分岐0）。

別途 VALIDATOR-P1A-001〜050 の構造前提のみ50/50 PASS。意味・参照整合性の成否、GLB バイナリ、glTF 標準全体、実コンテンツ、製品コードのカバレッジはこの結果に含めない。Rust テストの実行結果については GitHub Actions を確認する。既存 MuJoCo PoC の回帰テストには変更前と同じ既知の失敗3件があり、別の残件として作業記録に残す。

---

[目次](../../目次.md) > テスト仕様 > 共通 > JSONスキーマテスト仕様
