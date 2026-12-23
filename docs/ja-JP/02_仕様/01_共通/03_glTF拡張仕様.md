<!--
HLDocS:LLM-MANAGED
doc_id: doc-20260504-000203Z-SV0D
lang: ja-JP
canonical_title: glTF拡張仕様
document_type: spec
canonical_document: true
-->

[目次](../../目次.md) > 仕様 > 共通 > glTF拡張仕様

# glTF拡張仕様

## 1. 目的

本仕様は、SansaVRM Format を glTF の拡張として表現するための
データ構造および記述規則を定義する。

本仕様により、SansaVRM Core が扱う内部メタモデルを、
glTF を物理表現基盤とする外部交換表現へ
一貫してシリアライズ／デシリアライズ可能とする。

---

## 2. 基本方針

- glTF 2.0 を物理表現基盤として利用する
- SansaVRM Format は glTF 本体とは独立した論理フォーマットとする
- 本仕様では glTF extensions を用いて SansaVRM Format を保持する
- glTF 標準で表現可能な情報は標準構造を優先して用いる
- SansaVRM 固有情報のみを拡張領域に保持する
- 非可逆変換情報は diagnostics および source_raw に保持する
- 部分シリアライズを許容する
- VRM / URDF / custom 由来情報は Extension Layer に保持する

### 2.1 コンテンツ交換ファイル（Phase 1A）

- 配布・他リポジトリ間の受け渡し用の拡張子は `.svrm` とし、内部形式は glTF 2.0 の GLB とする。独自バイナリヘッダ等は追加しない。
- GLB 内に形状バッファと必要な画像を内包し、外部ファイルまたは外部 URL に依存しない自己完結型とする。
- 1 ファイルに 1 Model を格納する。複数 Module を許容する。default scene は当該 Model 自身の Node 群であり、ワールド内のインスタンス配置は含めない。
- `.gltf` と関連ファイルの構成は編集・検証用途に利用できる。`.glb` と同じ内部表現を使用するが、拡張子だけでは SansaVRM としての適合性を判定しない。内容、glTF のバージョン、独自 format_version、必須拡張を確認する。
- glTF 標準の scene / nodes / meshes / materials / textures / images / samplers / accessors / bufferViews / buffers は標準領域を正本とする。特に Node の階層、ローカル変換、Mesh 参照、実体の頂点・材質値を SansaVRM 拡張に複製しない。
- [glTF 2.0 Specification](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html) を GLB と標準表現の根拠とする。

---

## 3. 適用範囲

本仕様は以下を対象とする。

- Model
- Module
- Node / Geometry
- Physics
- Slot
- State
- Rights
- Revenue
- Compatibility
- diagnostics
- source_raw
- 拡張層情報

以下は本仕様の対象外とする。

- glTF 標準仕様そのものの定義
- VRM 独自仕様の全文定義
- URDF 独自仕様の全文定義
- Core API の定義
- Runtime 実行ロジック

---

## 4. 拡張全体構成

SansaVRM Format は、glTF の `extensions` 領域に以下の拡張群として格納する。

- `SansaVRM_model`
- `SansaVRM_modules`
- `SansaVRM_slots`
- `SansaVRM_states`
- `SansaVRM_rights`
- `SansaVRM_revenue`
- `SansaVRM_compatibility`
- `SansaVRM_diagnostics`
- `SansaVRM_extension_layer`
- `SansaVRM_geometry`
- `SansaVRM_physics`

### 4.1 extensionsUsed

SansaVRM を含む glTF では、使用する拡張を `extensionsUsed` に列挙する。

例:

```json
{
  "extensionsUsed": [
    "SansaVRM_model",
    "SansaVRM_modules",
    "SansaVRM_slots",
    "SansaVRM_states",
    "SansaVRM_rights",
    "SansaVRM_revenue",
    "SansaVRM_compatibility",
    "SansaVRM_diagnostics",
    "SansaVRM_extension_layer",
    "SansaVRM_geometry",
    "SansaVRM_physics"
  ]
}
```

### 4.2 extensionsRequired

