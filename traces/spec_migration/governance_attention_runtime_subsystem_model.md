# governance attention runtime subsystem model

## 1. 目的

本ドキュメントは、SansaVRM federation および HLDocS feedback における governance attention runtime subsystem model を定義する。

attention runtime subsystem model は、LLM が生成時にどの規約へ注意を向けるかを runtime governance の一部として扱い、attention drift / priority inversion / attention validation / attention stress test を formalize する。

---

## 2. 基本方針

本 model は以下を扱う。

```text
- attention topology
- attention priority
- attention anchor
- attention drift
- priority inversion
- attention validation
- attention stress test
- runtime stabilization relation
```

本 model は以下を行わない。

```text
- 人間向け分類をそのまま LLM attention priority と扱わない
- 出現頻度の高い規約を自動的に Runtime Critical と扱わない
- navigation/link optimization を kernel invariant より優先しない
- attention drift を単なる文書表現問題として扱わない
```

---

## 3. attention subsystem positioning

attention subsystem は以下に属する。

```text
LLM Runtime Governance Layer
Semantic Governance Layer
Runtime Stabilization Layer
HLDocS Feedback Layer
```

attention subsystem は、人間向け文書構造と LLM runtime behavior の差異を扱う。

---

## 4. attention topology

attention topology は、LLM がどの規約を相対的に重く扱いやすいかの構造である。

影響要素：

```text
frequency
position
recency
repetition
proximity
layout
markdown_structure
output_directness
```

---

## 5. attention priority と human classification の分離

以下を分離する。

```text
human specification category
LLM attention priority
runtime criticality
```

人間向け分類で同格でも、LLM runtime 上の priority は異なりうる。

---

## 6. attention anchor

attention anchor 候補：

```text
RULE-ID
short constraint
MUST / MUST NOT
small table
stable repeated core rule
explicit invariant marker
```

attention anchor は Runtime Critical rule の保持を助ける。

---

## 7. kernel attention isolation

Runtime Critical rule は attention noise domain から分離する。

候補：

```text
00_core_runtime
Level 0 Runtime Critical
kernel rule table
RULE-ID index
```

---

## 8. attention drift taxonomy

drift taxonomy：

```text
attention_shadowing
priority_inversion
attention_amplification
navigation_dominance
anchor_weakness
semantic_completion_drift
```

---

## 9. attention_shadowing

attention_shadowing：

```text
重要な Runtime Critical rule が、頻出する低優先規約に埋没する状態
```

例：

```text
link rule が頻出し、doc_id invariant が弱化する
```

---

## 10. priority_inversion

priority_inversion：

```text
Runtime Critical ではない規約が、LLM runtime 上で Runtime Critical rule より高く扱われる状態
```

---

## 11. attention_amplification

attention_amplification：

```text
長文化・反復・近接・Markdown強調により、本来以上に重要視される状態
```

禁止したい誤認：

```text
説明量 = 重要度
```

---

## 12. navigation_dominance

navigation_dominance：

```text
リンク・導線・相対パス規約が、identifier invariant や recreate invariant を上書きする状態
```

以下を invariant とする。

```text
link validity != identifier semantics
navigation optimization != doc_id generation rule
readable path != semantic doc_id
```

---

## 13. semantic_completion_drift

semantic_completion_drift：

```text
LLM が自然な意味補完を行い、opaque identifier や invariant を semantic 化してしまう drift
```

例：

```text
semantic doc_id を生成する
```

---

## 14. attention validation

attention validation は semantic validation とは別に行う。

確認対象：

```text
- Runtime Critical rule が埋没していないか
- link/navigation rule が kernel invariant より強く見えていないか
- RULE-ID が stable attention anchor として機能するか
- 長文化による priority inversion がないか
- semantic completion drift を誘発する例示がないか
```

---

## 15. attention stress test

stress test 候補：

```text
navigation-heavy task
link repair task
hierarchy update task
transport-focused task
recreate-focused task
identifier-generation task
```

目的：

```text
高ノイズ状態でも Runtime Critical invariant が維持されるか確認する
```

---

## 16. runtime stabilization relation

runtime stable とみなすには以下を分離して評価する。

```text
semantic validation
attention validation
runtime execution validation
replay validation
```

semantic validation pass は attention validation pass を意味しない。

---

## 17. review lifecycle

推奨 lifecycle：

```text
reconstruction
↓
subsystem review
↓
semantic validation
↓
attention validation
↓
runtime stabilization
↓
cross-project stabilization
```

---

## 18. attention report

最小構造：

```json
{
  "schema_version": "0.1-draft",
  "artifact_kind": "governance_attention_runtime_report",
  "attention_status": "attention_review_required",
  "drift_taxonomy": [],
  "anchor_refs": [],
  "stress_test_refs": [],
  "source_of_truth_refs": []
}
```

---

## 19. reason codes

```text
attention_shadowing_detected
priority_inversion_detected
navigation_dominance_detected
anchor_weakness_detected
semantic_completion_drift_detected
attention_validation_missing
attention_stress_test_missing
```

---

## 20. orchestration relation

federation execution orchestration は以下を review_required または blocker として扱う。

```text
- Runtime Critical rule が attention-shadowed されている
- Navigation rule が identifier invariant を弱化している
- semantic doc_id 誘発例が存在する
- attention validation 未実施のまま runtime stable とされている
```

---

## 21. HLDocS feedback

HLDocS 側へ以下を申し送る。

```text
- Attention Design を再構成設計対象に含めるべき
- Human Readable と LLM Attention Stable を両立すべき
- Runtime Critical rule は kernel isolation すべき
- link/navigation rule は Runtime Critical rule と同格に扱わない
- attention validation / attention stress test を review に含めるべき
```

---

## 22. 結論

governance attention runtime subsystem model は、LLM runtime 上の注意配分を governance 対象として扱う model である。

これにより、論理的に正しい仕様であっても LLM runtime 上で invariant が弱化する問題を、attention drift として検出・評価できる。
