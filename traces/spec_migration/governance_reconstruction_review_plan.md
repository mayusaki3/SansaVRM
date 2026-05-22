# governance reconstruction review plan

## 1. 目的

本ドキュメントは、SansaVRM governance federation 再構成後に実施する review plan を定義する。

本 review plan は、再構成により追加された governance model 群について、構成単位ごとに semantic validation / attention validation / runtime stabilization を確認するための計画である。

---

## 2. 基本方針

SansaVRM は、現時点では仕様自体の評価が完了していない。

そのため、再構成後に以下を順に実施する。

```text
1. 構成単位ごとの仕様レビュー
2. semantic validation
3. attention validation
4. runtime execution validation
5. replay validation
6. stabilization 判定
7. 旧構成比較
8. 旧構成削除可否判定
```

---

## 3. review scope

review scope：

```text
semantic governance
attention governance
policy governance
restriction governance
distribution governance
compatibility governance
migration governance
replay governance
audit governance
recovery governance
runtime kernel governance
HLDocS feedback governance
```

---

## 4. review entry condition

review entry condition：

```text
- governance model file set が一覧化されている
- topology が概ね閉じている
- reconstruction completion criteria が存在する
- HLDocS feedback summary が存在する
- attention design feedback が存在する
```

review entry ready は old deletion authorized ではない。

---

## 5. subsystem review order

推奨 review order：

```text
1. runtime kernel governance
2. semantic governance
3. attention governance
4. policy / restriction governance
5. license / distribution governance
6. compatibility / migration governance
7. replay / audit governance
8. recovery / emergency governance
9. stabilization / completion criteria
10. HLDocS feedback
```

---

## 6. runtime kernel governance review

確認対象：

```text
- kernel invariant
- hard boundary
- subsystem topology
- execution graph
- replay subsystem
- observability subsystem
- stabilization subsystem
```

確認観点：

```text
- kernel invariant が十分か
- hard boundary が破れない設計か
- hidden governance debt を検出できるか
- execution graph と topology graph が混同されていないか
```

---

## 7. semantic governance review

確認対象：

```text
- semantic invariant
- semantic vocabulary governance
- semantic authority
- semantic conflict resolution
- semantic drift remediation
```

確認観点：

```text
- semantic drift を検出できるか
- silent semantic remap が禁止されているか
- canonical vocabulary と projection vocabulary が分離されているか
- invariant authority が明確か
```

---

## 8. attention governance review

確認対象：

```text
- attention topology
- attention drift taxonomy
- attention anchor
- attention validation
- attention stress test
```

確認観点：

```text
- Runtime Critical rule が attention-shadowed されないか
- Navigation rule が identifier invariant を弱化しないか
- RULE-ID / short constraint / table-first が attention anchor として機能するか
- semantic doc_id を誘発する例示がないか
```

---

## 9. policy / restriction governance review

確認対象：

```text
- policy expression
- policy evaluation
- conditional restriction
- restriction propagation
- restriction merge
```

確認観点：

```text
- unknown != allow が一貫しているか
- operation-aware evaluation が可能か
- conditional restriction が propagation 可能か
- unresolved restriction conflict が distribution blocker になるか
```

---

## 10. license / distribution governance review

確認対象：

```text
- license reconciliation
- license compatibility matrix
- distribution authorization
- distribution authorization execution
- rights inheritance
- provenance snapshot
```

確認観点：

```text
- VN3 / VRM / CC / Booth terms / custom license 混在を扱えるか
- unknown_license が allow にならないか
- public/commercial distribution が replayable authorization を要求するか
- rights holder conflict が non-overridable blocker になるか
```

---

## 11. compatibility / migration governance review

確認対象：

```text
- compatibility matrix governance
- dependency sovereignty
- migration bridge lifecycle
- rollback bridge
- policy/license/restriction bridge
```

確認観点：

```text
- temporary bridge と stable baseline が分離されているか
- bridge_active 中に old deletion authorized にならないか
- compatibility matrix invalidation が可能か
- migration bridge が replayable か
```

---

## 12. replay / audit governance review

確認対象：

```text
- replay validator orchestration
- audit escalation
- federation audit
- audit authority
- audit debt
```

確認観点：

```text
- replay validator bypass を検出できるか
- audit escalation が blocker 化できるか
- accepted risk が audit / expiration / follow-up を持つか
- replayability missing が production/distribution blocker になるか
```

---

## 13. recovery / emergency governance review

確認対象：

```text
- federation recovery
- emergency override lifecycle
- rollback federation
- recovery debt
- override debt
```

確認観点：

```text
- rollback と recovery が分離されているか
- non-overridable blocker が override されないか
- emergency override に expiration / follow-up があるか
- recovery source が permanent canonical source にならないか
```

---

## 14. stabilization / completion review

確認対象：

```text
- federation stabilization
- reconstruction completion criteria
- review_entry_ready
- old_structure_deletion_authorized
```

確認観点：

```text
- gate pass と stabilization complete が分離されているか
- review_entry_ready と deletion_authorized が分離されているか
- semantic coverage が確認可能か
- old/new comparison plan が存在するか
```

---

## 15. HLDocS feedback review

確認対象：

```text
- HLDocS governance feedback summary
- HLDocS attention design feedback
```

確認観点：

```text
- HLDocS 側へ還元すべき内容が明確か
- Runtime Critical layer / Attention Design / replayability governance が含まれているか
- Human Readable + LLM Attention Stable が反映されているか
```

---

## 16. validation taxonomy

validation taxonomy：

```text
semantic_validation
attention_validation
runtime_execution_validation
replay_validation
stabilization_validation
coverage_validation
```

---

## 17. review result taxonomy

review result taxonomy：

```text
pass
pass_with_notes
review_required
revision_required
blocked
not_evaluated
```

not_evaluated を pass と扱ってはならない。

---

## 18. review report

最小構造：

```json
{
  "schema_version": "0.1-draft",
  "artifact_kind": "governance_reconstruction_review_report",
  "review_scope": "attention_governance",
  "review_status": "review_required",
  "validation_refs": [],
  "blocker_refs": [],
  "source_of_truth_refs": []
}
```

---

## 19. reason codes

```text
review_scope_not_evaluated
semantic_validation_missing
attention_validation_missing
runtime_execution_validation_missing
replay_validation_missing
stabilization_validation_missing
old_new_comparison_missing
```

---

## 20. 禁止事項

以下を禁止する。

```text
- not_evaluated を pass と扱うこと
- review_entry_ready を deletion_authorized と扱うこと
- semantic validation pass を attention validation pass と扱うこと
- topology complete を specification validated と扱うこと
- new files generated を reconstruction complete と扱うこと
```

---

## 21. HLDocS feedback

HLDocS 側へ以下を申し送る。

```text
- 再構成後レビューは subsystem 単位で行うべき
- semantic validation と attention validation を分離すべき
- topology complete と specification validated を分離すべき
- review_entry_ready と deletion_authorized を分離すべき
```

---

## 22. 結論

governance reconstruction review plan は、SansaVRM governance federation 再構成後の仕様評価を安全に進めるための review plan である。

これにより、再構成後に構成単位ごとに仕様を確認し、semantic / attention / runtime / replay / stabilization を段階的に評価できる。
