# governance old/new comparison plan

## 1. 目的

本ドキュメントは、SansaVRM governance federation 再構成後に実施する old/new comparison の計画を定義する。

本 comparison は、旧構成削除前に、再構成済み model 群と旧構成の関係を整理するために実施する。

---

## 2. 基本方針

old/new comparison は以下を目的とする。

```text
- migration 状態確認
- superseded 状態確認
- unresolved 内容検出
- bridge_active 内容確認
- rollback / recovery path 確認
- deletion authorization 判定補助
```

本 comparison は以下を意味しない。

```text
- specification validated
- semantic coverage verified
- automatic deletion authorized
```

---

## 3. comparison taxonomy

分類：

```text
migrated
superseded
still-active
bridge-active
unresolved
candidate-for-deletion
```

---

## 4. migrated

```text
旧構成内容が新 governance model 群へ移行済み
```

条件：

```text
- 新側 reference exists
- replay path exists
- semantic scope preserved
```

---

## 5. superseded

```text
旧構成内容が新 model により完全上位互換化されている
```

条件：

```text
- canonical source moved
- review path exists
- rollback path exists
```

---

## 6. still-active

```text
旧構成が依然 active source として参照されている
```

still-active は deletion candidate にしてはならない。

---

## 7. bridge-active

```text
migration bridge 中のため、一時的に旧構成依存が残っている状態
```

bridge-active は stable baseline として扱ってはならない。

---

## 8. unresolved

```text
semantic mapping / replayability / migration relation が未整理な状態
```

unresolved は削除禁止。

---

## 9. candidate-for-deletion

以下を満たした場合のみ candidate とする。

```text
- migrated or superseded
- rollback path exists
- replay path exists
- no bridge-active dependency
- no unresolved relation
```

candidate-for-deletion は deletion_authorized を意味しない。

---

## 10. deletion authorization prerequisite

前提条件：

```text
subsystem reviews completed or isolated
semantic coverage verified
attention validation completed
replay validation completed
old/new comparison completed
review approval exists
```

---

## 11. rollback / recovery requirement

削除前に以下が必要。

```text
rollback path
recovery path
replayable comparison record
```

rollback != recovery とする。

---

## 12. comparison report

最小構造：

```json
{
  "schema_version": "0.1-draft",
  "artifact_kind": "governance_old_new_comparison_report",
  "comparison_status": "review_required",
  "migrated_refs": [],
  "bridge_active_refs": [],
  "unresolved_refs": [],
  "candidate_for_deletion_refs": []
}
```

---

## 13. reason codes

```text
still_active_detected
bridge_active_detected
unresolved_relation_detected
rollback_path_missing
replayability_missing
semantic_coverage_not_verified
attention_validation_missing
```

---

## 14. 禁止事項

以下を禁止する。

```text
- bridge-active content を削除すること
- unresolved content を削除すること
- replayability 無しで削除すること
- rollback/recovery path 無しで削除すること
- comparison 前に deletion_authorized と扱うこと
```

---

## 15. 結論

governance old/new comparison plan は、旧構成削除前に migration / superseded / bridge-active / unresolved 状態を整理するための comparison plan である。

これにより、再構成後レビューと stabilization が未完了な状態で旧構成を削除することを防止できる。
