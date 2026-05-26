# governance review dependency graph model

## 1. 目的

本ドキュメントは、SansaVRM governance federation 再構成後レビューにおける review dependency graph を定義する。

review dependency graph は、kernel / semantic / attention / policy / distribution / compatibility / replay / recovery / stabilization / old-new comparison の依存関係を明確化する。

---

## 2. 基本方針

review dependency graph は以下を前提とする。

```text
- kernel invariant が上流にある
- semantic validation は attention validation の前提である
- policy / restriction / license review は distribution review の前提である
- compatibility / migration review は old/new comparison の前提である
- replay / audit review は stabilization review の前提である
- deletion authorization は全 review の後段である
```

---

## 3. review dependency graph

標準 graph：

```text
file set completeness
↓
subsystem review order confirmation
↓
runtime kernel review
↓
semantic governance review
↓
attention governance review
↓
policy / restriction / license review
↓
distribution governance review
↓
compatibility / migration / dependency review
↓
replay / audit review
↓
recovery / emergency review
↓
stabilization / reconstruction completion review
↓
HLDocS feedback review
↓
old/new comparison planning
↓
old/new comparison execution
↓
deletion authorization review
```

---

## 4. dependency cascade risk

上流 review が未完了の場合、下流 review へ以下が波及する。

```text
kernel invariant unresolved
↓
semantic invariant unstable
↓
attention priority unstable
↓
policy evaluation unstable
↓
distribution authorization unstable
↓
stabilization invalid
```

---

## 5. kernel dependency

kernel review は以下の前提である。

```text
semantic review
attention review
policy review
distribution review
replay review
stabilization review
```

kernel invariant が未確定の場合、下流 review は provisional 扱いとする。

---

## 6. semantic dependency

semantic review は以下の前提である。

```text
attention validation
policy semantic mapping
license reconciliation
semantic drift remediation
```

semantic drift unresolved の場合、attention validation と stabilization は review_required とする。

---

## 7. attention dependency

attention review は以下の前提である。

```text
promptability validation
LLM runtime stability
HLDocS feedback stabilization
```

attention validation 未実施の場合、dual-runtime stable として扱ってはならない。

---

## 8. policy / distribution dependency

policy / restriction / license review は distribution review の前提である。

以下が未確定の場合、distribution authorization は provisional とする。

```text
unknown != allow
license reconciliation
restriction propagation
operation-aware evaluation
```

---

## 9. compatibility / migration dependency

compatibility / migration review は old/new comparison の前提である。

以下が未確定の場合、旧構成削除不可とする。

```text
temporary bridge state
migration bridge replayability
source-of-truth resolution
compatibility matrix validity
```

---

## 10. replay / audit dependency

replay / audit review は stabilization の前提である。

以下が未確定の場合、runtime stabilization 不可とする。

```text
replay validator orchestration
replay validator bypass detection
audit escalation
accepted risk follow-up
```

---

## 11. recovery / emergency dependency

recovery / emergency review は destructive operation 前提である。

以下が未確定の場合、削除・破壊的再構成を行ってはならない。

```text
rollback vs recovery separation
non-overridable blocker
override expiration / follow-up
recovery source boundary
```

---

## 12. deletion dependency

削除許可は以下を満たした後にのみ検討する。

```text
subsystem review completed or review_required items isolated
semantic coverage verified
old/new comparison completed
replay / recovery path exists
bridge_active content excluded
review approval exists
```

---

## 13. result taxonomy

```text
dependency_ready
dependency_provisional
dependency_review_required
dependency_blocked
dependency_not_evaluated
```

not_evaluated を ready と扱ってはならない。

---

## 14. reason codes

```text
kernel_dependency_unresolved
semantic_dependency_unresolved
attention_dependency_unresolved
policy_distribution_dependency_unresolved
compatibility_migration_dependency_unresolved
replay_audit_dependency_unresolved
recovery_dependency_unresolved
deletion_dependency_unresolved
```

---

## 15. 結論

governance review dependency graph model は、再構成後レビューの順序と依存関係を定義する。

これにより、未評価の上流要素が下流の stabilization や deletion authorization に誤って流入することを防止できる。
