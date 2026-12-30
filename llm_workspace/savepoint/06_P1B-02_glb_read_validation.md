[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > P1B-02 GLB 読取・検証境界

# P1B-02 GLB 読取・検証境界 — 要件整理

- 日付: 2026-12-30
- 基準: [develop ab20d66](https://github.com/mayusaki3/SansaVRM/commit/ab20d666c33de14ac3fa62990ab1b465412e9793)
- 状態: 2026-12-30 ユーザーが R01〜R11 と §4 の設計方向を承認。後続の [詳細設計案](07_P1B-02_glb_read_validation_design.md) を作成し確認待ち。正式仕様・テスト仕様・実装は未変更。
- 区分: WORK。番号は作業内の識別子であり正式要件 ID・テスト ID ではない。
- 目的: 既存の自己完結 .svrm を安全に読み、P1B-03 以降の共通論理 Model / 描画情報の構築に渡せる入力・検証境界を構成する。他リポジトリでの早期利用を優先する。

## 1. 照合根拠と現状

- [glTF拡張仕様 §2.1、4.2、5、6.4、22〜23](../../docs/ja-JP/02_仕様/01_共通/03_glTF拡張仕様.md): 配布 .svrm は glTF 2.0 GLB、自己完結、1 Model。標準材質・形状との対応、必須拡張と未知必須拡張の扱い。
- [JSONスキーマ仕様 §8、18.3](../../docs/ja-JP/02_仕様/01_共通/04_JSONスキーマ仕様.md): Draft 2020-12、実 root Schema、ローカル参照、標準 glTF 検証と意味検証の区別。Layer の [5001](../../docs/ja-JP/02_仕様/50_Validation%20Layer/5001_JSONスキーマ仕様.md) は旧共通仕様を参照する仮配置である。
- [Validator実装仕様 §8.10、11、12](../../docs/ja-JP/02_仕様/01_共通/05_Validator実装仕様.md)、[Layer側 5002](../../docs/ja-JP/02_仕様/50_Validation%20Layer/5002_Validator実装仕様.md)、[CoreAPI仕様 §13、14](../../docs/ja-JP/02_仕様/01_共通/06_CoreAPI仕様.md)、[変換仕様](../../docs/ja-JP/02_仕様/01_共通/07_変換仕様.md)、[診断コード体系](../../docs/ja-JP/02_仕様/01_共通/13_Validation%20Error%20Code体系仕様.md)。
- [既存 Core I/O](../../crates/sansavrm-core/src/io_api.rs): GltfDocument は String。Core の import / export は未実装エラー。[glTF Adapter](../../crates/sansavrm-gltf/src/lib.rs) は一般 glTF JSON の asset.version と node.name を使い Module を生成する初期実装。原本 .svrm の読み込みとは区別が必要。
- [既存 Validator API](../../crates/sansavrm-validator/src/validate_api.rs) と [実装](../../crates/sansavrm-validator/src/validate.rs): Core Model の検査が中心。ValidateOptions.strict はまだ挙動を変更せず、GLB と JSON Schema の製品検証は未実装。
- [既存実 Schema](../../schemas/) のルート直下13種。[先行 Python ランナー](../../tests/schema/phase1a_runner.py) は開発検証用。[先行ファイル検証](../../tests/validator/test_demo1_svrm.py) は2 chunk、専用の頂点レイアウト、固定寸法等を対象とするサンプル専用チェックであり、GLB 一般仕様の制限として転用しない。
- [Validatorテスト仕様 §14](../../docs/ja-JP/03_テスト仕様/01_共通/03_Validatorテスト仕様.md)、[既存50件](../../tests/validator/phase1a_cases.json)、[床・キューブ](../../examples/sansaxr/demo1/README.md)、[CI](../../.github/workflows/ci.yml) を回帰基準にする。過去の550件構造合格・26件実ファイル合格のみを既知の結果とし、本工程の製品テスト結果として転記しない。
- 標準仕様: Khronos [glTF 2.0 §3.6.1.2、4.4.2〜4.4.3](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html)。

## 2. 本工程の範囲

P1B-02 はバイト列の受理、GLB/JSON 解析、自己完結性、実 Schema 検証、標準 glTF の検査・対応範囲、拡張一覧の整合および対応可否の検証境界を対象にする。論理 Model の生成、ID・物理の全意味検証、描画用派生物の出力、実行環境への適用、書込・roundtrip は後続工程とする。本工程でファイルを読めることと、完全モデルとして使用可能であることを区別する。

| 作業内 ID | 要件候補 | 根拠・受入れ観点 |
|---|---|---|
| P1B02-R01 | 原本を変更せず、ファイルのバイト列から GLB を読み込む。拡張子・パス・エンジン API に依存しない。 | glTF拡張 §2.1、CoreAPI §14。完全 .svrm と普通の glTF import は別の呼出し・契約にする。 |
| P1B02-R02 | GLB header と chunk の長さ、順序、整列、境界、JSON の UTF-8・構文・root object を検査する。 | glTF 2.0 §4.4。切断、未整列、加算・乗算 overflow、重複 JSON/BIN、不正順序等を拒否。入力が壊れても panic や範囲外アクセスを起こさない。 |
| P1B02-R03 | 標準 glTF の asset.version と SansaVRM の format_version を別々に確認する。 | root.schema.json / model.schema.json の完全モデル要求は glTF 2.0、SansaVRM format_version 1.0。GLB header version 2 だけでは形式適合としない。将来形式は現行版として扱わない。 |
| P1B02-R04 | 配布モデルの形状・画像に必要なデータを自己完結で解決する。ネットワークや任意のローカルファイルを入力由来の URI から取得しない。 | glTF拡張 §2.1。外部 URI の禁止は配布 .svrm の制約。GLB 内の標準 buffer / bufferView / accessor / image の参照・長さを安全に解決する。 |
| P1B02-R05 | 実 root.schema.json と root から参照するローカル実 Schema を Draft 2020-12 で検証する。 | JSONスキーマ仕様 §18.3。13種の実 Schema の $id 固定解決、未登録 URI の取得拒否。default の自動追加、入力の修正、仕様書埋込 Schema からの代用、不明 Schema の暗黙スキップは禁止。 |
| P1B02-R06 | 標準 glTF の正当性を SansaVRM Schema の合否と分け、標準配列参照・Node 階層・バッファ配置等を検査する。 | VALIDATOR-P1A-012/013、SVRM-FILE-007。対象範囲と未対応項目を明記し、部分的な検査だけで glTF 全体の適合を宣言しない。 |
| P1B02-R07 | 使用拡張の列挙、Required ⊆ Used、完全配布モデルに必要な拡張の条件を検証する。 | glTF拡張 §4.2、root.schema.json、VALIDATOR-P1A-014/015。旧テストの stage と期待 path を維持する。 |
| P1B02-R08 | 必須拡張の実装対応可否を確認し、未知・未対応必須拡張を持つモデルを完全な読込成功としない。未知任意拡張の存在だけでは拒否せず原情報を保持する。 | VALIDATOR-P1A-016/017、Preservation / Loss Report。識別子が既知、Schemaが解釈可能、意味や実利用が可能、の三者を区別する。 |
| P1B02-R09 | 検査段階ごとの結果・問題の位置・診断を返却し、未実行や未対応を成功としない。 | Validator実装 §11/12、番号付きテストの stage/path/severity/rule。完全検証と限定検査の結果を区別する。 |
| P1B02-R10 | 既存 API、Schema、モデル、既存番号付きケースに対する回帰を維持する。 | WORK §4.20。既存の部分シリアライズ・一般 glTF import や MuJoCo Validator の挙動を配布 .svrm 用の厳格な入力契約で置換しない。 |
| P1B02-R11 | 後続処理が原本 JSON・GLBのバイナリ・拡張情報と検査結果を参照できるようにし、再解釈・黙った欠落を防ぐ。 | Core / glTF 正本の既存責務、Format Compatibility Preservation。原情報の保持は安全に実行可能な拡張を意味しない。 |

## 3. 既存のサンプル検証との差異（標準に基づく整理）

- 正常 GLB の JSON chunk は先頭に1個、必要な場合の BIN chunk は2番目に1個。BIN を必要としない合法なモデルで BIN が必須とはしない。未知 chunk は標準で許容される範囲で処理上読み飛ばし、原本は保持する。JSON を未知 chunk で置き換えた負例は引き続き拒否する。
- GLB の BIN chunk は必要な padding により buffers[0].byteLength より最大3 byte 大きくなり得る。先行サンプルで採用した完全一致、2 chunk 固定、648 byte 固定、特定 accessor 配置等を製品へ持ち込まない。
- URI のうち自己完結の Data URI と外部ファイル・URL は異なる。先行サンプルの全 URI なしはサンプル条件である。Data URI の配布プロファイル上の扱いと対応範囲、未知拡張固有の依存の扱いは詳細設計で明確にし、未対応時に外部取得に切り替えない。任意の文字列を URI と誤認してはならない。
- byteStride、sparse accessor、componentType、行列レイアウト、画像形式などは先行サンプルより広い。正当な構造をサンプルに合わないだけで不正とせず、検証・対応範囲を明示する。実際にデータを解釈する前に、配列参照、alignment、stride、サイズの安全性を確認する。

## 4. 推奨設計方向（採否確認後に詳細化）

### 4.1 検証の段階と結果

処理の安全性・前提を確保したうえで、以下の検査層を区別する。依存条件が成立しなければ後段は未実施として記録する。具体順序・全診断収集の範囲・型名は詳細設計で確定する。

| 検査層 | 判定すること |
|---|---|
| container / JSON | バイト列と GLB / JSON の解析可能性 |
| gltf_standard | 標準部の構造・参照・バッファ範囲等。対応する標準検査範囲を明示 |
| svrm_schema | 完全 .svrm 用の実 Schema と形式バージョン |
| semantic（拡張一覧） | Used/Required、使用実態および既存拡張条件 |
| capability | 必須機能が当該読取経路で解釈可能か。既知だが未実装も区別 |
| semantic（論理・物理） | P1B-03/04 の検査。P1B-02 では未完了 |

結果の候補は各層について PASS / FAIL / NOT_RUN / UNSUPPORTED を区別し、入力不正と検証器自身の設定・実行エラーも区別する。既存の VALIDATOR-P1A-016 の semantic / valid=false / required_extension_unsupported は互換のままとし、対応不能の補足情報を別の結果で表現する。NOT_RUN である論理検査を PASS に置換せず、P1B-02 自体の対象検査合格と完全 SansaVRM Model の読込成功を区別する。

### 4.2 Rust の責務・依存関係

既存 crate を利用し、新 crate の先行追加を避ける案を推奨する。

- sansavrm-core: エンジン非依存の論理モデル、共通診断。GLB や外部 Validator 実装へ逆依存しない。
- sansavrm-validator: 実 Schema の登録・検証、拡張・論理の意味検証を担当する。必要な元 JSON / 検査コンテキストを受け取り、sansavrm-gltf に逆依存しない。
- sansavrm-gltf: GLB コンテナ、標準 glTF 検査、SansaVRM 専用読取処理の調停を担当する。既存の import_gltf / export_gltf と分離し、Core / Validator を利用する。P1B-03 の構築処理を追加できる境界にする。
- 利用側: Rust crate のバイト列入力および結果で利用できることを優先し、OS 固有ファイルアクセス、外部 CLI、Python、ネットワークを製品の必須実行依存にしない。パス入力の補助や他言語向け API は後続。

### 4.3 ライブラリ選択の候補と実証必要事項

| 処理 | 候補 | 確認事項 |
|---|---|---|
| JSON | 既存 serde_json | 安全な数値、重複キー処理、異常入力、深さ・サイズの制限。重複キーの曖昧な解釈を避ける方針を詳細化 |
| GLB | 小さい安全な Rust parser または gltf crate の GLB parser + 補完 | 長さ、overflow、chunk 順序、未知 chunk、padding、RO 読取。既存サンプル固定制約の流用不可 |
| glTF標準 | gltf / gltf-json 候補 + 必要な追加検査 | gltf-json は実装していない extensionsRequired を Unsupported とするため、自作拡張を含む正常 .svrm にそのまま適用できるとは限らない。ライブラリの検査範囲を実測する |
| JSON Schema | Rust jsonschema 候補 | Draft 2020-12 とローカル URI 登録、外部取得拒否、Python 既存550件との同等判定。バージョン・feature・MSRV・依存ライセンスを詳細設計で確認 |
| 独立検証 | Khronos glTF-Validator | 標準 glTF の検証基準として開発/CI で利用候補。必須独自拡張に対する診断と標準部検査の差異を実測し、製品の必須実行依存にしない |

根拠（公開 API / 実装の静的確認、動作未実証）:

- https://docs.rs/gltf/latest/gltf/struct.Gltf.html
- https://docs.rs/gltf-json/latest/src/gltf_json/root.rs.html （root_validate_hook の未知必須拡張判定）
- https://docs.rs/jsonschema/latest/jsonschema/
- https://docs.rs/jsonschema/latest/jsonschema/struct.ValidationOptions.html （local resources / retriever）
- https://github.com/KhronosGroup/glTF-Validator

重要: SansaVRM が担当する必須拡張による標準ライブラリの Unsupported 診断のみを識別して扱う方針を検討し、原本の extensionsRequired を削除して完全検証済みとする方法は採用しない。仮に検査用ビューを用いる場合も、内容・参照・原本の適合判定を別にし、未知必須拡張・他の本来のエラーを隠さないことを条件にする。検証器の実対応は詳細設計・テストで実証する。現時点で特定 crate/version は確定しない。

## 5. 後続の設計・テストへの引継ぎ

- 詳細設計では入力・出力の型と所有権、リソース制限、GLB 安全境界、ローカル Schema 登録、標準 glTF 対応範囲、診断・レポート対応、依存と利用ライブラリを定義する。
- 既存 50件中 012/013/014/015/016/017 と、SVRM-FILE-002〜007 の関連ケースを P1B-02 の回帰対象候補とする。既存 fixture は JSON メタデータ検査と完成 GLB 検査の文脈を分離し、前提条件のない JSON を無理に完全配布モデルとして扱わない。正常 SVRM-FILE-001 の寸法・Rights等の残検査は後続。SVRM-FILE-008 は SansaXR 側。
- 番号付き新規テスト仕様・データでは、GLB 不正境界、padding/未知 chunk、正常な BIN なしのケース、外部参照禁止、Schema 未登録参照、未知必須／任意拡張、不正な参照、段階別結果、原本保持、実ファイル、既存回帰を具体化する。新規単体テストの行・分岐カバレッジ100%を必須とする。範囲外は明示し、実行前には合格を記録しない。
- 既存の正式フォーマット、Schema、テスト、製品コードは本段階で変更しない。SansaSurface 等の新規要求は追加しない。HLDocS 全規約の確認および正式文書更新は別工程で判断する。
- 判断事項（2026-12-30 確定）: 上記要件と既存 crate 利用・段階別検証の方針を採用する。詳細は [P1B-02-02 詳細設計案](07_P1B-02_glb_read_validation_design.md) で確認する。

---

[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > P1B-02 GLB 読取・検証境界
