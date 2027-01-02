[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [カバレッジ](15_P1B-02_coverage_checkpoint.md) > 標準glTF境界試験

# P1B-02-04-B6-B 標準glTF境界単体試験

- WORK。基準: [develop 4cd9788](https://github.com/mayusaki3/SansaVRM/commit/4cd9788561094a904ec4dc5c331e30b1853ed1ca)。R05〜R09、[詳細設計07](07_P1B-02_glb_read_validation_design.md)、[テスト設計08](08_P1B-02_glb_read_validation_test_design.md)、[B6-A](15_P1B-02_coverage_checkpoint.md) を参照。
- 未到達数の大きい accessors / references / resources を対象とする。公開読取器と分離した各段階の単体試験で、他段階の成立や完全glTF妥当性を主張しない。資源は実際の解決器を通して構成し、無効な内部状態を直接作って防御分岐を強制到達させない。
- 既存仕様・Schema・製品コード・先行コンテンツ・契約期待値は変更しない。異常系では段階結果・診断code・元JSON Pointer、成功時は必要な解決値・走査数を照合する。未達の不変条件は後続に記録し、除外を先行確定しない。

## 追加テスト仕様（実装前）

| 番号 | 対象・期待 |
|---|---|
| P1B02-B6B-UNIT-001 | accessorの型、非対応型、count、alignment、stride、checked arithmetic、未走査の失敗と範囲境界 |
| P1B02-B6B-UNIT-002 | vertex属性のcomponent/type/normalized、番号付きsemantic、custom、alignmentの適否 |
| P1B02-B6B-UNIT-003 | 静的profile外、primitive構造、属性参照/count/target、POSITION bounds、有限性、modeの診断 |
| P1B02-B6B-UNIT-004 | unsigned index各型、範囲・禁止値・format・target・stride・mode数・予算 |
| P1B02-B6B-UNIT-005 | version形式、最小版、変換長/型/有限性・matrix/TRS、階層の正常境界 |
| P1B02-B6B-UNIT-006 | 配列参照、sparse、morph、材質・texture、skin、animation参照と不正位置 |
| P1B02-B6B-UNIT-007 | integerの整数/浮動小数点・上限、Data URI復号・予算・構文・未対応の区別 |
| P1B02-B6B-UNIT-008 | BINと複数buffer、実データ宣言範囲、bufferViewのoffset/length/stride/target |
| P1B02-B6B-UNIT-009 | 画像の単一ソース、MIME/型、URI・bufferView、signature確認（完全画像復号ではない） |

判定: 上記追加単体と既存workspace・138契約・550 Schema独立対照・原本検査を回帰し、B6-Aと同一固定ソース範囲で行・分岐を再測定する。未達のままB6全体を完了扱いしない。


## 実装・回帰結果（2027-01-02）

上記9件を3ファイルの `#[cfg(test)]` モジュールに追加。Rust/Cargo 1.101.0、LLVM 23.1.8、Linux x86_64。B6-Aと同じ計測コマンド・対象ファイル・補助集計を使用。第1回再測定で未到達だったLINESの要素数1とpbrMetallicRoughness欠落を既存追加試験内に補強し、再実行した。製品実装の固定範囲・既存テストを変更していない。

| 対象 | 結果 |
|---|---:|
| B6-B追加単体 | 9/9 PASS |
| 通常Rust Workspace | 207/207 PASS |
| 検証featureありRust Workspace | 214/214 PASS |
| 実138契約 | 138/138 PASS |
| Schema独立対照・meta | 550/550・13/13 PASS、合否・診断集合差異0、登録外取得要求0 |
| Floor/Cube原本検査 | 26/26 PASS、SVRM-FILE-008 NOT_RUN |

### カバレッジ

| 指標 | B6-A後 | B6-B後 |
|---|---:|---:|
| LLVM公式ファイル行（同一ファイル内テスト含む） | 2925/3206 (91.24%) | 4009/4072 (98.45%) |
| LLVM公式ファイル分岐（同一ファイル内テスト含む） | 378/464 (81.47%) | 452/472 (95.76%) |
| 固定実装範囲の行（補助集計） | 2140/2379 (89.95%) | 2332/2379 (98.02%) |
| 固定実装範囲の分岐結果（補助集計） | 357/438 (81.51%) | 423/438 (96.58%) |

| 対象 | 行・前→後 | 分岐結果・前→後 |
|---|---:|---:|
| accessors | 303/413 → 411/413 | 50/98 → 97/98 |
| references | 230/277 → 277/277 | 44/54 → 53/54 |
| resources | 315/354 → 352/354 | 67/78 → 77/78 |

対象3モジュールの実装範囲で192行・66分岐結果を追加到達。全体で未到達47行・15分岐結果（固定範囲）。LLVMの公式ファイル集計と同一実装範囲の補助集計を混同しない。100%条件は未達。

### 対象3モジュールの残件（不変条件の候補、除外未承認）

| 位置（基準実装行） | 未到達と根拠候補 |
|---|---|
| accessors 34, 155, 181 | componentTypeはaccessor生成前に限定済み。viewはresolve完了・index範囲検査済み。宣言strideは4の倍数、成分sizeは1/2/4、既定strideはsize×componentsのためstride % component_size != 0を成立させる正規入力が見当たらない。 |
| references 110 | serde_json::ValueのJSON numberから取得したf64で非有限値を返さない型の保証を最終確認する。有限f64だがf32変換でoverflowする値は追加試験済み。 |
| resources 210, 392 | canonical base64復号後サイズの再確認、resolve済みviewの再取得。正規入力で不成立となる可能性と依存実装の保証を後続で確認する。 |

上記は不変条件の照合候補であり、除外確定・分母変更・製品コード削除はしない。LLVM branch coverageは全制御フローを表すものではなく、regionや関数等の未到達も別確認する。

## 次工程

B6-Bは追加試験・再計測の個別工程として完了。次はB6-Cとして library・json・materials・extensions・report・contract_probe・固定Schema/differential の未到達経路を分類し、既存仕様に基づく番号付き試験を追加する。その後、残る全防御経路、LLVM公式集計との違いと100%達成条件を照合し、対応困難な箇所の扱いは根拠とともにユーザー確認する。Windows、CI、Khronos比較、後段Model/Physicsは未完了のまま。

---

[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [カバレッジ](15_P1B-02_coverage_checkpoint.md) > 標準glTF境界試験
