# governance dual-runtime governance model

## 1. 目的

本ドキュメントは、SansaVRM federation および HLDocS feedback における governance dual-runtime governance model を定義する。

dual-runtime governance model は、人間が読むための Human runtime と、LLM が生成・再構成・検証するための LLM runtime を分離し、Human Readable と LLM Attention Stable の両立条件を扱う。

---

## 2. 基本方針

本 model は以下を扱う。

```text
- human runtime
- LLM runtime
- dual-runtime invariant
- attention stability
- semantic stability
- runtime stabilization
- dual-runtime conflict
- cross-project dual-runtime synchronization
```

本 model は以下を行わない。

```text
- Human readable を LLM attention stable と同義扱いしない
- LLM attention stable を human readable と同義扱いしない
- semantic validation pass を attention validation pass と扱わない
- topology complete を runtime stable と扱わない
```

---

## 3. dual-runtime positioning

dual-runtime governance は以下に属する。

```text
LLM Runtime Governance Layer
Human Documentation Governance Layer
Semantic Governance Layer
Runtime Stabilization Layer
HLDocS Feedback Layer
```

---

## 4. runtime taxonomy

runtime taxonomy：

```text
human_runtime
llm_runtime
semantic_runtime
attention_runtime
execution_runtime
review_runtime
```

---

## 5. human_runtime

human_runtime は、人間が仕様を理解・レビュー・運用するための runtime である。

評価観点：

```text
readability
traceability
navigability
reviewability
maintainability
```

---

## 6. llm_runtime

llm_runtime は、LLM が生成・再構成・検証・差分更新を行うための runtime である。

評価観点：

```text
attention stability
invariant retention
rule priority stability
prompt-time retrievability
generation consistency
```

---

## 7. dual-runtime invariant

dual-runtime invariant：

```text
Human Readable + LLM Attention Stable
semantic correctness + attention stability
navigation validity + identifier invariant preservation
readability + opaque identifier preservation
```

---

## 8. dual-runtime conflict taxonomy

conflict taxonomy：

```text
readability_attention_conflict
navigation_identifier_conflict
explanation_priority_conflict
structure_attention_conflict
reviewability_promptability_conflict
```

---

## 9. readability_attention_conflict

readability_attention_conflict：

```text
人間向けに説明量を増やした結果、LLM runtime 上で priority inversion が発生する conflict
```

---

## 10. navigation_identifier_conflict

navigation_identifier_conflict：

```text
リンクや導線の都合により、人間可読な semantic identifier を誘発する conflict
```

以下を invariant とする。

```text
link validity != identifier semantics
readable path != semantic doc_id
```

---

## 11. explanation_priority_conflict

explanation_priority_conflict：

```text
説明量が多い規約が、Runtime Critical 規約より重要に見える conflict
```

これは attention amplification と接続する。

---

## 12. structure_attention_conflict

structure_attention_conflict：

```text
Markdown構造や近接配置により、LLM attention priority が人間向け構造と異なる conflict
```

---

## 13. reviewability_promptability_conflict

reviewability_promptability_conflict：

```text
人間レビューしやすい構成が、LLM prompt-time retrieval に不利になる conflict
```

---

## 14. dual-runtime stabilization criteria

stabilization criteria：

```text
- semantic validation pass
- attention validation pass
- runtime execution validation pass
- replay validation pass
- human readability acceptable
- LLM attention stability acceptable
```

semantic validation pass のみでは dual-runtime stable としない。

---

## 15. dual-runtime validation

validation taxonomy：

```text
human_readability_validation
semantic_validation
attention_validation
promptability_validation
runtime_execution_validation
replay_validation
```

---

## 16. promptability_validation

promptability_validation は、LLM が生成時に必要規約を安定して利用できるかを確認する。

確認例：

```text
- Runtime Critical rule を prompt-time に取得しやすいか
- RULE-ID が参照しやすいか
- Runtime Critical rule が長文説明に埋没していないか
- Navigation rule が invariant rule より優先されていないか
```

---

## 17. dual-runtime review order

推奨順：

```text
1. semantic validation
2. human readability validation
3. attention validation
4. promptability validation
5. runtime execution validation
6. replay validation
7. stabilization validation
```

---

## 18. dual-runtime blocker

blocker taxonomy：

```text
semantic_blocker
attention_blocker
promptability_blocker
readability_blocker
runtime_execution_blocker
replay_blocker
```

not_evaluated を pass と扱ってはならない。

---

## 19. dual-runtime replayability

replayability 条件：

```text
- validation refs recorded
- attention refs recorded
- readability refs recorded
- promptability refs recorded
- blocker refs recorded
- stabilization refs recorded
```

Replay 不可能 dual-runtime validation は stabilization evidence として扱わない。

---

## 20. dual-runtime invalidation

invalidation trigger：

```text
attention drift detected
semantic drift detected
Runtime Critical rule shadowed
promptability degraded
human readability degraded below acceptable threshold
replayability lost
```

invalidated dual-runtime state を stable として扱ってはならない。

---

## 21. cross-project dual-runtime synchronization

対象例：

```text
SansaVRM
HLDocS
SansaVRM Studio AI
distribution pipeline
```

同期対象：

```text
dual-runtime invariant
attention validation policy
promptability validation policy
review lifecycle
blocker taxonomy
```

---

## 22. dual-runtime lifecycle

```text
dual_runtime_pending
dual_runtime_review_required
dual_runtime_validated
dual_runtime_stabilized
dual_runtime_invalidated
dual_runtime_archived
```

---

## 23. dual-runtime report

最小構造：

```json
{
  "schema_version": "0.1-draft",
  "artifact_kind": "governance_dual_runtime_report",
  "dual_runtime_status": "dual_runtime_review_required",
  "validation_refs": [],
  "attention_refs": [],
  "source_of_truth_refs": []
}
```

---

## 24. reason codes

```text
dual_runtime_attention_validation_missing
dual_runtime_promptability_validation_missing
dual_runtime_priority_conflict_detected
dual_runtime_navigation_identifier_conflict
dual_runtime_not_evaluated_treated_as_pass
dual_runtime_invalidated_but_active
```

---

## 25. orchestration relation

federation execution orchestration は以下を review_required または blocker として扱う。

```text
- semantic validation pass onlyで stable 扱いしている
- attention validation 未実施で runtime stable 扱いしている
- promptability validation 未実施で LLM runtime stable 扱いしている
- navigation_identifier_conflict が未解消
```

---

## 26. HLDocS feedback

HLDocS 側へ以下を申し送る。

```text
- Human Readable と LLM Attention Stable を dual-runtime invariant として扱うべき
- semantic validation と attention validation と promptability validation を分離すべき
- 人間向け分類と LLM runtime priority を分離すべき
- Runtime Critical rule は LLM runtime 上で attention stable になるよう設計すべき
```

---

## 27. 結論

governance dual-runtime governance model は、人間向け文書構造と LLM runtime behavior の両方を governance 対象として扱う model である。

これにより、Human Readable でありながら LLM Attention Stable な仕様構成を評価できる。
