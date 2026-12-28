[SansaVRM](../../../README.md) > SansaXR Demo1 > 先行コンテンツ

# SansaXR Demo1 先行コンテンツ

## 目的・利用範囲

既存の SansaXR Godot / O3DE デモのオブジェクト定義を共通化し、他リポジトリから早期に利用可能にする。ここではユーザー承認済みの Godot 版の実寸を採用する。O3DE の元メッシュ寸法は未確定であり、現行 O3DE オブジェクトの外観・実寸との完全一致は保証しない。

| ファイル | モデル内の寸法 (X, Y, Z; m) | モデル原点 |
|---|---|---|
| `floor.svrm` | (10, 0.1, 10) | 直方体中心 |
| `cube.svrm` | (0.5, 0.5, 0.5) | 直方体中心 |

各ファイルは独立の SansaVRM Model（内部形式 GLB 2.0）。Cube の3配置は同一データの再利用であり、3ファイルには分割しない。ワールドへの配置・照明・カメラ・XR機器・描画・物理実行は SansaXR 側の責任。O3DE のサンプル由来テーブルは、当初の Godot 同等構成が動作しなかった際の比較調査用に追加されたものであり、共通検証用コンテンツには採用しない。先行対象は床とキューブの2種（2026-12-29 ユーザー確認）。

## コンテンツ設計

- 右手系 Y-up、メートル、モデル空間の恒等変換。頂点は実寸で定義し、Node の scale で寸法を作らない。
- 1 Model / 1 WorldObject Module / 1 Node / 1 Mesh / 1 visual Primitive。default scene は当該 Node のみ。Model・Module・Node・Geometry の対応を一意にする。
- Model ID は `model/mayusaki3/sansavrm/examples/sansaxr/demo1/floor` または末尾 `cube` とする。Module・Node・Geometry・Mesh・Primitive・Rights の ID は各 Model 内の型ごとに `module/floor` など（Cube の場合は `cube`）。Node / Mesh / Primitive の標準 glTF index はいずれも 0。
- 6面、各4頂点（24頂点、平坦な面法線）、各2三角形（12三角形、36 index）。外側から見て反時計回り。POSITION / NORMAL は float32 VEC3、index は unsigned short SCALAR、TRIANGLES。POSITION の min/max は各寸法の半分の負値/正値（float32 表現）。
- Floor の bounds は (-5, -0.05, -5) ～ (5, 0.05, 5)。Cube の bounds は (-0.25, -0.25, -0.25) ～ (0.25, 0.25, 0.25)。検証時の絶対許容差は本サンプルの実寸照合に限定し 1e-6 m。製品 Validator の一般許容差を定めるものではない。
- 1 BIN chunk、POSITION / NORMAL 各288 byte、indices 72 byte（計648 byte）。bufferView は順に offset 0 / 288 / 576、各長を保持し、すべて4 byte 境界。JSON chunk は UTF-8 / space padding、GLB header と chunk 長は little-endian。
- 元 Godot シーンに材質・テクスチャ指定はなく、追加の材質を割り当てない。外観は標準 glTF の未指定材質の扱いに従い、既存エンジンの既定材質と同じ見え方とは断定しない。Collider / Rigid Body も定義しない。
- ルート拡張は `SansaVRM_model`、`SansaVRM_modules`、`SansaVRM_slots`、`SansaVRM_geometry`、`SansaVRM_rights`。前4者を extensionsRequired とする。format_version は "1.0"。Slot 一覧は空。
- Rights は既存 Phase 1A 正常系 fixture と同様のテスト値（TEST ONLY - NOT A LICENSE、許諾 boolean は false、source_raw.raw.test_only=true、明示的な注記）。実際の許諾を表明・変更するものではなく、技術検証専用。本リポジトリの既存 LICENSE と実際のコンテンツ利用条件を Rights のテスト値で置き換えない。
- 外部 URI への依存なし。glTF 標準構造と SansaVRM 拡張の正本を区別する。未対応ローダーに原本の直接読込を保証しない。必要に応じて利用側で描画用派生 GLB を生成し、原本を変更しない。

## 検証

[Validatorテスト仕様 §14.2](../../../docs/ja-JP/03_テスト仕様/01_共通/03_Validatorテスト仕様.md) に従う。実ファイルを作成し、独立した実ファイルチェックを行った。

| ファイル | 実寸 (m) | サイズ (byte) | SHA-256 |
|---|---|---:|---|
| [floor.svrm](./floor.svrm) | (10, 0.1, 10) | 2920 | `1e1fb9a74a6f74d453800b8e145c3ec7d4a50120c2cda11044a9809337dbf902` |
| [cube.svrm](./cube.svrm) | (0.5, 0.5, 0.5) | 2880 | `e990281706105eff3a6e664c9fe5837e1fd481550b77f308abf9049fcd12cf91` |

リポジトリルートで再実行する（Python 3.12）:

```bash
python -m pip install -r tests/schema/requirements-phase1a.txt
python tests/validator/test_demo1_svrm.py
```

結果（2026-12-29）: SVRM-FILE-001〜007 の Floor / Cube 別26ケース（正常2・異常24）が全件 PASS。現行実 Schema、限定した GLB/glTF のバイナリ・参照・形状の確認を含む。既存 Phase 1A CI に同チェックを追加。補助スモークテストは Godot 4.8 standalone headless で実施し、原本から SansaVRM 拡張のみを除外した描画用派生 GLB を GLTFDocument で読込、各1 MeshInstance3D の AABB 寸法・中心原点を確認（2/2 PASS）。派生物はリポジトリに含めない。

標準 glTF 全体の検証器、製品 Validator、Core の完全な読込、および SansaXR の実デモによる Godot / O3DE 共通利用 (SVRM-FILE-008) は未検証。実際のデモへの統合は SansaXR 側で実施する。

## 情報元

- [コンテンツ先行再構成 WORK §4.15〜4.19](../../../llm_workspace/savepoint/05_content_first_reconstruction_work.md)
- [glTF拡張仕様](../../../docs/ja-JP/02_仕様/01_共通/03_glTF拡張仕様.md)
- [JSONスキーマ仕様](../../../docs/ja-JP/02_仕様/01_共通/04_JSONスキーマ仕様.md)
- [現行実スキーマ](../../../schemas/root.schema.json)

---

[SansaVRM](../../../README.md) > SansaXR Demo1 > 先行コンテンツ