SansaVRM Format を完全な SansaVRM モデルとして解釈させる場合、
少なくとも以下を extensionsRequired に含めることを必須とする。

- `SansaVRM_model`
- `SansaVRM_modules`
- `SansaVRM_slots`

また、状態・権利・収益・適合条件の解釈を必要とする場合は、
対応する拡張を extensionsRequired に追加しなければならない。

Phase 1A の完全モデルでは、Geometry を使用する場合は `SansaVRM_geometry`、Physics を定義する場合は `SansaVRM_physics` も必須とする。物理なしの場合は Physics 拡張を要求しない。`extensionsUsed` は使用される全拡張を列挙し、`extensionsRequired` はその部分集合でなければならない。

未知の必須拡張を解釈できない場合、完全な SansaVRM として読込成功としない。SansaVRM を理解する利用側は原本から論理・物理データを取得した上で、必要に応じ描画用の派生 glTF / GLB を生成できる。派生物は完全モデルではなく、必要な非 SansaVRM 拡張を維持し、原本を変更しない。一般 glTF ローダーによる `.svrm` の直接読込は保証しない。

---

## 5. ルート拡張配置

SansaVRM 拡張は原則として glTF ルートの `extensions` に配置する。

例:

```json
{
  "asset": {
    "version": "2.0"
  },
  "extensions": {
    "SansaVRM_model": { ... },
    "SansaVRM_modules": { ... },
    "SansaVRM_slots": { ... },
    "SansaVRM_states": { ... },
    "SansaVRM_rights": { ... },
    "SansaVRM_revenue": { ... },
    "SansaVRM_compatibility": { ... },
    "SansaVRM_diagnostics": { ... },
    "SansaVRM_extension_layer": { ... },
    "SansaVRM_geometry": { ... },
    "SansaVRM_physics": { ... }
  }
}
```

ノード、メッシュ、マテリアル等に局所的に関連付ける場合は、
当該 glTF 要素の `extensions` に補助情報を配置してよい。
ただし、SansaVRM の正本はルート拡張とする。

---

## 6. IDおよび参照規則

### 6.1 ID形式

ID は以下のいずれかを許容する。

- UUID
- パス形式

例:

- `550e8400-e29b-41d4-a716-446655440000`
- `model/main`
- `model/main/module/body`
- `module/body.slot/head_mount`

### 6.2 スコープ

- `model_id` はグローバル一意
- `module_id` は `model_id` 配下で一意
- `slot_id` は `module_id` 配下で一意
- `state_id` は `model_id` 配下で一意
- `property_id` は所有要素配下で一意

### 6.3 参照方式

参照は以下を許容する。

- ID直接参照
- パス参照

例:

```json
{
  "module_id": "module/body",
  "slot_id": "module/body.slot/head_mount"
}
```

### 6.4 glTF要素との参照

必要に応じて glTF 標準要素への参照を保持する。

- `node_index`
- `mesh_index`
- `material_index`
- `texture_index`
- `animation_index`

これらは glTF 配列インデックスを参照する（0 始まり）。

Phase 1A では Node / Mesh / Primitive / Material / Texture / Material Slot / Physics Container / Rigid Body / Collider / Physics Material の ID を Model 内で型ごとに一意とする。Primitive の index は所属 Mesh 内の index とする。論理参照は ID、標準 glTF との対応のみ index を使用する。対応表は対象要素と一対一に対応し、再順序化時に index を更新する。重複・欠落・範囲外・解決不能な参照を検証エラーとする。

---

## 7. SansaVRM_model

`SansaVRM_model` はモデル全体のメタ情報および接続グラフを保持する。

### 7.1 構造

```json
{
  "format_version": "1.0",
  "model_id": "model/main",
  "nodes": [
    {"node_id": "node/body", "node_index": 0, "owner_module_id": "module/body"}
  ],
  "modules": ["module/body", "module/hat_a"],
  "slots": ["module/body.slot/head_mount"],
  "states": ["state/default", "state/hat_a"],
  "rights_ref": "rights/model/main",
  "revenue_ref": "revenue/model/main",
  "diagnostics_ref": "diagnostics/model/main",
  "connections": [
    {
      "connection_id": "connection/hat_a_to_head",
      "from_id": "module/hat_a.slot/root",
      "to_id": "module/body.slot/head_mount",
      "connection_type": "attach",
      "enabled": true,
      "conditions": null
    }
  ]
}
```

