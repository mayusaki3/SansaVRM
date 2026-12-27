<!--
HLDocS:LLM-MANAGED
doc_id: doc-20260504-000204Z-SV0E
lang: ja-JP
canonical_title: JSONスキーマ仕様
document_type: spec
canonical_document: true
-->

[目次](../../目次.md) > 仕様 > 共通 > JSONスキーマ仕様

# JSONスキーマ仕様

## 1. 目的

本仕様は、SansaVRM Format の JSON 表現に対する
バリデーション規則を JSON Schema により定義する。

本仕様の目的は以下とする。

- SansaVRM Format の構造妥当性を自動検証可能とする
- 必須項目、型、列挙値、配列構造を機械的に検証可能とする
- [メタモデル仕様](./02_メタモデル仕様.md) および [glTF拡張仕様](./03_glTF拡張仕様.md) の形式仕様を固定する
- Core API、変換処理、Runtime 入出力の前提となるデータ契約を明確化する

---

## 2. 基本方針

- JSON Schema Draft 2020-12 を前提とする
- SansaVRM Format のルート拡張構造を検証対象とする
- glTF 標準構造の全文検証は本仕様の対象外とする
- SansaVRM 固有拡張領域のみを検証対象とする
- 参照整合性のうち、Schema で表現可能な範囲を本仕様で定義する
- 完全な参照存在確認や相互整合の一部は追加バリデータで補完してよい
- 各拡張は独立して検証可能としつつ、全体スキーマでも検証可能とする

---

## 3. 適用範囲

本仕様は以下を対象とする。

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
- Property 共通表現
- conditions / actions / connection_rules / constraints の共通表現

以下は対象外とする。

- glTF 標準 JSON 全体の完全バリデーション
- 外部ファイルの実在確認
- UUID の生成方法
- パス形式 ID の意味論的正当性
- 実行時状態遷移の妥当性
- Core API 呼び出し順序
- Runtime のイベント実行順序

---

## 4. スキーマ構成

本仕様では以下のスキーマ群を定義する。

- ルートスキーマ
- 共通定義スキーマ
- 各拡張個別スキーマ

### 4.1 ルートスキーマ

ルートスキーマは、glTF ルート `extensions` に配置される
SansaVRM 拡張群の妥当性を検証する。

### 4.2 共通定義スキーマ

共通定義スキーマは以下を含む。

- ID
- Property
- diagnostics item
- state condition
- state action
- connection rule
- compatibility rule
- source_raw
- glTF binding

### 4.3 個別スキーマ

個別スキーマは以下ごとに定義する。

- model
- modules
- slots
- states
- rights
- revenue
- compatibility
- diagnostics
- extension layer
- geometry
- physics

---

## 5. スキーマ識別子

本仕様で使用する `$id` は以下を基本とする。

```text
https://sansavrm.local/schema/sansavrm/v1/root.schema.json
https://sansavrm.local/schema/sansavrm/v1/defs.schema.json
https://sansavrm.local/schema/sansavrm/v1/model.schema.json
https://sansavrm.local/schema/sansavrm/v1/modules.schema.json
https://sansavrm.local/schema/sansavrm/v1/slots.schema.json
https://sansavrm.local/schema/sansavrm/v1/states.schema.json
https://sansavrm.local/schema/sansavrm/v1/rights.schema.json
https://sansavrm.local/schema/sansavrm/v1/revenue.schema.json
https://sansavrm.local/schema/sansavrm/v1/compatibility.schema.json
https://sansavrm.local/schema/sansavrm/v1/diagnostics.schema.json
https://sansavrm.local/schema/sansavrm/v1/extension-layer.schema.json
https://sansavrm.local/schema/sansavrm/v1/geometry.schema.json
https://sansavrm.local/schema/sansavrm/v1/physics.schema.json
```

実運用では、上記は配布 URL またはローカル参照 URI に置き換えてよい。Phase 1A の検証環境は上記識別子をローカルに登録し、相対 $ref を解決する。

---

## 6. 共通バリデーション規則

### 6.1 構造検証
<!-- hldocs:sec_id=sec_a8k3m2q1 -->

JSON Schema により、オブジェクト構造および必須項目の存在を検証する。

- 必須項目は各オブジェクトごとに `required` で定義する
- 配列項目は、存在する場合は配列型でなければならない

---

### 6.2 制約検証
<!-- hldocs:sec_id=sec_c6t5v8s3 -->

以下の制約を検証する。

- `additionalProperties` は `false` とする（特に断りがない限り）
- 列挙値は `enum` により制約する

ただし以下は例外とする。

- `extensions`
- `source_raw.raw`
- フォーマット固有拡張保持領域
- 将来拡張を前提とした custom 領域

---

### 6.3 型検証
<!-- hldocs:sec_id=sec_b7n4p9r2 -->

値の型は Schema 定義と一致しなければならない。

- `null` を許容する場合は `type: ["string", "null"]` 等で明示する

---

### 6.4 参照構造検証
<!-- hldocs:sec_id=sec_d5w6x7u4 -->

`$ref` によるスキーマ参照は正しく解決可能でなければならない。

---

### 6.5 文字列規則

文字列値に対して以下を適用する。

- ID や識別子は空文字列を許容しない

---

## 7. 共通定義スキーマ

以下は `defs.schema.json` 相当の共通定義である。

### 7.1 ID

```json
{
  "$defs": {
    "Id": {
      "type": "string",
      "minLength": 1
    }
  }
}
```

### 7.2 StringOrNull

```json
{
  "$defs": {
    "StringOrNull": {
      "type": ["string", "null"]
    }
  }
}
```

### 7.3 NumberOrNull

```json
{
  "$defs": {
    "NumberOrNull": {
      "type": ["number", "null"]
    }
  }
}
```

### 7.4 PropertyConstraints

```json
{
  "$defs": {
    "PropertyConstraints": {
      "type": "object",
      "properties": {
        "required": { "type": "boolean" },
        "enum": {
          "type": "array",
          "items": {}
        },
        "min": { "type": "number" },
        "max": { "type": "number" },
        "min_length": { "type": "integer", "minimum": 0 },
        "max_length": { "type": "integer", "minimum": 0 },
        "pattern": { "type": "string" }
      },
      "additionalProperties": false
    }
  }
}
```

