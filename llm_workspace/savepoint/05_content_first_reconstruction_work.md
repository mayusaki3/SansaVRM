[作業記録](./) > コンテンツ先行再構成

# SansaVRM コンテンツ先行再構成 WORK

## 1. 状態

- 記録日: 2026-12-19
- 更新日: 2026-12-22
- 対象: develop
- 棚卸し基準: [f51c62f91c8f6d99c63feb7a714db0436e02506c](https://github.com/mayusaki3/SansaVRM/commit/f51c62f91c8f6d99c63feb7a714db0436e02506c)
- 区分: WORK（会話での決定、既存仕様の照合、未決事項の記録）。正式仕様ではない。
- 現工程: Phase 1A の対象仕様棚卸し完了、ISSUE-01 方針確定、OBJ-01〜07 要件確定、論理データ構造 C 案確定、座標・基本形状・物理値詳細案の確認待ち。正式仕様・スキーマ・プログラム・テストの変更は未実施。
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

### 4.7 Phase 1A 座標・基本形状・物理値の詳細案（2026-12-22、未承認）

設計基準: [SansaVRM develop 9b693e7c8597a1b84c42f31f192ff8ceaadcbfef](https://github.com/mayusaki3/SansaVRM/tree/9b693e7c8597a1b84c42f31f192ff8ceaadcbfef)。§4.6 の方針を具体化する設計候補。対象は OBJ-02〜05。フィールド名は論理上の説明用。既存の Physics Extension §5〜8 を活用する。以下の数値・方式はユーザー承認前の提案であり、正式仕様やコードは変更していない。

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

#### 4.7.4 自動算出（重要な設計判断、未承認）

C 案を推奨する。算出は SansaVRM 共通処理（Phase 1B）で行うため、Phase 1A は入力と計算結果の意味を規定する。単純形状を含め、適用対象の Collider 寸法・局所 pose が解決済みであることが前提。

- A: すべての衝突形状の実体積の和集合（Mesh も含む）を求めて正確な重心・慣性算出を試みる。複雑なメッシュの閉曲面判定・交差形状処理等が必要。
- B: 単一の基本 primitive のみ自動算出し、複数 Collider や Mesh の剛体は明示値とする。
- C（推奨）: 単一・複数の基本 primitive を、均質な独立した体積要素として自動算出できるようにする。複雑な Mesh を含む形状等は明示値を使用する。重複体積の厳密除去や Mesh の質量性質積分を先行範囲に含めない。

C 案の計算定義:

- 各 Collider の体積 V_i を primitive 寸法から求め、ユーザー指定の Body 全質量 M を、m_i = M × V_i / ΣV_i で配分する。すべての対象を共通密度と仮定する。質量の合計は常に M。
- 各 Collider の重心 c_i をその局所 pose から Body 座標に変換し、全体重心 C = Σ(m_i × c_i) / M を得る。
- 各 Collider の均質体の慣性テンソルを自身の形状中心基準で求め、局所回転により Body 座標軸へ変換する。平行軸の定理により全体重心へ移し、合計を Body の慣性テンソルとする。数式表現: I = Σ[R_i I_i R_i^T + m_i((d_i·d_i)E - d_i d_i^T)]、d_i = c_i - C、E は単位行列。
- 重複する Collider は独立要素として加算する（重複部分が二重に寄与する）。これは実体積の和集合や物体の材質分布を厳密に表現する方式ではなく、決定的な近似として明記する。本案は overlap の判定処理を要件としない。正確な値が必要なら明示値を指定できる。
- Mesh / Convex Mesh を含む場合、または算出可能な Collider がない場合は、自動算出を不適用とする。dynamic では必要な値の明示を要求する。元フォーマットに明示値があれば尊重する。メッシュの有無自体を禁止しない。
- 自動慣性は上記の均質分布が示す重心と一致した重心を前提とする。任意に明示した重心と自動重心が異なるときは、妥当な慣性を制作者が明示する。明示慣性と自動重心の組合せは妥当な値として検証する。許容誤差は後続テスト設計で定義する。
- 自動算出に用いる primitive の閉形式、演算順序、許容誤差、数値範囲、エラーケースはこの案の承認後に設計・テスト仕様化する。
- 説明例（実デモ値ではない）: 一辺 0.5m、全質量 1kg、原点中心の単一 Box は自動重心 (0,0,0)、対角慣性 1/24 kg·m²、非対角 0。物理なしの登録済み Godot キューブにこの値を設定済みとは扱わない。

関連情報源:
- [Physics Extension Specification](../../docs/ja-JP/02_仕様/30_Data%20Model%20Layer/3004_Physics%20Extension%20Specification.md) §5〜8 と [Geometry Rig Skinning Extension Specification](../../docs/ja-JP/02_仕様/30_Data%20Model%20Layer/3001_Geometry%20Rig%20Skinning%20Extension%20Specification.md) §5〜6。
- [Khronos glTF 2.0 Specification](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html) §3.4、§3.5（座標・単位・Node）。
- [MuJoCo XML Reference](https://mujoco.readthedocs.io/en/3.6.0/XMLreference.html) body/inertial、geom/mass・density（明示された慣性と形状からの推定の参考。MuJoCo の規則を SansaVRM の正本として採用するわけではない）。
- 旧 [MuJoCo連携仕様](../../docs/ja-JP/02_仕様/01_共通/09_MuJoCo連携仕様.md) に Property ベースの mass/inertia 記述があるため、ISSUE-01 の承認済み方針と整合を取る後続対象に含める。

## 5. 保持する追加タスク

- VN3 対応: [VN3 roadmap](../../traces/spec_migration/governance_vn3_policy_extension_roadmap.md) を保持。候補の各モデルが正式採用済みとはみなさない。
- ISO/IEC 24216-1: [検討記録](03_ISO_IEC_24216-1_review.md) の ISO-001〜003 の確定方針を維持。規格本文入手まで詳細設計保留。
- MuJoCo Adapter: [申し送り](../../traces/cross_project_handoffs/sansavrm_mujoco_adapter_handoff.md)、[回答](../../traces/cross_project_handoffs/sansavrm_mujoco_adapter_response.md) を保持。後者では draft schema 作成可・正本ではないと整理されている。Adapter 入力 JSON、schema、Extension Property、更新候補、diagnostics / conversion_report、CLI / export API の正本整理は後続対象。Adapter 入力 JSON はコンテンツの交換 Format とは区別する。
- Studio AI: [回答](../../traces/cross_project_handoffs/sansavrm_studio_ai_response.md)、[分析](../../traces/cross_project_handoffs/sansavrm_studio_ai_feedback_analysis.md)、[追加フィードバック](../../traces/cross_project_handoffs/sansavrm_studio_ai_governance_feedback.md) を保持。layered asset structure、authoring / distribution / export state separation、reversible / irreversible export、preservation / validation / export への責務分離等の後続検討を消失させない。正式仕様化・採否の状態を別途確認する。
- SansaXR: §2〜§3 の先行利用対象。§4.4 のとおり登録済み Godot シーンを確認済み。最新の両デモの実データ照合は未完了。既存ルームを参照し、新しいルームを先に設計しない。

## 6. 次工程

1. ISSUE-01 の設計方針確定（C 案、完了）。
2. Phase 1A の要件一覧を確定（§4.5、完了）。新規要件候補の採否は別途判断する。
3. 論理データ構造（§4.6、C 案確定済み）。座標・基本形状・物理値の詳細案（§4.7）を確認・確定し、glTF 格納、JSON Schema、番号付き検証ケースを順に整理する。
4. 最新の既存テストルーム実データを照合し、仕様に沿った床・テーブル・キューブ等のコンテンツを作成する。SansaXR 側で同一データを利用する技術検証へつなげる。ワールド配置作業は対象外。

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
