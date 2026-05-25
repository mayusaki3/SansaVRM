# governance subsystem review order confirmation

## 1. 目的

本ドキュメントは、SansaVRM governance federation 再構成後レビューにおける subsystem review order を確認・固定する。

本ドキュメントは、file set completeness review の次段として、構成単位ごとのレビュー順序、入口条件、完了条件、次段への接続を定義する。

---

## 2. 基本方針

subsystem review は、仕様全体を一括で評価するのではなく、runtime kernel を起点として、semantic / attention / policy / distribution / compatibility / replay / recovery / stabilization を順に確認する。

本 review order は以下を重視する。

```text
- kernel invariant を先に確認する
- semantic validation と attention validation を分離する
- policy / restriction / license は distribution より先に確認する
- compatibility / migration は旧構成比較前に確認する
- replay / audit は stabilization 前に確認する
- deletion_authorized は最後まで扱わない
```

---

## 3. review order

確定 review order：

```text
1. runtime kernel governance review
2. semantic governance review
3. attention governance review
4. policy / restriction / license governance review
5. distribution governance review
6. compatibility / migration / dependency governance review
7. replay / audit governance review
8. recovery / emergency governance review
9. stabilization / reconstruction completion review
10. HLDocS feedback review
11. old/new comparison planning
```

---

## 4. review state taxonomy

review state taxonomy：

```text
review_not_started
review_in_progress
review_pass
review_pass_with_notes
review_required
revision_required
review_blocked
```

review_not_started を pass と扱ってはならない。

---

## 5. global entry condition

subsystem review 全体の入口条件：

```text
- governance_model_file_set_index.md exists
- governance_file_set_completeness_review.md exists
- governance_reconstruction_review_plan.md exists
- governance_reconstruction_completion_criteria.md exists
- HLDocS feedback files exist
```

入口条件は specification validated を意味しない。

---

## 6. runtime kernel governance review

入口条件：

```text
- runtime kernel architecture model exists
- runtime execution model exists
- dual-runtime governance model exists
- attention runtime subsystem model exists
```

確認対象：

```text
kernel invariant
kernel hard boundary
runtime subsystem topology
execution graph vs topology graph separation
dual-runtime invariant
```

完了条件：

```text
- kernel invariant が列挙されている
- non-overridable blocker が定義されている
- execution graph と topology graph の混同がない
- dual-runtime validation が review plan に接続されている
```

---

## 7. semantic governance review

入口条件：

```text
- semantic invariant model exists
- semantic vocabulary governance model exists
- semantic authority model exists
- semantic conflict resolution model exists
- semantic drift remediation model exists
```

確認対象：

```text
semantic invariant
canonical vocabulary
semantic authority
semantic conflict taxonomy
semantic drift remediation
```

完了条件：

```text
- silent semantic remap が禁止されている
- projection vocabulary と canonical vocabulary が分離されている
- semantic drift が blocker / remediation 対象になっている
```

---

## 8. attention governance review

入口条件：

```text
- attention runtime subsystem model exists
- dual-runtime governance model exists
- HLDocS attention design feedback exists
```

確認対象：

```text
attention topology
attention drift taxonomy
attention anchor
attention validation
attention stress test
promptability validation
```

完了条件：

```text
- semantic validation pass != attention validation pass が定義されている
- Runtime Critical rule の attention shadowing が review 対象である
- navigation_identifier_conflict が定義されている
- attention stress test が定義されている
```

---

## 9. policy / restriction / license governance review

入口条件：

```text
- policy expression model exists
- policy evaluation model exists
- conditional restriction model exists
- license reconciliation model exists
- VN3 policy roadmap exists
```

確認対象：

```text
policy expression
operation-aware evaluation
conditional restriction
license reconciliation
restriction merge
VN3 / VRM / CC / Booth terms compatibility
```

完了条件：

```text
- unknown != allow が一貫している
- conditional restriction propagation が定義されている
- license semantic mapping が source license と分離されている
- unresolved restriction conflict が blocker 化されている
```

---

## 10. distribution governance review

入口条件：

```text
- distribution authorization model exists
- distribution authorization execution model exists
- operational readiness model exists
- release gating model exists
```

確認対象：

```text
distribution authorization
public/commercial distribution blocker
authorization stabilization
release gate vs readiness separation
```

完了条件：