### 7.5 PropertyMetadata

```json
{
  "$defs": {
    "PropertyMetadata": {
      "type": "object",
      "properties": {
        "description": { "$ref": "#/$defs/StringOrNull" },
        "unit": { "$ref": "#/$defs/StringOrNull" },
        "source": { "$ref": "#/$defs/StringOrNull" },
        "notes": { "$ref": "#/$defs/StringOrNull" }
      },
      "required": ["description", "unit", "source", "notes"],
      "additionalProperties": false
    }
  }
}
```

### 7.6 Property

#### 7.6.1 Property 型検証
<!-- hldocs:sec_id=sec_e4y7z6v5 -->

```json
{
  "$defs": {
    "PropertyValue": {
      "oneOf": [
        {
          "type": "object",
          "properties": {
            "type": { "const": "String" },
            "data": { "type": "string" }
          },
          "required": ["type", "data"],
          "additionalProperties": false
        },
        {
          "type": "object",
          "properties": {
            "type": { "const": "Number" },
            "data": { "type": "number" }
          },
          "required": ["type", "data"],
          "additionalProperties": false
        },
        {
          "type": "object",
          "properties": {
            "type": { "const": "Bool" },
            "data": { "type": "boolean" }
          },
          "required": ["type", "data"],
          "additionalProperties": false
        }
      ]
    },
    "Property": {
      "type": "object",
      "properties": {
        "property_id": { "$ref": "#/$defs/Id" },
        "key": { "type": "string", "minLength": 1 },
        "value": { "$ref": "#/$defs/PropertyValue" },
        "property_type": {
          "type": "string",
          "enum": [
            "Metadata",
            "Physics",
            "Geometry",
            "Material",
            "Texture",
            "Rig",
            "Animation",
            "Expression",
            "Control",
            "Sensor",
            "Actuator",
            "Constraint",
            "Compatibility",
            "Rights",
            "Revenue",
            "Custom"
          ]
        },
        "context": {
          "type": "string",
          "enum": [
            "Description",
            "Simulation",
            "Rendering",
            "IO",
            "Validation",
            "Conversion",
            "Execution",
            "Binding",
            "Authoring",
            "Custom"
          ]
        }
      },
      "required": ["property_id", "key", "value", "property_type", "context"],
      "additionalProperties": false
    }
  }
}
```

---

#### 7.6.2 Property 制約検証
<!-- hldocs:sec_id=sec_f3a8b5w6 -->

Property の context は必須項目であり、Property.properties.context.enum に定義された列挙値のいずれかでなければならない。

---

### 7.7 ConnectionRule

```json
{
  "$defs": {
    "ConnectionRule": {
      "type": "object",
      "properties": {
        "min_connections": { "type": "integer", "minimum": 0 },
        "max_connections": { "type": "integer", "minimum": 0 },
        "exclusive": { "type": "boolean" },
        "replace_mode": { "type": "string", "minLength": 1 },
        "priority": { "type": "integer" }
      },
      "required": ["min_connections", "max_connections", "exclusive", "replace_mode", "priority"],
      "additionalProperties": false
    }
  }
}
```

### 7.8 ConditionExpression

```json
{
  "$defs": {
    "ConditionExpression": {
      "type": "object",
      "properties": {
        "left": {},
        "comparator": {
          "type": "string",
          "enum": ["eq", "neq", "gt", "gte", "lt", "lte", "in", "not_in"]
        },
        "right": {}
      },
      "required": ["left", "comparator", "right"],
      "additionalProperties": false
    }
  }
}
```

### 7.9 Conditions

```json
{
  "$defs": {
    "Conditions": {
      "type": "object",
      "properties": {
        "operator": {
          "type": "string",
          "enum": ["AND", "OR", "NOT"]
        },
        "expressions": {
          "type": "array",
          "items": { "$ref": "#/$defs/ConditionExpression" }
        }
      },
      "required": ["operator", "expressions"],
      "additionalProperties": false
    }
  }
}
```

### 7.10 StateAction

```json
{
  "$defs": {
    "StateAction": {
      "type": "object",
      "properties": {
        "action": {
          "type": "string",
          "enum": [
            "module_enable",
            "module_disable",
            "slot_bind",
            "slot_unbind",
            "expression_change",
            "property_override",
            "visibility_change",
            "connection_enable",
            "connection_disable"
          ]
        },
        "module_id": { "$ref": "#/$defs/Id" },
        "slot_id": { "$ref": "#/$defs/Id" },
        "target_slot_id": { "$ref": "#/$defs/Id" },
        "expression_id": { "$ref": "#/$defs/Id" },
        "property_id": { "$ref": "#/$defs/Id" },
        "value": {},
        "target_id": { "$ref": "#/$defs/Id" },
        "visible": { "type": "boolean" },
        "connection_id": { "$ref": "#/$defs/Id" }
      },
      "required": ["action"],
      "additionalProperties": false,
      "allOf": [
        {
          "if": {
            "properties": { "action": { "const": "module_enable" } },
            "required": ["action"]
          },
          "then": { "required": ["module_id"] }
        },
        {
          "if": {
            "properties": { "action": { "const": "module_disable" } },
            "required": ["action"]
          },
          "then": { "required": ["module_id"] }
        },
        {
          "if": {
            "properties": { "action": { "const": "slot_bind" } },
            "required": ["action"]
          },
          "then": { "required": ["slot_id", "target_slot_id"] }
        },
        {
          "if": {
            "properties": { "action": { "const": "slot_unbind" } },
            "required": ["action"]
          },
          "then": { "required": ["slot_id", "target_slot_id"] }
        },
        {
          "if": {
            "properties": { "action": { "const": "expression_change" } },
            "required": ["action"]
          },
          "then": { "required": ["expression_id"] }
        },
        {
          "if": {
            "properties": { "action": { "const": "property_override" } },
            "required": ["action"]
          },
          "then": { "required": ["property_id", "value"] }
        },
        {
          "if": {
            "properties": { "action": { "const": "visibility_change" } },
            "required": ["action"]
          },
          "then": { "required": ["target_id", "visible"] }
        },
        {
          "if": {
            "properties": { "action": { "const": "connection_enable" } },
            "required": ["action"]
          },
          "then": { "required": ["connection_id"] }
        },
        {
          "if": {
            "properties": { "action": { "const": "connection_disable" } },
            "required": ["action"]
          },
          "then": { "required": ["connection_id"] }
        }
      ]
    }
  }
}
```

