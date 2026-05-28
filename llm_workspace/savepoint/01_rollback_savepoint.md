# rollback savepoint

## 1. 目的

本ドキュメントは、SansaVRM governance federation 再構成作業を rollback / freeze するための savepoint を記録する。

---

## 2. 現在の状態

現在の作業は以下へ drift している。

```text
reconstruction
↓
runtime governance exploration
↓
attention governance exploration
↓
execution graph exploration
```

これは HLDocS の以下 lifecycle を逸脱し始めている。

```text
1. requirement/spec addition
2. reconstruction
3. reconstruction discovery
```

現在は 2 より 3 が主導状態。

---

## 3. rollback/freeze 方針

現在の再構成を以下として固定する。

```text
reconstruction candidate
```

以下は canonical governance として扱わない。

```text
attention routing graph
single federated governance execution graph
execution graph abstraction
attention edge abstraction
```

これらは以下として扱う。

```text
DISCOVERY
HYPOTHESIS
runtime observation
```

---

## 4. 戻し候補

最初に確認できている governance 再構成系コミット：

```text
db4c7323034ffea8b7756d578de02cb8dd29fbc1
Add governance semantic invariant model
```

戻す候補は、この直前のコミット。

ローカル確認コマンド例：

```bash
git rev-parse db4c7323034ffea8b7756d578de02cb8dd29fbc1^ 
```

注意：

```text
GitHub connector 上では parent SHA を確定取得できていないため、最終的な reset 先はローカルで確認すること。
```

---

## 5. reconstruction freeze

以下を reconstruction freeze 対象とする。

```text
traces/spec_migration/governance_*.md
traces/spec_migration/HLDocS_feedback_*.md
```

新規 abstraction を追加しない。

新しい発見は以下へ分離する。

```text
research/
discovery/
runtime_observation/
```

---

## 6. llm_workspace の扱い

以下は退避対象として保持する。

```text
llm_workspace/savepoint/01_rollback_savepoint.md
llm_workspace/savepoint/02_HLDocS_reconstruction_handoff.md
```

git 本体を戻す場合も、llm_workspace は手元で退避してから戻す。

---

## 7. next step

次段は以下。

```text
1. pure reconstruction 抽出
2. discovery/hypothesis 分離
3. subsystem review
4. discovery review
5. requirement/spec adoption review
```

---

## 8. important invariant

```text
topology complete != specification validated
review_entry_ready != deletion_authorized
feedback != canonical invariant
```

---

## 9. conclusion

現在の状態は reconstruction completion ではなく、exploration-heavy reconstruction candidate である。

そのため、reconstruction freeze 後に discovery review を行い、採用する内容のみ requirement/spec addition として再投入する。