### 7.2 必須項目

- `model_id`

Phase 1A の完成配布モデルでは `format_version`（文字列 `"1.0"`）、`modules`（1 個以上の Module ID）、`nodes`（Node 対応一覧）を追加で必須とする。`format_version` は glTF の `asset.version` と独立した SansaVRM 形式のバージョンで、既存のスキーマ URI `v1` に対応する初版の値である。

### 7.3 任意項目

- `modules`（部分表現のみ。完成配布モデルでは §7.2 のとおり必須）
- `slots`
- `states`
- `rights_ref`
- `revenue_ref`
- `diagnostics_ref`
- `connections`
- `properties`（Model 直下 Property）

### 7.4 Node 対応

`nodes` の各要素は `node_id`（ID）、`node_index`（非負整数）、任意の `owner_module_id`（Module ID）を持つ。default scene を明示し、その階層内に対象 Node（空 Node・物理 anchor を含む）を含める。Node の親子関係、ローカル TRS または matrix、Mesh は glTF 標準領域から復元する。Module 側に別の Node 所有一覧を正本として保持せず、階層から意味上の Connection を自動生成しない。

---

## 8. SansaVRM_modules

`SansaVRM_modules` はモジュール一覧を保持する。

### 8.1 構造

```json
{
  "modules": [
    {
      "module_id": "module/body",
      "type": "Body",
      "slots": [
        "module/body.slot/head_mount"
      ],
      "properties": [
        {
          "property_id": "prop/body/display_name",
          "key": "display_name",
          "value": {
            "type": "String",
            "data": "Body"
          },
          "property_type": "Metadata",
          "context": "Description"
        }
      ],
      "state_refs": [
        "state/default"
      ]
    }
  ]
}
```

### 8.2 module.type

以下を基本とする。

- Body
- Clothing
- Accessory
- Equipment
- Prop
- Module
- WorldObject
- CompositeRoot
- Custom

### 8.3 glTF_binding

glTF 標準要素との対応を保持する。

- `node_index`
- `mesh_index`
- `material_indices[]`
- `animation_indices[]`

従来の単一 `node_index` / `mesh_index` は Phase 1A の Node 所有・Mesh 参照の正本としない。既存データにおける対応情報は保持できるが、Node 対応表と標準 glTF の参照を優先し、不一致を診断する。Module と Node / Mesh の一対一対応を要求しない。

---

## 9. SansaVRM_slots

`SansaVRM_slots` は接続・装着・状態制御の基盤を保持する。

### 9.1 構造

```json
{
  "slots": [
    {
      "slot_id": "module/body.slot/head_mount",
      "slot_type": "Equipment",
      "owner_module_id": "module/body",
      "target_slot_types": ["Structure", "Equipment"],
      "current_connections": [
        "connection/hat_a_to_head"
      ],
      "connection_rules": {
        "min_connections": 0,
        "max_connections": 1,
        "exclusive": true,
        "replace_mode": "replace",
        "priority": 100
      },
      "constraints": [
        {
          "property_id": "constraint/head_mount/required_tag",
          "key": "required_tag",
          "value": {
            "type": "String",
            "data": "head_item"
          },
          "property_type": "Constraint",
          "context": "Validation"
        }
      ],
      "properties": [
        {
          "property_id": "prop/head_mount/display_name",
          "key": "display_name",
          "value": {
            "type": "String",
            "data": "Head Mount"
          },
          "property_type": "Metadata",
          "context": "Description"
        }
      ]
    }
  ]
}
```

モデル全体の正規接続関係は SansaVRM_model.connections を正本とする。
SansaVRM_slots.current_connections は各 Slot から見た局所参照であり、
接続中の connection_id を保持する。

### 9.2 slot_type

以下を基本とする。

- Structure
- Equipment
- State
- Rights
- Revenue
- Custom
- Physics
- Control
- Sensor
- Actuator
- Compatibility
- SemanticTag
- Morph
- Animation