### 7.11 CompatibilityRule

```json
{
  "$defs": {
    "CompatibilityRule": {
      "type": "object",
      "properties": {
        "rule_id": { "$ref": "#/$defs/Id" },
        "condition": { "type": "string", "minLength": 1 },
        "result": {
          "type": "string",
          "enum": ["ALLOW", "CONDITIONAL", "DENY"]
        },
        "severity": {
          "type": "string",
          "enum": ["info", "normal", "warning", "critical"]
        }
      },
      "required": ["rule_id", "condition", "result", "severity"],
      "additionalProperties": false
    }
  }
}
```

### 7.12 DiagnosticsItem

```json
{
  "$defs": {
    "DiagnosticsItem": {
      "type": "object",
      "properties": {
        "type": {
          "type": "string",
          "enum": [
            "non_reversible_conversion",
            "validation_error",
            "rights_warning",
            "structure_error",
            "compatibility_error",
            "runtime_warning",
            "custom"
          ]
        },
        "message": { "type": "string", "minLength": 1 },
        "severity": {
          "type": "string",
          "enum": ["info", "normal", "warning", "critical"]
        },
        "source": { "type": "string", "minLength": 1 }
      },
      "required": ["type", "message", "severity", "source"],
      "additionalProperties": false
    }
  }
}
```

### 7.13 SourceRaw

```json
{
  "$defs": {
    "SourceRaw": {
      "type": "object",
      "properties": {
        "format_type": {
          "type": "string",
          "enum": ["glTF", "VRM", "URDF", "custom"]
        },
        "raw": {
          "type": "object"
        }
      },
      "required": ["format_type", "raw"],
      "additionalProperties": false
    }
  }
}
```

### 7.14 GlTFBinding

```json
{
  "$defs": {
    "GlTFBinding": {
      "type": "object",
      "properties": {
        "node_index": { "type": "integer", "minimum": 0 },
        "mesh_index": { "type": "integer", "minimum": 0 },
        "material_indices": {
          "type": "array",
          "items": { "type": "integer", "minimum": 0 }
        },
        "animation_indices": {
          "type": "array",
          "items": { "type": "integer", "minimum": 0 }
        }
      },
      "additionalProperties": false
    }
  }
}
```

---

## 8. ルートスキーマ
<!-- hldocs:sec_id=sec_mkpmwikadu86 -->

ルートスキーマは、完成配布モデルの GLB JSON chunk（または同じ完成モデルを表現した編集用 glTF JSON）を対象とする。拡張の断片検査は個別スキーマを使用し、部分データや編集途中の空 Model の検証を完成モデルの合格とみなさない。別形式や別の配布用プロファイルは作らない。

