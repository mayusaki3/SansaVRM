# governance reconstruction completion criteria

## 1. 目的

本ドキュメントは、SansaVRM governance federation 再構成における完了判定条件を定義する。

再構成完了は、新 governance model 群を追加した時点ではなく、旧構成との比較調査、semantic coverage 確認、migration bridge 状態確認、旧構成削除可否判定を経て成立する。

---

## 2. 基本方針

再構成完了は以下を満たした時点で成立する。

```text
- new governance topology が成立している
- old governance content が coverage 済みである
- semantic regression がない
- migration bridge が replayable である
- review blocker が解消済みである
- old structure deletion が許可されている
```

---

## 3. 再構成完了ではない状態

以下は再構成完了ではない。

```text
- 新ファイルを追加しただけ
- 旧構成との差分比較が未実施
- 旧構成の semantic coverage が未確認
- temporary bridge が active のまま
- invalidated / superseded 判定が未実施
- 旧構成削除可否が未判定
```

---

## 4. completion criteria taxonomy

completion criteria：

```text
topology_complete
semantic_coverage_verified
replayability_verified
stabilization_verified
old_structure_comparison_completed
old_structure_deletion_authorized
review_entry_ready
```

---

## 5. topology_complete

topology_complete 条件：

```text
- semantic topology exists
- authority topology exists
- dependency topology exists
- policy topology exists
- restriction topology exists
- distribution topology exists
- replay topology exists
- recovery topology exists
```

---

## 6. semantic_coverage_verified

semantic coverage 確認対象：

```text
- rights / provenance governance
- policy / restriction governance
- distribution authorization governance
- compatibility / migration governance
- replay / audit / recovery governance
- HLDocS feedback governance
```

旧構成に存在した semantic が新構成に未反映の場合、completion blocker とする。

---

## 7. replayability_verified

replayability_verified 条件：

```text
- source evidence refs exist
- topology refs exist
- migration bridge refs exist
- replay validator refs exist
- review/audit refs exist where applicable
```

Replay 不可能な再構成は完了扱いしない。

---

## 8. stabilization_verified

stabilization_verified 条件：

```text
- freeze-valid
- replayable
- audit-clean
- semantic-drift-free
- dependency-stable
- bridge-reconciled
- cross-project synchronized
```

stabilization 未完了の場合、review_entry_ready に進めても deletion_authorized には進めない。

---

## 9. old_structure_comparison_completed

旧構成比較では以下を確認する。

```text
- deleted candidate content
- migrated content
- superseded content
- still-active content
- unresolved content
```

unresolved content がある場合、旧削除不可。

---

## 10. old_structure_deletion_authorized

旧構成削除許可条件：

```text
- comparison completed
- semantic coverage verified
- no unresolved blocker
- rollback/recovery path exists
- deletion scope frozen
- review approval exists
```

削除許可前に旧構成を削除してはならない。

---

## 11. review_entry_ready

review_entry_ready 条件：

```text
- new governance file set listed
- completion criteria listed
- known review points listed
- HLDocS feedback summary exists
- old/new comparison plan exists
```

review_entry_ready は deletion_authorized ではない。

---

## 12. 再構成対象と再構成後が分離できない場合

再構成対象と再構成後が明確に分離できない場合、以下の手順を取る。

```text
1. new governance topology を並行作成する
2. old governance semantic を source evidence として保持する
3. migration bridge を作成する
4. semantic coverage を比較する
5. old structure を superseded / still-active / unresolved に分類する
6. unresolved が解消されるまで削除しない
```

---

## 13. temporary bridge handling

temporary bridge は以下の lifecycle で管理する。

```text
bridge_active
bridge_reconciled
bridge_frozen
bridge_invalidated
bridge_archived
```

bridge_active のまま old deletion authorized としてはならない。

---

## 14. deletion report

旧削除時には deletion report を作成する。

最小構造：

```json
{
  "schema_version": "0.1-draft",
  "artifact_kind": "governance_reconstruction_deletion_report",
  "deletion_status": "review_required",
  "deleted_candidates": [],
  "superseded_refs": [],
  "coverage_refs": [],
  "rollback_refs": []
}
```

---

## 15. reason codes

```text
reconstruction_topology_incomplete
semantic_coverage_missing
old_structure_comparison_missing
temporary_bridge_still_active
old_deletion_without_authorization
unresolved_old_content_exists
reconstruction_replayability_missing
```

---

## 16. HLDocS feedback

HLDocS 側へ以下をフィードバック候補とする。

```text
- 再構成完了は生成完了ではなく、比較調査と削除許可を含めるべき
- 再構成対象と再構成後が分離できない場合、migration bridge を formal artifact 化すべき
- deletion_authorized と review_entry_ready を分離すべき
- temporary bridge active 中は旧構成削除不可とすべき
```

---

## 17. 結論

governance reconstruction completion criteria は、SansaVRM governance federation 再構成の完了条件を定義する。

これにより、再構成後レビュー、旧構成比較、旧削除を安全に進めることができる。