### 9.3 connection_rules

- `min_connections`
- `max_connections`
- `exclusive`
- `replace_mode`
- `priority`

### 9.4 constraints

`constraints` は Property.constraints と同一仕様を持つ条件定義とする。

---

## 10. SansaVRM_states

`SansaVRM_states` は状態定義を保持する。

### 10.1 構造

```json
{
  "states": [
    {
      "state_id": "state/hat_a",
      "category": "Equipment",
      "conditions": {
        "operator": "AND",
        "expressions": [
          {
            "left": "prop/current_mode",
            "comparator": "eq",
            "right": "hat_a"
          }
        ]
      },
      "actions": [
        {
          "action": "module_enable",
          "module_id": "module/hat_a"
        },
        {
          "action": "slot_bind",
          "slot_id": "module/hat_a.slot/root",
          "target_slot_id": "module/body.slot/head_mount"
        }
      ],
      "priority": 100,
      "enabled": true
    }
  ]
}
```

### 10.2 category

以下を基本とする。

- Expression
- Configuration
- Equipment
- Visibility
- Control
- Physics
- Actuator

### 10.3 conditions

```json
{
  "operator": "AND",
  "expressions": [
    {
      "left": "prop/current_mode",
      "comparator": "eq",
      "right": "default"
    }
  ]
}
```

#### comparator

- `eq`
- `neq`
- `gt`
- `gte`
- `lt`
- `lte`
- `in`
- `not_in`

### 10.4 actions

action は以下を基本とする。

- `module_enable`
- `module_disable`
- `slot_bind`
- `slot_unbind`
- `expression_change`
- `property_override`
- `visibility_change`
- `connection_enable`
- `connection_disable`

### 10.5 action パラメータ

#### module_enable / module_disable

- `module_id`

#### slot_bind / slot_unbind

- `slot_id`
- `target_slot_id`

#### expression_change

- `expression_id`

#### property_override

- `property_id`
- `value`

#### visibility_change

- `target_id`
- `visible`

#### connection_enable / connection_disable

- `connection_id`

---

## 11. SansaVRM_rights

`SansaVRM_rights` は権利情報を保持する。

### 11.1 構造

```json
{
  "rights": [
    {
      "rights_id": "rights/model/main",
      "owner_id": "model/main",
      "normalized": {
        "authors": ["author_a"],
        "license_name": "Custom License",
        "commercial_use_allowed": true,
        "redistribution_allowed": false,
        "modification_allowed": true,
        "attribution_required": true,
        "violent_expression_allowed": true,
        "sexual_expression_allowed": false,
        "political_or_religious_use_allowed": false,
        "prohibited_uses": ["illegal_use"],
        "additional_notes": "sample"
      },
      "source_raw": {
        "format_type": "VRM",
        "raw": {}
      },
      "diagnostics": [
        "unmapped_license_field"
      ]
    }
  ]
}
```

### 11.2 normalized

要件定義の Rights Slot に対応する正規化情報を保持する。copyright / license_url は既存要件の項目であり、任意の文字列として保持できる。技術検証用データは実際の許諾を意味しない。

### 11.3 source_raw

- `format_type`
- `raw`

### 11.4 diagnostics

権利変換上の問題を保持する。

---

## 12. SansaVRM_revenue

`SansaVRM_revenue` は収益分配情報を保持する。

### 12.1 構造

```json
{
  "revenue": [
    {
      "revenue_id": "revenue/model/main",
      "owner_id": "model/main",
      "distribution_rules": [
        {
          "rule_id": "rule/default",
          "policy": "proportional"
        }
      ],
      "stakeholders": [
        {
          "contributor_id": "user_a",
          "contributor_type": "individual",
          "contribution_role": "creator",
          "weight": 1.0,
          "royalty_rate": 0.5,
          "fixed_fee": null,
          "external_account": "acct_001"
        }
      ],
      "logs": []
    }
  ]
}
```

### 12.2 policy

- `proportional`
- `fixed_priority`
- `minimum_guarantee`
- `exclusive`

---

## 13. SansaVRM_compatibility