以下は Phase 1A の root.schema.json の定義である。標準 glTF の完全検証や GLB バイナリの検証を代替しない。extensionsUsed / extensionsRequired の集合関係、全拡張の使用実態、各参照は §18.2 および §18.3 で検証する。

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://sansavrm.local/schema/sansavrm/v1/root.schema.json",
  "type": "object",
  "properties": {
    "extensions": {
      "type": "object",
      "properties": {
        "SansaVRM_model": {
          "allOf": [
            {
              "$ref": "model.schema.json"
            },
            {
              "required": [
                "format_version",
                "modules",
                "nodes"
              ],
              "properties": {
                "modules": {
                  "minItems": 1
                }
              }
            }
          ]
        },
        "SansaVRM_modules": {
          "allOf": [
            {
              "$ref": "modules.schema.json"
            },
            {
              "properties": {
                "modules": {
                  "minItems": 1
                }
              }
            }
          ]
        },
        "SansaVRM_slots": {
          "$ref": "slots.schema.json"
        },
        "SansaVRM_states": {
          "$ref": "states.schema.json"
        },
        "SansaVRM_rights": {
          "$ref": "rights.schema.json"
        },
        "SansaVRM_revenue": {
          "$ref": "revenue.schema.json"
        },
        "SansaVRM_compatibility": {
          "$ref": "compatibility.schema.json"
        },
        "SansaVRM_diagnostics": {
          "$ref": "diagnostics.schema.json"
        },
        "SansaVRM_extension_layer": {
          "$ref": "extension-layer.schema.json"
        },
        "SansaVRM_geometry": {
          "$ref": "geometry.schema.json"
        },
        "SansaVRM_physics": {
          "$ref": "physics.schema.json"
        }
      },
      "required": [
        "SansaVRM_model",
        "SansaVRM_modules",
        "SansaVRM_slots"
      ],
      "additionalProperties": true
    },
    "extensionsUsed": {
      "type": "array",
      "items": {
        "type": "string",
        "minLength": 1
      },
      "uniqueItems": true,
      "allOf": [
        {
          "contains": {
            "const": "SansaVRM_model"
          }
        },
        {
          "contains": {
            "const": "SansaVRM_modules"
          }
        },
        {
          "contains": {
            "const": "SansaVRM_slots"
          }
        }
      ]
    },
    "extensionsRequired": {
      "type": "array",
      "items": {
        "type": "string",
        "minLength": 1
      },
      "uniqueItems": true,
      "allOf": [
        {
          "contains": {
            "const": "SansaVRM_model"
          }
        },
        {
          "contains": {
            "const": "SansaVRM_modules"
          }
        },
        {
          "contains": {
            "const": "SansaVRM_slots"
          }
        }
      ]
    },
    "asset": {
      "type": "object",
      "properties": {
        "version": {
          "const": "2.0"
        }
      },
      "required": [
        "version"
      ],
      "additionalProperties": true
    },
    "scene": {
      "type": "integer",
      "minimum": 0
    },
    "scenes": {
      "type": "array",
      "minItems": 1
    },
    "meshes": {
      "type": "array"
    }
  },
  "required": [
    "asset",
    "scene",
    "scenes",
    "extensions",
    "extensionsUsed",
    "extensionsRequired"
  ],
  "additionalProperties": true,
  "allOf": [
    {
      "if": {
        "required": [
          "meshes"
        ],
        "properties": {
          "meshes": {
            "minItems": 1
          }
        }
      },
      "then": {
        "properties": {
          "extensions": {
            "required": [
              "SansaVRM_geometry"
            ]
          }
        }
      }
    },
    {
      "if": {
        "properties": {
          "extensions": {
            "required": [
              "SansaVRM_geometry"
            ]
          }
        }
      },
      "then": {
        "properties": {
          "extensionsUsed": {
            "contains": {
              "const": "SansaVRM_geometry"
            }
          },
          "extensionsRequired": {
            "contains": {
              "const": "SansaVRM_geometry"
            }
          }
        }
      }
    },
    {
      "if": {
        "properties": {
          "extensions": {
            "required": [
              "SansaVRM_physics"
            ]
          }
        }
      },
      "then": {
        "properties": {
          "extensionsUsed": {
            "contains": {
              "const": "SansaVRM_physics"
            }
          },
          "extensionsRequired": {
            "contains": {
              "const": "SansaVRM_physics"
            }
          }
        }
      }
    }
  ]
}
```

---

## 9. model.schema.json
<!-- hldocs:sec_id=sec_jr8qh37w8bp7 -->

個別の Model 拡張スキーマは model_id を必須とする。完成配布モデルは §8 の追加条件により format_version / modules / nodes が必須となり、modules は 1 個以上を指定する。空の Node 対応一覧は、実際に対象 Node が存在しない場合のみ許容する。Node の親子関係・TRS・mesh 等は glTF 標準領域から取得する。

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://sansavrm.local/schema/sansavrm/v1/model.schema.json",
  "type": "object",
  "properties": {
    "model_id": {
      "$ref": "defs.schema.json#/$defs/Id"
    },
    "modules": {
      "type": "array",
      "items": {
        "$ref": "defs.schema.json#/$defs/Id"
      },
      "uniqueItems": true
    },
    "slots": {
      "type": "array",
      "items": {
        "$ref": "defs.schema.json#/$defs/Id"
      },
      "uniqueItems": true
    },
    "states": {
      "type": "array",
      "items": {
        "$ref": "defs.schema.json#/$defs/Id"
      },
      "uniqueItems": true
    },
    "rights_ref": {
      "$ref": "defs.schema.json#/$defs/Id"
    },
    "revenue_ref": {
      "$ref": "defs.schema.json#/$defs/Id"
    },
    "diagnostics_ref": {
      "$ref": "defs.schema.json#/$defs/Id"
    },
    "connections": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "connection_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          },
          "from_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          },
          "to_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          },
          "connection_type": {
            "type": "string",
            "enum": [
              "attach",
              "joint",
              "logical"
            ]
          },
          "enabled": {
            "type": "boolean"
          },
          "conditions": {
            "anyOf": [
              {
                "$ref": "defs.schema.json#/$defs/Conditions"
              },
              {
                "type": "null"
              }
            ]
          }
        },
        "required": [
          "connection_id",
          "from_id",
          "to_id",
          "connection_type",
          "enabled"
        ],
        "additionalProperties": false
      }
    },
    "format_version": {
      "type": "string",
      "const": "1.0"
    },
    "properties": {
      "type": "array",
      "items": {
        "$ref": "defs.schema.json#/$defs/Property"
      }
    },
    "nodes": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "node_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          },
          "node_index": {
            "type": "integer",
            "minimum": 0
          },
          "owner_module_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          }
        },
        "required": [
          "node_id",
          "node_index"
        ],
        "additionalProperties": false
      }
    }
  },
  "required": [
    "model_id"
  ],
  "additionalProperties": false
}
```

---

## 10. modules.schema.json
<!-- hldocs:sec_id=sec_vzlp63cs6ijf -->

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://sansavrm.local/schema/sansavrm/v1/modules.schema.json",
  "type": "object",
  "properties": {
    "modules": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "module_id": { "$ref": "defs.schema.json#/$defs/Id" },
          "type": {
            "type": "string",
            "enum": [
              "Body",
              "Clothing",
              "Accessory",
              "Equipment",
              "Prop",
              "Module",
              "WorldObject",
              "CompositeRoot",
              "Custom"
            ]
          },
          "slots": {
            "type": "array",
            "items": { "$ref": "defs.schema.json#/$defs/Id" }
          },
          "properties": {
            "type": "array",
            "items": { "$ref": "defs.schema.json#/$defs/Property" }
          },
          "state_refs": {
            "type": "array",
            "items": { "$ref": "defs.schema.json#/$defs/Id" }
          },
          "glTF_binding": { "$ref": "defs.schema.json#/$defs/GlTFBinding" }
        },
        "required": ["module_id", "type"],
        "additionalProperties": false
      }
    }
  },
  "required": ["modules"],
  "additionalProperties": false
}
```

---

## 11. slots.schema.json
<!-- hldocs:sec_id=sec_0fpvgz6ijt6v -->

正本は既存 glTF 拡張仕様に従う slot_type / connection_rules とする。旧実ファイルの type / connection_rule は Phase 1A の初版実スキーマ整合時に置き換え、別名を増設しない。Slot がない完成モデルは slots: [] とする。

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://sansavrm.local/schema/sansavrm/v1/slots.schema.json",
  "type": "object",
  "properties": {
    "slots": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "slot_id": { "$ref": "defs.schema.json#/$defs/Id" },
          "slot_type": {
            "type": "string",
            "enum": [
              "Structure",
              "Equipment",
              "State",
              "Rights",
              "Revenue",
              "Physics",
              "Control",
              "Sensor",
              "Actuator",
              "Compatibility",
              "SemanticTag",
              "Morph",
              "Animation",
              "Custom"
            ]
          },
          "owner_module_id": { "$ref": "defs.schema.json#/$defs/Id" },
          "target_slot_types": {
            "type": "array",
            "items": { "type": "string" }
          },
          "current_connections": {
            "type": "array",
            "items": { "$ref": "defs.schema.json#/$defs/Id" }
          },
          "connection_rules": { "$ref": "defs.schema.json#/$defs/ConnectionRule" },
          "constraints": {
            "type": "array",
            "items": { "$ref": "defs.schema.json#/$defs/Property" }
          },
          "properties": {
            "type": "array",
            "items": { "$ref": "defs.schema.json#/$defs/Property" }
          }
        },
        "required": ["slot_id", "slot_type", "owner_module_id"],
        "additionalProperties": false
      }
    }
  },
  "required": ["slots"],
  "additionalProperties": false
}
```

