<!--
HLDocS:LLM-MANAGED
doc_id: dry-doc-3004-physics-extension-specification
lang: ja-JP
canonical_title: Physics Extension Specification
document_type: spec
canonical_document: true
-->

[目次](../../目次.md) > 仕様 > Data Model Layer > Physics Extension Specification

# Physics Extension Specification

## 1. 目的

本仕様は、SansaVRM における Physics 実体および Physics abstraction の保持方法を定義する。

本仕様は以下を統合するための基盤となる。

```text
- VRM spring bone
- MMD physics
- Bullet physics metadata
- MuJoCo physics
- URDF physical model
- Unity physics metadata
- O3DE physics metadata
```

---

## 2. 基本方針

SansaVRM 本体は Physics Runtime 非依存とする。

Physics Runtime 固有情報は Compatibility Extension または Adapter Extension Property へ隔離する。

以下を原則とする。

```text
1. Physics 実体は Physics Extension として保持する
2. Runtime 実装を Core Semantic に持ち込まない
3. Backend 固有 parameter は preservation 可能にする
4. 非可逆変換は loss_report に記録する
5. Constraint / Joint / Collider の意味保持を優先する
6. Runtime-specific optimization は Adapter 側責務とする
```

---

## 3. 対象範囲

本仕様の対象は以下である。

```text
- rigid body
- collider
- collision shape
- collision group
- joint
- constraint
- spring
- damping
- mass
- inertia
- runtime physics binding
```

---

## 4. 非対象範囲

以下は本仕様の直接対象外とする。

```text
- physics solver implementation
- realtime simulation engine
- GPU acceleration
- deterministic networking
- runtime threading model
```

これらは Runtime / Adapter 側で扱う。

---

## 5. Physics Container

Physics Container は Physics 情報の最上位保持単位である。

以下は一般構造である。Phase 1A では physics_container_id、rigid_body_list、collider_list を保持し、必要に応じ physics_material_list を使用する。未使用の Joint / Constraint、元形式情報等を完成配布コンテンツに強制しない。

```text
physics_container_id
name
source_format
rigid_body_list
collider_list
physics_material_list
joint_list
constraint_list
preservation_ref
source_raw
```

---

## 6. Rigid Body

Rigid Body は物理挙動単位である。

以下を共通項目とする。Phase 1A での適用条件は §8.1〜8.4 に従う。

```text
rigid_body_id
module_id
anchor_node_id
name
body_type
mass
inertia
center_of_mass
collider_ref_list
joint_ref_list
runtime_binding_ref
source_raw
```

`body_type` は以下を許可する。

```text
static
dynamic
kinematic
trigger
custom
preserve_only
```

---

## 7. Collider

Collider は collision 判定形状である。

以下を共通項目とする。Phase 1A での適用条件は §8.1〜8.4 に従う。

```text
collider_id
shape_type
shape_parameters
transform
material_ref
collision_group
source_raw
```

---

## 8. Collision Shape

shape_type は以下を許可する。

```text
sphere
capsule
box
cylinder
mesh
convex_mesh
heightfield
custom
preserve_only
```

Format 固有 shape は `custom` または `preserve_only` とし、元情報を保持する。

### 8.1 Phase 1A の共通剛体構造

- Physics がない Model と static Body を区別する。Body は所属 Module（module_id）と 1 個の anchor Node（anchor_node_id）を参照する。独立した Body が同じ anchor を共有してはならない。Module ごとの Body 数は 0 以上。
- Collider は Physics Container 内の独立した実体で、所属 Body は collider_ref_list で一元定義する。同一 Collider を複数 Body で共有しない。形状データは共有可能。
- Body の描画追従範囲は anchor と子孫（他 Body の anchor 以下を除く）とする。Node 親子関係から Joint を暗黙生成しない。
- Body の anchor は Model 内ローカル基準。物理姿勢に非単位 scale、鏡映、せん断が残る場合は明示的な焼き込みまたは正規化された別 Node で解決する。解決不能な定義を診断し、描画 Node の scale を暗黙に Collider に適用しない。
- Collider の transform は Body ローカルの translation（m）と単位 quaternion rotation（XYZW）。省略は恒等 pose。独立した scale は持たない。

