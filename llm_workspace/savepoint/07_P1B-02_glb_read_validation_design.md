[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [P1B-02 要件](06_P1B-02_glb_read_validation.md) > GLB 読取・検証 詳細設計

# P1B-02-02 GLB 読取・検証境界 詳細設計案

- 日付: 2026-12-30
- 正本参照基準: [develop a98bacb](https://github.com/mayusaki3/SansaVRM/commit/a98bacb535d8a60d32449326dbe714fe5a4b2dca)
- 状態: P1B02-R01〜R11 および要件記録 §4 の設計方向はユーザー承認済み。本詳細設計案はユーザー承認済み（2026-12-31）。
- 区分: WORK。名称、型、診断コード、制限値は承認済み設計案の具体値。正式仕様化・動作実証は未了。依存バージョン候補は実証結果により採否を判断する。
- 範囲: 配布 .svrm の読取・前段検証。論理 Model/物理の生成と完全利用判定は P1B-03/04、書込は P1B-05。SansaSurface の追加要求は別管理。

## 1. 参照した現行正本

[要件整理 §1](06_P1B-02_glb_read_validation.md) の根拠を develop a98bacb で再取得。特に [glTF拡張仕様 §2.1/4.2/6.4](../../docs/ja-JP/02_仕様/01_共通/03_glTF拡張仕様.md)、[JSONスキーマ仕様 §18.3](../../docs/ja-JP/02_仕様/01_共通/04_JSONスキーマ仕様.md)、[Validator実装仕様 §8.10/11/12](../../docs/ja-JP/02_仕様/01_共通/05_Validator実装仕様.md)、[CoreAPI仕様 §13/14](../../docs/ja-JP/02_仕様/01_共通/06_CoreAPI仕様.md)、[Validatorテスト仕様 §14](../../docs/ja-JP/03_テスト仕様/01_共通/03_Validatorテスト仕様.md) と [実 Schema 13種](../../schemas/)、[50ケース](../../tests/validator/phase1a_cases.json)、[root_visual.json](../../tests/schema/valid/phase1a/root_visual.json)、[root_minimal.json](../../tests/schema/valid/phase1a/root_minimal.json) を照合した。既存 [CoreResult](../../crates/sansavrm-core/src/result.rs)、[ValidationDiagnostic](../../crates/sansavrm-core/src/diagnostics.rs)、[ValidatorResult](../../crates/sansavrm-validator/src/result.rs) は現在の Model 用であり、複数検証段階と元バイト位置を表現できない。互換性維持のため置換しない。

## 2. モジュールと公開 API（R01/R09/R10/R11）

### 2.1 配置

| crate / モジュール候補 | 責務 |
|---|---|
| sansavrm-gltf / svrm | 専用読取の統括、読み取り専用 document、段階の実行・前段ゲート |
| sansavrm-gltf / glb | GLB header / chunk 範囲検査、借用 slice |
| sansavrm-gltf / standard | 元 JSON の標準参照、glTF 型・階層、自己完結リソースとバイナリ検査 |
| sansavrm-validator / svrm_schema | 13種実 Schema の固定登録、検証器初期化と構造検証 |
| sansavrm-validator / svrm_extensions | 拡張一覧の整合、対応状況の判定。後段論理検査に拡張可能 |
| sansavrm-validator / svrm_report | 段階・診断・coverage・対応状態の共通型 |
| sansavrm-core | 現行 Model / Diagnostics を維持。新たな依存・I/O 実装は要求しない |

依存: sansavrm-gltf → sansavrm-validator → sansavrm-core、および sansavrm-gltf → sansavrm-core。validator は gltf に依存しない。既存一般 glTF import / export とは別モジュールで実装し公開関数を維持。MuJoCo や VRM Adapter の挙動を変更しない。

### 2.2 シグネチャ案

以下は型・契約の説明用であり、製品コードではない。

```text
sansavrm_gltf::svrm::SvrmReader::new()
    -> Result<SvrmReader, SvrmInitError>

SvrmReader::inspect<'a>(&self, input: &'a [u8],
                        limits: &SvrmReadLimits)
    -> SvrmInspection<'a>

SvrmInspection::report(&self) -> &SvrmReadReport
SvrmInspection::parsed(&self) -> Option<&ParsedSvrm<'a>>
SvrmInspection::into_prevalidated(self)
    -> Result<PrevalidatedSvrm<'a>, SvrmReadReport>
```

- SvrmReader は固定の Schema 群を初期化時にコンパイルし再利用する。初期化失敗は入力不正とは別の SvrmInitError。schema registries を呼出しごとに差し替えない。
- input は呼出し側の不変バイト slice とし、原本全体を複製することを必須にしない。拡張子・ファイルパスは検証に用いない。ファイル取得と入力の所有は呼出し側の責務。
- ParsedSvrm は元バイト全体、新規所有の元 JSON Value（既定値補完・ID生成・再構成を行わない）、JSON/BIN/未知 chunk の範囲（offset,length,type）、BIN 用 slice に加え self-contained Data URI の解決結果を保持する。未知 chunk や拡張を消さない。元 JSON バイトが原情報の証跡となり Value の再シリアライズを同一原本とはみなさない。
- parsed は安全な container/JSON 読取が成立した場合のみ返す調査用データ。未検証データを描画に渡す API ではない。PrevalidatedSvrm は非公開の生成条件を持つ不変型とし、§3 の前段ゲートが成立した場合のみ生成。P1B-03 がこれを入力に論理 Model を構築する。P1B-02 では Model を絶対に返さない。
- 既存 CoreResult / ValidatorResult.success は P1B-02 結果の代用品にしない。意味・実行の未完了を bool 一つに押し込めない。

## 3. 検証手順・結果契約（R02〜R09）

### 3.1 段階

| 順 | 識別子 | 実施内容・依存 |
|---|---|---|
| 1 | container | 入力上限、GLB header/chunk、安全範囲 |
| 2 | json | UTF-8、JSON object、重複キー・有限数・入力予算 |
| 3 | gltf_standard | 元 JSON の asset.version / minVersion、標準参照・型・階層・GLB バッファ/画像リソース。§5 の対象プロファイル |
| 4 | svrm_schema | 元 JSON を完全モデル用 root Schema で検証。format_version 1.0 を確認 |
| 5 | semantic / extension_manifest | 使用実態と拡張一覧、SansaVRM に必須の payload/列挙の存在 |
| 6 | capability | 標準プロファイル・拡張の実装レベルと前段照合、意味検査の予定・未対応の識別 |
| 7 | semantic / model、semantic / physics | 後続の意味検査。本工程では NOT_RUN |

1/2 が FAIL、LIMIT_EXCEEDED、ERROR のとき後段は NOT_RUN。元 JSON が取得できれば 3/4 は互いに独立に行う。3 が不正でも安全であれば4を検査してよい。5 は4合格等の契約上の前提を満たした状態で実施、6 は拡張一覧の判定と安全な入力の成立に依存。安全な走査の前提がない部分は実行しない。標準部の一部や画像デコード等が未検証なら coverage として明示。7 の未実施を単に PASS に置換しない。

### 3.2 レポート

- StageOutcome: PASS / FAIL / NOT_RUN / UNSUPPORTED / LIMIT_EXCEEDED / ERROR。前4種は承認済み、後2種は入力の不正・機能未対応と運用上限・検証器内部障害を区別する追加候補。診断上限等で全検査未完了の場合は PASS にしない。
- 各段階: stage, check_group, outcome, reason, coverage（検査済み/保留/非該当検査項目）、diagnostics。全体: preflight_status = READY_FOR_SEMANTIC | INVALID | UNSUPPORTED | LIMIT_EXCEEDED | ERROR、full_model_status = NOT_RUN / BLOCKED（本工程）。完全モデル成功は後続でのみ付与。
- READY_FOR_SEMANTIC は段階1〜5が対象範囲で PASS、6が前段対応条件を満たすこと。段階7は必ず NOT_RUN。INVALID は確認された入力の違反、UNSUPPORTED は現在の読取プロファイルで処理不能、LIMIT_EXCEEDED は利用環境の上限、ERROR は検証環境側の問題。原本調査と前段ゲートは分離する。
- 複数の独立した結果があるなら個別の診断を保持し、全体結果の優先順位は ERROR > INVALID > LIMIT_EXCEEDED > UNSUPPORTED > READY_FOR_SEMANTIC。ただし未成立の検査が存在する限り READY としない。警告のみで所定ゲートを通過可能だが一律に error を無視する設定を設けない。
- 床/キューブの想定出力: 1〜5 PASS、6 PASS（前段についてのみ）、model/physics NOT_RUN（physics 定義なしの場合も本工程では意味判定しない）、preflight READY_FOR_SEMANTIC。完全モデル読込成功、描画成功、許諾成立ではない。未実測の期待である。

## 4. GLB/JSON・自己完結性（R02〜R04）

### 4.1 GLB

Khronos glTF 2.0 §4.4.2〜4.4.3 に従う。u32 little-endian header/chunk 長、magic、version=2、header length=実際の長さ、4-byte 整列。header 12 byte、chunk header 8 byte、各データ範囲を checked_add / checked conversions と get(range) で確認し、長さ・offset を先に検査。JSON は先頭に1個、BIN はある場合2番目に1個、重複や順序違反を拒否。後続未知 chunk は内容を解釈しないが原本と範囲を保持。未知 chunk で先頭 JSON を置換した既存負例は拒否。BIN なしを一律に拒否しない。必要な buffer と BIN の整合は JSON 後に確認する。

UTF-8 JSON は単一 object、後続の非 whitespace を拒否。JSON chunk alignment の追加 padding はスペース。JSON 文法上の末尾 whitespace と padding の境界は原本だけから一意に分離できないため、標準 JSON の末尾空白を一律不正とせず、alignment と JSON 構文を確認する。BIN padding は byteLength+0〜3 のゼロのみを許容し、bufferView が padding 部分を参照することは禁止。標準の非 BIN buffer は decoded resource の長さが宣言値以上で、参照は宣言値内に制限する。

### 4.2 JSON

serde_json を使用。通常の Value deserialize が重複キーを上書きし得るため、重複キーを検出する deserialization/preflight visitor を設け、同一 object 内の重複を JSON 検査 FAIL とする（曖昧さ防止の読取方針）。JSON number の変換エラー、有限性の欠如を成功とせず、整数 index / length / count では安全な変換と範囲を確認する。数値の無断丸め、文字列から数値への暗黙変換、null → 既定値を行わない。glTF の正当な整数値の小数点・指数表現を型ライブラリが扱えない場合も、値を推測して通過させず、表現未対応として診断する。これらの表記対応拡張は既存原本を変更せず追加可能。schema default は注釈のまま。

### 4.3 埋込データ

- buffers[0] の uri なしは BIN を参照する。BIN が必要なのにない、一致しない長さ、uri なしの通常 buffer が未解決なら拒否または未対応拡張として区別する。BIN を参照しない未使用 BIN も標準条件に照合する。
- Data URI は外部参照ではないため、自己完結 .svrm を変更せず標準の base64 data URI を扱う方向とする。buffers の MIME は application/octet-stream または application/gltf-buffer、images は標準の image/png または image/jpeg。image は uri/bufferView の選択、bufferView のとき mimeType を検証。宣言 MIME と内容の基本シグネチャを確認し、実画像の完全デコードは未実施として coverage に記録する。非対応の適法な URI 表記・画像拡張は UNSUPPORTED として区別する。
- Base64 デコード前に上限を確認し、厳格な復号と実長照合を行う。復号済みデータはコンテキスト内で保持する。外部 URL、任意ローカルパス、相対ファイル、file URI を配布 .svrm の必須描画資源として解決しない。入力からネットワーク・ファイル読み込みを行う機能自体を提供しない。権利情報 source_raw 等の単なる文字列まで URI とみなさない。
- 未知任意拡張内の依存は意味・構文を推測しない。原情報は保持し拡張を実行せず、対応する標準フォールバックが当該読取範囲で自己完結することを前段検証する。未知必須拡張、フォールバック無しの必要拡張は完全利用不可。

## 5. 標準 glTF の先行検査範囲（R06）

gltf-json 1.4.1 の Root deserialize / Validate を標準型・参照検査の補助として利用し、標準仕様の全適合検査を委譲したとはみなさない。元 JSON を正本として以下を先に/併せて検査する。

| 確認対象 | P1B-02 の設計範囲 |
|---|---|
| バージョン | GLB header version と asset.version、asset.minVersion を独立確認。現行 Schema の asset.version=2.0、format_version=1.0。minVersion が対応しない場合は利用不能。 |
| 生の index/size | gltf-json Index<T> が u64→u32 を切り詰めるため全ての解釈対象の標準 index を元 JSON から確認。0..u32::MAX の整数かつ参照先配列内。長さ・offset・count/stride も安全な数値/上限を確認。変換後の index だけを検証してはいけない。 |
| 参照 | scene→nodes、node→children/mesh/camera/skin、primitives→attributes/indices/material/targets、texture→image/sampler、material 標準 textureInfo→texture、accessor→bufferView、bufferView→buffer、image→bufferView、skin/animation 等の標準参照（先行プロファイル外は意味実行しない）。属性 map と対象配列も走査。 |
| Node 階層 | index 範囲確認後 parent count と DFS（明示 stack / color 状態）で循環・複数親、scene root が child にならないことを確認。複数 scene で同一 root node を参照可能。VALIDATOR-P1A-012/013 の既存 path を保持。 |
| 変換 | matrix と TRS の排他、配列長、有限値、quaternion 等の標準数値条件。座標を勝手に変換しない。行列の完全な分解・物理 anchor 条件は別検査。 |
| Buffer / View | offset + length を checked 演算、実リソース範囲ではなく宣言 byteLength 内と照合。使用別の target/stride、4-byte stride と glTF 規定 alignment。 |
| Accessor | 先行対象は非 sparse の SCALAR/VEC2/VEC3/VEC4。componentType/type/count、normalized、alignment、byteStride。最後の要素末尾 = byteOffset + (count-1)*stride + element_size。count>0 と checked 演算。element_size/stride、属性別条件と vertex 属性の整列を glTF §3.6.2 に従い確認。必要な情報が不足するものは通過させない。 |
| Primitive | POSITION 等の標準属性・index 参照、頂点 count の整合、unsigned SCALAR index の範囲、index 禁止値、必要な有限値、POSITION bounds、mode に対する count の条件。範囲確認後のみ little-endian 値を走査。stride や頂点 count の決め打ち禁止。 |
| Material / Texture / Image | 標準 PBR の array references、textureInfo/sampler・値の基本制約、画像 resource の内包・基本 MIME/シグネチャ。画像完全デコード、renderer の結果は後続。 |

P1B-02 は静的オブジェクト向けの先行検証プロファイルを明示する。sparse accessor、matrix accessor（列 padding を含む）、skin・animation・morph に必要な追加検査、圧縮/拡張専用 buffer 等を、単純に非 sparse の式で処理しない。標準として適法でも対象機能の安全な範囲・意味を未対応の場合は UNSUPPORTED（必要な機能の確認が完了しない）、具体的な構文異常なら FAIL。非解釈・任意拡張は保持し標準通常経路を検証する。対象外機能を原本から削除しない。標準の全数値規則、全拡張、全画像デコード、全 renderer / semantic 適合は本工程の合格に含まれない。正式規格を本記録で再定義せず、検査条件とテストを標準の該当節から導出する。

gltf-json の必須拡張診断について: 元 JSON から作成した Root を加工せず Validate 呼出し。Error::Unsupported であり、かつ元の extensionsRequired の厳密な該当 index/文字列と root_validate_hook が作る Path が一致するものだけを「必須拡張の対応判定」に引き渡す。Path は library の Path 生成 API で候補と照合する。単なる prefix/部分文字列や Unsupported 全体の無視は禁止。unknown required は段階5/6で必ず拒否、SansaVRM 既知必須は後段の自前対応表に従う。他の glTF 診断は保持する。gltf-json の型変換や診断 path の実際の振舞いはテストで実証し、実装によってこの分離が成立しない場合は前段検証を合格扱いせず選定を再評価する。

情報源:
- [Khronos glTF 2.0](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html) §2.7〜2.8、§3.6、§3.7、§3.8、§3.10、§3.12、§4.4。実装の対象・未対象を規範に照合。
- [gltf-json 1.4.1 root.rs](https://docs.rs/gltf-json/1.4.1/src/gltf_json/root.rs.html) root_validate_hook (155〜173)、Index<T>::deserialize (286〜306)。Index::new(value as u32) による狭い型への変換を確認。
- [Khronos glTF-Validator](https://github.com/KhronosGroup/glTF-Validator) は独立の開発・CI 比較器候補。原本の標準部分と必須独自拡張診断を区別し、それでも全検証を保証しない。

## 6. SansaVRM 固有検証（R03/R05/R07/R08）

### 6.1 実 Schema

- ルート直下の root, defs, model, modules, slots, states, rights, revenue, compatibility, diagnostics, extension-layer, geometry, physics の13 Schema をコンパイル時に正本から include_str! 等で直接取り込む。別の常設コピーを作らない。各 $schema / $id、重複、メタ検査・全 $ref 解決を初期化時に検査。$id 基底 https://sansavrm.local/schema/sansavrm/v1/ とファイル名の対応は固定。URI は識別用でありネットワーク取得しない。ルートは常に root.schema.json、draft=2020-12。schema_missing / unresolved_ref は初期化失敗。
- Rust jsonschema の既定 network/file feature を無効にし、registry 登録済み以外の取得を明示拒否する設定（offline および準備時 retriever の拒否）を使用。Cargo feature が他依存により有効化されても取得拒否を断らない。format annotation は Python 既存 Draft202012Validator と同じ方針。現行13種の format キーワードはなし。
- 検証時は全 root JSON をそのまま渡し、入力変更・default 挿入・後段用の値生成を行わない。schema_path と instance path を分離。既存550件、メタ13件の Python との判定一致が採用条件。将来 crates.io パッケージへの配布では workspace の外部相対 include は不適合となり得る。現在は workspace / Git リポジトリ依存を対象とし、配布パッケージ化時に同一正本を含む生成・包装手順（同一性検査）を別途整備する。

### 6.2 拡張一覧と対応

- 元 JSON の仕様で定める各 glTF object の extensions map のキーを集約し、使用名が extensionsUsed に列挙されること、extensionsRequired が Used の部分集合であることを確認。extras / source_raw 等の任意 payload を汎用再帰で extensions と誤認しない。未知拡張内部の依存を推測しない。実在する必須 SansaVRM root payload と root Schema の条件を照合。宣言型の glTF 拡張を一律に「同名 payload がない」と拒否しない。
- 拡張名の認識、構造の検査、意味の実装対応を別列に管理し、実装側固定表で判断する。任意拡張が未対応で標準フォールバック成立なら原本を保持し前段検査を通過可能。利用側・コンテンツ入力が arbitrary な名前を「対応済み」に設定する API は作らない。

| 拡張群 | P1B-02 前段 | 完全解釈 |
|---|---|---|
| model/modules/slots/geometry | 実 Schema・一覧確認 | P1B-03 の論理構築・意味検証待ち |
| rights | 構造確認 | P1B-03 の論理参照確認待ち。利用許諾の判断は別 |
| physics | 構造確認 | P1B-04 待ち |
| 既知他 SansaVRM 拡張 | Schema がある場合構造確認 | 現行工程で完全解釈未確定。必須なら UNSUPPORTED、任意は保持 |
| SansaVRM 未知 / KHR 等未対応の必須 | 一覧確認 | UNSUPPORTED、前段ゲート不可 |
| 未知任意 | 一覧確認・保持 | 未解釈。フォールバックを確認 |

対応表の各行は preflight support と semantic readiness を別々に返す。必須 model/modules/slots/geometry/physics の認識・前段検査を実施可能としただけで完全解釈が済んだとは扱わない（pending P1B-03/04）。VALIDATOR-P1A-016 の semantic/valid=false/required_extension_unsupported は報告互換維持。capability の UNSUPPORTED と同一原因で二重に入力不正を計上しない。VALIDATOR-P1A-017 の有効・未知任意は保持。

## 7. 診断・リソース制限（R02/R09）

### 7.1 診断

既存 Core DiagnosticSeverity を使用。既存 Model の DiagnosticCode / ValidationDiagnostic の機械互換を維持し、前段用に SvrmReadDiagnostic を追加する案。code、stage、check_group、severity、rule（必要時既存 test rule）、location（元 JSON Pointer または byte_offset/range、schema_path は別）、message を保持。入力不正、未対応、上限、内部エラーを分ける。ライブラリ固有の path/メッセージは補足情報であり正式 code と同一視しない。安定した順序（段階、原本走査順または path、code の決められた順）・診断上限と打切り理由を返す。

次表は既存コード体系仕様と整合させる正式差分候補（既存 enum の値を書き換えない）。

| 原因 | code 候補 | 報告 |
|---|---|---|
| magic/version/length | READ_GLB_MAGIC / READ_GLB_VERSION / READ_GLB_LENGTH | container/error、offset |
| chunk 境界・順序・個数 | READ_GLB_CHUNK_RANGE / READ_GLB_CHUNK_ORDER | container/error、offset |
| UTF-8/JSON/duplicate/root/number | READ_JSON_ENCODING / READ_JSON_SYNTAX / READ_JSON_DUPLICATE_KEY / READ_JSON_ROOT / READ_JSON_NUMBER | json/error、位置 |
| standard version / 型・値・参照 | READ_GLTF_VERSION / READ_GLTF_STRUCTURE / READ_GLTF_VALUE / READ_GLTF_INDEX | gltf_standard/error、JSON Pointer |
| hierarchy cycle / parent | READ_GLTF_NODE_CYCLE / READ_GLTF_MULTIPLE_PARENTS | gltf_standard/error、rule=node_cycle または node_multiple_parents。既存012/013の path |
| 外部依存 / buffer / accessor / image | READ_EXTERNAL_RESOURCE / READ_BUFFER_RANGE / READ_ACCESSOR_RANGE / READ_IMAGE_RESOURCE | gltf_standard/error、JSON Pointer |
| Schema mismatch / version | READ_SVRM_SCHEMA / READ_SVRM_VERSION | svrm_schema/error、instance/schema path |
| 拡張一覧 | READ_EXTENSION_NOT_LISTED / READ_REQUIRED_NOT_USED / READ_REQUIRED_PAYLOAD_MISSING | semantic/error、/extensionsUsed, /extensionsRequired または該当 root payload |
| 必須未対応 | READ_REQUIRED_EXTENSION_UNSUPPORTED | semantic/capability/error、rule=required_extension_unsupported |
| 任意未対応・保持 | READ_OPTIONAL_EXTENSION_PRESERVED | info、semantic/capability。標準 fallback 条件は別判定 |
| 対象プロファイル外 | READ_PROFILE_UNSUPPORTED | UNSUPPORTED、対象 path |
| 運用上限 | READ_RESOURCE_LIMIT | LIMIT_EXCEEDED、上限種別・実測値 |
| schema初期化/内部異常 | READ_SCHEMA_INIT_ERROR / READ_INTERNAL_ERROR | ERROR。入力不正としない |

詳細コードの正式登録は既存 [Validation Error Code体系仕様](../../docs/ja-JP/02_仕様/01_共通/13_Validation%20Error%20Code体系仕様.md) の分類・severity・安定性に従い差分提案する。本 WORK は正式コードの変更ではない。

### 7.2 上限候補

環境の負荷・メモリに応じて caller が調整可能とする（形式の上限ではない）。安全境界の無効化、外部アクセス許可、未知必須を成功扱いする項目は設けない。たとえば次の値を初期値として検証する。

| SvrmReadLimits | 初期値案 |
|---|---:|
| max_file_bytes | 256 MiB |
| max_json_bytes | 32 MiB |
| max_json_depth | 64 |
| max_json_entries | 1,000,000（object member/array element の合計） |
| max_chunks | 1,024 |
| max_decoded_data_uri_bytes | 128 MiB（累積） |
| max_binary_values_checked | 32,000,000（繰返し走査も計上） |
| max_diagnostics | 256 |

GLB の u32 長さ等、形式固有限界と checked arithmetic は調整不可。各上限は読取/割当/走査前に確認し、予算超過時の診断を1枠確保する。深さ上限は serde の安全な再帰範囲を超える設定を初期化/入力ベースで拒否。上限は検証負荷を抑制する方針であり、依存ライブラリを含む OOM や CPU 時間のハード隔離を保証しない。信頼できない大量入力を隔離する必要がある利用側は別プロセス等の実行予算を設ける。

## 8. 依存ライブラリ選定案

| 対象 | 具体候補 | 選定理由・制約 |
|---|---|---|
| GLB | std で小さな reader | 原本借用、未知 chunk、padding、境界を直接制御する |
| JSON | 既存 serde/serde_json（現 Cargo.lock の serde_json 1.0.149） | 既存依存を利用。重複キーと入力予算の補完、JSON 数値の変換を安全に扱う |
| glTF 標準型 | gltf-json =1.4.1、default-features=false、extensions/names/extras | MIT OR Apache-2.0、公開 MSRV 1.61。ロード・画像復号・URI取得をする gltf crate の import は不要。元 index 検査・標準補完を必須にする |
| Schema | jsonschema =0.68.0、default-features=false | 公開資料では Draft 2020-12、offline/registry API、MIT、MSRV 1.85。取得を禁止し、固定の実 Schema で合否対照。依存ツリー・Rust/Cargo.lock の整合は未実証 |
| Data URI | base64 =0.22.1 | MIT OR Apache-2.0、公開 MSRV 1.48。GLTF の標準 base64 に限定した厳格復号。制限を先に確認 |
| 比較検証 | Khronos glTF-Validator（開発/CI 専用、固定リリース選定は試験設計時） | 配布ファイルの追加比較。製品実行時に必要としない |

参照: [gltf-json 1.4.1 manifest](https://docs.rs/crate/gltf-json/latest/source/Cargo.toml)、[jsonschema の公開資料 (確認時0.68.0)](https://docs.rs/crate/jsonschema/latest)、[README feature / MSRV](https://docs.rs/crate/jsonschema/latest/source/README.md)、[ValidationOptions](https://docs.rs/jsonschema/latest/jsonschema/struct.ValidationOptions.html)、[base64 0.22.1 manifest](https://docs.rs/crate/base64/0.22.1/source/Cargo.toml.orig)。バージョンは本案の第一固定候補であり、実際の依存解決・コンパイル・間接依存のライセンス/セキュリティ確認・API 実証は未実施。環境に cargo/rustc がないことを確認した。未検証の Cargo.lock を手作業で作らない。テスト仕様/データ作成後の実装・検証で明示的に解決、Cargo.lock を生成し、Windows CI と必要な Linux 検証、依存 feature tree、Schema 合否を確認。不成立なら採用せず問題を記録して再選定する。

## 9. 次工程と正式仕様への反映候補

採用後、以下の位置に必要な差分を提示し正式文書への反映を判断する。正式仕様の根拠・既存識別子・旧/Layer の移行状態を維持し、HLDocS 全規約の確認延期と正式生成の前提を混同しない。

- glTF拡張仕様 §2.1/4.2・Validator実装仕様 §8.10/11/12: 前段読取契約、標準・Schema・拡張/意味の段階と対応可否、現行自己完結条件の扱いを明確化。
- CoreAPI仕様 §14.1 の後続、または既存 I/O 仕様との関係が明確な追加位置: 専用 .svrm 読取 (inspect / PrevalidatedSvrm) の契約を記載。既存の import_gltf を差し替えない。
- JSONスキーマ仕様 §18.3: root からの固定ローカル Schema 検証および入力差分を明示（schema.json自体の設計変更はなし）。
- Validator実装/診断コード体系: 段階別結果と前段診断の正式 code 対応を記載。
- P1B-02-03: 番号付きテスト仕様作成、テストデータの準備と正本照合。要件R01〜R11→設計→テストの対応を作る。既存 VALIDATOR-P1A-012〜017 の JSON の規定対象だけを検査し、BIN の存在を前提とした完全 GLB テストへ転用しない。例えば root_minimal.json から正常 BIN なし GLB、既存 floor/cube の正常・異常ファイル、未知 chunk、0〜3 byte padding、不正 index 2^32、明示未対応、依存取得拒否、limits、二重キー、段階/diagnostics、原本保持などを対象にする。既存550件・26件・50件の合否/未実行記録は変更しない。
- P1B-02-03 のテスト仕様案・138件の入力データ・正式差分案を [08_P1B-02 テスト設計](08_P1B-02_glb_read_validation_test_design.md) に整理済み（2026-12-31、確認待ち）。
- P1B-02-04: テスト仕様・テストデータ確定後に製品コードを作成し、Rust 新規単体テスト行・分岐100%の実測、結合・既存回帰、公式 glTF 検証器との限定比較。未実績は PASS としない。
- P1B-03: 前段を通過した入力の論理 Model・Geometry/Rights 等の構築と参照 Validator、描画利用の検証。P1B-04: Physics、P1B-05: 書込。SVRM-FILE-008 は SansaXR 側に残す。

---

[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [P1B-02 要件](06_P1B-02_glb_read_validation.md) > GLB 読取・検証 詳細設計