---

## 12. states.schema.json

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://sansavrm.local/schema/sansavrm/v1/states.schema.json",
  "type": "object",
  "properties": {
    "states": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "state_id": { "$ref": "defs.schema.json#/$defs/Id" },
          "category": {
            "type": "string",
            "enum": [
              "Expression",
              "Configuration",
              "Equipment",
              "Visibility",
              "Control",
              "Physics",
              "Actuator"
            ]
          },
          "conditions": { "$ref": "defs.schema.json#/$defs/Conditions" },
          "actions": {
            "type": "array",
            "items": { "$ref": "defs.schema.json#/$defs/StateAction" }
          },
          "priority": { "type": "integer" },
          "enabled": { "type": "boolean" }
        },
        "required": ["state_id", "category", "conditions", "actions", "priority", "enabled"],
        "additionalProperties": false
      }
    }
  },
  "required": ["states"],
  "additionalProperties": false
}
```

---

## 13. rights.schema.json
<!-- hldocs:sec_id=sec_icplvysl7diw -->

既存の glTF 拡張仕様と権利・許諾制御要件に従う。旧実ファイルの rule_id / rule_type / effect 形式は本節の正規化形式に整合させ、Phase 1A の初版実スキーマでは置き換える。copyright / license_url は既存要件の項目を保持可能にするため任意の文字列とする（他の必須項目は維持）。

先行技術検証では必要に応じて既存の additional_notes 等でテストデータであることを明示し、実際の許諾、法的判断、Runtime の利用許可を推定しない。Rights 拡張がないことも許諾を意味しない。VN3 等の追加対応は別タスクとする。

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://sansavrm.local/schema/sansavrm/v1/rights.schema.json",
  "type": "object",
  "properties": {
    "rights": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "rights_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          },
          "owner_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          },
          "normalized": {
            "type": "object",
            "properties": {
              "authors": {
                "type": "array",
                "items": {
                  "type": "string"
                }
              },
              "license_name": {
                "type": "string"
              },
              "commercial_use_allowed": {
                "type": "boolean"
              },
              "redistribution_allowed": {
                "type": "boolean"
              },
              "modification_allowed": {
                "type": "boolean"
              },
              "attribution_required": {
                "type": "boolean"
              },
              "violent_expression_allowed": {
                "type": "boolean"
              },
              "sexual_expression_allowed": {
                "type": "boolean"
              },
              "political_or_religious_use_allowed": {
                "type": "boolean"
              },
              "prohibited_uses": {
                "type": "array",
                "items": {
                  "type": "string"
                }
              },
              "additional_notes": {
                "type": "string"
              },
              "copyright": {
                "type": "string"
              },
              "license_url": {
                "type": "string"
              }
            },
            "required": [
              "authors",
              "license_name",
              "commercial_use_allowed",
              "redistribution_allowed",
              "modification_allowed",
              "attribution_required",
              "violent_expression_allowed",
              "sexual_expression_allowed",
              "political_or_religious_use_allowed",
              "prohibited_uses",
              "additional_notes"
            ],
            "additionalProperties": false
          },
          "source_raw": {
            "$ref": "defs.schema.json#/$defs/SourceRaw"
          },
          "diagnostics": {
            "type": "array",
            "items": {
              "type": "string"
            }
          }
        },
        "required": [
          "rights_id",
          "owner_id",
          "normalized",
          "source_raw",
          "diagnostics"
        ],
        "additionalProperties": false
      }
    }
  },
  "required": [
    "rights"
  ],
  "additionalProperties": false
}
```

---

## 14. revenue.schema.json

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://sansavrm.local/schema/sansavrm/v1/revenue.schema.json",
  "type": "object",
  "properties": {
    "revenue": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "revenue_id": { "$ref": "defs.schema.json#/$defs/Id" },
          "owner_id": { "$ref": "defs.schema.json#/$defs/Id" },
          "distribution_rules": {
            "type": "array",
            "items": {
              "type": "object",
              "properties": {
                "rule_id": { "$ref": "defs.schema.json#/$defs/Id" },
                "policy": {
                  "type": "string",
                  "enum": ["proportional", "fixed_priority", "minimum_guarantee", "exclusive"]
                }
              },
              "required": ["rule_id", "policy"],
              "additionalProperties": false
            }
          },
          "stakeholders": {
            "type": "array",
            "items": {
              "type": "object",
              "properties": {
                "contributor_id": { "$ref": "defs.schema.json#/$defs/Id" },
                "contributor_type": {
                  "type": "string",
                  "enum": ["individual", "organization", "system", "marketplace"]
                },
                "contribution_role": {
                  "type": "string",
                  "enum": ["creator", "modifier", "distributor", "platform", "integrator"]
                },
                "weight": { "type": "number" },
                "royalty_rate": { "type": ["number", "null"] },
                "fixed_fee": { "type": ["number", "null"] },
                "external_account": { "type": ["string", "null"] }
              },
              "required": [
                "contributor_id",
                "contributor_type",
                "contribution_role",
                "weight",
                "royalty_rate",
                "fixed_fee",
                "external_account"
              ],
              "additionalProperties": false
            }
          },
          "logs": {
            "type": "array",
            "items": {}
          }
        },
        "required": ["revenue_id", "owner_id", "distribution_rules", "stakeholders", "logs"],
        "additionalProperties": false
      }
    }
  },
  "required": ["revenue"],
  "additionalProperties": false
}
```

---

## 15. compatibility.schema.json

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://sansavrm.local/schema/sansavrm/v1/compatibility.schema.json",
  "type": "object",
  "properties": {
    "compatibility": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "compatibility_id": { "$ref": "defs.schema.json#/$defs/Id" },
          "owner_id": { "$ref": "defs.schema.json#/$defs/Id" },
          "required_slots": {
            "type": "array",
            "items": { "$ref": "defs.schema.json#/$defs/Id" }
          },
          "forbidden_slots": {
            "type": "array",
            "items": { "$ref": "defs.schema.json#/$defs/Id" }
          },
          "required_tags": {
            "type": "array",
            "items": { "type": "string" }
          },
          "forbidden_tags": {
            "type": "array",
            "items": { "type": "string" }
          },
          "constraint_rules": {
            "type": "array",
            "items": { "$ref": "defs.schema.json#/$defs/CompatibilityRule" }
          },
          "target_module_types": {
            "type": "array",
            "items": { "type": "string" }
          }
        },
        "required": [
          "compatibility_id",
          "owner_id",
          "required_slots",
          "forbidden_slots",
          "required_tags",
          "forbidden_tags",
          "constraint_rules",
          "target_module_types"
        ],
        "additionalProperties": false
      }
    }
  },
  "required": ["compatibility"],
  "additionalProperties": false
}
```

