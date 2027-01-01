[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [詳細設計](07_P1B-02_glb_read_validation_design.md) > 標準glTF検査チェックポイント

# P1B-02-04-B2 標準glTF先行profile検査

- 区分: WORK。2027-01-02、基準 develop [06a4002](https://github.com/mayusaki3/SansaVRM/commit/06a400276c7957d4cde783faf797e013dbd6270b)。
- 承認済み詳細設計 §4〜5、テスト仕様、番号付き138件に従った実装。正式仕様・Schema・既存期待値は変更しない。
- glTF標準検査のPASSは静的オブジェクト向け先行profileのみを表す。拡張一覧・capability・意味・完全画像デコードは別検査。全六段階がPASSになるまでゲートを閉じる。

## モジュール

- resources: BINの宣言範囲・padding、Data URI厳格復号と累積予算、view範囲、画像URI/view排他とMIME/基本signature、原本保持。標準外の埋込表記は未対応として区別。配布入力からファイル/ネットワークを読み込む経路なし。
- references: 元JSONのindex/参照範囲、バージョン、明示stackによるNode階層、matrix/TRS・数値条件。
- accessors: 非sparse SCALAR/VECのcount/stride/offset/component型・範囲、有限値、POSITION bounds、primitive属性型・count・index実値・mode、走査予算。matrix/sparse/skin/animation/morph等は未対応とし、matrixをSCALARとして読み取らない。実際の成分読取り回数を保持。
- materials: 標準PBR factorの基本制約、texture/sampler基本値、通常image fallback。
- library: gltf-json=1.4.1（extras featureのみ）を採用。生JSON・資源・先行profileの検査が成立してからRootを原本JSONでdeserializeしValidate。必須拡張名・index・library Path生成結果との厳密一致かつUnsupportedのみ後段へ引継ぐ。他の診断を保持。未変換のlibrary独自Pathはメッセージに補足する。

## 実装単体ケース

| 番号 | 対象 |
|---|---|
| P1B02-UNIT-012/013 | 必須拡張診断の厳密な分類とInvalid保持 |
| P1B02-B2-UNIT-001 | 実Rootから生成された必須拡張診断を引継ぎ |
| P1B02-B2-UNIT-002 | BIN宣言範囲、View、未解決範囲・padding異常 |
| P1B02-B2-UNIT-003 | Data URI復号予算、MIME、壊れた表記・外部参照、画像signature |
| P1B02-B2-UNIT-004 | 生indexの範囲、型、整数相当浮動表現、階層 |
| P1B02-B2-UNIT-005 | バージョン・変換・参照 |
| P1B02-B2-UNIT-006 | 成分型、stride、値走査、範囲、budget |
| P1B02-B2-UNIT-007 | Primitive mode/count |
| P1B02-B2-UNIT-008 | Material factorとsampler値 |
| P1B02-B2-UNIT-009 | 既存検査108件をRust読取器へ直接接続し原本・段階結果・診断・ゲート確認 |

## 実測

```sh
cargo test --workspace --locked
cargo build -p sansavrm-gltf --example svrm_contract_probe --locked
python tests/validator/p1b02_b2_verify.py target/debug/examples/svrm_contract_probe
```

契約ランナーは正本138件の期待と同条件で検査済みの負例を全照合する。正例20件は現在の4段階（container/JSON/standard/Schema）のPASS・原本と該当資源観測・ゲート閉鎖を二度観測する。全契約のPASSには数えない。

Linux x86_64、Rust/Cargo 1.101.0、Python 3.12.16で実測。

| 対象 | 結果 |
|---|---|
| GLB負例、JSON負例 | 14/14、11/11 PASS |
| glTF負例/未対応 | 48/48 PASS |
| Schema負例 | 8/8 PASS |
| 予算負例 | 7/7 PASS |
| 契約138件の集計 | 88 PASS、50 NOT_RUN、0 FAIL |
| 正例の前段4段階部分検証 | 20/20 PASS（GLB 9、JSON 1、glTF 7、LIMIT 3） |
| Rust Workspace | 192/192 PASS（新規11テストを含む） |
| Rust単体ハーネスの読取関連10ファイル、LLVM行カバレッジ | 1874/2186（85.73%） |
| Rust分岐 | 未計測。単体カバレッジ100%未達 |

カバレッジは `RUSTFLAGS="-C instrument-coverage"` で validator/gltf の lib testを実行し、llvm-profdataで結合した後、llvm-cov reportで対象を抽出した。Rust内で直接接続した108件も含む。テスト自体の専用ファイルtests.rsは集計対象外。モジュール別の不足行: accessors 127、container 0、json 10、library 26、materials 2、mod 36、references 53、report 4、resources 48、svrm_schema 6。これらは工程完了前の追加単体テスト対象。

## 残件

- 拡張一覧とcapability、対応判定への引継ぎ、全操作のプローブ接続、Schema全550件とメタ13件の独立対照。
- 単体行・分岐カバレッジ100%、Windows CI、追加依存のライセンス・セキュリティの確認。
- quaternion単位長の比較許容差は二乗長1に対し1e-4を仮設定した。正式仕様値ではなく、標準比較器と照合して調整要否を確認する。
- 画像完全デコード・全拡張・全数値規則はこのprofileの実証範囲外。未参照BIN等の境界条件、ライブラリ独自診断の元JSON Pointerの補足も後続で独立確認。
- SansaXR実デモ、SansaSurface格納要求は別工程として維持。

---

[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [詳細設計](07_P1B-02_glb_read_validation_design.md) > 標準glTF検査チェックポイント
