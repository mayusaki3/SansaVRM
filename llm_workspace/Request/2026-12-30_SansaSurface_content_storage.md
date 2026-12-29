[作業領域](../) > [Request](./) > SansaSurface コンテンツ格納方式

# SansaSurface からの申し送り：コンテンツ格納方式

- 受領日: 2026-12-30
- 管理識別子: REQ-SURFACE-001（作業管理用。正式な要件 ID ではない）
- 依頼元: [SansaSurface develop](https://github.com/mayusaki3/SansaSurface/tree/195bb7c9fc977ba725a86e556c9546212455b200)
- 状態: 受領・初期照合済み。設計方針の採否、詳細設計、相手側への申し戻しは未確定。
- 作業状態正本: [コンテンツ先行再構成 WORK](../savepoint/05_content_first_reconstruction_work.md)
- 区分: 未処理要求と初期検討。正式仕様、Schema、API 契約、実装ではない。

## 1. 受領した背景と要求

SansaSurface はテクスチャ画像や素材情報を基に、サイズ・ジオメトリー・描画条件に応じた表面表現を動的に生成する仕組み。SansaVRM の現行作業状態を維持し、並行してコンテンツ格納・参照・互換性を検討する。

現時点の SansaSurface 側の想定データ:

- Base Texture: 従来の描画に使用する基本テクスチャ。
- Surface Mapping: ピクセル単位で表面定義を指定する画像。色を表面 ID として扱い、複数レイヤーにも対応。
- Surface Parameters: 素材や表面生成に必要なパラメーター。
- Surface Generation Definition: 確定済みの生成ロジックおよびパラメーター。世代管理を可能とする。
- Reference Data: 解析・生成に必要な追加の参考画像や素材情報。

検討依頼の範囲:

1. コンテンツ内への表面定義の格納方法。
2. マテリアルと表面定義の関連付け。
3. 複数マテリアル・オブジェクト間での共有。
4. コンテンツへの内包および外部参照。
5. 生成定義の世代・バージョン・依存関係。
6. 非対応環境での Base Texture による通常描画。
7. 対応環境での表面定義の取得方法。
8. 既存コンテンツとの互換性。
9. コンテンツの権利情報との関連付け。

責任分界（依頼内容）:

- SansaVRM: 格納、参照、関連付け、コンテンツとしての整合性管理。
- SansaSurface: 表面定義の意味、生成ロジック、解析、生成、表面表現の仕様。
- SansaXR 等の実行環境: 実行環境に応じた描画およびリソース管理。
- 利用者の実行環境別負荷設定、実行環境固有のキャッシュは原則コンテンツ固有情報から分離する。

SansaSurface の内部データ構造、生成定義の詳細形式、ファイル形式、API は未確定。SansaVRM 側で先行固定しない。必要な要求事項は SansaSurface 側への申し送り候補として整理する。

## 2. 現行 SansaVRM との初期照合

照合基準: [SansaVRM develop 3719dd3](https://github.com/mayusaki3/SansaVRM/commit/3719dd337c69faa7bba46a876e11896b3ee1684b)。

- [glTF拡張仕様 §2.1、§4.2、§5、§6.4、§22](https://github.com/mayusaki3/SansaVRM/blob/3719dd337c69faa7bba46a876e11896b3ee1684b/docs/ja-JP/02_仕様/01_共通/03_glTF拡張仕様.md): .svrm は GLB、1ファイル1 Model、外部依存なし。標準 glTF 材質・テクスチャ・画像が正本。ルート拡張を原則とし、論理 ID と標準配列 index を区別する。Geometry の material_list / texture_list は必要時に利用できる。
- [Geometry Rig Skinning Extension §5.5〜5.6](https://github.com/mayusaki3/SansaVRM/blob/3719dd337c69faa7bba46a876e11896b3ee1684b/docs/ja-JP/02_仕様/30_Data%20Model%20Layer/3001_Geometry%20Rig%20Skinning%20Extension%20Specification.md) と [geometry.schema.json](https://github.com/mayusaki3/SansaVRM/blob/3719dd337c69faa7bba46a876e11896b3ee1684b/schemas/geometry.schema.json): 標準 Primitive.material から描画材質を解決し、材質値を二重管理しない。
- [glTF拡張仕様 §15](https://github.com/mayusaki3/SansaVRM/blob/3719dd337c69faa7bba46a876e11896b3ee1684b/docs/ja-JP/02_仕様/01_共通/03_glTF拡張仕様.md) の SansaVRM_extension_layer は外部形式由来情報の保持を目的とする。現行 [extension-layer.schema.json](https://github.com/mayusaki3/SansaVRM/blob/3719dd337c69faa7bba46a876e11896b3ee1684b/schemas/extension-layer.schema.json) は文書の extension_layers とは異なる layers 構造であり、実行用表面定義の汎用コンテナとして採用できるとは判断しない。この既存差異は本作業で修正しない。
- [root.schema.json](https://github.com/mayusaki3/SansaVRM/blob/3719dd337c69faa7bba46a876e11896b3ee1684b/schemas/root.schema.json) のルート拡張には追加プロパティの余地があるが、新規拡張の意味・検証・対応可否・互換性を保証するものではない。
- [権利・許諾制御 §3〜5](https://github.com/mayusaki3/SansaVRM/blob/3719dd337c69faa7bba46a876e11896b3ee1684b/docs/ja-JP/01_要件定義/01_基本要件/03_権利・許諾制御.md)、[rights.schema.json](https://github.com/mayusaki3/SansaVRM/blob/3719dd337c69faa7bba46a876e11896b3ee1684b/schemas/rights.schema.json)、[JSONスキーマ仕様 §18.3](https://github.com/mayusaki3/SansaVRM/blob/3719dd337c69faa7bba46a876e11896b3ee1684b/docs/ja-JP/02_仕様/01_共通/04_JSONスキーマ仕様.md): Rights ID / owner ID と元情報の保持、参照検証の仕組みがある。表面定義・素材・生成定義・参考資料等を個別の権利単位とする場合の owner_id の許容対象と関連付けは別途設計が必要。格納構造の妥当性は利用許諾を意味しない。
- 依頼元の参照コミットでは README と LICENSE のみを確認。内部形式・API の詳細仕様の確定を確認できないため、今回のチャットの申し送りを要求の正本として受領する。

## 3. 格納方式の初期検討（推奨候補、未採用）

独立したルート拡張に表面定義の共有集合と論理 Material ID との関連を保持する方式を推奨する。正式な拡張名、フィールド名、データ型、バイナリ格納方式は未決定。

- Base Texture は標準 glTF の描画材質・テクスチャとして維持し、表面拡張に重複格納しない。必要に応じ既存の Material / Texture ID 対応を使用する。SansaSurface が非対応でも通常描画用の情報が残る。
- 表面定義の構成を、SansaVRM の格納・参照・検証に必要な識別情報と、SansaSurface 側が定義するデータ本体に分ける。Mapping、Parameters、Generation Definition、Reference Data の内部形式はその仕様に従い、今は固定しない。
- 同じコンテンツ内で複数 Material / Module が同じ表面定義を参照できるようにする。使用する定義や共有・分割の粒度は制作者が選ぶ。手動の同一データ複製を強制しない。本体の定義 ID と material_id の関連を正本候補とし、glTF index は対応付けにのみ利用する。マテリアルごとの適用条件や上書きの要否は別途確認する。
- 現行 .svrm の自己完結性を維持する。配布時に必要な定義・画像・依存データは内包する。複数の独立 .svrm や編集用資産間での共有・外部参照は、別の運用・形式範囲として検討する。固定された版・世代および内容同一性を確認可能な参照（例: 内容ハッシュ）を候補とし、外部 URL 追加や暗黙の最新版取得を現行 Phase 1A の仕様に混入させない。
- Surface 定義の形式・仕様バージョンと、確定生成定義の世代を区別する候補。依存関係は明示的に解決し、必要なデータ・対応バージョンが不足した場合に、生成成功や完全解釈成功とはしない。Reference Data を実行に必要なものと制作・再解析用のものに区別するかは依頼元と確認する。
- 通常描画が成立する表面拡張は任意拡張（extensionsUsed に列挙するが原則 extensionsRequired に加えない）の候補とする。表面解釈を必要とする用途がある場合は別途整合条件を検討する。既存 SansaVRM 必須拡張の解釈、利用許諾、描画用派生仮ファイルと原本の区別を維持する。一般 glTF ローダーによる .svrm 直接読込を保証しない。
- 対応する SansaVRM 読取処理が定義と必要なデータを解決し、SansaSurface 側の処理へ渡す方向。内部処理、描画、キャッシュ、利用者ごとの負荷設定は別責任。格納された生成定義の取得と、許可された生成処理の実行を区別する。
- 既存表面情報なしのコンテンツを有効のまま維持する。未対応の表面拡張を保持・書き戻す際の非可逆性、参照整合性および診断は別途設計。未知拡張だから無条件に再書込可能とは扱わない。
- 権利情報は表面資産ごとの既存 Rights との関連を候補とする。素材・画像・生成定義の利用条件を区別し、元情報を保持する。実行時生成・派生物の条件や権利情報未確定の扱いは既存権利要件と今後の検討に従う。表面定義の共有や内包を権利許諾の根拠としない。

## 4. SansaSurface 側への申し戻し候補（未送信）

詳細形式の確定を求めるのではなく、将来の格納契約に必要な境界を確認する。

1. 表面定義と確定生成定義の識別・世代・仕様バージョン・互換性を区別できること。世代の選択・依存の固定が可能であること。
2. 定義が必要とする画像・データ・他定義等の依存関係、および実行に必要なものと制作・解析に必要なものの区別を、SansaVRM 側から解決可能とすること。
3. Mapping 画像の表面 ID が色空間変換、不可逆圧縮、フィルタ等で意図せず変化しないためのデータ要件、および UV・レイヤー・材質への適用条件を SansaSurface 側で定義すること。具体フォーマットやサンプリング方法は委ねる。
4. 表面定義の解釈・適用不能時の診断や Base Texture 描画への移行可否を検討すること。生成定義のデータ表現・実行モデル、対応バージョンの判断方法、データの取得境界を明らかにすること。
5. Base Texture と Surface 用の画像・情報を重複させず参照できること。コンテンツの権利単位との関連付けに必要な識別情報を維持できること。

## 5. 作業管理と未決事項

Phase 1B の P1B-02（GLB 読取・検証境界）を主作業として維持する。本件は追加要求として分離し、現行再構成・先行コンテンツ・テスト・正式仕様に新規要件として混入させない。初期検討の採否は未確定。採用が決まったら対象範囲と工程を Worklog に記録する。P1B-02 は既存の未知拡張の扱い以上に新規 Surface 機能への対応を先行追加しない。

管理規約の参照: [HLDocS main 9a2d40c（VERSION: 0.6.1-preview）](https://github.com/mayusaki3/HLDocS/tree/9a2d40c9e000ad3551da2800324bcd571216ddee) の前提条件・成果物更新運用規約・LLM_WORKSPACE規約。未処理要求を Request、現在作業を Worklog として既存保存先に記録する。HLDocS 全規約の再確認・正式文書生成は今回の対象外。

---

[作業領域](../) > [Request](./) > SansaSurface コンテンツ格納方式