---

## 16. diagnostics.schema.json

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://sansavrm.local/schema/sansavrm/v1/diagnostics.schema.json",
  "type": "object",
  "properties": {
    "diagnostics": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "diagnostics_id": { "$ref": "defs.schema.json#/$defs/Id" },
          "owner_id": { "$ref": "defs.schema.json#/$defs/Id" },
          "items": {
            "type": "array",
            "items": { "$ref": "defs.schema.json#/$defs/DiagnosticsItem" }
          }
        },
        "required": ["diagnostics_id", "owner_id", "items"],
        "additionalProperties": false
      }
    }
  },
  "required": ["diagnostics"],
  "additionalProperties": false
}
```

---

## 17. extension-layer.schema.json

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://sansavrm.local/schema/sansavrm/v1/extension-layer.schema.json",
  "type": "object",
  "properties": {
    "extension_layers": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "extension_layer_id": { "$ref": "defs.schema.json#/$defs/Id" },
          "owner_id": { "$ref": "defs.schema.json#/$defs/Id" },
          "format_type": {
            "type": "string",
            "enum": ["glTF", "VRM", "URDF", "custom"]
          },
          "extensions": {
            "type": "object"
          },
          "source_raw": { "$ref": "defs.schema.json#/$defs/SourceRaw" },
          "diagnostics": {
            "type": "array",
            "items": { "type": "string" }
          }
        },
        "required": ["extension_layer_id", "owner_id", "format_type", "extensions", "source_raw", "diagnostics"],
        "additionalProperties": false
      }
    }
  },
  "required": ["extension_layers"],
  "additionalProperties": false
}
```

---

## 18. バリデーション責務分担

### 18.1 JSON Schema で検証するもの

- 型
- 必須項目
- 列挙値
- オブジェクト構造
- 配列構造
- action ごとの必要引数（既存の後続整合対象）
- diagnostics item の構造
- connection_rules の構造
- source_raw の基本構造

### 18.2 追加バリデータで検証するもの

以下は JSON Schema だけでは完全に検証できないため、
追加バリデータで補完する。

- 参照先 ID の実在確認
- `current_connections` と `connections` の完全一致
- `slot_bind` の対象関係妥当性
- module type と slot_type の意味論的整合
- 条件式 DSL の意味評価
- glTF 標準構造との実インデックス整合
- rights / revenue / compatibility の owner 実在確認
- `property_type` / `context` / `key` の意味論的整合
- MuJoCo 変換時の Property 分類妥当性

---

### 18.3 Phase 1A の検証分担

- 構造検証: GLB の JSON を Draft 2020-12 の root.schema.json で検証する。各個別スキーマは同じ URI のローカル登録により参照解決する。外部ネットワーク取得を前提としない。JSON の number は有限な JSON 数値を前提とし、安全に数値表現へ変換できない値は読込・意味検証でエラーとする。default はスキーマに付与される注釈であり、検証器による値の自動挿入を要求しない。
- GLB / glTF 標準検証: GLB ヘッダ・chunk、バッファ長、外部 URI 依存の有無、glTF 標準構造・変換・参照を確認する。自前の JSON Schema は標準全体の再定義を行わない。
- 共通 Validator: extensionsUsed / extensionsRequired の集合関係、使用される拡張の列挙、完全モデルの必須拡張の存在、未知必須拡張の対応可否、以下の意味・参照条件を検証する。未対応機能を成功扱いしない。

| 検証対象 | 意味・参照条件 |
|---|---|
| Model / Module / Slot | Model.modules と Module 実体の ID 集合が一致すること。既存 ID スコープと Slot・Connection の参照規則を維持する。Model / Module の Property は一意の所有関係を満たすこと。 |
| Node | Node ID と index が重複せず、範囲内で、default scene の対象 Node と対応すること。所有 Module が指定される場合は実在すること。Node 階層の循環・複数親を許容しない。 |
| Geometry | Mesh index と Mesh ID が一対一で、参照対象の Mesh に欠落がないこと。Primitive index は所属 Mesh 内範囲、Primitive ID は Model 内一意。任意の Material / Texture 対応は各標準配列と整合し、Material Slot 参照は実在すること。 |
| Physics | Body / Collider / Physics Material ID の一意性、Body の所属 Module と anchor Node の実在・anchor の非共有、Collider の一意の所属 Body、Mesh / Physics Material 参照を検証する。未使用 Physics Material は可。 |
| 物理値 | quaternion の単位性、anchor 変換の剛体としての解決、有限性と慣性の物理妥当性、auto 適用条件、既定値を共通規則で解決する。 |
| 非凸 Mesh | dynamic / kinematic の非凸衝突形状のエンジン対応は保証せず、Runtime / Adapter 側で診断する。convex_mesh の形状実体の凸性は意味検証。 |
| 権利 | rights_ref / owner_id の実在を確認する。構造妥当性と利用許諾・Runtime 制御は別とする。 |

JSON Schema は ID 付きオブジェクト配列の ID の一意性、配列間参照、行列・固有値判定を単独で保証しない。数値許容差、auto の閉形式、診断コードの詳細は後続の Validator・テスト設計で確定し、Phase 1A では明示値を指定したデータを使用する。先行コンテンツは独立した検証で確認し、全 Core の完成を待つことを要求しない。

---

## 19. 運用方針

