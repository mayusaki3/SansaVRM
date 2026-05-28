# HLDocS reconstruction governance handoff

## 1. 目的

本ドキュメントは、SansaVRM governance federation 再構成で発生した問題と、その対策を HLDocS 側へ申し送る。

---

## 2. 問題

再構成中に以下が発生した。

```text
reconstruction
↓
new abstraction discovery
↓
runtime governance exploration
↓
exploration recursion
```

その結果：

```text
reconstruction target itself changed continuously
```

つまり：

```text
moving target problem
```

が発生。

---

## 3. 原因

主原因：

```text
reconstruction
```

と：

```text
discovery/research
```

が分離されていなかった。

さらに：

```text
DISCOVERY
HYPOTHESIS
FORMALIZED
CANONICALIZED
```

の lifecycle が無かった。

---

## 4. HLDocS への推奨

再構成 lifecycle を以下へ分離推奨。

```text
1. requirement/spec addition
2. reconstruction
3. reconstruction discovery
4. discovery review
5. canonical adoption
```

---

## 5. reconstruction rule

reconstruction は以下のみ許可。

```text
structure improvement
explanation order change
traceability-preserving merge
navigation cleanup
```

以下は禁止。

```text
new abstraction introduction
new runtime model introduction
new invariant formalization
```

これらは requirement/spec addition lifecycle へ戻す。

---

## 6. discovery rule

reconstruction 中の新発見は以下へ分離。

```text
DISCOVERY
HYPOTHESIS
runtime observation
```

reconstruction 本体へ直接混入しない。

---

## 7. required taxonomy

推奨 taxonomy：

```text
HYPOTHESIS
OBSERVED
REPRODUCED
FORMALIZED
CANONICALIZED
REJECTED
```

---

## 8. required separation

以下を分離推奨。

```text
WORK
DISCOVERY
HYPOTHESIS
FORMALIZED
```

特に：

```text
作業報告
```

と：

```text
runtime observation
```

を混ぜない。

---

## 9. attention governance finding

重要 observation：

```text
Human Readable
!=
LLM Attention Stable
```

さらに：

```text
semantic validation
!=
attention validation
```

の可能性が高い。

ただし現時点では canonical invariant ではなく、runtime observation / discovery として扱う。

---

## 10. promptability finding

重要 observation：

```text
prompt-time retrieval stability
```

が runtime behavior に強く影響する可能性。

ただし現時点では discovery/hypothesis 扱い。

---

## 11. exploration freeze

再構成フェーズでは以下を推奨。

```text
exploration freeze
```

subsystem review 開始後は、新 abstraction 導入を制限する。

---

## 12. conclusion

SansaVRM governance federation 再構成では、reconstruction と discovery/research が混線し、exploration recursion が発生した。

HLDocS 側では、reconstruction lifecycle と discovery lifecycle を明確に分離することを推奨する。