### 8.2 Phase 1A の基本形状

すべての primitive 寸法は有限な m 単位の実寸で、局所原点を形状中心とする。

| shape_type | shape_parameters | 条件 |
|---|---|---|
| box | size=[x,y,z] | 3 辺の全長、各正 |
| sphere | radius | 正 |
| capsule | radius, cylinder_length | 半径は正、半球を除いた円筒部長は 0 以上、+Y 軸、全長は cylinder_length + 2×radius |
| cylinder | radius, height | 両方正、+Y 軸、height は全軸長 |
| mesh | mesh_id | Mesh 全体の局所形状を参照、非凸を含む場合は static を共通利用の基準とする |
| convex_mesh | mesh_id | 明示された凸形状、暗黙の凸包生成・分解は行わない |

非凸 mesh の dynamic / kinematic における Runtime 対応は保証せず、対応不能・近似は診断する。heightfield / custom 等は引き続き一般構造として保持し、先行共通利用の詳細対象外とする。

### 8.3 Phase 1A の Body と Physics Material

- static: 物理挙動で pose が変化しない。kinematic: 外部指示で pose が変わる。いずれも実行に不要な質量・重心・慣性を省略できる。Phase 1A で保持する場合は非負の質量と明示の重心・慣性を指定し、auto は dynamic の値を解決するための指定とする。
- dynamic: finite な正の mass（kg）、finite な center_of_mass（m）、物理的に妥当な inertia（kg·m²）を解決すること。質量は明示し、密度を暗黙推定しない。center_of_mass は Body 座標の 3 成分または明示的な `"auto"`。inertia は Body 軸・重心基準の対称テンソル 6 成分 [Ixx,Iyy,Izz,Ixy,Ixz,Iyz] または `"auto"`。非対角成分は行列要素（例 Ixy = -∫xy dm）。dynamic では省略・null を auto と扱わない。主慣性モーメントの正値性と三角不等式を検証する。
- Physics Material は physics_material_list に格納し、physics_material_id で識別する。friction は有限で 0 以上（既定値 0.5）、restitution は有限で 0〜1（既定値 0.0）。Collider.material_ref はこの ID を参照する。参照または個別値省略の場合は共通既定値を使用する。描画 Material の値を物理値に流用しない。
- 物理エンジンの既定値への無通知置換をしない。摩擦・反発の組合せ則や物理挙動のエンジン間完全一致は本範囲の保証対象外。

### 8.4 Phase 1A の自動算出

Body の明示質量 M を基本 primitive Collider の各体積 V_i に比例して m_i = M × V_i / ΣV_i と配分する。均質な独立体積要素の仮定で、重複体積はそれぞれ加算する。和集合の体積計算は要求しない。

各 Collider の中心を Body 座標に変換した c_i として全体重心 C = Σ(m_i × c_i) / M。各形状の中心基準慣性 I_i は均質体として求め、Collider 回転 R_i と平行軸の定理で I = Σ[R_i I_i R_i^T + m_i((d_i·d_i)E - d_i d_i^T)] とする。d_i = c_i - C、E は単位行列。自動慣性はこの分布の重心を前提とする。明示した重心が異なる場合は慣性を明示する。

算出可能な正の体積の Collider が存在しない、Mesh / Convex Mesh を含む、または局所姿勢・寸法が解決不能の場合は auto を適用しない。dynamic で必要な値は明示する。自動算出に失敗した場合は診断し、代替値に黙って置換しない。導出結果と指定値を別正本として保持しない。

primitive の閉形式、数値許容差・異常系は詳細設計と検証ケースで規定する。共通算出処理は Phase 1B の実装対象とし、先行サンプルは明示値を使用する。GLB における具体的な格納は [glTF拡張仕様](../01_共通/03_glTF拡張仕様.md) に従う。

---

## 9. Collision Group

Collision Group は衝突制御を示す。

最低限以下を持つ。

```text
collision_group_id
name
mask
filter_rule
source_raw
```

---

## 10. Joint

Joint は Rigid Body 間の接続である。

最低限以下を持つ。