Phase 1A の §8〜§11、§13、§23〜§24 の定義は、リポジトリ直下の [schemas/](../../../../schemas/) に同一の JSON 構造として反映する。他の共通拡張の既存文書・実ファイル間の差異はこの工程の対象外とする。構造検証の対象と結果の詳細は [JSONスキーマテスト仕様](../../03_テスト仕様/01_共通/02_JSONスキーマテスト仕様.md) §14 を参照する。


- ルートスキーマをエントリポイントとする
- 共通定義は `defs.schema.json` に集約する
- 個別スキーマは単独テスト可能とする
- バージョン更新時は `$id` のパスにバージョンを反映する
- 下位互換を破る変更はメジャーバージョンアップとする
- Phase 1A は初版 1.0 の仕様・実スキーマの整合工程であり、未完成の実スキーマを別の正式形式として維持しない。既存データ・テストへの影響は調査して整合対象とし、無通知で上書き・削除しない

---

## 20. 非可逆変換

変換時に失われる情報は以下に保持する。

- `SansaVRM_diagnostics`
- `SansaVRM_extension_layer.source_raw`
- `SansaVRM_rights.source_raw`

---

## 21. 非スコープ

- glTF 標準仕様全文
- VRM 標準仕様全文
- URDF 標準仕様全文
- Runtime API の詳細
- C ABI の詳細

---

## 22. 将来拡張

- AI 属性保持
- 条件式言語拡張
- 分散状態同期
- 外部ライセンスサービス連携
- マーケットプレイス固有拡張
- Schema 自動生成とコード生成の連携

---

## 23. geometry.schema.json
<!-- hldocs:sec_id=sec_3epahm6f5ekm -->

[SansaVRM_geometry の格納規則](./03_glTF拡張仕様.md) と [Geometry Rig Skinning Extension Specification](../30_Data%20Model%20Layer/3001_Geometry%20Rig%20Skinning%20Extension%20Specification.md) の Phase 1A 対応表を定義する。material_list と texture_list は論理 ID が必要な場合だけ指定する。material_slot_list は論理 Slot を定義し、Primitive の material_slot_id から参照する。描画材質への関連は標準 Primitive.material から復元し、同じ実体の材質値・参照を再格納しない。

