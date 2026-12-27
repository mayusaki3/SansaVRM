<!--
HLDocS:LLM-MANAGED
doc_id: doc-20260504-000403Z-SV0Q
lang: ja-JP
canonical_title: Validatorテスト仕様
document_type: testspec
canonical_document: true
-->

[目次](../../目次.md) > テスト仕様 > 共通 > Validatorテスト仕様

# Validatorテスト仕様

## 1. 目的

本仕様は、[Validator実装仕様](../../02_仕様/01_共通/05_Validator実装仕様.md) に基づく Validator の検証テスト仕様を定義する。

本仕様の目的は以下とする。

- SansaVRM の意味整合性検証が正しく機能することを確認する
- 参照整合性、接続整合性、状態整合性が保証されることを検証する
- エラーコードおよび severity が仕様通りであることを確認する
- diagnostics が正しく生成されることを保証する

---

## 2. テスト対象

以下を対象とする。

- ID一意性検証
- 参照整合性検証
- 接続整合性検証（connections / current_connections）
- StateAction 整合性検証
- owner / *_ref 整合性検証
- Compatibility 検証
- Rights / Revenue 検証
- diagnostics 生成
- diagnostics の順序安定性

---

## 3. テスト分類

---

### 3.1 ID一意性検証

対象：

- model_id
- module_id
- slot_id
- state_id
- property_id

---

### 3.2 参照整合性検証

対象：

- module_id / slot_id / state_id
- owner_id
- *_ref

---

### 3.3 接続整合性検証

対象：

- connections（主）
- current_connections（補助整合確認）

検証内容：

- 正本と局所参照の一致
- max_connections 制約
- exclusive 制約
- target_slot_types 適合

---

### 3.4 StateAction 検証

対象：

- module_enable / disable
- slot_bind / unbind
- property_override
- visibility_change

---

### 3.5 Compatibility 検証

対象：

- required / forbidden
- constraint_rules

---

### 3.6 Rights / Revenue 検証

対象：

- source_raw
- normalized
- policy / weight / rate

---

### 3.7 diagnostics 検証

対象：

- type
- severity
- message

---

### 3.8 Property分類整合性検証

対象：

- property_type
- context

検証内容：

- property_type と key の整合
- property_type と context の整合

---

### 3.9 MuJoCo変換前提整合性

対象：

- property_type
- context
- connection_type

検証内容：

- joint以外のConnectionが混在しないこと（MuJoCo対象）

---

## 4. テスト方針

---

### 4.1 正常系

- 正しいデータが Validator を通過すること

---

### 4.2 異常系

- 不正なデータが必ず検出されること
- 複数エラーが同時に検出されること

---

### 4.3 網羅性

以下を必ずカバーする。

- すべてのエラーコード
- すべての severity
- 複合エラー（複数不整合）

---

### 4.4 再現性

- 同一入力で同一結果が返ること

---

## 5. テストケース設計

各テストケースは以下を持つ。

- テストID
- テスト分類
- 入力データ
- 期待結果（pass / fail）
- エラーコード
- severity
- diagnostics内容

---

## 6. テストケース

---

### VALIDATOR-REF-001

sec_id: sec_g2c9d4x7

- テストID：VALIDATOR-REF-001
- 分類：参照整合性
- 内容：存在しない module_id を参照
- 期待結果：fail
- エラーコード：REF_NOT_FOUND
- severity：error

---

### VALIDATOR-CONN-002

sec_id: sec_h1e0f3y8

- テストID：VALIDATOR-CONN-002
- 分類：接続整合性
- 内容：max_connections 超過
- 期待結果：fail
- エラーコード：MAX_CONNECTION_EXCEEDED
- severity：error

---

### VALIDATOR-STATE-003

sec_id: sec_j9g1h2z9

- テストID：VALIDATOR-STATE-003
- 分類：StateAction
- 内容：無効な property_override
- 期待結果：fail
- エラーコード：PROPERTY_OVERRIDE_TYPE_MISMATCH
- severity：error

---

## 7. 成功条件

以下を満たすこと。

- 正常系テストがすべて pass
- 異常系テストがすべて fail
- エラーコードが仕様と一致する
- severity が仕様と一致する
- diagnostics の内容が期待と一致する

---

## 8. 失敗条件

以下の場合は失敗とする。

- 不正データが通過する
- 正常データが失敗する
- エラーコードが不正
- severity が不正
- diagnostics が不正

---

## 9. テストデータ管理

- JSON データとして管理
- ケースごとにファイル分割

例：

```text
tests/validator/
  valid/
  invalid/
```

---