```text
joint_id
joint_type
parent_body_id
child_body_id
anchor
axis
limit
spring
motor
source_raw
```

`joint_type` は以下を許可する。

```text
fixed
hinge
slider
ball
cone_twist
six_dof
custom
preserve_only
```

---

## 11. Constraint

Constraint は joint 以外の拘束条件を示す。

最低限以下を持つ。

```text
constraint_id
constraint_type
target_ref_list
parameter_set
source_raw
```

---

## 12. Spring

Spring は spring 系物理を抽象化する。

最低限以下を持つ。

```text
spring_id
stiffness
damping
gravity_scale
collision_group_ref
runtime_parameter_ref
source_raw
```

---

## 13. Runtime Physics Binding

Runtime Physics Binding は Runtime 固有 parameter を参照する。

最低限以下を持つ。

```text
runtime_binding_id
runtime_type
adapter_scope
property_ref_list
runtime_raw_ref
```

`runtime_type` の例：

```text
mmd
bullet
mujoco
unity
o3de
custom
```

---

## 14. VRM Spring Bone Mapping

VRM 対応では以下を保持できなければならない。

```text
spring bone
collider group
joint chain
stiffness
drag force
gravity
hit radius
```

VRM 固有 parameter は Preservation Layer または Compatibility Extension に保持する。

---

## 15. MMD Physics Preservation

MMD 対応では以下を保持できなければならない。

```text
rigid body
joint
collision group
bone binding
physics mode
shape parameter
```

MMD 固有情報は source_raw または Preservation Layer に保持する。

---

## 16. MuJoCo Mapping

MuJoCo 対応では以下へ接続する。

```text
body
geom
joint
actuator
sensor
constraint
```

MuJoCo 固有 parameter は Adapter Extension Property または Compatibility Extension に保持する。

---

## 17. URDF Mapping

URDF 対応では以下へ接続する。

```text
link
joint
visual
collision
inertial
```

URDF 固有 parameter は Compatibility Extension に保持する。

---

## 18. Preservation Requirements

Physics Extension は以下を満たす。

```text
- 元形式へ戻すための source_raw を保持できる
- Runtime 固有 physics parameter を破棄しない
- raw_binary_ref を参照できる
- loss_report と接続できる
- Conversion Profile と接続できる
```

---

## 19. Loss Report Requirements

以下の損失は loss_report に記録する。

```text
- unsupported joint type
- unsupported collider type
- runtime parameter loss
- solver parameter loss
- constraint approximation
- collision filter approximation
- spring approximation
```

---

## 20. Validator Requirements

Validator は以下を検査する。

```text
- rigid body reference integrity
- collider reference integrity
- joint body reference integrity
- collision group validity
- invalid constraint reference
- unsupported shape type
- unsupported joint type
- preservation_ref integrity
```

---

## 21. RoundTrip Requirements

RoundTrip では以下を検査する。

```text
- physics semantic preservation
- source_raw preservation
- runtime binding preservation
- collision group preservation
- loss_report consistency
```

---

## 22. Adapter Boundary

### SansaVRM 本体

```text
- Physics 共通構造保持
- source_raw / preservation_ref 保持
- validator
- loss_report
```

### Adapter

```text
- format-specific physics parse
- format-specific physics export
- runtime-specific parameter interpretation
- runtime-specific optimization
- solver binding
```

---

## 23. 関連仕様

本仕様は以下と連携する。

```text
Core Semantic Definition
Geometry Rig Skinning Extension Specification
Animation Extension Specification
Adapter Extension Property Specification
Format Compatibility Preservation Specification
MuJoCo連携仕様
RoundTrip Semantic Criteria
```

---

## 24. 結論

Physics Extension は、VRM spring bone、MMD physics、Bullet、MuJoCo、URDF を接続するための実データモデル基盤である。

SansaVRM は Physics 実体を保持するが、Runtime 固有情報は Compatibility Extension または Adapter Extension Property に隔離する。

これにより、共通化できる physics 情報を利用しつつ、元形式への RoundTrip に必要な情報を破棄しない。

---

[目次](../../目次.md) > 仕様 > Data Model Layer > Physics Extension Specification
