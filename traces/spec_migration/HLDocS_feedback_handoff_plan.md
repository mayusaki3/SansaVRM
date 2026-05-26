# HLDocS feedback handoff plan

## 1. 目的

本ドキュメントは、SansaVRM governance federation 再構成から得られた HLDocS feedback を、HLDocS 側へ安全に申し送るための handoff plan を定義する。

---

## 2. handoff scope

対象：

```text
- Runtime Critical layer separation
- Attention Design
- Human Readable + LLM Attention Stable
- semantic validation != attention validation
- promptability validation
- replayability governance
- review topology governance
- topology complete != specification validated
- review_entry_ready != deletion_authorized
```

---

## 3. handoff classification

分類：

```text
feedback_candidate
feedback_review_required
feedback_ready_for_handoff
feedback_blocked
```

feedback_ready_for_handoff は HLDocS 側採用を意味しない。

---

## 4. handoff prerequisites

前提条件：

```text
- feedback source file exists
- feedback is separated from SansaVRM canonical specification
- runtime observation and rationale recorded
- no unresolved semantic ambiguity
```

---

## 5. Attention Design feedback

申し送り対象：

```text
- Human classification != LLM attention priority
- Runtime Critical rule should be isolated
- RULE-ID / short constraint / table-first are attention anchors
- explanation volume may distort runtime priority
- navigation-heavy structure may induce semantic doc_id drift
```

---

## 6. dual-runtime governance feedback

申し送り対象：

```text
- Human runtime and LLM runtime should be separated
- Human Readable + LLM Attention Stable should be treated as dual-runtime invariant
- semantic validation != attention validation
- promptability validation should be introduced
```

---

## 7. review topology governance feedback

申し送り対象：

```text
- reconstruction != specification validated
- review_entry_ready != deletion_authorized
- subsystem review should precede destructive cleanup
- old/new comparison should be mandatory before deletion
```

---

## 8. replayability governance feedback

申し送り対象：

```text
- replayability missing should be blocker
- replay validator bypass should be anomaly
- accepted risk should have expiration/follow-up
```

---

## 9. source-of-truth governance feedback

申し送り対象：

```text
projection != source-of-truth
unknown != allow
execution_unknown != pass
```

---

## 10. handoff safety

以下を防止する。

```text
- SansaVRM draft governance を HLDocS canonical spec と誤認すること
- 未評価 feedback を canonical rule 扱いすること
- observation と formal invariant を混同すること
```

---

## 11. handoff report

最小構造：

```json
{
  "schema_version": "0.1-draft",
  "artifact_kind": "HLDocS_feedback_handoff_report",
  "handoff_status": "feedback_review_required",
  "feedback_refs": [],
  "blocked_refs": [],
  "source_of_truth_refs": []
}
```

---

## 12. reason codes

```text
feedback_source_missing
feedback_semantic_ambiguity
feedback_mixed_with_canonical_spec
feedback_not_reviewed
handoff_without_runtime_observation
```

---

## 13. 結論

HLDocS feedback handoff plan は、SansaVRM governance federation 再構成から得られた runtime governance / attention governance / dual-runtime governance feedback を、HLDocS 側へ安全に申し送るための handoff plan である。