## 10. 実行環境

- Core API 実装（Rust）
- Validator
- テストランナー
- CI

---

## 11. 自動化

- 全テストを自動実行
- CI に組み込む
- Validator変更時は必ず実行

---

## 12. 将来拡張

- DSL条件式テスト
- 大規模モデル検証
- パフォーマンステスト

---

## 13. 結論

本テスト仕様により、Validator の意味整合性検証の正当性を検証する。

---

## 14. Phase 1A の参照・意味検証

### 14.1 メタデータ検証
<!-- hldocs:sec_id=sec_9egkjlepe9i4 -->

[JSONスキーマテスト仕様](./02_JSONスキーマテスト仕様.md) §14 の構造検証とは独立して実施する。対象は SansaVRM のメタデータと標準 glTF JSON 部の対応であり、入力の型・必須項目は構造検証で合格していることを前提とする。

番号付きケースの入力・期待結果は [tests/validator/phase1a_cases.json](../../../../tests/validator/phase1a_cases.json) を参照する。

| テストID範囲 | 対象 |
|---|---|
| VALIDATOR-P1A-001〜011 | 基準モデル、Module / Node 対応・所属・一意性 |
| VALIDATOR-P1A-012〜013 | 標準 glTF Node 階層（循環・複数親） |
| VALIDATOR-P1A-014〜017 | 拡張一覧間の対応、未知拡張の扱い |
| VALIDATOR-P1A-018〜028 | Geometry 対応、ID / index、参照、衝突専用 Mesh |
| VALIDATOR-P1A-029〜039 | Body / Collider の所属、anchor、物理材質・Mesh 参照 |
| VALIDATOR-P1A-040〜048 | 姿勢・scale・慣性の意味、auto の適用条件、既定値解決 |
| VALIDATOR-P1A-049〜050 | Rights の参照先・所有者 |

50件（正常6・異常44）を個別の ID で管理する。各ケースの基準 JSON、changes の適用手順は JSONスキーマテスト仕様 §14.4 と共通とする。

- schema_expected は先行構造検証の結果。false なら本ケースの前提が成立せずテスト失敗とする。全50件の期待値は true。
- expected.stage により semantic（SansaVRM 固有）と gltf_standard（標準 glTF）を区別する。
- expected.valid、異常時の path・severity、該当する場合の resolved（既定値の解決結果）を照合する。rule は既存要件に対応する検証観点の識別で、確定した診断コードではない。追加診断コード・数値許容差・auto 算出の詳細は Phase 1B の設計時に確定する。
- expected.valid=true は該当するメタデータ検証で問題なしを示す。BIN chunk なしのテスト入力を完成 .svrm の合格と判定しない。権利情報は技術検証専用とする。

2026-12-27: Phase 1A の整合後の実スキーマ root.schema.json に対し、全50件の構造検証が合格することを確認した。参照・意味検証自体の合否ではない。

2026-12-25: 全50件が仕様書の設計 Schema による構造検証を通過することを確認済み。意味・GLB/glTF標準検証の実行、実診断コードとの照合およびコードカバレッジ測定は未実施。期待結果の定義は製品 Validator の検証完了を意味しない。

### 14.2 後続の .svrm 実ファイル検証

完成配布ファイルは GLB コンテナ、標準 glTF、SansaVRM 構造、参照・意味の各検証を区別して扱う。実コンテンツ作成時の検証項目を以下に記録する。現時点で実ファイルのケース作成・実施は未着手であり、§14.1 の50件には含めない。

| 予定テストID | 確認内容 | 期待結果 |
|---|---|---|
| SVRM-FILE-001 | 自己完結した実 .svrm | 合格 |
| SVRM-FILE-002 | GLB magic 不正 | 不合格 |
| SVRM-FILE-003 | GLB version 不正 | 不合格 |
| SVRM-FILE-004 | GLB 全長不一致 | 不合格 |
| SVRM-FILE-005 | JSON chunk 欠落・不正長 | 不合格 |
| SVRM-FILE-006 | 外部ファイル参照に依存 | 不合格 |
| SVRM-FILE-007 | accessor / bufferView の範囲外参照 | 不合格 |
| SVRM-FILE-008 | 同一オブジェクトデータを Godot / O3DE から利用 | 同一の定義を解釈可能 |

SVRM-FILE-008 のワールド配置やエンジン実行は SansaXR の責任範囲で検証する。必要な実ファイルの詳細テストデータと実行手順は、対象の実コンテンツと照合して確定する。

---

[目次](../../目次.md) > テスト仕様 > 共通 > Validatorテスト仕様
