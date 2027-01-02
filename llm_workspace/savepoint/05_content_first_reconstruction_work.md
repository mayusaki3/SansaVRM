[作業記録](./) > コンテンツ先行再構成

# SansaVRM コンテンツ先行再構成 WORK

## 1. 状態

- 記録日: 2026-12-19
- 更新日: 2026-12-31
- 対象: develop
- 棚卸し基準: [f51c62f91c8f6d99c63feb7a714db0436e02506c](https://github.com/mayusaki3/SansaVRM/commit/f51c62f91c8f6d99c63feb7a714db0436e02506c)
- 区分: WORK（会話での決定、既存仕様の照合、未決事項の記録）。正式仕様ではない。
- 現工程: Phase 1A の対象仕様棚卸し完了、ISSUE-01 方針確定、OBJ-01〜07 要件確定、論理データ構造 C 案確定、座標・基本形状・物理値詳細 C 案確定、glTF 格納構造案採用、拡張子 `.svrm` 確定。Phase 1A の共通メタモデル・格納・形状・物理・glTF 変換の正式仕様への初回反映を実施。Phase 1A の JSON Schema 設計（仕様書）を反映。番号付き Phase 1A テスト仕様・テストデータの整備、および設計 Schema に対する独立確認を実施（§4.11）。自動テストランナーの実装・単体テスト・現行実スキーマとの比較を実施（§4.12）。Phase 1A の実スキーマ整合・構造検証550/550 PASSを確認（§4.13）。SansaXR の既存オブジェクト定義の照合を開始（§4.14〜4.19、現行両実シーンを確認し、Floor / Cube の先行 .svrm 作成・実ファイル26ケースの合格・申し送りを完了。O3DE サンプル由来 Table は対象外。実デモ統合・製品検証は残件）。Phase 1B の着手前棚卸しと実施順案を §4.20 に整理しユーザー承認済み。P1B-02 の要件・設計方向は承認済み（§4.22〜4.23）。詳細設計はユーザー承認済み（§4.24）。P1B-02-03 のテスト仕様と138ケースは承認済み。P1B-02-04-A の契約ランナー、番号付き単体試験を作成・検証した（§4.25）。Rust側の部分接続 P1B-02-04-B1（§4.26）に続き、標準glTF先行profileを P1B-02-04-B2（§4.27）、拡張・対応判定とGLB契約118件の全接続を P1B-02-04-B3（§4.28）として保存。SansaSurface の追加要求 REQ-SURFACE-001 は別の Request に受領し初期照合済み（§4.21）、詳細採否は未確定。製品への部分実装を開始。完全検証・利用可否は未確定。
- HLDocS の最新版規約確認は後続工程へ延期する（ユーザー指示）。

## 2. 確定した作業方針

- Git を過去時点へ戻すことを前提としない。現行 develop を基準に、目標機能範囲に沿って既存内容を再構成する。過去コミットは必要に応じて参照するだけとし、reset / force push は行わない。
- 再構成は既存仕様の統合・説明順序・階層・構造の整理とする。新規要件・仕様の追加は別工程とする。発見は DISCOVERY として区別し、採否を別途判断する。
- 旧 Governance 関連の研究・仮説を正式仕様と同一視しない。不要候補の発見を削除の許可とはしない。
- 他リポジトリから早期に SansaVRM コンテンツを利用できることを優先する。最初の対象は SansaXR の既存 Godot 版・O3DE 版テストルームの共通オブジェクト（床・キューブ）。O3DE の動作比較用に追加したサンプル由来テーブルは対象外（§4.19）。
- SansaVRM は再利用可能なオブジェクト定義・共通データを担当し、ワールド内配置、エンジン固有の描画・実行は SansaXR が担当する。技術検証用の権利情報はテストデータ扱いとする。正式な権利仕様の変更や削除は行わない。
- 全体の仕様構造整理を進めつつ、詳細は先行利用範囲から固める。通常の実装上の詳細は逐一選択肢化せず、設計の結果を示し、仕様の意味や他プロジェクトに影響する判断のみ確認する。
- 本記録は [旧復元方針](01_rollback_savepoint.md) および [旧テストルーム共通化記録](04_SansaXR_test_room_commonization.md)、[旧タスク記録](04_SansaXR_test_room_task.md) の後続記録である。過去の記録は保持する。

## 3. 先行機能範囲（決定時点の記録、正式仕様への反映状況は §4.9）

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

### 4.5 Phase 1A 要件確定（2026-12-21）

ユーザーの進行指示により OBJ-01〜07 の要件範囲を確定した。以下の番号は WORK 内の照合用仮番号であり、正式要求 ID ではない。§3 の決定と既存定義を実用単位に整理したもの。具体的なフィールド構造、数値、格納方式の追加は詳細設計・承認を経て確定する。最新デモの実データはコンテンツ作成前に照合する。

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

### 4.6 Phase 1A 論理データ構造（2026-12-21 提案、2026-12-22 C 案採用）

基準: [SansaVRM develop 4c2430cf3f1a59a848a8ef2f7168f1b2287daf99](https://github.com/mayusaki3/SansaVRM/tree/4c2430cf3f1a59a848a8ef2f7168f1b2287daf99)。ユーザーの C 案選択により論理構造の方針を確定した。正式仕様への反映は未実施。§4.6.3 の具体的な数値・算出・解釈規則は §4.7 の詳細案として確認する。構造名・参照名は論理上の説明用であり、JSON フィールド名の確定ではない。

#### 4.6.1 既存構造から残すもの

- Model: 交換・再利用対象のまとまり、Module、Model 直下 Property、既存 Slot / Connection / State / Rights 等。
- Module: 内容・機能・権利等の論理的な構成単位。分割の粒度は制作者が決定する。Node / Mesh との一対一対応は要求しない。
- Geometry Container: 共通形状データの管理。既存 Mesh / Primitive / Material Slot を保持。
- Physics Container: 物理実体の管理。既存 Rigid Body / Collider、将来の Joint / Constraint 等を保持。
- Property: 汎用・追加属性。標準の物理値を重複格納しない（ISSUE-01 C）。
- Slot / Connection: 装着・機能・意味的接続。オブジェクト内の Node 親子関係を常に Connection として複製するものではない。既存の用途を維持する。

#### 4.6.2 推奨構造（C: 論理構造と幾何学的構造を分離）

Model に Module 群、Node 群、Geometry Container、必要な場合に Physics Container を関連付ける。従来の関連要素も保持する。

- Node: ID、親 Node 参照（ルートは無し）、ローカル変換、任意の Mesh 参照、必要に応じて所有 Module 参照。形状の配置・姿勢の定義単位であり、空 Node も許容する。
- Mesh: 形状データ自身。複数 Node から同一 Mesh を参照できる。Primitive と Material Slot を利用し、Material / Texture の参照を保持する。
- Rigid Body: 所属 Module の参照、物理基準となる 1 Node の参照（anchor）、body_type、標準物理量、collider_ref_list。Module の剛体数は 0 以上。
- Collider: 独立した ID、shape_type、形状寸法または Mesh 参照、Rigid Body に対するローカル位置・回転、物理材質参照。Collider の実体は Physics Container 内で管理し、所属は Rigid Body の collider_ref_list のみで定義する。Collider の共有が必要な場合も同じ Collision Mesh 等の形状情報を参照し、配置を持つ Collider 実体は別にする。
- Material / Texture は外観用。Physics Material は摩擦・反発等の物理用であり、外観材質と別の実体・意味を持つ。既存 Collider.material_ref の参照先を物理材質として明確化する。
- Model 内の参照は ID ベースとし、配列インデックス等の外部シリアライズ方式は論理上の正本とはしない。

所有と参照の重複防止:

- Node の所有 Module を必要な場合に 1 つとし、モデル全体の共通ルート等は特定 Module の所有を必要としない。Module は自身の Node 参照一覧を別の正本として保持しない（逆引きは派生）。
- Module が複数 Node / Rigid Body を持っても、Node 親子関係から Module の意味上の装着関係を自動的に決めない。
- Node の Mesh 参照は Shape の再利用を表す。形状実体と配置実体を混同しない。
- 1 Rigid Body は 1 anchor Node を持つ。異なる独立 Rigid Body に同じ anchor Node を使わない。anchor は Model 内ローカル基準であり、ワールド位置ではない。
- 基本剛体の描画追従は anchor とその子孫（別 Rigid Body の anchor 以降を除く）を利用する案。親子 Node であっても別剛体の拘束関係を暗黙には生成しない。Module 所有と剛体追従の範囲は別概念とする。
- Collider の transform は Rigid Body の基準に対する相対姿勢とし、描画 Node の姿勢と別の正本である。両者の寸法や位置を常に一致させる必要はない。明示された Mesh 参照によって同じ形状データを利用できる。
- Node の初期ローカル変換は定義情報である。実行時の位置・回転、速度等をコンテンツの定義値とは区別する。

#### 4.6.3 座標・形状・物理値の設計方向

- 基準座標は glTF 2.0 に合わせる案（右手系、+Y 上、正面を持つモデルは +Z 正面、長さ m）。回転は正規化 quaternion の XYZW、描画 Node のローカル変換は translation・rotation・scale またはそれと同等の行列として解釈する。外部形式からの座標変換は意味を維持し、元形式の情報を必要に応じ保存する。この選択は論理内部を glTF 配列構造に依存させることを意味しない。
- 物理量は SI 単位を基準とする案（質量 kg、重心 m、慣性 kg·m²）。重心と慣性の基準位置・軸を Rigid Body のローカル基準で定義する。慣性の表現形式と詳細規則は次工程。
- Collider の primitive 寸法は正の実寸で定義する方向。Box の 3 辺、Sphere の半径、Capsule/Cylinder の半径・軸方向長さ。Capsule の長さ定義、軸の向き、Mesh の適用条件、物理での scale 解決は詳細設計時に確定する。非一様 scale 等の処理を Runtime の暗黙動作に委ねない。
- 描画だけのオブジェクトは Physics Container / Rigid Body を持たないことを許容する。物理なしと static body は区別する。
- 質量・重心・慣性等は明示値／共通既定値／規定された自動算出の既決定方針を適用する。各値の適用条件・既定値と算出法は未確定。Runtime が暗黙の値を決定する仕様にはしない。
- Joint / Constraint / Sensor / Control、衝突グループ等をここで追加設計しない。既存の後続仕様は削除しない。

glTF 座標系・Node 変換の参照: [Khronos glTF 2.0 Specification](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html)（Coordinate System and Units、Transformations）。格納方式、extension 名、ID とインデックスのマッピングは次工程で扱う。

#### 4.6.4 代表例による構造の確認（設計説明、コンテンツ未作成）

- 既存 Godot の床: 1 Model、1 Module、1 Node、1 Mesh とできる。物理属性は登録済みデータからは確認できないため付けない。床のワールド位置は SansaXR 側。
- 既存 Godot のキューブ: 1 Model、1 Module、1 Node、1 Mesh を定義すれば、SansaXR の 3 インスタンスから同じコンテンツを参照できる。
- 仮想的な物理付きテーブルの構造例: 1 Module、天板・脚等の複数 Node / Mesh、1 Rigid Body、複数 Collider。制作者が必要と判断すれば天板・脚を複数 Module に分けても良い。部品を Module として分割しただけで物理的に独立した挙動を要求しない。これは実際のデモの形状・寸法・剛体方式の決定ではない。
- 将来の複数剛体: 1 Module 内でも複数の物理基準 Node と Rigid Body を定義できる。今回 Joint 等は扱わない。

#### 4.6.5 整合性変更と再構成の区別

- 既存の [変換仕様 §glTF変換](../../docs/ja-JP/02_仕様/01_共通/07_変換仕様.md) は glTF node を Module、node.children を Connection に直接マッピングする。SansaVRM が明示した Module / Node / Connection を保持する場合には、これを強制すると制作者裁量や両構造の独立性を失う。
- よって、C 案採用時の変更候補は、明示済み SansaVRM 構造の読み込みではその定義を優先し、SansaVRM 拡張を持たない glTF の import 時に限って Node から Module を生成する従来方式を一つの変換方針として扱うこと。変換時の自動生成規則自体は後続で確定する。
- 物理・制御メタモデルの Property 正本記述は ISSUE-01 で承認済みの専用構造優先方針に合わせる。
- Node 実体、Module / Body との参照、形状寸法、物理材質等の不足仕様を補完する必要がある。単なる文書並び替えとは区別し、承認済みの論理構造方針を基に具体化する。
- 旧共通文書・Layer 文書の内容とトレーサビリティを保持し、移行先だけで判断しない。未承認の削除・置換は行わない。

比較した選択肢:

- A: 従来変換仕様の Node と Module の一対一対応を全コンテンツに適用する。既決定の制作者裁量に合わない。
- B: Node と Module を分けるが、Module ごとに独自の Node ツリーを持つ。共通ルートや複数 Module にまたがる階層の表現に追加の仕組みを要する。
- C（採用）: Model の共通 Node 階層と Module の論理構造を独立させ、ID 参照で関連付ける。Physics は Rigid Body の anchor と Collider で定義し、Module の分割に依存しない。既存 Geometry / Physics Container と Slot / Connection を再利用する。

### 4.7 Phase 1A 座標・基本形状・物理値の詳細（2026-12-22、C 案採用）

設計基準: [SansaVRM develop 9b693e7c8597a1b84c42f31f192ff8ceaadcbfef](https://github.com/mayusaki3/SansaVRM/tree/9b693e7c8597a1b84c42f31f192ff8ceaadcbfef)。§4.6 の方針を具体化する設計候補。対象は OBJ-02〜05。フィールド名は論理上の説明用。既存の Physics Extension §5〜8 を活用する。ユーザーは自動算出の C 案を選択した。前回提示した座標・形状・物理値の詳細と合わせ、先行設計の基準とする。正式仕様やコードは変更していない。具体的な算出式・数値許容差・格納形式は後続工程。

#### 4.7.1 座標・変換

- 共通座標は右手系、+Y 上、正面を持つモデルは +Z 正面、長さ m、角度 rad、質量 kg、慣性 kg·m²。glTF の座標・長さ単位と一致させる提案。外部形式固有の座標情報は必要に応じ元情報として保持する。
- Model 原点を基準とし、Node の transform は親 Node に対する相対変換（ルートなら Model 原点）。ローカル変換は TRS または glTF が表現可能な同等の行列。回転は単位 quaternion XYZW。親から子へ T×R×S の順序に従う変換を合成する。
- Node の transform の省略時は translation=(0,0,0)、rotation=(0,0,0,1)、scale=(1,1,1) とする案。階層は循環を持たず、親 Node は 0 または 1。
- Collider の局所 pose は Body 基準の translation と rotation。形状寸法は Body 基準で確定した実寸とし、描画 Mesh の Node scale を暗黙には継承しない。Collider に描画用 scale を別管理しない。
- 物理基準 Node までの変換に非単位 scale、鏡映、せん断等がある場合、先行共通利用では座標・形状への明示的な焼き込みまたは別の正規化された物理基準 Node により剛体 pose と物理寸法を解決する。解決できない物理定義は診断対象とし、エンジン固有の自動解決に委ねない。描画だけの Node の scale を一律禁止しない。
- ワールド内の位置・姿勢・インスタンス変換は今回の SansaVRM オブジェクト定義の対象外。

#### 4.7.2 Collider の基本形状

すべての primitive 寸法は有限の実数で m 単位。形状の局所原点は形状中心、Collider の局所 pose で Body からのずれと方向を指定する。

- Box: x / y / z の全辺長（すべて正）。
- Sphere: radius（正）。
- Capsule: radius（正）、cylinder_length（半球を除いた円筒部の長さ、0 以上）。局所 +Y を軸とし、全長は cylinder_length + 2×radius。円筒部長 0 は球に相当する。
- Cylinder: radius と全軸長 height（ともに正）。局所 +Y を軸とする。
- Mesh: 既存 Mesh ID を参照し、その形状データを衝突形状として使用する。描画用と衝突専用のどちらも参照可能。Mesh の局所座標で定義された確定寸法を使用し、別 Node の描画変換を暗黙に取得しない。
- Convex Mesh: 明示された凸衝突形状の Mesh ID を参照する。自動凸包生成・凸分解は先行定義に含めない。
- 共通利用の基準: 非凸を含み得る mesh は static を先行基準とする。動的・kinematic な非凸メッシュのエンジン間実行可能性は保証せず、対象 Runtime で対応可否・近似を診断する。convex_mesh と primitive は basic rigid body の共通候補。既存の形状・Body Type の定義や保存対象を削除しない。

#### 4.7.3 Body Type と値の解決

- 物理なし: Rigid Body を持たず、表示形状だけを持つ。static と同一視しない。
- static: 物理挙動によって位置を変えない。質量・重心・慣性を実行上の必須値としない。
- kinematic: 外部指示による pose 変更を受ける。質量・重心・慣性をその移動のための必須値としない。
- dynamic: 力や衝突に応じて物理挙動を行う。有限で正の質量、有限な重心、妥当な慣性を解決できること。
- static / kinematic に物理量の原情報がある場合は保持可能。dynamic と同じ動作を意味しない。

値の指定方針案:

- mass: dynamic は制作者の明示した正の値を必須とする。質量を Collider 寸法だけから推定しない。材質密度なしで任意の全体質量を暗黙決定することを避ける。質量の密度指定による推定は承認済みの先行範囲に含めず、後続検討とする。
- center_of_mass: 明示値または規定した自動算出。
- inertia: 明示値または規定した自動算出。
- friction: 有限で 0 以上、共通既定値 0.5（提案）。
- restitution: 0〜1、共通既定値 0.0（提案）。
- Physics Material は Collider から参照可能とし、未指定の場合は共通既定値を適用する。外観用 Material を物理材質として解釈しない。摩擦・反発の組合せ則やエンジン固有設定は今回の数値完全一致保証の対象としない。適用不能・近似は診断し、エンジン固有既定値への無通知置換はしない。
- 明示値、規定された既定値、自動算出のどれを利用するかを解釈規則で区別する。null・欠落・自動指定の格納表現は次工程で確定する。未定義値や算出失敗を別の値に黙って置換しない。導出結果を別正本として重複編集しない。

慣性の共通表現案:

- Body のローカル座標軸と center_of_mass を基準にした 3×3 対称慣性テンソル。独立な 6 成分 (Ixx, Iyy, Izz, Ixy, Ixz, Iyz) を保持する。非対角成分は行列要素（例: Ixy = -∫xy dm、重心基準）とする。主軸形式を必要とする Adapter は変換する。
- dynamic では有限、正の主慣性モーメントおよび物理的に妥当な三角不等式を検証する方向とする。数値許容誤差や丸めはテスト仕様とともに定義する。

#### 4.7.4 自動算出（C 案確定）

C 案をユーザーが採用した。算出は SansaVRM 共通処理（Phase 1B）で行うため、Phase 1A は入力と計算結果の意味を規定する。単純形状を含め、適用対象の Collider 寸法・局所 pose が解決済みであることが前提。

- A: すべての衝突形状の実体積の和集合（Mesh も含む）を求めて正確な重心・慣性算出を試みる。複雑なメッシュの閉曲面判定・交差形状処理等が必要。
- B: 単一の基本 primitive のみ自動算出し、複数 Collider や Mesh の剛体は明示値とする。
- C（採用）: 単一・複数の基本 primitive を、均質な独立した体積要素として自動算出できるようにする。複雑な Mesh を含む形状等は明示値を使用する。重複体積の厳密除去や Mesh の質量性質積分を先行範囲に含めない。

C 案の計算定義:

- 各 Collider の体積 V_i を primitive 寸法から求め、ユーザー指定の Body 全質量 M を、m_i = M × V_i / ΣV_i で配分する。すべての対象を共通密度と仮定する。質量の合計は常に M。
- 各 Collider の重心 c_i をその局所 pose から Body 座標に変換し、全体重心 C = Σ(m_i × c_i) / M を得る。
- 各 Collider の均質体の慣性テンソルを自身の形状中心基準で求め、局所回転により Body 座標軸へ変換する。平行軸の定理により全体重心へ移し、合計を Body の慣性テンソルとする。数式表現: I = Σ[R_i I_i R_i^T + m_i((d_i·d_i)E - d_i d_i^T)]、d_i = c_i - C、E は単位行列。
- 重複する Collider は独立要素として加算する（重複部分が二重に寄与する）。これは実体積の和集合や物体の材質分布を厳密に表現する方式ではなく、決定的な近似として明記する。本案は overlap の判定処理を要件としない。正確な値が必要なら明示値を指定できる。
- Mesh / Convex Mesh を含む場合、または算出可能な Collider がない場合は、自動算出を不適用とする。dynamic では必要な値の明示を要求する。元フォーマットに明示値があれば尊重する。メッシュの有無自体を禁止しない。
- 自動慣性は上記の均質分布が示す重心と一致した重心を前提とする。任意に明示した重心と自動重心が異なるときは、妥当な慣性を制作者が明示する。明示慣性と自動重心の組合せは妥当な値として検証する。許容誤差は後続テスト設計で定義する。
- 自動算出に用いる primitive の閉形式、演算順序、許容誤差、数値範囲、エラーケースは後続工程で設計・テスト仕様化する。
- 説明例（実デモ値ではない）: 一辺 0.5m、全質量 1kg、原点中心の単一 Box は自動重心 (0,0,0)、対角慣性 1/24 kg·m²、非対角 0。物理なしの登録済み Godot キューブにこの値を設定済みとは扱わない。

関連情報源:
- [Physics Extension Specification](../../docs/ja-JP/02_仕様/30_Data%20Model%20Layer/3004_Physics%20Extension%20Specification.md) §5〜8 と [Geometry Rig Skinning Extension Specification](../../docs/ja-JP/02_仕様/30_Data%20Model%20Layer/3001_Geometry%20Rig%20Skinning%20Extension%20Specification.md) §5〜6。
- [Khronos glTF 2.0 Specification](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html) §3.4、§3.5（座標・単位・Node）。
- [MuJoCo XML Reference](https://mujoco.readthedocs.io/en/3.6.0/XMLreference.html) body/inertial、geom/mass・density（明示された慣性と形状からの推定の参考。MuJoCo の規則を SansaVRM の正本として採用するわけではない）。
- 旧 [MuJoCo連携仕様](../../docs/ja-JP/02_仕様/01_共通/09_MuJoCo連携仕様.md) に Property ベースの mass/inertia 記述があるため、ISSUE-01 の承認済み方針と整合を取る後続対象に含める。

### 4.8 Phase 1A glTF 格納構造案（提案時点の記録、§4.9 で採用）

基準: [SansaVRM develop ebb02ba560f7be7ae049ac501cc9671e22fce1f8](https://github.com/mayusaki3/SansaVRM/tree/ebb02ba560f7be7ae049ac501cc9671e22fce1f8)。OBJ-01〜07 および確定済み §4.6〜4.7 を glTF 2.0 にシリアライズする具体案。既存の glTF 拡張仕様 §2、4〜8、17 を優先して活用する。新しい暫定的なコンテンツ形式を設けない。以下の未承認のフィールド名・名前空間・ファイル拡張子・バージョン・解釈規則は詳細案であり、正式仕様・スキーマの変更はまだ行わない。

#### 4.8.1 ファイル構成

- 共通データは glTF 2.0 + SansaVRM 拡張として表現する。
- Phase 1A の配布・リポジトリ間受け渡し用には、GLB（JSON とバイナリを格納）を第一候補とする。形状バッファと必要な画像を内包し、外部の相対パスや URL がなくてもオブジェクト単体で利用できるようにする。
- ファイル名は既存 Adapter Input JSON 仕様に使用例のある .sansavrm を SansaVRM コンテンツの識別用拡張子とする案。.glb でも同一の内容を保持できる。拡張子を変更するだけで別形式になったり SansaVRM 拡張の処理が不要になったりするわけではない。読み込み時には内容・バージョン・必須拡張を確認する。
- 編集・デバッグ用途として標準の .gltf + buffer / image の構成を利用できる方向とするが、先行配布標準は自己完結 GLB。これは既存要求の複数ファイル構成を廃止するものではない。
- 1 ファイルに 1 Model を格納する Phase 1A の先行配布例とし、複数の Module を許容する。標準 glTF の default scene は当該オブジェクト自身の描画構成とする。ワールド内の Floor や Cube の複数配置のルートシーンは格納しない。既存の複合モデル・将来の形式構成に関する要件を削除しない。

#### 4.8.2 glTF 標準領域を正本とするデータ

- asset.version: glTF のバージョン 2.0（SansaVRM 独自仕様バージョンと区別）。
- scene / scenes / nodes: Model 内の描画対象と root Node 群、Node の親子関係（children）、local TRS または matrix、Mesh の配列参照。Phase 1A 配布例は default scene を明示し、全ての対象 Node がその階層に含まれる（空 Node や物理 anchor Node を含む）。論理 Model の原点はこのシーンの座標原点とする。
- meshes / primitives / accessors / bufferViews / buffers: Mesh の頂点、インデックス、属性等。描画用 Mesh の Primitive から標準 material を参照する。
- materials / textures / images / samplers: 外観用の材質・テクスチャ（glTF で表現可能な範囲）。
- 標準の Node 階層、変換、Mesh 結合、頂点実体、材質値等は SansaVRM 固有領域に複製しない。論理データモデルへの解釈時に標準領域から構築する。
- 衝突用の Mesh も標準 meshes に格納し、SansaVRM Physics が対応する論理 Mesh ID を参照する。専用衝突 Mesh は描画対象 Node に結び付けない。共用 Mesh は通常どおり描画できる。Phase 1A では Collider は参照 Mesh 全体を衝突形状と解釈し、一部 Primitive のみ必要なら別 Mesh として定義する（基礎データの accessors 等は共用可能）。用途フラグだけで glTF 描画を停止させることを前提にしない。

#### 4.8.3 ルート拡張の構成

既存構造を以下のように活用する:

- SansaVRM_model: Model の ID、Module ID 一覧、Slot ID 一覧、Property、Connection 等を保持する。SansaVRM 独自 format_version を追加する案（初版候補 "1.0"。既存 schema URI の v1 と整合を確認した上で正式値を確定）。Node の論理 ID と glTF index の対応、および任意の owner_module_id を nodes 一覧として追加する案。
- SansaVRM_modules: 既存 Module 一覧、module_id、type、slots、properties 等。Node や Mesh と一対一対応を強制しない。
- SansaVRM_slots: 既存仕様を保持し、今回 Slot のないコンテンツは slots: [] として表現する。
- SansaVRM_geometry（追加候補）: Geometry Container と、Mesh / Primitive / Material Slot 等の論理 ID と標準 glTF 要素の対応を保持する。実際の頂点・材質データ、Node の TRS 等は標準領域に置く。既存 Geometry Extension の意味情報（usage、必要なら source_raw / preservation_ref 等）は保持できる。
- SansaVRM_physics（追加候補）: Physics Container の実体を保持する。rigid_body_list、collider_list、physics_material_list。物理なしのコンテンツには不要。既存の後続 Physics 要素は維持するが今回の詳細対象外。
- SansaVRM_rights、SansaVRM_states、SansaVRM_revenue、SansaVRM_compatibility、SansaVRM_diagnostics、SansaVRM_extension_layer: 既存仕様に従い、必要な場合に利用する。未使用要素は今回新規設計しない。技術検証用の権利情報は既存仕様・スキーマの差異を確認してテストデータとして扱い、実際の権利許諾とみなさない。

ID とインデックス:

- 既存 Model / Module / Slot の ID 規則を維持。Node / Mesh / Primitive / Material / Texture / Material Slot / Physics Container / Rigid Body / Collider / Physics Material は Model 内で型ごとに ID により識別する案。Primitive の glTF index は所属 Mesh 内の index。
- SansaVRM 内部の参照は論理 ID。標準 glTF 要素へのマッピングにのみ 0 始まりの index を使用する。
- Node の対応: node_id、node_index、任意の owner_module_id。glTF nodes 配列の対象要素と一対一の対応とし、同じ glTF node_index を複数の論理 Node の正本に割り当てない。所有 Module を他方に別一覧として正本保持しない。
- Mesh の対応: mesh_id、mesh_index、必要な Primitive 対応（primitive_id、primitive_index、usage、任意の material_slot_id）。マテリアル／テクスチャの論理 ID が必要な場合は、それぞれの glTF index との対応を同じ Geometry 拡張に保持する。Material Slot の関連付けと標準 Primitive の材質参照を整合させる。材質値・標準参照そのものは複製しない。
- import / export 時に論理 ID を維持し、glTF 配列が再順序化される場合は対応表を更新する。ID と index の解決不能、範囲外、重複・欠落は検証エラーとする。
- 既存 Module.glTF_binding.node_index / mesh_index の単一参照は Phase 1A の複数 Node 構造の正本にはしない。既存の明示的な対応の意味・移行を確認し、必要なら派生情報として扱う。Node の所有や Mesh 対応を二重管理しない。
- 既存の普通の glTF の import 時の自動 Module 生成は、SansaVRM 構造が明示されていない場合の変換方針として整理する。完全な SansaVRM からの読み込みは明示された論理構造を優先する。Node と Connection の両方を一律に複製しない。

#### 4.8.4 Physics 拡張の具体表現候補

- Rigid Body: rigid_body_id、module_id、anchor_node_id、body_type、mass、center_of_mass、inertia、collider_ref_list 等。
- Collider: collider_id、shape_type、transform（translation / rotation）、shape_parameters（種類別）、任意の material_ref。transform の省略値は恒等 pose。shape_parameters には box の size=[x,y,z]、sphere の radius、capsule の radius / cylinder_length、cylinder の radius / height、mesh / convex_mesh の mesh_id を格納する案。
- Physics Material: physics_material_id、friction、restitution。参照または個別値が省略されたときの解釈は §4.7 の共通既定値。material_ref の参照先は描画用 glTF materials ではない。
- dynamic の mass は有限正値の数値で指定する。center_of_mass は 3 要素のベクトルまたは文字列 "auto"。inertia は 6 独立成分の配列 [Ixx,Iyy,Izz,Ixy,Ixz,Iyz] または文字列 "auto"。制作者の指定と自動算出を曖昧にしないため、dynamic では明示値または "auto" を必須にし、null や省略を自動扱いしない案。static / kinematic は不要物理量を省略可能。
- "auto" の適用・失敗条件は §4.7.4。既定値と算出規則は format_version に対応する仕様で解決する。共通処理は Phase 1B で実装されるため、それ以前に利用する物理付きサンプルは初期状態から明示値を指定し、未実装の自動算出に依存しない。明示値と自動算出値を別正本として二重格納しない。

説明用の JSON 断片（完全な glTF / GLB ではない。Mesh / buffer 等はここでは省略。物理付き Cube は既存デモの実データではなく、構造を示す検証候補）:

```json
{
  "asset": {"version": "2.0"},
  "scene": 0,
  "scenes": [{"nodes": [0]}],
  "nodes": [{"mesh": 0}],
  "extensionsUsed": [
    "SansaVRM_model",
    "SansaVRM_modules",
    "SansaVRM_slots",
    "SansaVRM_geometry",
    "SansaVRM_physics"
  ],
  "extensionsRequired": [
    "SansaVRM_model",
    "SansaVRM_modules",
    "SansaVRM_slots",
    "SansaVRM_geometry",
    "SansaVRM_physics"
  ],
  "extensions": {
    "SansaVRM_model": {
      "format_version": "1.0",
      "model_id": "model/cube",
      "modules": ["module/cube"],
      "nodes": [
        {
          "node_id": "node/root",
          "node_index": 0,
          "owner_module_id": "module/cube"
        }
      ]
    },
    "SansaVRM_modules": {
      "modules": [{"module_id": "module/cube", "type": "Prop"}]
    },
    "SansaVRM_slots": {"slots": []},
    "SansaVRM_geometry": {
      "geometry_id": "geometry/cube",
      "mesh_list": [
        {
          "mesh_id": "mesh/cube",
          "mesh_index": 0,
          "primitive_list": [
            {"primitive_id": "primitive/cube", "primitive_index": 0, "usage": "visual"}
          ]
        }
      ]
    },
    "SansaVRM_physics": {
      "physics_container_id": "physics/cube",
      "rigid_body_list": [
        {
          "rigid_body_id": "body/cube",
          "module_id": "module/cube",
          "anchor_node_id": "node/root",
          "body_type": "dynamic",
          "mass": 1,
          "center_of_mass": [0, 0, 0],
          "inertia": [0.0416666666666667, 0.0416666666666667, 0.0416666666666667, 0, 0, 0],
          "collider_ref_list": ["collider/cube"]
        }
      ],
      "collider_list": [
        {
          "collider_id": "collider/cube",
          "shape_type": "box",
          "shape_parameters": {"size": [0.5, 0.5, 0.5]}
        }
      ]
    }
  }
}
```

#### 4.8.5 拡張の必須性と他リポジトリ利用

- glTF の extensionsUsed には使用したすべての拡張を列挙し、extensionsRequired はその部分集合とする。
- 完全な SansaVRM モデルとして扱う Phase 1A コンテンツでは既存の model / modules / slots を extensionsRequired に列挙する。Geometry 対応・Physics 等、該当コンテンツの正しい解釈に必要な拡張も列挙する。描画のみのオブジェクトに Physics 拡張は要求しない。
- 必須拡張が理解できないローダーは完全な SansaVRM コンテンツとしての読み込みを成功扱いしない。一般 glTF ローダーが未知の必須拡張を無視して表示できるとは前提にしない。
- SansaXR が SansaVRM の論理・物理拡張を読み取った後、エンジンの通常 glTF ローダーへ標準描画データを渡すことを可能にする。必要なら SansaVRM 拡張を除去した描画専用の派生 glTF / GLB を一時生成する。ただし SansaVRM 原本ではなく物理・権利・論理構造を欠く描画用派生物であることを明確にし、必要な非 SansaVRM 拡張は維持する。原本を書き換えない。エンジン用の派生ファイルを制作者が個別管理することを要求しない。
- Godot / O3DE の実際の読み込み方法・対応 API・未知拡張の挙動は SansaXR 側の技術検証対象であり、本記録では動作保証しない。

#### 4.8.6 既存標準拡張・仕様不整合の扱い

- Khronos の [KHR_physics_rigid_bodies 提案 PR #2424](https://github.com/KhronosGroup/glTF/pull/2424) および [KHR_implicit_shapes 提案 PR #2370](https://github.com/KhronosGroup/glTF/pull/2370) は確認時点で Open な Draft Proposal。先行コンテンツはこれらの正式仕様化を待たず、既存 Physics Extension の論理意味を SansaVRM 拡張で保持する。将来の標準との相互変換を排除しない。正式な採用状態・マッピングは後続で再確認する。同じ物理値を二つの拡張に正本として持たせない。
- [glTF 2.0 仕様 §3.12、GLB](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html) を格納仕様の根拠とする。SansaVRM_geometry / SansaVRM_physics はプロジェクト固有の名前候補であり、Khronos が承認済みの拡張を意味しない。
- 現行 root.schema.json には Geometry / Physics の専用参照がない。追加候補のスキーマおよび Model の Node 対応を正式化する必要がある。
- 旧 JSONスキーマ仕様、実際の model / modules / slots / rights / extension-layer 等のスキーマに差異がある。Phase 1A で使用する要素を先行して照合し、整合性を解消した後にテスト仕様・コンテンツを作成する。無関係な領域の変更をこの工程に混入させない。
- 現行変換仕様の glTF Node と Module / Connection の一対一変換は §4.6 の確定方針に合わせて見直す。旧共通仕様と Layer 側の対応、既存関連テストへの影響を確認する。

確認事項: この単一の格納案（標準 glTF の描画データ + ルート拡張の論理・物理データ、GLB 自己完結型、完全な SansaVRM と描画用派生の明確な区別）の採否。承認後にフィールド型、必須／任意、参照・意味検証、JSON Schema、番号付きテスト仕様の作成へ進む。

### 4.9 Phase 1A 格納構造の採用・正式仕様への初回反映（2026-12-23）

ユーザーの「推奨で進めて、拡張子は短いしたい」を受け、§4.8 の格納案を採用する。ただし提案時の .sansavrm は採用せず、短い .svrm を正式な配布コンテンツ拡張子とする（SansaVRM の略称）。内部は自己完結 GLB / glTF 2.0 のまま。スキーマ URI の既存 v1 と整合する format_version = "1.0" を初版の値として採用する。外部の登録・名前の一意性・各エンジンの直接対応を主張するものではない。

既存 develop 10ac3e3ba9a8dde4f6d8fbb8e56f94cee4172586 の各対象ファイルを取得し、既存 doc_id / sec_id を維持したまま承認済み範囲の仕様の具体化・不整合修正を実施。正式仕様への反映先:

- [03_glTF拡張仕様.md](../../docs/ja-JP/02_仕様/01_共通/03_glTF拡張仕様.md)
- [02_メタモデル仕様.md](../../docs/ja-JP/02_仕様/01_共通/02_メタモデル仕様.md)
- [15_Geometry Rig Skinning Extension Specification.md](../../docs/ja-JP/02_仕様/01_共通/15_Geometry%20Rig%20Skinning%20Extension%20Specification.md)
- [3001_Geometry Rig Skinning Extension Specification.md](../../docs/ja-JP/02_仕様/30_Data%20Model%20Layer/3001_Geometry%20Rig%20Skinning%20Extension%20Specification.md)
- [3004_Physics Extension Specification.md](../../docs/ja-JP/02_仕様/30_Data%20Model%20Layer/3004_Physics%20Extension%20Specification.md)
- [18_Physics Extension Specification.md](../../docs/ja-JP/02_仕様/01_共通/18_Physics%20Extension%20Specification.md)
- [4001_物理・制御メタモデル仕様.md](../../docs/ja-JP/02_仕様/40_Runtime%20Integration%20Layer/4001_物理・制御メタモデル仕様.md)
- [08_物理・制御メタモデル仕様.md](../../docs/ja-JP/02_仕様/01_共通/08_物理・制御メタモデル仕様.md)
- [5003_変換仕様.md](../../docs/ja-JP/02_仕様/50_Validation%20Layer/5003_変換仕様.md)
- [07_変換仕様.md](../../docs/ja-JP/02_仕様/01_共通/07_変換仕様.md)
- [4102_Adapter Input JSON Specification.md](../../docs/ja-JP/02_仕様/41_Adapter%20Contract%20Layer/4102_Adapter%20Input%20JSON%20Specification.md)

Geometry / Physics の旧共通文書と Layer 文書は両方に同じ Phase 1A の内容を反映し、移行や削除はしない。詳細の参照先は Layer 文書とする。変換仕様については明示済み SansaVRM の構造を従来 glTF の自動生成から分離した。URDF / MuJoCo の個別マッピング、Validator / Core API、旧スキーマ仕様および実スキーマとの不整合、既存テストとの対応は後続対象。完全な仕様整理またはテスト完了を意味しない。

既存 schema URI は実ファイル schemas/root.schema.json、model.schema.json、modules.schema.json で確認した。HLDocS は main の安定版 v0.6.1 の関連共通規定のみ参照した（develop v0.7.0 は評価版）。包括的な規約確認・適合性評価は引き続き保留する。新規 sec_id は testspec 工程で確定する。新規プログラム・テスト・データは作成していない。

### 4.10 Phase 1A JSON Schema 設計（2026-12-23）

根拠: develop [20dd30d](https://github.com/mayusaki3/SansaVRM/commit/20dd30d2745db359d1530e770ebd85a8f91d0aa8) の正式仕様・実スキーマ 11 ファイル・関連 Core / glTF Adapter ソース・既存テスト仕様を取得し照合した。OBJ-01〜07 と §4.6〜4.9 の決定を基準とし、先行利用範囲を超えた新規機能は追加しない。

WORK — 設計反映:

- 既存 JSON Schema Draft 2020-12 と v1 URI を維持する。root.schema.json を完成配布モデルの JSON の構造検証に用いる。部分・編集データは個別スキーマを検証し、完成モデルとしない。新たなファイル形式・別名スキーマプロファイルを設けない。
- root / model / slots / rights を既存正式仕様と整合させる設計。model の format_version / modules / nodes は完成配布で必須。Module は 1 個以上、Slot のない場合は空配列を許容。Model 直下 Property を維持。
- geometry.schema.json、physics.schema.json を追加する設計。Node / Mesh / Primitive / Material / Texture の論理 ID と標準 index 対応、Material Slot、Body / Collider / Physics Material の型・必須項目・基本形状別制約を定義。Geometry / Physics は利用時必須、物理なしを static と混同しない。
- 設計上の具体化: Material / Texture の任意対応一覧を material_list / texture_list、Material Slot 一覧を material_slot_list とする。static / kinematic は不要な物理量省略可・保持する質量は非負・重心と慣性は明示値。auto は dynamic で使用する。先行サンプルは明示値。
- Slot の型名は仕様書・Core の slot_type / connection_rules とし、実スキーマの type / connection_rule を別名対応として残さない。Rights は既存 glTF 仕様の rights_id / owner_id / normalized / source_raw / diagnostics を正本とする。既存権利要件の copyright / license_url は任意の文字列で保持可。テスト用 Rights は追加注記で識別し、実許諾の推定・規約変更をしない。
- Schema 構造検証、GLB/glTF 標準検証、参照・意味 Validator の検証を分離する。数値許容差、自動算出の閉形式、追加診断コード、実行系は Phase 1B の詳細設計・検証に残す。先行コンテンツの独立検証を妨げない。
- 旧共通 JSONスキーマ仕様を実設計の反映先とし、Validation Layer の 5001 は dry-run placeholder として保持し正本への案内を追加。Geometry / Physics / Validator の旧・Layer 両方に必要な整合を反映する。移行・統合自体は未実施。

反映先:

- [04_JSONスキーマ仕様.md](../../docs/ja-JP/02_仕様/01_共通/04_JSONスキーマ仕様.md)
- [03_glTF拡張仕様.md](../../docs/ja-JP/02_仕様/01_共通/03_glTF拡張仕様.md)
- [3004_Physics Extension Specification.md](../../docs/ja-JP/02_仕様/30_Data%20Model%20Layer/3004_Physics%20Extension%20Specification.md)
- [18_Physics Extension Specification.md](../../docs/ja-JP/02_仕様/01_共通/18_Physics%20Extension%20Specification.md)
- [3001_Geometry Rig Skinning Extension Specification.md](../../docs/ja-JP/02_仕様/30_Data%20Model%20Layer/3001_Geometry%20Rig%20Skinning%20Extension%20Specification.md)
- [15_Geometry Rig Skinning Extension Specification.md](../../docs/ja-JP/02_仕様/01_共通/15_Geometry%20Rig%20Skinning%20Extension%20Specification.md)
- [5002_Validator実装仕様.md](../../docs/ja-JP/02_仕様/50_Validation%20Layer/5002_Validator実装仕様.md)
- [05_Validator実装仕様.md](../../docs/ja-JP/02_仕様/01_共通/05_Validator実装仕様.md)
- [5001_JSONスキーマ仕様.md](../../docs/ja-JP/02_仕様/50_Validation%20Layer/5001_JSONスキーマ仕様.md)

DISCOVERY / 残件 — 現時点で未修正の実装差異:

- 現行 root に Geometry / Physics がなく、Model には format_version / nodes の定義なし、modules 等の要素型制約不足。Slot / Rights は上記の差異。現行 rules 型 rights は先行正式仕様の正規化型と異なる。
- States / Revenue / Compatibility / Diagnostics / Extension Layer の文書と実スキーマにも差異がある（例: diagnostics の items グループ、extension_layers と layers）。これらは Phase 1A の使用範囲外であり、今回の対象に追加しない。完全な全領域の整合を宣言しない。
- Core Model / glTF Adapter に Node / Geometry / Physics の専用データ構造・読込は未実装。glTF Adapter の現行 import は Node ごとに Module を生成する。MuJoCo schema-driven validation の別入力は .svrm と区別する。
- 既存 crates/sansavrm-core/tests/schema_validation.rs は 11 ファイルの JSON 構文・構造の静的な検査等であり、有効/無効インスタンスに対する全制約テストを行うものではない。既存 testspec の番号・sec_id を保持し、Phase 1A の構造テストを追加する。参照先・物理の意味検証は別の検証単位として扱う。

今回は仕様書内の設計を確定候補として記述し、既存 JSON Schema 実ファイルやプログラム、コンテンツを変更していない。次工程で設計を根拠に番号付きテスト仕様・テストデータを確定し、その後実スキーマおよび必要な検証コードを整合させる。実スキーマが変更済み・検証済みとは扱わない。HLDocS 規約の包括的確認・レイヤー統合は延期を維持する。


### 4.11 Phase 1A の番号付きテスト仕様・データ整備（2026-12-25）

- 基準: [599d5c0](https://github.com/mayusaki3/SansaVRM/commit/599d5c0b9d3df75df4236c1088e021df69e5894e) の正式仕様・実スキーマ・既存テスト。既存のテスト番号と追跡 ID を維持し、追加ケースとの対応を記録した。
- [JSONスキーマテスト仕様 §14](../../docs/ja-JP/03_テスト仕様/01_共通/02_JSONスキーマテスト仕様.md): SCHEMA-P1A-001〜550（正常129、異常421）。[基準フィクスチャ11件](../../tests/schema/valid/phase1a/) と [差分ケース8ファイル](../../tests/schema/phase1a_cases/) に分ける。基準から JSON Pointer による変更を適用し、個別 ID の期待結果と比較する。
- [Validatorテスト仕様 §14](../../docs/ja-JP/03_テスト仕様/01_共通/03_Validatorテスト仕様.md): [VALIDATOR-P1A-001〜050](../../tests/validator/phase1a_cases.json)（正常6、異常44）。全件が構造検証に合格することを前提とし、参照・意味、標準 glTF の階層検証を分離する。診断コードの詳細と数値許容差等は Phase 1B に残す。
- 設計確認: 仕様書から7設計 Schema を一時抽出し、残る現行 Schema と合わせて Draft 2020-12 の独立検証器で13件のメタスキーマ検証を実施。550件全ての構造検証が期待結果と一致（path / keyword / missing の照合を含む）。意味検証用50件は全て構造検証に合格した。意味・標準検証の実行結果は未取得。
- 基準データは合成メタデータであり、実際の床・テーブル・キューブの形状、BIN chunk、.svrm 実ファイル、実権利を提供するものではない。実ファイル検証項目は Validator テスト仕様に予定として記録する。
- 現行 schemas/ および製品ソースは未変更。現行実スキーマに対する550件の合格、CI合格、コードカバレッジ100%は確認していない。既存テストの回帰、実コードのカバレッジ測定は実装工程で行う。

DISCOVERY / 残件:

- 既存 Rust テストは静的なスキーマ定義確認が中心である。次工程は番号付きケースを実ファイルで実行する自動テストを追加し、現状との差異を確認してから実スキーマを整合させる。
- 新しい仕様追跡 ID のテスト・実装側の参照が揃うまでは、CI の厳格な追跡検査が未充足を検出し得る。検査の無効化や、実装済み・テスト合格とみなす処理はしない。HLDocS 全体の規約確認は引き続き延期する。


### 4.12 Phase 1A 自動テストランナー・現行スキーマ基準測定（2026-12-26）

基準: [f9db581](https://github.com/mayusaki3/SansaVRM/commit/f9db581b0870afb7fab1804a36bd084ed7e14ffb)。現行 develop のテスト仕様・600件のデータ・共通実スキーマ・既存 CI を再取得し、Phase 1A の構造検証を独立実装した。

WORK:

- [JSONスキーマテスト仕様 §14.6](../../docs/ja-JP/03_テスト仕様/01_共通/02_JSONスキーマテスト仕様.md) に、実行・判定・ランナー単体テスト RUNNER-001〜010 を規定する。
- [ランナー](../../tests/schema/phase1a_runner.py)、[単体テスト](../../tests/schema/test_phase1a_runner.py)、[直接依存の固定](../../tests/schema/requirements-phase1a.txt) を追加する。Python 3.12、jsonschema 4.26.0、referencing 0.37.0、coverage 7.18.0 を使用。MuJoCo の subset Validator と製品 Validator は変更しない。
- [CI](../../.github/workflows/ci.yml) に独立した Phase 1A ジョブを追加する。ランナー単体テストの成功・行/分岐カバレッジ100%と、現行実スキーマの全ケース成功を要求する。既存 Rust・HLDocS 検査を維持する。
- ランナー単体テスト RUNNER-001〜010: 10/10 PASS。coverage.py の実測で 183 statements、80 branches、未実行0・部分分岐0、100%。対象は新規ランナーのみ。製品のカバレッジは未測定。

現行実スキーマの基準結果（終了コード1）:

| 分類 | PASS | FAIL | ERROR | 合計 |
|---|---:|---:|---:|---:|
| root | 13 | 34 | 0 | 47 |
| model_modules | 56 | 43 | 0 | 99 |
| slots | 12 | 42 | 0 | 54 |
| rights | 5 | 56 | 0 | 61 |
| geometry | 0 | 0 | 56 | 56 |
| physics | 0 | 0 | 159 | 159 |
| property | 49 | 0 | 0 | 49 |
| existing_common | 11 | 14 | 0 | 25 |
| 合計 | 146 | 189 | 215 | 550 |

- SCHEMA-META-001〜013: 11 PASS、2 ERROR。欠落は geometry.schema.json と physics.schema.json。現存11種のメタスキーマとローカル $ref 解決は成功。
- 同一ランナーで、別の隔離コピーに正式仕様書の7設計 Schemaを明示配置した比較検証は、メタ13/13 PASS、構造550/550 PASS（終了コード0）。これはランナーの期待判定の確認用であり、現行実スキーマの成功ではない。通常実行・CI では設計文書から自動抽出・代用しない。
- 参照・意味 Validator の50件、実 .svrm、Rust の回帰テストおよび CI の実行結果はこの基準測定に含めない。ローカル検証環境に Rust toolchain がないため、既存 Rust テストは未実行。
- HLDocS の構造テスト追跡参照を実際のケース実行器に追加する。製品実装・意味テストが未着手のため、strict 検査の未充足は残り得る。規約の包括的確認は保留したまま。

DISCOVERY / 次工程:

- FAIL 189件の root・model/modules・slots・rights・既存共通定義の差異と、未作成の Geometry / Physics を本測定の基準として扱う。
- 次工程で、確定済みの7設計 Schema と現行実ファイルの差分を反映する。既存 Rust の静的スキーマ一覧も13種へ整合させ、実スキーマに対してメタ13件・構造550件を再実行する。Phase 1A の未使用領域の仕様変更、製品の意味検証・コンテンツ作成を混入させない。


### 4.13 Phase 1A 実スキーマ整合・回帰確認（2026-12-27）

基準: [46b6941](https://github.com/mayusaki3/SansaVRM/commit/46b6941050db1ae010c44ec7bef50a56c2a6e50f)。正式 JSONスキーマ仕様・現行 schemas/・ランナー・番号付きケース・Rust テストを再取得し、Phase 1A に限って整合させた。

WORK:

- [root.schema.json](../../schemas/root.schema.json): 完成配布 Model の必須構造、版、Geometry / Physics の対応条件、拡張配列。
- [model.schema.json](../../schemas/model.schema.json): format_version、Node 対応、参照 ID、Connection、Property、閉じた構造の設計と一致。
- [slots.schema.json](../../schemas/slots.schema.json): slot_type / connection_rules を正本とし、既存設計との整合。旧別名は許容しない。
- [rights.schema.json](../../schemas/rights.schema.json): rights_id / owner_id / normalized / source_raw / diagnostics の承認済み構造と一致。実権利の確定・許諾判定は含まない。
- [geometry.schema.json](../../schemas/geometry.schema.json)、[physics.schema.json](../../schemas/physics.schema.json): 設計済みの専用スキーマを追加。
- modules.schema.json は既存ファイルが仕様書 §10 と JSON 構造上等価であったため変更しない。整合対象7種のうち実際の変更は既存4種・追加2種。defs / States / Revenue / Compatibility / Diagnostics / Extension Layer、MuJoCo、移行スキーマは変更しない。正式仕様書の各 JSON 定義そのものも変更しない。
- [既存 Rust テスト](../../crates/sansavrm-core/tests/schema_validation.rs) の SCHEMA_FILES に Geometry と Physics の2種を追加し、既存テスト番号と追跡 ID を維持する。取得した Rust ソースで対象スキーマファイル名や schemas/ の直接参照を持つテスト・製品コードは当該静的検査以外に見つからなかった。製品コードは変更しない。

実スキーマを対象とした検証（候補ファイルをローカルに配置して実行）:

| 検証項目 | 結果 |
|---|---|
| SCHEMA-META-001〜013 | 13/13 PASS |
| SCHEMA-P1A-001〜550 | 550/550 PASS、FAIL 0、ERROR 0、終了コード 0 |
| VALIDATOR-P1A-001〜050 の構造前提 | 50/50 PASS（意味検証ではない） |
| RUNNER-001〜010 | 10/10 PASS |
| ランナー単体テストの行・分岐カバレッジ | 双方100%、183 statements、80 branches |
| 既存 Rust 静的検査の同一アサーションを Python で照合 | 一致（Rust の実行ではない） |
| 既存 MuJoCo PoC 回帰 | 5 PASS / 2 FAIL / 1 ERROR、変更前と同一 |
| 既存 migration manifest 検証 | PASS |

比較には変更前の実スキーマを保持する別作業コピーを用いた。MuJoCo 回帰の失敗箇所・理由・結果は変更前後で一致し、時間・作業パスを除いたログ全体も一致した。ランナーの検証に設計 Schema の自動抽出による代用は行っていない。テスト仕様 §14.7 および Validator テスト仕様 §14.1 に結果を記録する。

基準コミットの [GitHub Actions 実行](https://github.com/mayusaki3/SansaVRM/actions/runs/51935366972) の Rust テストステップは成功、ランナー単体テストとカバレッジ検査も成功。Phase 1A の実スキーマジョブは基準測定と同じ結果で失敗。strict trace check は CHECK-004（9件）・CHECK-005（1件）で失敗していた。本更新の Rust テスト・CI 結果は push 後の GitHub Actions で確認する（ローカル環境には Rust toolchain がない）。検査の無効化は行わない。

DISCOVERY / 残件:

- MuJoCo PoC の既存不具合: test_runtime_mismatch_fixture_matches_golden_data（期待終了コード5、実際1）、test_capability_fixture_schema_validation（diagnostics_policy が Schema の additionalProperties で拒否）、test_detect_breaking_changes（Python の真偽値を true と記述しているため NameError）。変更前から再現するため、SansaXR コンテンツ先行作業と区別し、修正は MuJoCo 対応の後続工程で検討する。
- HLDocS の CHECK-004 は製品実装の追跡不足と sec_mappings の検出を含む。CHECK-005 は意味検証 sec_id のテスト参照不足。Schema / Python の実装を Rust の製品実装済みと偽って解消せず、規約と検査器の包括的確認は後続へ残す。
- 参照・意味検証の50件、GLB バイナリ・標準 glTF 全体、実際の Godot / O3DE のデモオブジェクト、およびエンジン間の同一コンテンツ利用は未検証。製品のコードカバレッジも未測定。
- 次工程: 既存 Godot / O3DE テストルームから床・テーブル・キューブ等の実オブジェクト定義を照合し、対象コンテンツの値・形状・物理データを確定。実ファイルテスト SVRM-FILE-001〜008 のデータ・手順を具体化した後、実 .svrm を作成して独立検証する。ワールド配置は SansaXR の責任とし、Phase 1B 全体の完成を待たず進める。


### 4.14 SansaXR 既存テストルームの実データ照合（2026-12-27）

対象は既存テストルーム用の個々のオブジェクト。新しいルームや配置の設計ではない。

WORK — 照合根拠:

- SansaVRM の基準コミットは [73765e8](https://github.com/mayusaki3/SansaVRM/commit/73765e8306763467fa13b5017e99ea90e42a73db)。同コミットの [CI](https://github.com/mayusaki3/SansaVRM/actions/runs/52058925546) は Phase 1A 構造550/550・メタ13/13・ランナー単体10/10と行/分岐カバレッジ100%、既存 Rust テスト177件が成功。strict trace check の指摘10件は前コミットと同一。
- SansaXR の develop は [3b57f7c](https://github.com/mayusaki3/SansaXR/tree/3b57f7c4a4443616089383c0aa019e9c38123290) であり、§4.4 の確認時点から変更なし。全205ツリー項目を確認し、Godot の実シーンは確認できるが O3DE の実 Prefab、テーブルのメッシュ実体は登録されていない。main にも実シーンはない。
- Godot: [main.tscn](https://github.com/mayusaki3/SansaXR/blob/3b57f7c4a4443616089383c0aa019e9c38123290/demo/demo1/godot/sansa-xr-demo-1-godot/main.tscn)、[main.gd](https://github.com/mayusaki3/SansaXR/blob/3b57f7c4a4443616089383c0aa019e9c38123290/demo/demo1/godot/sansa-xr-demo-1-godot/main.gd)、[project.godot](https://github.com/mayusaki3/SansaXR/blob/3b57f7c4a4443616089383c0aa019e9c38123290/demo/demo1/godot/sansa-xr-demo-1-godot/project.godot)。2026-12-01 にユーザーから共有された Godot 全ファイル検査ログ（scene SHA256 D4A2CA9488C324C676AE8523A8C4FC405C896EFD814958C1FB8BB2BEA56AEBA0）の行番号を除いたシーン本文が、末尾改行差を除き現行 GitHub の main.tscn と一致した。現行のローカル作業ツリーとの差異は未確認。
- O3DE: ユーザーが過去に共有した検証ログ、2026-11-29 の BEFORE/CURRENT Prefab 全文（貼り付けたテキスト（1）(20261129-044843).txt）から、当時の Demo1XR.prefab の CURRENT JSON（SHA256 FA197012B25B86C4F83338BA8B99F2F9A08F4F7B4A8BAF81A69B164E5F35123F、13 Entity）を取得・解析した。2026-11-30 の Transform/Component 検査ログ（貼り付けたテキスト（1）(20261130-154926).txt、SHA256 F76993EFC77A9C5B32BB7377E72FE48333C4E9BA949BD34AAA8C14B34C4BE769、13 Entity）から同名の対象 Entity と階層、Transform と Component 種別を確認した。後者は Prefab 全文・MeshAsset 実体・NonUniformScale 値を含まないため、11-29 の全文を現在の実ファイルと同一とは扱わない。該当ログ自体は GitHub に転載しない。

対象オブジェクトの比較（実シーンと過去 Prefab 記録）:

| 対象 | Godot: develop 登録済み | O3DE: 11-29 全文・11-30 検査記録 | 共通化に必要な確認 |
|---|---|---|---|
| Floor | BoxMesh (10, 0.1, 10)。描画メッシュ | cube.fbx.azmodel を参照。11-29 の NonUniformScale (10, 10, 0.10000000149011612)。11-30 も同名 Entity・NonUniformScale Component あり | O3DE 元 Cube の寸法・最新 scale を確認し、SansaVRM Y-up/m へ正規化 |
| FrontCube / LeftCube / RightCube | 同一 BoxMesh (0.5, 0.5, 0.5) を3インスタンスで参照 | 11-29 は3 Entity とも Floor と同一の cube.fbx.azmodel、Transform に UniformScale 指定なし。LeftCube に NonUniformScale Component はあるが NonUniformScale 値の明示なし。11-30 も同名 Entity と Component 種別あり | O3DE 元 Cube の寸法・最新 scale を確認。同一寸法なら1つの再利用定義、差があれば寸法差を記録し制作側判断 |
| Office_Table | 登録済みシーンに存在しない | Office_Table_fbx の子 Office_Table と Office_Table_phys。11-29 はそれぞれ default_office_table の異なる azmodel product を参照し、各子に約90度の X 回転あり。11-30 も同じ階層と Transform | 元 FBX/メッシュ・材質・実寸・最新の描画/衝突設定を取得。親のワールド配置は含めず、必要な子ローカル変換は保持 |
| XR コントローラー表示 | 2 marker | 2 controller model | XR デバイス表示なので今回の対象外 |
| 照明・カメラ・配置 | シーン側 | Level 側 | SansaXR の責任。個別コンテンツへの混入なし |

- Godot の対象 Entity は MeshInstance3D のみ。Jolt Physics のエンジン設定はあるが、この点から個々の Collider、Rigid Body、質量、摩擦等を推定しない。材質・テクスチャの明示設定はない（エンジン既定の外観とは区別）。
- O3DE の過去 Prefab の対象 Entity は EditorMeshComponent を持つが、対象の PhysX collider/rigid body component は全文（11-29）と後日の component list（11-30）に見当たらない。Office_Table_phys という名称だけでは実際の衝突形状とは断定しない。元の cube.fbx / table FBX の mesh geometry・bounds・材質は取得できていない。scale 値を実寸と同一視せず、現時点で両エンジンの寸法一致を確定しない。
- 先行候補の対象種別は床・キューブ・テーブル。Godot の3キューブを3個の独立コンテンツとして複製する理由は現時点ではない。オブジェクト原点・材質・物理値は制作者の選択と実データによる。標準座標に変換する際、モデル内部の姿勢・寸法とワールド位置を区別する。

DISCOVERY / 次の確認:

- 現行の O3DE レベルファイル（repo 相対 demo/demo1/o3de/SansaXRDemo1O3DE/Levels/Demo1XR/Demo1XR.prefab）をユーザーから取得するか、SansaXR の GitHub に反映された実データを確認する。最新 Godot シーンが上記 develop と異なる場合は最新 main.tscn および参照リソースも必要。
- O3DE レベルが参照する Cube の元メッシュの実寸（または元メッシュ）、テーブルの元 FBX/メッシュと必要な材質・テクスチャ・衝突用メッシュを確認する。外部由来資産は実際の利用・再配布条件を別途扱い、テスト用 Rights を実許諾とみなさない。元資産を提供できない場合は、寸法・構造をユーザーが確定した独自テスト用形状で代替する案を別途確認する。
- 最新の両ソースと不明値の確定前に、既存ルームの共通コンテンツが完成したことにはしない。Phase 1A 実スキーマの整合は完了しているが、実コンテンツ、変換ツール、正式仕様および SansaXR のレベルは今回変更しない。次の実ファイルテスト設計はデータの確認後とする。

### 4.15 添付された現行シーンによる実データ確認（2026-12-29）

WORK — ユーザー提供の現行実ファイルを直接解析した。過去ログによる推定事項を、実ファイルで確認できた事項と区別する。

| 入力 | SHA-256 | 照合結果 |
|---|---|---|
| main.tscn | `d4a2ca9488c324c676ae8523a8c4fc405c896efd814958c1fb8bb2bea56aeba0` | §4.14 の 12-01 検査ログ記録値と一致（52行） |
| Demo1XR.prefab | `f76993efc77a9c5b32bb7377e72fe48333c4e9ba949bd34aaa8c14b34c4be769` | §4.14 の 11-30 検査ログ記録値と一致（13 Entity） |

- Floor: Godot の明示 BoxMesh は (10, 0.1, 10)。O3DE は `materialeditor/viewportmodels/cube.fbx.azmodel` を使用し、NonUniformScale は (10, 10, 0.10000000149011612)。これを実寸と断定しない。
- Cube: Godot は (0.5, 0.5, 0.5) の単一 BoxMesh を FrontCube / LeftCube / RightCube が共有。O3DE の3 Entity も Floor と同じ assetId / assetHint の Cube メッシュを共有する。3 Entity とも UniformScale 値の明示なし、LeftCube の NonUniformScale Component にも値の明示なし。
- O3DE の Cube 元メッシュの bounds は Prefab に含まれない。通常の単位スケールを仮定すると、Floor の水平寸法と FrontCube の辺の比は O3DE の設定で10倍となるのに対し、Godot は20倍である。元メッシュ寸法を取得する前から、両者が同じ寸法であるとは扱わない。O3DE の実寸確定には元メッシュまたは bounds の取得を要する。
- Table: Godot に存在しない。O3DE の Office_Table_fbx の子 Office_Table と Office_Table_phys はともに EditorMeshComponent を持つ。同一 asset GUID に対し subId がそれぞれ 275675716 / 274368780 であり、Product Hint は `assets/xrcontrol/default_office_table_1f4cddbb_8067_5d9f_b68a_2010069f3b29_.fbx.azmodel` / `assets/xrcontrol/default_office_table_e7043283_3cf6_56e2_97f7_30bcbe7becf2_.fbx.azmodel`。各子の局所 X 回転は 90.00000762939453 度。メッシュ実体、寸法、材質・テクスチャは未取得。
- 両ファイルとも、対象の床・キューブ・テーブルに明示的な Collider / Rigid Body や材質上書きの設定は確認できない。Office_Table_phys は現ファイルでは EditorMeshComponent を持ち、名称だけでは衝突データと確定できない。元資産内部の材質やその他データの有無は別途確認が必要。
- XR デバイスの表示物・照明・カメラとワールド配置は従来どおり対象外。添付ファイルそのものは GitHub に転載しない。

次工程の提案（未承認）:

- 早期コンテンツ利用のため、§4.5 の Godot 寸法を照合基準とする方針に沿い、Floor を (10, 0.1, 10) m、Cube を (0.5, 0.5, 0.5) m として各1つの独立した `.svrm` を先行させる。BoxMesh 相当の原点中心の直方体を用い、ワールド配置・新しい物理属性・実権利の推定を混入させない。O3DE 既存 Cube と Floor の実寸がこれに一致すると主張せず、SansaXR 側の共通コンテンツ使用時に確認・調整する。
- テーブルは元 FBX/メッシュ（必要な外部材質・テクスチャを含む）と利用可能範囲を確認した後に追加する。テーブルの確認によって床・キューブの先行作成を阻害しない。
- この方針を確定した後、既存実 Schema と正式設計、SVRM-FILE-001〜008 のテスト仕様に基づいて床・キューブのコンテンツ設計および具体的な実ファイル検証条件を整備し、その後に実ファイル作成に進む。

今回は現行ファイルの確認と WORK 更新のみ。仕様・テスト仕様・製品プログラム・コンテンツの追加変更は未実施。

### 4.16 Floor / Cube の先行コンテンツ設計確定（2026-12-29）

ユーザー承認により §4.15 の先行方針を確定する。Godot 実寸を共通コンテンツの基準に採用し、Floor (10, 0.1, 10) m、Cube (0.5, 0.5, 0.5) m の2ファイルを先行する。O3DE の既存実寸・外観の一致は未確認。テーブルは元メッシュ等の取得後の追加対応とする。

- [先行コンテンツ設計](../../examples/sansaxr/demo1/README.md): `examples/sansaxr/demo1/` に独立 .svrm 2件を格納する設計。原点中心、1 Model / Module / Node / Mesh / visual Primitive、実寸の面頂点、法線、index、参照、GLB 内包、既存テスト Rights を具体化。物理・材質・ワールド配置は新規追加しない。
- [Validatorテスト仕様 §14.2](../../docs/ja-JP/03_テスト仕様/01_共通/03_Validatorテスト仕様.md): SVRM-FILE-001〜008 の入力、異常系の変異内容、判定段階と基準 bounds、検証範囲を具体化。008 の実デモ利用は SansaXR 側の検証である。
- この更新はコンテンツ設計および番号付きテストケース仕様の確定。実ファイル、実行テスト、製品実装はまだ作成していない。Phase 1A の正式形式や既存 Schema は変更しない。

### 4.17 Floor / Cube 実ファイル作成・独立検証（2026-12-29）

基準: [adca402](https://github.com/mayusaki3/SansaVRM/commit/adca402b275fabcaac05a12b45fae44e7e8d4853) の先行設計、番号付きテスト仕様、現行実 Schema 13種の Git blob SHA を照合して使用した。

- [floor.svrm](../../examples/sansaxr/demo1/floor.svrm): 2920 byte、SHA-256 `1e1fb9a74a6f74d453800b8e145c3ec7d4a50120c2cda11044a9809337dbf902`。
- [cube.svrm](../../examples/sansaxr/demo1/cube.svrm): 2880 byte、SHA-256 `e990281706105eff3a6e664c9fe5837e1fd481550b77f308abf9049fcd12cf91`。
- [README / コンテンツ設計と利用・検証手順](../../examples/sansaxr/demo1/README.md)、[番号付き独立結合チェック](../../tests/validator/test_demo1_svrm.py)、[テスト仕様 §14.2](../../docs/ja-JP/03_テスト仕様/01_共通/03_Validatorテスト仕様.md) に記録。既存 Phase 1A CI に実ファイルチェックを追加。
- 2つの形状は承認された寸法から新規の直方体メッシュとして生成したもので、O3DE Cube/Office_Table の FBX やメッシュの転載ではない。1 Model / Module / Node / Mesh / visual Primitive、24頂点・12三角形、中心原点。ワールド配置・新規物理・材質は含めない。Rights は既存正常系 fixture 由来の明示テスト値のみ。
- SVRM-FILE-001〜007: 26/26 PASS（正常2、指定データ異常24、FAIL 0）。実 Schema、GLB 構造、限定した glTF 参照・バイナリ、対応 ID、実寸と法線・巻き順を確認。再生成して SHA-256 が同一であることも確認した。
- Godot 4.8 standalone / headless で、原本から SansaVRM 拡張を取り除いた描画用派生 GLB を GLTFDocument で読込、各1 MeshInstance3D の AABB の寸法と中心原点を確認（2/2 PASS）。派生ファイルは原本ではなく、GitHub に登録しない。
- SVRM-FILE-008 は NOT RUN、O3DE 実寸・SansaXR 実デモでの両エンジン共通利用、標準 glTF 全体の検証器と製品意味 Validator / Core は未検証。CI 結果は push 後に確認する。現時点で実際の SansaXR リポジトリ、製品ソース、正式 Format / Schema は変更していない。
- 次工程: SansaXR へコンテンツと SHA-256、利用時の原本・派生物の区別を申し送る。既存テーブルの FBX/材質・必要な権利情報の確認は独立の残件。

### 4.18 SansaXR への先行コンテンツ申し送り・CI結果確認（2026-12-29）

- [SansaXR develop 6c83799](https://github.com/mayusaki3/SansaXR/commit/6c837991f99c2ac26df2483af799ff92f33cb94a) に [先行コンテンツ申し送り](https://github.com/mayusaki3/SansaXR/blob/6c837991f99c2ac26df2483af799ff92f33cb94a/LLM_Workspace/Worklog/2026-12-29_SansaVRM先行コンテンツ申し送り.md) を登録し、既存 [SansaXR Worklog](https://github.com/mayusaki3/SansaXR/blob/6c837991f99c2ac26df2483af799ff92f33cb94a/LLM_Workspace/Worklog/2026-09-14_SansaXR再構成.md) から参照できるようにした。SansaVRM の原本は [122c93a](https://github.com/mayusaki3/SansaVRM/commit/122c93a04b8f77a6268297781a48af24bc9aecec) に固定し、ファイルサイズ・SHA-256、Model ID、Windows での取得例、責任境界、描画派生物の区別、SVRM-FILE-008 の照合観点を記録した。
- SansaXR 既存要求 SXR-D1-REQ-002/006/014〜016、基本設計 SXR-D1-DES-010〜012 を照合。各 Engine native 経路を優先し、既存移動制御の DY-48 工程を変更しない。新規 Runtime Adapter の先行実装を要求しない。受領側の設計・テスト仕様・実装・実施順は SansaXR の作業として整理する。
- [CI run 52328306745](https://github.com/mayusaki3/SansaVRM/actions/runs/52328306745) の完了結果を再確認した。Phase 1A Schema ジョブ（ランナー単体テスト・カバレッジ、Schema ケース、Demo1 実ファイルケース）成功、既存 Rust テストステップ成功。strict trace check は CHECK-004 9件、CHECK-005 1件のため失敗。[基準 run 52058925546](https://github.com/mayusaki3/SansaVRM/actions/runs/52058925546) とログ中の指摘一覧が完全一致することを確認した。CI 全体は失敗であり、新規指摘なしと失敗なしを混同しない。
- 申し送り完了。SVRM-FILE-008 は引き続き未実施（SansaXR 実デモの Godot / O3DE 利用結果待ち）。Table 元資産取得は保留。今回、両リポジトリとも仕様書・テスト仕様・製品コード・コンテンツ・ワールド配置および CI 設定は変更していない。HLDocS 全規約の確認は引き続き延期。

### 4.19 共通検証用コンテンツ範囲の確定・O3DE サンプル除外（2026-12-29）

ユーザーから、O3DE 版は当初 Godot 版と同じ内容で試験したが動作しなかったため、サンプルと比較する目的で O3DE 提供のテーブル (`default_office_table`) を使用したとの説明があった。したがって添付された現行 Prefab に存在する Office_Table は、本来の共通テストルームに必要なコンテンツではない。

確定事項:

- 共通テストルーム用の先行コンテンツは既に作成・検証済みの Floor / Cube の2種。Cube は同一原本の3配置とする。
- O3DE サンプル由来 Table は先行・共通検証用コンテンツに採用しない。§4.5、§4.14〜4.18 の Table 追加候補・元 FBX/材質等の取得待ちは、この判断により取り下げる。それらの記述は当時の経過として保持する。
- 一般的な複合メッシュ・物理・テーブル等を表現できる SansaVRM の既存機能要件・仮想例を削除するものではない。ただし、別の検証用テーブルを自動的に新規制作するタスクは設定しない。追加コンテンツが必要になった際に用途・制作方針を確認する。
- [SansaXR 申し送り更新](https://github.com/mayusaki3/SansaXR/commit/ffbabbf4ad2b61ece56590fc2ceafe893bc65dac) にて相手側へも対象除外を記録。O3DE のシーン内の既存サンプルは過去の比較調査用と区別し、共通検証対象には含めない。シーンからの除去・非表示等は SansaXR 側で判断する。
- 本変更は作業記録とコンテンツ README の範囲訂正のみ。正式仕様・プログラム・実コンテンツ・シーンは変更していない。SVRM-FILE-008 は引き続き SansaXR 側の実デモ検証待ち。

### 4.20 Phase 1B 着手前棚卸し・先行工程整理（2026-12-30）

SansaXR へのチャットでの申し送りはユーザーから完了報告を受けた。[SansaXR develop b3bd2ab](https://github.com/mayusaki3/SansaXR/commit/b3bd2ab3e606af3b13e441fb0813ffeadab83404) の [Worklog](https://github.com/mayusaki3/SansaXR/blob/b3bd2ab3e606af3b13e441fb0813ffeadab83404/LLM_Workspace/Worklog/2026-09-14_SansaXR再構成.md) でも、DY-53 完了後に独立の共通コンテンツ検証を着手候補とする記録を確認した。SansaVRM は結果を待たず Phase 1B へ進む。SVRM-FILE-008 が実行済みという意味ではない。

#### 4.20.1 既存仕様・実装の照合（WORK）

照合基準: [SansaVRM develop c07cc1a](https://github.com/mayusaki3/SansaVRM/commit/c07cc1aa7c055efb3f6004fdf01f56080a2c7c8b)。Phase 1A で承認済みの §3、§4.6〜4.10 および 50 件の参照・意味検証を基準にする。

| 対象 | 既存実装で確認した範囲 | Phase 1B で扱う不足 |
|---|---|---|
| Core Model | [model.rs](../../crates/sansavrm-core/src/model.rs)、[module.rs](../../crates/sansavrm-core/src/module.rs): ID、Module、Slot、State、Connection、Property 等 | Node 階層・Geometry・Physics・形式バージョン、Rights 等の専用データ・原情報保持。既存の論理 Model を利用し、型ごとの論理 ID を維持 |
| Core I/O | [io_api.rs](../../crates/sansavrm-core/src/io_api.rs): GltfDocument=String、各 import/export は未実装のエラーを返す。既存テストもその初期状態を対象 | GLB バイト列の安全な処理と正式 .svrm の読込・書込。変換 Adapter と Core の責務・API を整理 |
| glTF Adapter | [lib.rs](../../crates/sansavrm-gltf/src/lib.rs): asset.version と node.name を読み、各 Node から Module を生成、export は Module ID を node.name として出力 | 明示済み SansaVRM の Model/Module/Node/Geometry/Physics/Rights、標準 glTF の実データを解釈・保持。従来の通常 glTF 向け変換と混同しない |
| Validator | [validate.rs](../../crates/sansavrm-validator/src/validate.rs) と [validate_api.rs](../../crates/sansavrm-validator/src/validate_api.rs): 既存 Model の ID、Slot/Connection、State、Property 等。ValidateOptions.strict は現時点で挙動に反映しない | JSON Schema 後段の完全モデル対応・Node/Geometry/Physics の意味・参照。diagnostics 側は基本検証と検査範囲が異なるため、同一範囲と誤認しない |
| Diagnostics | [diagnostics.rs](../../crates/sansavrm-core/src/diagnostics.rs)、[ValidatorResult](../../crates/sansavrm-validator/src/result.rs): code/severity/message/target | §4.11 の期待 path、検証段階を追跡できる診断。既存の診断コードを維持し、不足コードのみ詳細設計で定める |
| 既存構造・実ファイル試験 | Schema 13種・550件、実ファイル26件、ランナー単体10件。Python 既存実行器と例専用試験は製品共通 Validator ではない | 既存テストを変更前後の回帰基準とし、製品のテストを分離する |
| 意味・参照試験 | [VALIDATOR-P1A-001〜050](../../tests/validator/phase1a_cases.json) は正常6・異常44で全50件構造前提合格。期待 stage は semantic 48件・gltf_standard 2件 | 50件の期待結果、path、severity、rule、必要な resolved 値を実装に対して検証。JSONのみのケース合格を完全な GLB 合格とみなさない |

根拠仕様: [glTF拡張仕様](../../docs/ja-JP/02_仕様/01_共通/03_glTF拡張仕様.md) §2.1/4.2/6.4、[JSONスキーマ仕様](../../docs/ja-JP/02_仕様/01_共通/04_JSONスキーマ仕様.md) §18.3、[Validator実装仕様](../../docs/ja-JP/02_仕様/01_共通/05_Validator実装仕様.md) §8.10/11/12 と [Layer側](../../docs/ja-JP/02_仕様/50_Validation%20Layer/5002_Validator実装仕様.md)、[CoreAPI仕様](../../docs/ja-JP/02_仕様/01_共通/06_CoreAPI仕様.md) §13/14、[変換仕様](../../docs/ja-JP/02_仕様/01_共通/07_変換仕様.md) §6/12/14、[Validatorテスト仕様](../../docs/ja-JP/03_テスト仕様/01_共通/03_Validatorテスト仕様.md) §14。旧共通文書と Layer 文書を並行参照し、現時点で移行や正式仕様の削除・追加を行わない。

#### 4.20.2 Phase 1B の実施順（提案・詳細設計未着手）

目的は既に提供済みの自己完結 .svrm を製品共通処理で利用可能にし、後続の物理・書込・他形式への展開も既決定の論理データ構造に基づいて実現すること。以下の番号は WORK 内の工程識別子であり、正式な要求・テスト ID ではない。

| 工程 | 対象 | 完了判定の方向 |
|---|---|---|
| P1B-01（本工程） | 現状棚卸し、差分と実施順 | 当該記録。実装着手ではない |
| P1B-02（先行） | GLB 読取と検証境界 | GLB/BIN/JSON の読取、実 Schema のローカル参照解決、標準 glTF 検証・対応拡張確認の分離。完全配布ファイル向けの入力・エラー契約、利用ライブラリ、対応範囲を設計・テストで定める |
| P1B-03 | 論理 Model・描画コンテンツ読込と参照 Validator | Model/Module/Slot、Node と Geometry、Rights の専用参照、標準配列対応を保持し、床・キューブを共通の読込 API で利用可能にする。VALIDATOR-P1A-001〜028、049〜050 の該当検査を段階的に適用（012〜013 は標準階層検証）。物理を必要とする入力は対応完了前に完全な読込成功としない |
| P1B-04 | Physics Container・意味 Validator・共通算出 | VALIDATOR-P1A-029〜048 と物理を持つ正常系を含む全50件の照合、既定値・auto、明示値の保持、数値許容差・閉形式・診断を確定して実装。追加が必要な数値・形状実体テストも設計 |
| P1B-05 | 書込・Core外部利用 API 完成、往復検証 | 読取と同じ意味・参照条件を出力時に満たし、Model ID/論理参照、Node・Geometry・Physics、実バッファ、対応する拡張・原情報を保持。実 .svrm の roundtrip、既存テスト回帰、新規単体テスト100%（行・分岐）の確認 |

一貫した方針候補:

- 早期に read-only の描画コンテンツ対応を提供し、全 Physics・書込・一般変換の完成を待たせない。対応していない必要機能のあるファイルを、完全に検証済み・解釈済みと返さない。既存 .svrm の仕様やバイナリは変更しない。
- GLB/JSON 構文・標準 glTF・SansaVRM 構造・意味の各判定を区別する。元の不正な対応を自動生成・正規化して検出不能にしてから検証しない。解決済み情報と原本を区別する。
- Core の論理 Model を正本とし、配列 index を論理 ID の代用にしない。通常 glTF の import と明示済み SansaVRM の読み込みを区別。既存 API は回帰を確認した上で拡張し、Core / Validator / Adapter 間に循環依存を作らない。具体的な crate・型・API とライブラリ選択は P1B-02 の詳細設計で決める。
- P1B-03 までの描画先行範囲で、通常の既定材質や物理なしを新規物理定義に変換しない。未知必須拡張は完全な読込成功としない。未知任意拡張・保存対象の取り扱いは既存 Preservation / source_raw を尊重し、非可逆性は明示する。
- 既存 50 ケースの ID・期待を維持し、各工程で実際に実行したケースだけを PASS と記録する。メタデータケース、実 GLB、SansaXR 実デモ検証の完了判定を分ける。
- 各工程は要件 → 設計・記録 → 番号付きテスト仕様・テストデータ → 実装 → 検証の順。正式仕様変更が必要な場合は差分を示してから反映する。HLDocS 全規約の確認は従来どおり延期し、既存の厳格検査を無効化しない。

今回は棚卸しと WORK 内の工程案のみ。製品コード、正式仕様、テストケース、Schema、実コンテンツは変更しない。次工程 P1B-02 は方針確認後、詳細設計に進む。

### 4.21 SansaSurface からの追加要求受領・初期照合（2026-12-30）

ユーザーから §4.20.2 の Phase 1B 実施順について OK を受けた。P1B-01 の棚卸しを完了とし、P1B-02（GLB 読取・検証境界）の要件・詳細設計を次の主作業とする。P1B-02 の詳細設計・テスト作成・実装はまだ未着手。

続いて [SansaSurface コンテンツ格納方式の申し送り](../Request/2026-12-30_SansaSurface_content_storage.md)（REQ-SURFACE-001）を受領・初期照合した。既存 .svrm の材質・テクスチャ正本、論理 ID、ルート拡張、自己完結性、Rights の仕組みを確認し、共有表面定義と Material ID による関連付けを別拡張として保持する方式を候補に整理した。SansaSurface 固有の内部データ形式・API は固定しない。

- 本件は追加要求の Request として管理し、合意済みの Phase 1B 作業状態を維持する。新規要件・仕様・実装を再構成に混入させない。
- 格納方式の初期検討・SansaSurface への申し戻し候補を記録したが、正式採用・申し戻し送信は未実施。任意拡張と従来描画、外部参照・世代管理、権利単位の詳細は未決定。
- HLDocS main の VERSION（0.6.1-preview）、前提条件、成果物更新運用規約、LLM_WORKSPACE規約を作業管理のため参照した。正式生成のための全規約再確認は延期のままとし、正式仕様書・Schema・コード・テスト・先行コンテンツは変更しない。

### 4.22 P1B-02 要件・検証境界の整理（2026-12-30）

[詳細作業記録 06_P1B-02](06_P1B-02_glb_read_validation.md) に現行 develop ab20d66 の仕様・実装・実 Schema・回帰ケースと Khronos glTF 2.0 標準を参照した P1B02-R01〜R11 の要求候補、および設計方向を記録した。採否確認待ち。正式要件 ID ではない。

- 先行コンテンツの独立検査はサンプル専用条件があり、製品 GLB 共通読取に固定条件を流用しない。GLB container/JSON、標準 glTF、実 Schema、拡張一覧、対応可否、後続意味検査を分離する。
- 既存 sansavrm-gltf / sansavrm-validator / sansavrm-core の責務を維持し、既存 crate を利用する候補。専用 .svrm 読取の調停を glTF 側に置き、Validator は Core に依存しつつ元 JSON を検証する方向。既存 API を置き換えず、新 crate・具体型名・ライブラリバージョンは未確定。
- gltf-json が自ら未対応とする必須独自拡張を拒否することを確認した。標準検査と SansaVRM 側対応判定を分ける。原本や診断を一律削除して合格としない。ライブラリ動作確認は未実施。
- 次工程は要件・設計方向の確認後、詳細設計（入力・結果・診断契約、対応範囲、ライブラリ選定・依存、検証器差異）とする。テスト仕様・実装・実行は未着手。SansaSurface の Request は別管理のまま。

### 4.23 P1B-02-02 詳細設計案（2026-12-30）

ユーザーから P1B-02 要件 R01〜R11 と既存 crate・段階別検証方式について OK を受けた。承認を [06_P1B-02 要件](06_P1B-02_glb_read_validation.md) に反映。[07_P1B-02 詳細設計案](07_P1B-02_glb_read_validation_design.md) を追加し、現行 develop a98bacb と glTF 標準、ライブラリ公開ソースを照合した。

- SvrmReader::inspect の入力・診断・原本借用と PrevalidatedSvrm の前段ゲートを提案。完全解釈・Model は後続。PASS/FAIL/NOT_RUN/UNSUPPORTED に加え LIMIT_EXCEEDED/ERROR を区別する候補。
- GLB/JSON、自己完結・Data URI、標準 glTF 検査範囲、実 Schema 13種のローカル固定登録、拡張一覧と前段/意味実装の対応判定、診断、設定可能な読取予算を具体化。標準全体・画像完全復号・sparse/matrix 等の未対応を合格とみなさない。
- ライブラリ第一候補: gltf-json 1.4.1、jsonschema 0.68.0、base64 0.22.1。gltf-json の u64→u32 index 切り詰めをソースで確認。元 JSON から安全な変換・参照検査を行う。未知必須拡張の診断を一括無視しない。cargo/rustc は当環境で未確認ではなく、コマンド探索で利用不可を確認。依存解決・コンパイル・動作適合・カバレッジは未実施。
- 詳細設計案の採否確認待ち。次は P1B-02-03 番号付きテスト仕様・テストデータ・必要な正式仕様差分の提示（実装前）。実 Schema、正式仕様、プログラム、正式テスト、Cargo.lock、先行コンテンツは未変更。SansaSurface Request は別管理のまま。

### 4.24 P1B-02-03 番号付きテスト設計・データ整備（2026-12-31）

ユーザーから §4.23 の詳細設計について OK を受けた。[07 詳細設計](07_P1B-02_glb_read_validation_design.md) に承認を反映した。[08 テスト設計](08_P1B-02_glb_read_validation_test_design.md) と [テストデータ](../../tests/validator/p1b02/) を追加した。正本基準は [develop 7b45ea7](https://github.com/mayusaki3/SansaVRM/commit/7b45ea74a1158bbc7fdbc1081c3620da30b4bac0)。

- 138件: GLB 23、JSON 12、glTF 55、Schema 8、拡張10、制限10、メタデータ6、内部単体14。実GLB入力118件（原本参照2、独立base64バイト列116）、R01〜R11対応、番号・期待段階/code/位置/前段gateを定義。実Floor/Cubeは不変。
- 入力の長さ/hash118件、READY期待24件の基本コンテナ境界、Schema構造照合92/92（84合格期待・8不合格期待）を独立確認。既存Schema meta 13/13、構造550/550、Python runner単体10/10、Floor/Cube実ファイル26/26 PASS。SVRM-FILE-008はNOT_RUN。新規製品テスト138件は全てNOT_RUN。既存50件の定義と結果区分を維持。
- Khronos glTF-Validator 2.0.0-dev.3.10（prerelease）を独立比較候補として記録。実機適合、Rust依存解決・コンパイル、製品カバレッジは未実施。行・分岐100%を実測で必須とし、必要な追加単体テストは番号付与する。
- 正式仕様・テスト仕様への追記位置と内容候補を08 §6に示したが、既存正式文書・製品コード・CI・Cargo.lock・実Schema・コンテンツは変更していない。新規データはWORKのケース案のため正式IDへの登録は未了。HLDocS全規約の確認延期を維持。SansaSurface Requestは別管理。
- 次工程: P1B-02-03 の採否確認後に正式差分の反映条件を照合し、P1B-02-04-A（契約テスト／自動テストハーネスを先に準備）へ。製品実装はテスト準備・期待確認後に着手。

### 4.25 P1B-02-04-A 自動ランナー・契約テスト（2026-12-31）

P1B-02-03 テスト仕様・データの承認を受け、[契約テストランナーの設計・実行手順・結果](09_P1B-02_contract_runner.md) を追加した。基準は [develop 94eb7b6](https://github.com/mayusaki3/SansaVRM/commit/94eb7b62de1c1135b351f4ffe62e2d72feec27b7)。正式仕様への差分候補は08 §6で管理する。

- 既存 Python テスト環境で実GLB 118件・既存メタデータ6件・内部単体14件の入力を準備。テスト側に期待値を保持し、プローブの実測と照合する。未接続時は138件すべてNOT_RUN、終了コード2を確認。
- HAR-001〜010 は10/10 PASS。coverage.py 7.18.0 でランナーと契約照合の実行文240/240、分岐120/120を実測。既存 Schema ケース550件、runner単体10件、Floor/Cube実ファイル26件は合格。
- CIのPythonジョブにテストランナーの単体検査（行・分岐100%必須）と入力準備を追加。製品実行・Rustカバレッジ・Windowsプローブは接続後に実測する。
- 次は P1B-02-04 の読取器実装とテスト専用 Rust 観測プログラムの接続。先行入力は既存Floor/Cube。実デモ SVRM-FILE-008 および SansaSurface は別工程。

### 4.26 P1B-02-04-B1 読取器実装途中（2027-01-02）

[読取器実装チェックポイント](10_P1B-02_reader_checkpoint.md) にGLB/JSON・固定Schema・段階別結果の部分実装と検証を記録。既存契約は30 PASS / 108 NOT_RUN、残るGLBの構造・原本保持等の部分観測88/88 PASS。全138契約、全Schema対照、単体カバレッジ100%、標準・拡張検査およびWindows確認は未完了。ゲートは閉鎖。

### 4.27 P1B-02-04-B2 標準glTF先行profile（2027-01-02）

[標準glTF検査チェックポイント](11_P1B-02_standard_gltf_checkpoint.md) に実装・単体試験・実契約を記録。138件中88 PASS / 50 NOT_RUN、正常20件は前段4段階のみPASS。Rust Workspace 192/192 PASS、単体ハーネス計測の行85.73%・分岐未計測。カバレッジ100%未達のため工程完了不可。拡張一覧・対応判定と完全意味検査は未接続、ゲート閉鎖。

### 4.28 P1B-02-04-B3 拡張一覧・Capability（2027-01-02）

[拡張・対応判定チェックポイント](12_P1B-02_extension_capability_checkpoint.md) に固定対応表とゲートの実装・試験を記録。GLB118/118契約PASS、24件READY_FOR_SEMANTIC（Floor/Cube含む）、94件は期待どおりゲート閉。全138件中20件のmetadata/内部単体プローブ未接続。Rust Workspace196/196 PASS、拡張モジュールLLVM行100%、全体88.57%、分岐未計測。P1B-02の完了判定・論理モデル構築は未実施。

### 4.29 P1B-02-04-B4 全契約接続（2027-01-02）

[全契約接続チェックポイント](13_P1B-02_full_contract_checkpoint.md) にメタデータ6件・内部単体14件の接続を記録した。全138件を既存期待値で二度照合し138/138 PASS（NOT_RUN 0）。通常Rust workspace196/196、検証featureあり198/198 PASS。Schema異常注入で実ゲートが閉じ、後段4段階NOT_RUNを確認。正本13Schemaのmeta検査13/13、登録外取得要求0。全550件独立対照、カバレッジ100%、Windows等は未完了。正式仕様・Schema・コンテンツは不変。

### 4.30 P1B-02-04-B5 Schema独立対照（2027-01-02）

[Schema独立対照チェックポイント](14_P1B-02_schema_differential_checkpoint.md) に固定Schemaの開発検証と実測を記録。Python/Rust双方で既存550/550、meta13/13 PASS。正常129・異常421の合否・期待診断および正規化診断集合差異0、登録外取得要求0。通常Rust workspace196/196、検証feature200/200、全138契約、既存Python回帰・Floor/Cube原本26件もPASS。正式仕様・Schema・期待データ・先行コンテンツは不変。P1B-02全体の完了判定はカバレッジ100%、Windows、CI等の残件後とする。

### 4.31 P1B-02-04-B6-A カバレッジ基準計測・追加試験（2027-01-02）

[カバレッジチェックポイント](15_P1B-02_coverage_checkpoint.md) にRust LLVM行・分岐計測および第一群の追加単体を記録。固定実装範囲の補助集計で行1954/2379→2140/2379（82.14%→89.95%）、分岐329/438→357/438（75.11%→81.51%）。Python B5補助単体は実行文136/136・分岐62/62の100%実測。通常Rust workspace198/198、検証feature205/205、全138契約・550独立対照・meta13・Floor/Cube26件回帰PASS。製品コード・Schema・期待不変。Rust100%は未達、B6-Bで最大未到達のaccessor・参照・資源境界を優先する。Windows等は未完了。

### 4.32 P1B-02-04-B6-B 標準glTF境界単体試験（2027-01-02）

[標準glTF境界試験チェックポイント](16_P1B-02_boundary_coverage_checkpoint.md) にaccessors・references・resourcesの番号付き追加単体9件と再測定を記録。追加9/9、通常Rust Workspace207/207、検証feature214/214、138契約、Schema550件およびmeta13件、原本26件PASS。固定実装範囲で行2332/2379（98.02%）、分岐結果423/438（96.58%）。100%未達。対象3モジュールの残件は不変条件候補として記録し、除外は未確定。製品実装・正式仕様・Schema・既存契約期待値・先行コンテンツ不変。次はB6-Cで他モジュールの未到達経路を照合・追加試験する。


### 4.33 P1B-02-04-B6-C 残存単体試験（2027-01-02）

[残存単体試験チェックポイント](17_P1B-02_remaining_coverage_checkpoint.md) に8件追加単体・実ライブラリ診断・再測定を記録。追加8/8、通常Rust Workspace213/213、検証feature222/222、全138契約、Schema550/meta13、原本26件PASS。固定実装範囲は行2371/2379（99.66%）、分岐結果430/438（98.17%）。全未到達8行/8分岐結果を根拠候補として列挙、100%未達。32bit固有経路未実行、除外は未承認。製品実装・正式仕様・Schema・契約入力／期待値・先行コンテンツ不変。次はB6-Dで全残件および公式計測との差異の分類、100%条件との扱いを確認。


### 4.34 P1B-02-04-B6-D 未到達経路評価（2027-01-02）

[未到達経路・計測差異評価](18_P1B-02_coverage_reachability_review.md) に、B6-Cの全証跡SHA-256一致、固定実装範囲8行/8分岐結果の個別分類（内部不変条件3/4・固定依存契約2/3・対象環境2/0・検証結果矛盾検知1/1）およびLLVM公式・ソース表示・instantiation等の差異を記録。従来の行99.66%/分岐98.17%を再現。32bit未実行、除外0、Fは異常注入等の独立単体試験候補。推奨B案（生の実測値維持、根拠付き対象範囲評価・異常伝搬補強）についてユーザー承認済み（§4.35）。製品コード・試験コード・正式仕様・Schema・先行コンテンツ・依存不変。


### 4.35 P1B-02-04-B6-E-A 個別評価・追加試験設計（2027-01-02）

B6-DのB案の承認を受け、[個別評価・追加試験設計](19_P1B-02_coverage_completion_design.md) に14 IDの処置候補、64bit限定の根拠付き対象範囲の計測方法、検証専用整合判定の局所設計、番号付き追加試験仕様19組を記録した。R07/R14は試験対象、I/Dの5行・6分岐結果とTの2行を候補として個別照合。32bitはNOT_RUN。診断Pointerの不整合候補D-B6E-01はDISCOVERYとして分離。個別扱い・試験仕様の確認後にテストコード作成、局所実装、実測へ。今回は除外0、新規試験NOT_RUN。製品・試験コード・正式仕様・Schema・コンテンツ・依存不変。

## 5. 保持する追加タスク

- VN3 対応: [VN3 roadmap](../../traces/spec_migration/governance_vn3_policy_extension_roadmap.md) を保持。候補の各モデルが正式採用済みとはみなさない。
- ISO/IEC 24216-1: [検討記録](03_ISO_IEC_24216-1_review.md) の ISO-001〜003 の確定方針を維持。規格本文入手まで詳細設計保留。
- MuJoCo Adapter: [申し送り](../../traces/cross_project_handoffs/sansavrm_mujoco_adapter_handoff.md)、[回答](../../traces/cross_project_handoffs/sansavrm_mujoco_adapter_response.md) を保持。後者では draft schema 作成可・正本ではないと整理されている。Adapter 入力 JSON、schema、Extension Property、更新候補、diagnostics / conversion_report、CLI / export API の正本整理は後続対象。Adapter 入力 JSON はコンテンツの交換 Format とは区別する。
- Studio AI: [回答](../../traces/cross_project_handoffs/sansavrm_studio_ai_response.md)、[分析](../../traces/cross_project_handoffs/sansavrm_studio_ai_feedback_analysis.md)、[追加フィードバック](../../traces/cross_project_handoffs/sansavrm_studio_ai_governance_feedback.md) を保持。layered asset structure、authoring / distribution / export state separation、reversible / irreversible export、preservation / validation / export への責務分離等の後続検討を消失させない。正式仕様化・採否の状態を別途確認する。
- SansaXR: §2〜§3 の先行利用対象。§4.14〜4.15 のとおり登録済み Godot シーン、過去の O3DE Prefab 記録およびユーザー提供の現行両実シーンを照合済み。§4.16〜4.17 で Floor / Cube の共通寸法を確定、実ファイル作成と独立検証を実施。§4.19 により O3DE サンプル由来 Table は対象外に確定し、元メッシュ取得タスクを取り下げた。既存ルームを参照し、新しいルームを先に設計しない。

- SansaSurface: [REQ-SURFACE-001](../Request/2026-12-30_SansaSurface_content_storage.md) として受領・初期照合済み。現行 Phase 1B と分離し、表面定義の格納・参照・互換性を検討する。内部形式、詳細設計、申し戻しの採否は未確定。

## 6. 次工程

1. ISSUE-01 の設計方針確定（C 案、完了）。
2. Phase 1A の要件一覧を確定（§4.5、完了）。新規要件候補の採否は別途判断する。
3. 論理データ構造（§4.6）、座標・基本形状・物理値（§4.7）、glTF 格納規則（§4.8〜4.9）確定。Phase 1A の JSON Schema 設計は §4.10 に反映済み。番号付きテスト仕様・テストデータおよび設計 Schema の独立確認は §4.11 に記録済み。自動テストランナーと現行実ファイルとの差異の基準測定は §4.12 に記録済み。実スキーマ整合・構造検証550件の完了および回帰確認の範囲は §4.13 に記録済み。後続の参照・意味 Validator は Phase 1B と区別しつつ先行データの独立検証を行う。
4. §4.17 により床・キューブのコンテンツ作成・独立検証が完了。§4.19 により O3DE サンプル由来テーブルは共通検証対象外であり、元メッシュ取得不要。§4.18〜4.19 により SansaXR への申し送り・範囲訂正完了。同一データを利用する技術検証（SVRM-FILE-008）は SansaXR 側の実施・結果待ち。ワールド配置作業は対象外。

5. §4.20 の Phase 1B 工程案はユーザー承認済み（§4.21）。P1B-02 の要件・設計方向は承認済み。§4.24 の詳細設計は承認済み。P1B-02-03 の番号付きケース138件を承認。P1B-02-04-A でハーネスと契約照合を検証した（§4.25）。Rust GLB/JSON・固定Schemaの部分接続を §4.26 に記録。標準glTF先行profile実装を§4.27に記録。拡張一覧・capabilityとGLB118件の全契約を§4.28に記録。§4.29で残り20件を接続し全138契約PASS。§4.30でSchema全550件・メタ13件の独立対照を完了。§4.31でカバレッジ基準と第1次追加試験を完了。§4.32でB6-Bの3モジュール追加試験・再測定を完了。§4.33でB6-Cの残存単体8件を追加・再計測し残8行/8分岐結果を列挙。§4.34でB6-Dの全残件分類と公式計測との差異を確認、根拠付き対象範囲評価案を提示。§4.35でB案の承認、個別扱い・追加試験設計を記録。次工程は個別設計・試験仕様の確認後のテストコード作成、局所実装、再計測。Rust行・分岐の根拠付き評価、Windows等の完了条件確認は未完了。SansaXR 側は DY-53 後の独立検証候補として登録したことを確認済み。

## 7. 主要な照合元

- [基本要件](../../docs/ja-JP/01_要件定義/01_基本要件/)
- [メタモデル仕様](../../docs/ja-JP/02_仕様/01_共通/02_メタモデル仕様.md)、[glTF拡張仕様](../../docs/ja-JP/02_仕様/01_共通/03_glTF拡張仕様.md)、[JSONスキーマ仕様（旧共通）](../../docs/ja-JP/02_仕様/01_共通/04_JSONスキーマ仕様.md)
- [Core Semantic Definition](../../docs/ja-JP/02_仕様/10_Core%20Semantic%20Layer/1001_Core%20Semantic%20Definition.md)
- [Geometry Rig Skinning Extension](../../docs/ja-JP/02_仕様/30_Data%20Model%20Layer/3001_Geometry%20Rig%20Skinning%20Extension%20Specification.md)、[Physics Extension](../../docs/ja-JP/02_仕様/30_Data%20Model%20Layer/3004_Physics%20Extension%20Specification.md)
- [物理・制御メタモデル](../../docs/ja-JP/02_仕様/40_Runtime%20Integration%20Layer/4001_物理・制御メタモデル仕様.md)、[Adapter Input JSON](../../docs/ja-JP/02_仕様/41_Adapter%20Contract%20Layer/4102_Adapter%20Input%20JSON%20Specification.md)
- [JSONスキーマ仕様（移行先）](../../docs/ja-JP/02_仕様/50_Validation%20Layer/5001_JSONスキーマ仕様.md)、[正式仕様セット](../../docs/ja-JP/05_トレーサビリティ/01_共通/01_正式仕様セット.md)、[移行マニフェスト](../../traces/spec_migration/migration_manifest.dry-run.json)
- [schemas](../../schemas/)、[Core](../../crates/sansavrm-core/src/)、[glTF adapter](../../crates/sansavrm-gltf/src/lib.rs)

照合は上記基準コミットの文書・当該スキーマ・ソースの静的確認に基づく。§4.11〜4.13 の設計・実 Schema 構造検証、ランナー単体テストおよび既存 Python 回帰確認を除き、製品の動作テスト、全リポジトリの要件・仕様の完全性評価、HLDocS 規約適合性判定は実施していない。

---

[作業記録](./) > コンテンツ先行再構成