`SansaVRM_compatibility` は適合条件を保持する。

### 13.1 構造

```json
{
  "compatibility": [
    {
      "compatibility_id": "compat/module/hat_a",
      "owner_id": "module/hat_a",
      "required_slots": ["module/body.slot/head_mount"],
      "forbidden_slots": [],
      "required_tags": ["humanoid"],
      "forbidden_tags": ["static_only"],
      "constraint_rules": [
        {
          "rule_id": "rule/head_mount_required",
          "condition": "required_slots contains module/body.slot/head_mount",
          "result": "ALLOW",
          "severity": "normal"
        }
      ],
      "target_module_types": ["Body"]
    }
  ]
}
```

### 13.2 判定結果

- `ALLOW`
- `CONDITIONAL`
- `DENY`

### 13.3 severity

- `info`
- `normal`
- `warning`
- `critical`

---

## 14. SansaVRM_diagnostics

`SansaVRM_diagnostics` は非正規情報および変換・判定上の問題を保持する。

### 14.1 構造

```json
{
  "diagnostics": [
    {
      "diagnostics_id": "diagnostics/model/main",
      "owner_id": "model/main",
      "items": [
        {
          "type": "non_reversible_conversion",
          "message": "Some VRM metadata was not fully mapped",
          "severity": "warning",
          "source": "VRM"
        }
      ]
    }
  ]
}
```

### 14.2 type

- `non_reversible_conversion`
- `validation_error`
- `rights_warning`
- `structure_error`
- `compatibility_error`
- `runtime_warning`
- `custom`

---

## 15. SansaVRM_extension_layer

`SansaVRM_extension_layer` は外部フォーマット由来情報を保持する。

### 15.1 構造

```json
{
  "extension_layers": [
    {
      "extension_layer_id": "ext/model/main",
      "owner_id": "model/main",
      "format_type": "VRM",
      "extensions": {
        "VRM_meta": {}
      },
      "source_raw": {
        "format_type": "VRM",
        "raw": {}
      },
      "diagnostics": [
        "partial_mapping"
      ]
    }
  ]
}
```

### 15.2 format_type

- `glTF`
- `VRM`
- `URDF`
- `custom`

---

## 16. Property 共通表現

Property は JSON Schema に準拠し、
以下の項目を必須とする：

- property_id
- key
- value
- property_type
- context

これらが欠落する場合は無効なデータとする。

Property は以下の共通構造で表現する。

```json
{
  "property_id": "prop/example",
  "key": "display_name",
  "value": {
    "type": "String",
    "data": "Body"
  },
  "property_type": "Metadata",
  "context": "Description",
  "constraints": {
    "required": true
  },
  "metadata": {
    "description": "display label",
    "unit": null,
    "source": "manual",
    "notes": null
  }
}
```

`property_type` は Property が何の種類の情報かを表す。
`context` は Property をどの処理文脈で解釈するかを表す。

`context` は単一値とする。
複数の処理文脈が必要な場合は Property を分割する。

### 16.1 constraints

constraints は PropertyConstraints に準拠する。

以下を基本とする。

- `required`
- `enum`
- `min`
- `max`
- `min_length`
- `max_length`
- `pattern`

---

## 17. シリアライズ方針

### 17.1 基本方針

- JSON 構造を基本とする
- glTF ルート `extensions` に格納する
- 必要に応じてノード等の局所 `extensions` に補助配置してよい
- ルート拡張を正本とする
- 部分シリアライズを許容する。ただし §2.1 の完成配布 `.svrm` は完全モデルの必須条件を満たす。

### 17.2 部分シリアライズ

以下を許容する。

- states のみ保持
- rights のみ保持
- revenue のみ保持
- diagnostics のみ保持

ただし、部分シリアライズであることが解釈に影響する場合は
diagnostics に記録する。部分データを完全な `.svrm` として扱わない。

---

## 18. バリデーション規則

### 18.1 必須

- `SansaVRM_model.model_id` は必須
- 参照先 ID は存在しなければならない
- `slot_bind` の対象 Slot は実在しなければならない
- `current_connections` は `connections` と整合しなければならない
- Phase 1A の完成配布モデルでは §2.1、4.2、6.4、7.2、7.4 の条件および Geometry / Physics の参照・値の条件を検証する。JSON Schema で表現できない参照・意味条件は Validator で検証する