```text
- public/commercial distribution は replayable authorization を要求する
- unknown authorization != allow が定義されている
- blocker unresolved の場合 distribution 停止になる
- gate pass != readiness/stabilization が定義されている
```

---

## 11. compatibility / migration / dependency governance review

入口条件：

```text
- compatibility matrix governance model exists
- migration bridge lifecycle model exists
- dependency sovereignty model exists
- source-of-truth resolution model exists
- governance plane separation model exists
- governance-package topology model exists
```

確認対象：

```text
compatibility matrix
migration bridge lifecycle
temporary bridge vs stable baseline
dependency sovereignty
source-of-truth resolution
governance topology
```

完了条件：

```text
- temporary bridge != stable baseline が定義されている
- bridge_active 中の old deletion が禁止されている
- source-of-truth と projection が分離されている
- compatibility matrix invalidation が定義されている
```

---

## 12. replay / audit governance review

入口条件：

```text
- replay validator orchestration model exists
- audit escalation model exists
- federation audit model exists
```

確認対象：

```text
replay validator orchestration
audit escalation
audit evidence chain
accepted risk governance
replay validator bypass
```

完了条件：

```text
- replay validator bypass が blocker/anomaly 化されている
- accepted risk が audit / expiration / follow-up を持つ
- replayability missing が production/distribution blocker になる
```

---

## 13. recovery / emergency governance review

入口条件：

```text
- federation recovery model exists
- emergency override lifecycle model exists
- rollback federation model exists
```

確認対象：

```text
rollback vs recovery separation
emergency override lifecycle
non-overridable blocker
override debt
recovery debt
```

完了条件：

```text
- rollback と recovery が分離されている
- non-overridable blocker が override 不可である
- emergency override に expiration / follow-up がある
- recovery source が permanent canonical source ではない
```

---

## 14. stabilization / reconstruction completion review

入口条件：

```text
- federation stabilization model exists
- reconstruction completion criteria exists
- reconstruction review plan exists
- file set completeness review exists
```

確認対象：

```text
stabilization criteria
review_entry_ready
delete authorization
old/new comparison readiness
semantic coverage readiness
```

完了条件：

```text
- topology complete != specification validated が定義されている
- review_entry_ready != deletion_authorized が定義されている
- old/new comparison が deletion 前提条件になっている
```

---

## 15. HLDocS feedback review

入口条件：

```text
- HLDocS governance feedback summary exists
- HLDocS attention design feedback exists
```

確認対象：

```text
runtime governance feedback
attention design feedback
replayability governance feedback
projection != source-of-truth
unknown != allow
Human Readable + LLM Attention Stable
```

完了条件：

```text
- HLDocS へ申し送る項目が分離されている
- SansaVRM 仕様本体と feedback が混同されていない
- Attention Design が明示されている
```

---

## 16. old/new comparison planning

入口条件：

```text
- subsystem reviews が少なくとも review_required 以上で整理されている
- old/new comparison scope が定義されている
- deletion report format が定義されている
```

確認対象：

```text
deleted candidate
migrated
superseded
still-active
unresolved
```

完了条件：

```text
- unresolved content が削除対象から除外されている
- rollback/recovery path が定義されている
- deletion_authorized の前提条件が明確である
```

---

## 17. review result report

最小構造：

```json
{
  "schema_version": "0.1-draft",
  "artifact_kind": "governance_subsystem_review_order_report",
  "review_order_status": "review_required",
  "subsystem_reviews": [],
  "blocker_refs": [],
  "source_of_truth_refs": []
}
```

---

## 18. reason codes

```text
subsystem_review_order_missing
subsystem_entry_condition_missing
subsystem_completion_condition_missing
review_not_started_treated_as_pass
old_new_comparison_planned_before_review
feedback_mixed_with_spec_body
```

---

## 19. 禁止事項

以下を禁止する。

```text
- review_not_started を pass と扱うこと
- subsystem review 前に old/new comparison を削除判定へ進めること
- HLDocS feedback を SansaVRM 仕様評価済み本文として扱うこと
- kernel review 前に stabilization complete と扱うこと
```

---

## 20. 結論

governance subsystem review order confirmation は、SansaVRM governance federation 再構成後レビューを subsystem 単位で安全に進めるための順序確認資料である。

これにより、review entry 後の作業を、kernel → semantic → attention → policy/restriction/license → distribution → compatibility/migration → replay/audit → recovery/emergency → stabilization → HLDocS feedback → old/new comparison の順で進められる。
