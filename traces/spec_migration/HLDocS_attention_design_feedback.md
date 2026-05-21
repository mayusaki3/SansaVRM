# HLDocS attention design feedback

## 1. 目的

本ドキュメントは、HLDocS 再構成時に考慮すべき LLM Attention Design の申し送り事項を、SansaVRM governance federation 側の feedback として記録する。

HLDocS の再構成では、人間向けの仕様整理だけでなく、LLM が生成時にどの規約へ注意を向けるかを設計対象として扱う必要がある。

---

## 2. 重要認識

HLDocS develop 系統では、参照リンク規約・階層リンク規約・導線規約などが増加した結果、LLM がリンク整合性へ過剰に注意を向け、doc_id 生成規約や invariant 規約などの Runtime Critical な規約を弱化する傾向がある。

これは仕様不足ではなく、LLM の attention distribution の問題である可能性が高い。

---

## 3. Human classification と LLM attention priority の分離

人間向けの仕様カテゴリと、LLM が生成時に注視する priority は一致しない。

LLM は以下に影響されやすい。

```text
- 出現頻度
- 出現位置
- 直近性
- 繰り返し回数
- 出力との直接関連
- 隣接規約
- Markdown構造との結びつき
```

そのため、リンク規約のように頻出しやすい規約は、doc_id invariant のような Runtime Critical 規約より attention を集めやすい。

---

## 4. Attention drift

注意すべき drift chain：

```text
リンク規約が頻出する
↓
リンク成立性へ attention が集中する
↓
人間可読IDが望ましいという誤推論が起きる
↓
semantic doc_id を生成する
↓
doc_id opaque invariant が破られる
```

これは semantic drift の一種として扱うべきである。

---

## 5. Runtime Critical layer

HLDocS 再構成では Runtime Critical 規約を独立 layer として扱うことを推奨する。

推奨階層：

```text
Level 0 : Runtime Critical
Level 1 : Structure / Generation
Level 2 : Navigation / Links
Level 3 : Operational / Supplemental
```

---

## 6. Level 0 candidates

Level 0 には以下を含める。

```text
- doc_id
- document_type
- invariant
- hierarchy
- structure token
- recreate invariant
- transport encoding
```

これらはリンク規約や導線規約より上位に扱う。

---

## 7. Rule encoding recommendation

Runtime Critical 規約は以下の形式が望ましい。

```text
- 短文化
- 表形式
- RULE-ID 化
- 再掲許可
- 例示明確化
- 意味論より制約重視
```

例：

```text
RULE-DOCID-001
 doc_id MUST be opaque.
 Semantic words are prohibited.
```

---

## 8. Link governance priority

参照リンク規約・相対パス規約・README導線規約は重要だが、Runtime Critical 規約より優先してはならない。

特に以下を分離する。

```text
link validity != identifier semantics
navigation optimization != doc_id generation rule
readable path != semantic doc_id
```

---

## 9. Prohibited reconstruction patterns

以下を避ける。

```text
- Runtime Critical 規約の長文化
- doc_id 規約の局所埋没
- リンク規約の過剰反復
- Navigation 規約を Runtime Critical と同格に扱うこと
- 説明量 = 重要度 になる構成
- semantic doc_id を誘発する例示
```

---

## 10. Attention validation

HLDocS 再構成後レビューでは、semantic validation とは別に attention validation を行うことを推奨する。

確認例：

```text
- Runtime Critical 規約が文書構造上埋没していないか
- リンク規約が doc_id invariant より強く見えていないか
- RULE-ID が stable attention anchor として機能しているか
- 長文化により priority inversion が起きていないか
- semantic doc_id を誘発する例示がないか
```

---

## 11. Attention stress test

再構成後、以下のような stress test を検討する。

```text
- navigation-heavy input でも opaque doc_id を維持できるか
- link repair task でも doc_id invariant を維持できるか
- hierarchy update task でも recreate invariant を維持できるか
- transport-focused task でも structure invariant を維持できるか
```

---

## 12. SansaVRM governance への取り込み

本 feedback は、SansaVRM governance 側では以下へ接続する。

```text
- governance_runtime_kernel_architecture_model
- governance_semantic_drift_remediation_model
- governance_reconstruction_completion_criteria
- governance_federation_stabilization_model
```

特に以下を kernel invariant に近い観点として扱う。

```text
- Runtime Critical rules must not be attention-shadowed
- Navigation rules must not weaken identifier invariants
- Human readable structure must not override LLM runtime stability
```

---

## 13. HLDocS feedback

HLDocS 側へ以下を申し送る。

```text
- Human Readable と LLM Attention Stable を両立する構成が必要
- Runtime Critical 規約群を独立 layer 化すべき
- link/navigation 規約は Runtime Critical と分離すべき
- RULE-ID / short constraint / table-first encoding を導入すべき
- attention validation / attention stress test をレビュー項目に含めるべき
```

---

## 14. 結論

HLDocS 再構成では、仕様の論理構造だけでなく、LLM が生成時にどの規約へ注意を向けるかを設計対象として扱う必要がある。

この観点は、SansaVRM governance federation の runtime kernel / semantic drift / stabilization model とも整合する。