### 18.2 推奨

- ID は UUID または一貫したパス形式を用いる
- `format_type` は既定値集合を用いる
- severity は既定値集合を用いる

---

## 19. 非可逆変換

変換時に失われる情報は以下に保持する。

- `SansaVRM_diagnostics`
- `SansaVRM_extension_layer.source_raw`
- `SansaVRM_rights.source_raw`

---

## 20. 非スコープ

- glTF 標準仕様全文
- VRM 標準仕様全文
- URDF 標準仕様全文
- Runtime API の詳細
- C ABI の詳細

---

## 21. 将来拡張

- AI 属性保持
- 条件式言語拡張
- 分散状態同期
- 外部ライセンスサービス連携
- マーケットプレイス固有拡張

---


## 22. SansaVRM_geometry

Geometry Container の共通構造は [Geometry Rig Skinning Extension Specification](../30_Data%20Model%20Layer/3001_Geometry%20Rig%20Skinning%20Extension%20Specification.md) に従う。Phase 1A の GLB への対応表は以下とする。

```json
{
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
}
```

- Mesh ID と標準 `meshes` の index、Primitive ID と所属 Mesh の primitive index を対応付ける。`geometry_id` と `mesh_list`、各 Mesh の `mesh_id` / `mesh_index` / `primitive_list`、各 Primitive の `primitive_id` / `primitive_index` / `usage` は必須とする。
- `usage` は Geometry Extension の規定値とする。必要に応じ `material_slot_id` を指定できる。`material_list` は任意の Material ID / index 対応（material_id / material_index）、`texture_list` は任意の Texture ID / index 対応（texture_id / texture_index）とする。
- `material_slot_list` は任意の論理 Material Slot 一覧（material_slot_id、任意の name）とし、Primitive の material_slot_id が指定される場合はこの一覧を参照する。描画材質への関連は標準 Primitive.material から復元し、材質値や標準参照を複製しない。
- 衝突用 Mesh も標準 `meshes` に格納する。専用衝突 Mesh は描画 Node に関連付けない。Collider は Mesh 全体を参照する。一部 Primitive のみを使う場合は別 Mesh として定義する（accessor 等は共有可）。
- 本節は Rig / Skinning や既存 Preservation 要件を廃止しない。

---

## 23. SansaVRM_physics

Physics の論理構造・単位・値の解釈は [Physics Extension Specification](../30_Data%20Model%20Layer/3004_Physics%20Extension%20Specification.md) に従う。

```json
{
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
  ],
  "physics_material_list": []
}
```

上記は説明用の拡張断片であり、実際の SansaXR デモの物理値ではない。

- Body の anchor、所属 Module、Collider 参照は ID。Collider の局所 `transform` は translation / rotation のみで、省略は恒等 pose。
- Collider の `shape_parameters` は shape_type に応じた寸法または mesh_id とする。任意の `material_ref` は Physics Material ID を参照し、描画材質を参照しない。
- Physics Material のフィールドは `physics_material_id`、`friction`、`restitution`。省略時は Physics Extension の規定値を解決する。
- dynamic の mass は有限正値。center_of_mass は 3 要素の数値配列または文字列 `"auto"`、inertia は 6 要素の数値配列または `"auto"`。dynamic はいずれも必須で、null や欠落を自動指定とみなさない。static / kinematic は不要な量を省略でき、保持する場合は非負の mass と明示の重心・慣性を指定する。
- 自動算出処理の実装前に利用するサンプルでは明示値を指定する。Joint / Constraint 等の既存定義は本節によって廃止しない。
- 上記の拡張名は SansaVRM 独自のものであり、Khronos に登録済みの標準拡張を意味しない。
- Phase 1A の Geometry / Physics の型・必須項目・検証規則は [JSONスキーマ仕様](./04_JSONスキーマ仕様.md) に従う。

---

[目次](../../目次.md) > 仕様 > 共通 > glTF拡張仕様