ID は defs の Id とする。標準配列の index は非負整数。実体データの存在・対応の完全性は Validator により確認する。source_raw 等のフォーマット固有情報および Rig / Skinning の詳細は既存仕様として保持し、次工程の対象とする。Phase 1A の対応表に未定義の値を無条件に追加して合格としない。

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://sansavrm.local/schema/sansavrm/v1/geometry.schema.json",
  "type": "object",
  "properties": {
    "geometry_id": {
      "$ref": "defs.schema.json#/$defs/Id"
    },
    "mesh_list": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "mesh_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          },
          "mesh_index": {
            "type": "integer",
            "minimum": 0
          },
          "primitive_list": {
            "type": "array",
            "items": {
              "type": "object",
              "properties": {
                "primitive_id": {
                  "$ref": "defs.schema.json#/$defs/Id"
                },
                "primitive_index": {
                  "type": "integer",
                  "minimum": 0
                },
                "usage": {
                  "enum": [
                    "visual",
                    "collision",
                    "physics",
                    "proxy",
                    "preserve_only"
                  ]
                },
                "material_slot_id": {
                  "$ref": "defs.schema.json#/$defs/Id"
                }
              },
              "required": [
                "primitive_id",
                "primitive_index",
                "usage"
              ],
              "additionalProperties": false
            }
          }
        },
        "required": [
          "mesh_id",
          "mesh_index",
          "primitive_list"
        ],
        "additionalProperties": false
      }
    },
    "material_list": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "material_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          },
          "material_index": {
            "type": "integer",
            "minimum": 0
          }
        },
        "required": [
          "material_id",
          "material_index"
        ],
        "additionalProperties": false
      }
    },
    "texture_list": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "texture_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          },
          "texture_index": {
            "type": "integer",
            "minimum": 0
          }
        },
        "required": [
          "texture_id",
          "texture_index"
        ],
        "additionalProperties": false
      }
    },
    "material_slot_list": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "material_slot_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          },
          "name": {
            "type": "string"
          }
        },
        "required": [
          "material_slot_id"
        ],
        "additionalProperties": false
      }
    }
  },
  "required": [
    "geometry_id",
    "mesh_list"
  ],
  "additionalProperties": false
}
```

---

## 24. physics.schema.json
<!-- hldocs:sec_id=sec_g92wmch96f7u -->

[Physics Extension Specification](../30_Data%20Model%20Layer/3004_Physics%20Extension%20Specification.md) の Phase 1A の専用共通構造を定義する。static / kinematic の mass を保持する場合は非負の数値とし、center_of_mass / inertia は明示値を保持可能とする。auto は先行範囲の動的剛体について解決する指定であり、static / kinematic は不要な値を省略する。dynamic の mass は正。Collider の translation / rotation はそれぞれ省略可能、恒等 pose を既定値として解決する。Collider の scale は持たない。

shape_type ごとに shape_parameters を個別制約し、異なる形状のパラメータ混在や余分な項目を許容しない。Physics Material の値が欠落する場合は共通規定値を解決する。値の自動挿入や算出演算は JSON Schema の責務ではない。

Joint / Constraint / Spring / Runtime 固有項目、heightfield / custom 等は既存の一般 Physics 仕様から削除しないが、初回の Schema は対応確定済みの Phase 1A 基本形状と Body に限定する。既存形式を取り込む際の保存と変換は後続工程とする。

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://sansavrm.local/schema/sansavrm/v1/physics.schema.json",
  "type": "object",
  "properties": {
    "physics_container_id": {
      "$ref": "defs.schema.json#/$defs/Id"
    },
    "name": {
      "type": "string"
    },
    "rigid_body_list": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "rigid_body_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          },
          "module_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          },
          "anchor_node_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          },
          "name": {
            "type": "string"
          },
          "body_type": {
            "enum": [
              "static",
              "dynamic",
              "kinematic"
            ]
          },
          "mass": {
            "type": "number",
            "minimum": 0
          },
          "center_of_mass": {
            "oneOf": [
              {
                "type": "array",
                "items": {
                  "type": "number"
                },
                "minItems": 3,
                "maxItems": 3
              },
              {
                "const": "auto"
              }
            ]
          },
          "inertia": {
            "oneOf": [
              {
                "type": "array",
                "items": {
                  "type": "number"
                },
                "minItems": 6,
                "maxItems": 6
              },
              {
                "const": "auto"
              }
            ]
          },
          "collider_ref_list": {
            "type": "array",
            "items": {
              "$ref": "defs.schema.json#/$defs/Id"
            },
            "uniqueItems": true
          }
        },
        "required": [
          "rigid_body_id",
          "module_id",
          "anchor_node_id",
          "body_type",
          "collider_ref_list"
        ],
        "additionalProperties": false,
        "if": {
          "properties": {
            "body_type": {
              "const": "dynamic"
            }
          },
          "required": [
            "body_type"
          ]
        },
        "then": {
          "required": [
            "mass",
            "center_of_mass",
            "inertia"
          ],
          "properties": {
            "mass": {
              "type": "number",
              "exclusiveMinimum": 0
            }
          }
        },
        "else": {
          "properties": {
            "center_of_mass": {
              "type": "array",
              "items": {
                "type": "number"
              },
              "minItems": 3,
              "maxItems": 3
            },
            "inertia": {
              "type": "array",
              "items": {
                "type": "number"
              },
              "minItems": 6,
              "maxItems": 6
            }
          }
        }
      }
    },
    "collider_list": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "collider_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          },
          "shape_type": {
            "enum": [
              "box",
              "sphere",
              "capsule",
              "cylinder",
              "mesh",
              "convex_mesh"
            ]
          },
          "transform": {
            "type": "object",
            "properties": {
              "translation": {
                "type": "array",
                "items": {
                  "type": "number"
                },
                "minItems": 3,
                "maxItems": 3
              },
              "rotation": {
                "type": "array",
                "items": {
                  "type": "number"
                },
                "minItems": 4,
                "maxItems": 4
              }
            },
            "additionalProperties": false
          },
          "shape_parameters": {
            "type": "object"
          },
          "material_ref": {
            "$ref": "defs.schema.json#/$defs/Id"
          }
        },
        "required": [
          "collider_id",
          "shape_type",
          "shape_parameters"
        ],
        "additionalProperties": false,
        "allOf": [
          {
            "if": {
              "properties": {
                "shape_type": {
                  "const": "box"
                }
              },
              "required": [
                "shape_type"
              ]
            },
            "then": {
              "properties": {
                "shape_parameters": {
                  "type": "object",
                  "properties": {
                    "size": {
                      "type": "array",
                      "items": {
                        "type": "number",
                        "exclusiveMinimum": 0
                      },
                      "minItems": 3,
                      "maxItems": 3
                    }
                  },
                  "required": [
                    "size"
                  ],
                  "additionalProperties": false
                }
              }
            }
          },
          {
            "if": {
              "properties": {
                "shape_type": {
                  "const": "sphere"
                }
              },
              "required": [
                "shape_type"
              ]
            },
            "then": {
              "properties": {
                "shape_parameters": {
                  "type": "object",
                  "properties": {
                    "radius": {
                      "type": "number",
                      "exclusiveMinimum": 0
                    }
                  },
                  "required": [
                    "radius"
                  ],
                  "additionalProperties": false
                }
              }
            }
          },
          {
            "if": {
              "properties": {
                "shape_type": {
                  "const": "capsule"
                }
              },
              "required": [
                "shape_type"
              ]
            },
            "then": {
              "properties": {
                "shape_parameters": {
                  "type": "object",
                  "properties": {
                    "radius": {
                      "type": "number",
                      "exclusiveMinimum": 0
                    },
                    "cylinder_length": {
                      "type": "number",
                      "minimum": 0
                    }
                  },
                  "required": [
                    "radius",
                    "cylinder_length"
                  ],
                  "additionalProperties": false
                }
              }
            }
          },
          {
            "if": {
              "properties": {
                "shape_type": {
                  "const": "cylinder"
                }
              },
              "required": [
                "shape_type"
              ]
            },
            "then": {
              "properties": {
                "shape_parameters": {
                  "type": "object",
                  "properties": {
                    "radius": {
                      "type": "number",
                      "exclusiveMinimum": 0
                    },
                    "height": {
                      "type": "number",
                      "exclusiveMinimum": 0
                    }
                  },
                  "required": [
                    "radius",
                    "height"
                  ],
                  "additionalProperties": false
                }
              }
            }
          },
          {
            "if": {
              "properties": {
                "shape_type": {
                  "const": "mesh"
                }
              },
              "required": [
                "shape_type"
              ]
            },
            "then": {
              "properties": {
                "shape_parameters": {
                  "type": "object",
                  "properties": {
                    "mesh_id": {
                      "$ref": "defs.schema.json#/$defs/Id"
                    }
                  },
                  "required": [
                    "mesh_id"
                  ],
                  "additionalProperties": false
                }
              }
            }
          },
          {
            "if": {
              "properties": {
                "shape_type": {
                  "const": "convex_mesh"
                }
              },
              "required": [
                "shape_type"
              ]
            },
            "then": {
              "properties": {
                "shape_parameters": {
                  "type": "object",
                  "properties": {
                    "mesh_id": {
                      "$ref": "defs.schema.json#/$defs/Id"
                    }
                  },
                  "required": [
                    "mesh_id"
                  ],
                  "additionalProperties": false
                }
              }
            }
          }
        ]
      }
    },
    "physics_material_list": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "physics_material_id": {
            "$ref": "defs.schema.json#/$defs/Id"
          },
          "friction": {
            "type": "number",
            "minimum": 0,
            "default": 0.5
          },
          "restitution": {
            "type": "number",
            "minimum": 0,
            "maximum": 1,
            "default": 0
          }
        },
        "required": [
          "physics_material_id"
        ],
        "additionalProperties": false
      }
    }
  },
  "required": [
    "physics_container_id",
    "rigid_body_list",
    "collider_list"
  ],
  "additionalProperties": false
}
```

---

[目次](../../目次.md) > 仕様 > 共通 > JSONスキーマ仕様
