[作業記録](./) > コンテンツ先行再構成

# SansaVRM コンテンツ先行再構成 WORK

## 1. 状態

- 記録日: 2026-12-19
- 更新日: 2026-12-20
- 対象: develop
- 棚卸し基準: [f51c62f91c8f6d99c63feb7a714db0436e02506c](https://github.com/mayusaki3/SansaVRM/commit/f51c62f91c8f6d99c63feb7a714db0436e02506c)
- 区分: WORK（会話での決定、既存仕様の照合、未決事項の記録）。正式仕様ではない。
- 現工程: Phase 1A の対象仕様棚卸し完了、ISSUE-01 方針確定、既存デモ照合・要件整理中。正式仕様・スキーマ・プログラム・テストの変更は未実施。
- HLDocS の最新版規約確認は後続工程へ延期する（ユーザー指示）。

## 2. 確定した作業方針

- Git を過去時点へ戻すことを前提としない。現行 develop を基準に、目標機能範囲に沿って既存内容を再構成する。過去コミットは必要に応じて参照するだけとし、reset / force push は行わない。
- 再構成は既存仕様の統合・説明順序・階層・構造の整理とする。新規要件・仕様の追加は別工程とする。発見は DISCOVERY として区別し、採否を別途判断する。
- 旧 Governance 関連の研究・仮説を正式仕様と同一視しない。不要候補の発見を削除の許可とはしない。
- 他リポジトリから早期に SansaVRM コンテンツを利用できることを優先する。最初の対象は SansaXR の既存 Godot 版・O3DE 版テストルームのオブジェクト（床、テーブル、キューブ等）。
- SansaVRM は再利用可能なオブジェクト定義・共通データを担当し、ワールド内配置、エンジン固有の描画・実行は SansaXR が担当する。技術検証用の権利情報はテストデータ扱いとする。正式な権利仕様の変更や削除は行わない。
- 全体の仕様構造整理を進めつつ、詳細は先行利用範囲から固める。通常の実装上の詳細は逐一選択肢化せず、設計の結果を示し、仕様の意味や他プロジェクトに影響する判断のみ確認する。
- 本記録は [旧復元方針](01_rollback_savepoint.md) および [旧テストルーム共通化記録](04_SansaXR_test_room_commonization.md)、[旧タスク記録](04_SansaXR_test_room_task.md) の後続記録である。過去の記録は保持する。

## 3. 先行機能範囲（会話での決定、正式仕様に未反映）

### Phase 1A: オブジェクト定義・コンテンツ先行利用

- エンジンに依存しない論理データモデルを先に整理し、その後に glTF とのマッピングを整理する。
- 基本メタデータ・識別子、形状（mesh）、ノード階層・モデル内ローカル変換、座標系・単位、材質・テクスチャ、基本的な剛体物理を範囲とする。
- 単体モデルも 1 個以上の Module で構成可能なものとして扱う。Model 直下の Property も認める。完成コンテンツの構造条件と、作成中の空モデルの扱いは区別して詳細設計する。
- Module はメッシュやノードと必ずしも一対一対応しない。分割の粒度はコンテンツ制作者が決める。仕様で粒度を強制せず、定義済み構造の整合性を検証する。
- Module は 0 個以上の Rigid Body を持ち得る。1 Rigid Body に複数 Collider を関連付け可能とする。
- 先行対応形状は Box、Sphere、Capsule、Cylinder、メッシュ参照（描画メッシュの利用と衝突専用メッシュの利用）。既存の mesh / convex_mesh の区別を参照して詳細を整理する。Heightfield / custom 等は後続。
- 剛体種別は static / dynamic / kinematic。質量、重心、慣性、摩擦、反発と基本衝突を対象とする。
- 物理値について、コンテンツ制作者による明示値、SansaVRM 共通の既定値、規定した方法による自動算出を併用する（C案）。各エンジンの暗黙の既定値には依存しない。重心・慣性の算出条件、既定値の具体値、適用対象、エラー条件は未確定。
- 衝突グループ・マスク、減衰、重力影響指定、trigger、joint、constraint、制御、センサ等の詳細対応は後続とし、既存要件を削除しない。

想定成果物はオブジェクト定義仕様、glTF 格納規則、対応 JSON Schema、テスト用コンテンツである。別の暫定コンテンツ形式を増やさず既存形式を活用する方向を推奨する（詳細設計で確認）。

### Phase 1B: 共通処理

- Validator の意味・参照整合性検証、Core の読込・書込、外部利用 API を順次整理する。
- 1A の算出規則・既定値解決処理を実装し、Runtime 側で結果を利用できるようにする。
- 先行コンテンツの利用を、全体の Core / Runtime 実装完了まで不必要に待たせない。
- Format / Core / Runtime の既存責任分離を維持する。
- プログラムは要件定義、設計文書化、番号付きテストケース作成・文書化を経て着手する。

## 4. 現行資産の照合結果（WORK: 事実）

### 4.1 既存仕様で利用できるもの

- 基本要件の目的・モデル構造・モジュール構成・実行基盤が、非人型・ワールドオブジェクト、Format / Core / Runtime の分離を既に定義している。
- 共通メタモデルが Model / Module / Slot / Property / Connection / State、および ID と参照を既に定義している。WorldObject と Prop の Module 種別も存在する。
- Core Semantic Definition の Structure / Transform / Physics Semantic がノード階層、Module 階層、座標系、ローカル変換、剛体等の意味保持を要求している。
- Geometry Extension が Geometry Container、Mesh、Primitive、vertex attribute、index、Material Slot を定義し、Primitive 用途 visual / collision 等を区別している。
- Physics Extension が Physics Container、Rigid Body、Collider を定義し、剛体種別 static / dynamic / kinematic、mass / inertia / center_of_mass、collider_ref_list、および sphere / capsule / box / cylinder / mesh / convex_mesh 等の形状種別を既に定義している。
- glTF 拡張仕様は glTF 2.0 を物理表現基盤にし、標準で保持可能な情報は標準構造を優先、固有情報はルート extensions に格納する。Module の glTF_binding は既に存在する。
- JSON Schema と Rust の Model / Module / Property は存在する。これらを廃棄して別構造を作る前提とはしない。

### 4.2 内容の再構成だけでは解決したことにならない不整合

- ISSUE-01 物理データの正本: 物理・制御メタモデル §2・§5・§6 は物理量を Property で表現すると定義する。一方、Physics Extension §2・§5〜§8 は剛体・コライダーの実体と mass 等を専用構造で保持する。正本と参照関係を明確化しなければ複数剛体の値が二重管理される可能性がある。既存 PropertyValue と JSON 定義は String / Number / Bool に限られ、同メタモデルの「array 等」とも整合していない。
- ISSUE-02 オブジェクト内部の参照: Geometry / Physics の個別定義はあるが、Module と Rigid Body、一般 Node と Mesh / Body、Collider と Mesh の対応、形状パラメータとローカル座標・単位を一貫した形でシリアライズする規則は照合対象の文書で確定を確認できなかった。既存 glTF_binding の node_index / mesh_index は単一インデックスである。
- ISSUE-03 物理定数: Physics Extension は Collider の transform / material_ref を含むが §7〜§8 には形状別寸法、メッシュ参照の具体フィールド、物理材質（摩擦・反発）の定義、既定値・自動算出規則が明記されていない。Core Semantic の「意味的挙動一致」は、異種エンジン間で数値的結果まで同一にする要求ではない。
- ISSUE-04 格納仕様と実装: glTF 拡張仕様 §4 / §5 と schemas/root.schema.json に Geometry / Physics 専用構造を明示した格納先・スキーマ参照がない。既存 Model / Module の Rust 構造は、専用の形状・剛体コレクションを直接持たない。sansavrm-gltf/src/lib.rs の現行アダプターは asset.version と node.name を主に扱い、ノードごとに Module を生成している。現行 Core で 1A データの意味保持・読込・書込が実装済みとはみなさない。
- ISSUE-05 移行途上の文書: 旧共通仕様と Layer 別文書が併存する。5001_JSONスキーマ仕様は明示的に dry-run placeholder であり、旧 04_JSONスキーマ仕様からの全文移行が未実施。移行先だけを参照し、旧文書の記述を落とさない。正式仕様セットも旧パスを列挙する暫定基準であり、両方の内容と migration 情報を参照する。
- 補足: schemas/extension-layer.schema.json の layers と glTF 拡張仕様 §15 の extension_layers は表現が異なる。Property の constraints / metadata の仕様記述と schemas/defs.schema.json の Property にも差がある。Phase 1A に関わる範囲をまず整理し、他の不整合は別途扱う。

### 4.3 ISSUE-01 設計方針確定（2026-12-20）

ユーザーは C 案を採用した。以下は比較した案の記録:

- A: 汎用 Property を正本とし、剛体・コライダー専用構造を参照または派生表現にする。
- B: 既知の物理データは専用構造だけを正本とし、物理用途の Property を使用しない。
- C（採用）: 既知の構造化物理データを Physics Extension の専用構造で一元管理し、Property は汎用・追加属性として残す。標準の物理値を Property と専用構造に重複して正本格納しない。Module や Slot との意味的参照、Property ベースの既存用途、Adapter 向け派生出力を整理する。エンジン固有属性は現行 Preservation / Adapter Extension の責任を維持する。

C案は既存の専用データモデルを再利用しつつ、既存 Property の拡張性と将来の制御・変換用途を保持できる。採用を要件・仕様の整合性判断として記録する。正式仕様への反映は後続工程で行い、未承認の形式変更を単なる再構成に混入させない。フィールド名、参照方向、状態から物理値を変更する方法は未確定。

### 4.4 既存 SansaXR デモとの照合（2026-12-20）

照合対象: [SansaXR develop のコミット 3b57f7c4a4443616089383c0aa019e9c38123290](https://github.com/mayusaki3/SansaXR/tree/3b57f7c4a4443616089383c0aa019e9c38123290)。

- [Godot main.tscn](https://github.com/mayusaki3/SansaXR/blob/3b57f7c4a4443616089383c0aa019e9c38123290/demo/demo1/godot/sansa-xr-demo-1-godot/main.tscn) を取得した。
  - Floor: BoxMesh の size は (10, 0.1, 10)。床のワールド配置は y=-0.05。
  - FrontCube / LeftCube / RightCube: 3 インスタンスが同じ BoxMesh (0.5, 0.5, 0.5) を参照する。配置はそれぞれ別。
  - LeftHandMarker / RightHandMarker: BoxMesh (0.08, 0.08, 0.15)。コントローラーを可視化するものであり、検証ルーム用オブジェクトとは区別する。
  - Floor と各 Cube は MeshInstance3D であり、保存されたシーン内には RigidBody3D / StaticBody3D / CollisionShape3D や物理値の設定がない。main.gd も XR 初期化処理のみである。したがってこのシーンを根拠に衝突や剛体属性を確定しない。
  - 寸法はシーン記載の数値。SansaVRM の座標・単位へのマッピングは後続設計で確定する。配置座標は照合根拠のみであり、SansaVRM コンテンツの定義に取り込まない。
- [Demo1 比較要求仕様 SXR-D1-REQ-006 / UGC 関連](https://github.com/mayusaki3/SansaXR/blob/3b57f7c4a4443616089383c0aa019e9c38123290/docs/ja-JP/仕様/10_Demo/01_Demo1_O3DE_Godot比較要求仕様.md) は床、位置を判断可能な Grid 相当、複数固定 Object、照明を比較用ワールド最低構成とする。UGC の正本はエンジン固有 Scene / Prefab に固定しない。
- [Demo1 基本設計](https://github.com/mayusaki3/SansaXR/blob/3b57f7c4a4443616089383c0aa019e9c38123290/docs/ja-JP/仕様/10_Demo/02_Demo1基本設計.md) は Content ID で事前配置 asset を参照する方式も許容する。Content ID の配布・ワールド参照は SansaXR 側の設計事項である。
- [O3DE 検証環境構築手順 §8](https://github.com/mayusaki3/SansaXR/blob/3b57f7c4a4443616089383c0aa019e9c38123290/docs/ja-JP/マニュアル/開発向け/10_Demo/01_Demo1_O3DE検証環境構築手順.md) は最小 level に Floor、照明、HMD、左右コントローラー表示を置くことを記載する。develop の再帰ツリーには O3DE 実シーン／Prefab およびテーブルの実データを確認できなかった。
- 現在ユーザーが利用中の Godot / O3DE テストルームが、この GitHub 登録済み Godot シーンと同一時点の内容であるかは未確認。両実シーンに基づく寸法・外観・物理の共通化は未完了。

### 4.5 Phase 1A 要件整理案（未承認の新仕様は含めない）

以下の番号は WORK 内の照合用仮番号であり、正式要求 ID ではない。§3 の決定と既存定義を実用単位に整理したもの。具体的なフィールド構造、数値、格納方式の追加は個別の不足整理・承認を経て確定する。

- OBJ-01 識別と構成: 各再利用可能なオブジェクトを独立した Model として定義でき、Module、基本メタデータ、ID、Property を関連付けられること。複数配置で同一オブジェクト定義を再利用できること。既存 Model / Module / Property を活用し、Module の分割は制作者が決める。
- OBJ-02 外観形状: 床、キューブ、テーブル等の形状をメッシュとして保持し、必要に応じて複数 Mesh / Primitive を関連付けられること。既存 Geometry Extension の mesh / primitive 構造を活用し、Module と Geometry の参照ルールを補完する。
- OBJ-03 オブジェクト内座標: Node 階層、ローカル変換、座標系・単位をエンジンに依存せず解釈できること。オブジェクトの原点とモデル内配置を保持する。ワールド上のインスタンス位置、回転等は SansaXR 責任とする。Core Semantic の Transform Semantic を活用し、具体的データと変換ルールを補完する。
- OBJ-04 外観材質: オブジェクトの基本的な Material / Texture を保持し、Mesh / Primitive と対応付けられること。既存 Material Slot と glTF 標準表現を利用する方向で具体化する。エンジン固有のシェーダー等は範囲外。
- OBJ-05 基本物理: 物理を必要としない Module を許容する。必要な場合は 0 個以上の Rigid Body と各 Body の Collider 群を定義でき、§3 の対応 Shape、Body Type、質量、重心、慣性、摩擦、反発を解釈できること。Physics Extension を正本とし標準値を Property と二重管理しない（C 案）。既定値・自動算出方法、参照、形状寸法は未確定。
- OBJ-06 交換・検証: 既存 glTF 拡張 Format を活用して共通データを作成でき、対応 Schema で構造を検証できること。標準 glTF で表現できる要素の重複格納は避け、SansaVRM 固有構造の格納規則を整備する。意味・参照検証や Core API の実装は Phase 1B。
- OBJ-07 先行利用: SansaXR 側で同一のオブジェクト定義を参照して両エンジンで使用できること。技術検証の権利情報はテストデータ扱いとし、ネットワーク同期、ワールド構成、描画実装、エンジン固有物理は SansaVRM の今回の対象外。

先行検証データ候補（未作成）:

- Floor と Cube: 登録済み Godot シーンで定義される寸法を照合基準とする。同一 Cube 定義を複数配置する利用例と、描画のみのオブジェクト定義を確認できる。ワールド位置は含めない。
- Table: ユーザーが示した対象として保持。最新の実オブジェクトの形状・寸法・材質・物理設定を参照して作成する。任意の寸法やモジュール分割を新たに決定しない。
- 基本物理: 登録済み Godot シーンには明示された物理がないため、物理ありの既存シーンの確認を優先する。既存値がない場合は仕様に従った別の検証用サンプルとして明示し、現行ルームの仕様と混同しない。
- 完了判定: 取得可能な現行オブジェクト定義の外観・モデル内構成・物理属性（定義がある場合）を共通 Format で表現できること。両エンジン上の表示と挙動は SansaXR 側で検証する。物理演算の数値完全一致は要求しない。

## 5. 保持する追加タスク

- VN3 対応: [VN3 roadmap](../../traces/spec_migration/governance_vn3_policy_extension_roadmap.md) を保持。候補の各モデルが正式採用済みとはみなさない。
- ISO/IEC 24216-1: [検討記録](03_ISO_IEC_24216-1_review.md) の ISO-001〜003 の確定方針を維持。規格本文入手まで詳細設計保留。
- MuJoCo Adapter: [申し送り](../../traces/cross_project_handoffs/sansavrm_mujoco_adapter_handoff.md)、[回答](../../traces/cross_project_handoffs/sansavrm_mujoco_adapter_response.md) を保持。後者では draft schema 作成可・正本ではないと整理されている。Adapter 入力 JSON、schema、Extension Property、更新候補、diagnostics / conversion_report、CLI / export API の正本整理は後続対象。Adapter 入力 JSON はコンテンツの交換 Format とは区別する。
- Studio AI: [回答](../../traces/cross_project_handoffs/sansavrm_studio_ai_response.md)、[分析](../../traces/cross_project_handoffs/sansavrm_studio_ai_feedback_analysis.md)、[追加フィードバック](../../traces/cross_project_handoffs/sansavrm_studio_ai_governance_feedback.md) を保持。layered asset structure、authoring / distribution / export state separation、reversible / irreversible export、preservation / validation / export への責務分離等の後続検討を消失させない。正式仕様化・採否の状態を別途確認する。
- SansaXR: §2〜§3 の先行利用対象。§4.4 のとおり登録済み Godot シーンを確認済み。最新の両デモの実データ照合は未完了。既存ルームを参照し、新しいルームを先に設計しない。

## 6. 次工程

1. ISSUE-01 の設計方針確定（C 案、完了）。
2. Phase 1A の要件一覧案を整理（§4.5、完了）。最新の既存テストルーム実データと照合し、要件一覧を確認・確定する。新規要件候補の採否は別途判断する。
3. 承認後、オブジェクト定義の論理構造、glTF 格納、JSON Schema、番号付き検証ケースを順に整理する。物理値の既定値・算出は実際のオブジェクト構成を基にまとめて設計する。
4. 仕様に沿った床・テーブル・キューブ等のコンテンツを作成し、SansaXR 側で同一データを利用する技術検証へつなげる。ワールド配置作業は対象外。

## 7. 主要な照合元

- [基本要件](../../docs/ja-JP/01_要件定義/01_基本要件/)
- [メタモデル仕様](../../docs/ja-JP/02_仕様/01_共通/02_メタモデル仕様.md)、[glTF拡張仕様](../../docs/ja-JP/02_仕様/01_共通/03_glTF拡張仕様.md)、[JSONスキーマ仕様（旧共通）](../../docs/ja-JP/02_仕様/01_共通/04_JSONスキーマ仕様.md)
- [Core Semantic Definition](../../docs/ja-JP/02_仕様/10_Core%20Semantic%20Layer/1001_Core%20Semantic%20Definition.md)
- [Geometry Rig Skinning Extension](../../docs/ja-JP/02_仕様/30_Data%20Model%20Layer/3001_Geometry%20Rig%20Skinning%20Extension%20Specification.md)、[Physics Extension](../../docs/ja-JP/02_仕様/30_Data%20Model%20Layer/3004_Physics%20Extension%20Specification.md)
- [物理・制御メタモデル](../../docs/ja-JP/02_仕様/40_Runtime%20Integration%20Layer/4001_物理・制御メタモデル仕様.md)、[Adapter Input JSON](../../docs/ja-JP/02_仕様/41_Adapter%20Contract%20Layer/4102_Adapter%20Input%20JSON%20Specification.md)
- [JSONスキーマ仕様（移行先）](../../docs/ja-JP/02_仕様/50_Validation%20Layer/5001_JSONスキーマ仕様.md)、[正式仕様セット](../../docs/ja-JP/05_トレーサビリティ/01_共通/01_正式仕様セット.md)、[移行マニフェスト](../../traces/spec_migration/migration_manifest.dry-run.json)
- [schemas](../../schemas/)、[Core](../../crates/sansavrm-core/src/)、[glTF adapter](../../crates/sansavrm-gltf/src/lib.rs)

照合は上記基準コミットの文書・当該スキーマ・ソースの静的確認に基づく。動作テスト、全リポジトリの要件・仕様の完全性評価、HLDocS 規約適合性判定は実施していない。

---

[作業記録](./) > コンテンツ先行再構成
