[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [詳細設計](07_P1B-02_glb_read_validation_design.md) > カバレッジ

# P1B-02-04-B6-A カバレッジ基準計測・第1次追加単体試験

- 区分: WORK。基準 develop [93f9a07](https://github.com/mayusaki3/SansaVRM/commit/93f9a07679bd2f1543ebad78106ae6b8bff29e39)。
- 承認済み条件は行・分岐100%。対象は P1B-02 で作成・変更した読取・固定Schemaコードと検証補助。依存ライブラリ、テスト自身、既存無変更の別機能を対象外とする。通常ビルドおよび検証featureの境界を維持し、実測・追加試験・再測定を段階化。
- RustはLLVM行・region・function・branchを区別する。branch計測は現在のRustで試験的なため、計測専用ビルドに限って `RUSTC_BOOTSTRAP=1` と `-C instrument-coverage -Z coverage-options=branch` を使用。製品の設定は変更しない。単体libバイナリ実行とCLI結合実行を分離する。CLIの結果を単体テスト率に混入しない。
- Python補助はcoverage.py 7.18.0で実行文・分岐を個別計測。外部プローブの通信・異常結果を単体試験で差し替える場合はその区分を記録。実ライブラリによる既存550件対照・138契約は別途回帰する。
- 第一段階は基準計測、原本取得API・読取予算・検証補助の未到達経路を対象とする。残る標準glTFの境界・防御経路は次の追加試験群として計画する。製品コードをカバレッジ値だけのために変更しない。

## 第1次追加テスト仕様

| 番号 | 対象・期待 |
|---|---|
| P1B02-B6-UNIT-001 | 実Floorの原本取得、buffer範囲・BIN、走査数、範囲外参照と資源不成立時のNone |
| P1B02-B6-UNIT-002 | 無効な読取予算は内部ERROR、Schema診断予算超過でtruncated、ゲート閉 |
| P1B02-B6-UNIT-003 | メタデータ正常/循環/親重複/拡張異常、Schema初期化成功・失敗の実観測 |
| P1B02-B6-UNIT-004 | 集約・診断数上限・引渡し・異常注入の実観測および未接続・異常入力拒否 |
| P1B02-B6-UNIT-005 | 固定Schema local fragmentと複合診断の実観測、無効fragment拒否 |
| P1B02-B6-HAR-001 | Python実診断の複合・required平坦化、異常な診断形式・結果型拒否 |
| P1B02-B6-HAR-002 | 小規模既存データの論理単体試験：実Python検証と独立プローブ応答の照合・不一致出力 |
| P1B02-B6-HAR-003 | レジストリ不足・元ランナーERROR・fixture逸脱・プローブ起動異常を成功としない |
| P1B02-B6-HAR-004 | CLI引数・正常/異常終了・実行入口 |

## 実測環境・計測手順（2027-01-02）

Linux x86_64、Rust/Cargo 1.101.0、LLVM 23.1.8（同toolchainのllvm-cov/llvm-profdata）、Python 3.12.16、coverage.py 7.18.0。追加テスト5件（Rust、うち通常feature 2件）と4件（Python）を実装・実行した。製品コード・Schema・既存ケース・仕様を変更していない。

Rustの計測は独立したtargetとprofile出力先を使う。以下のコマンドは計測時の手順（環境のパスは適宜指定）。

```sh
export RUSTC_BOOTSTRAP=1
export RUSTFLAGS="-C instrument-coverage -Z coverage-options=branch"
export CARGO_TARGET_DIR=/path/to/coverage-target
cargo test -p sansavrm-gltf -p sansavrm-validator --lib --features sansavrm-gltf/contract-probe --locked --no-run --message-format=json > objects.jsonl
# compiler-artifact, profile.test=true, target.name=sansavrm_gltf/sansavrm_validator の executable 2本を抽出
# LLVM_PROFILE_FILE=/path/to/unit/%p-%m.profraw を設定して両バイナリを直接実行
llvm-profdata merge -sparse /path/to/unit/*.profraw -o unit.profdata
# filenames は gltf/src/svrm/{...}.rs と validator/src/svrm_schema.rs, svrm_schema/differential.rs
# 独立の tests.rs は除外
llvm-cov report "$BIN1" -object "$BIN2" -instr-profile=unit.profdata <files>
llvm-cov show "$BIN1" -object "$BIN2" -instr-profile=unit.profdata -show-branches=count -show-line-counts-or-regions <files>
llvm-cov export "$BIN1" -object "$BIN2" -instr-profile=unit.profdata <files>
```

比較時はLLVMファイル集計（同一ファイル内のテストを含む）と、実装のみの固定ソース範囲の補助集計を区別した。補助集計は `show` の各ファイル行番号・非空カウンタを重複排除し、0以外を到達として数える。各ファイルの最初の `#[cfg(test)]` より前に限定（存在しないファイルは全体）。`export` のbranchesを同範囲で開始行・列・終了行・列の組ごとに合算し、true/false各結果を別集計。LLVMの公式ファイル集計とは個数が異なる。実装の行/分岐の非到達を可視化するための補助指標であり、Rustの全制御フローを保証するものではない。

### Rust単体計測

| 指標 | 基準 | 第1次追加後 |
|---|---:|---:|
| LLVMファイル行（同一ファイル内テスト含む） | 2612/3083 (84.72%) | 2925/3206 (91.24%) |
| LLVMファイル分岐（同一ファイル内テスト含む） | 345/458 (75.33%) | 378/464 (81.47%) |
| 固定範囲・実装ソース行（補助集計） | 1954/2379 (82.14%) | 2140/2379 (89.95%) |
| 固定範囲・実装ソース分岐結果（補助集計） | 329/438 (75.11%) | 357/438 (81.51%) |

LLVMファイル集計の分母には新しい同一ファイル内のテストが含まれるため、改善幅は固定範囲の比較を用いる。行・分岐100%は未達。LLVMの計測での分岐0件や表示不能を100%とみなさない。

### 固定範囲の残件と次回分類

| 対象 | 到達行 | 到達分岐結果 | 次の主な確認 |
|---|---:|---:|---|
| accessors | 303/413 | 50/98 | 宣言範囲、安全なoffset/stride、normalization・属性・primitive・indexの例外経路 |
| references | 230/277 | 44/54 | バージョン形式、optional/配列参照、skin・animation・texture、変換・階層 |
| resources | 315/354 | 67/78 | integer・Data URI・buffer/view・画像範囲、型異常・上限 |
| library | 30/56 | 3/4 | deserialize失敗、library診断の各分類 |
| json | 146/156 | 12/12 | Visitorの未到達経路・予算境界 |
| materials | 96/98 | 24/28 | 数値範囲、列挙・材質異常 |
| extensions | 237/237 | 39/42 | object形状、truncated、前段未成立 |
| report | 128/129 | 23/24 | 診断上限と段階優先順位 |
| contract_probe | 188/189 | 25/26 | 上限診断存在条件の防御経路 |
| svrm_schema | 118/119 | 12/12 | 固定inventory不足時の防御経路 |
| differential | 69/71 | 12/14 | 複合/PropertyNames・判定矛盾防御経路 |
| container | 87/87 | 24/24 | 現計測で全到達、region等も確認 |
| mod | 193/193 | 22/22 | 補助集計上全到達、LLVMファイル行・region等には未到達あり |

- 固定範囲未到達行239、分岐結果81。各関数の不変条件で実行不能な経路を仕様と実装の根拠で区別し、根拠なしの除外・強制到達・期待値変更をしない。例: accessorsの検査済みcomponent typeのunreachable、Schema固定inventoryの欠損、変更不能な借用原本への防御。今の段階では除外を確定しない。
- CLIのinstrumented実行は別計測: 138契約・550独立対照・meta13件PASS。`svrm_contract_probe.rs` LLVM行101/101・分岐10/10、`svrm_schema_differential_probe.rs` 行8/8・分岐0（測定対象なし、100%とは扱わない）。CLIのカバレッジは単体率に加算しない。

### Python B5補助ランナー単体

```sh
python -m coverage run --branch --include='*/tests/schema/p1b02_schema_differential.py' -m unittest discover -s tests/schema -p test_p1b02_schema_differential.py
python -m coverage report --fail-under=100 -m
```

| 指標 | 基準 | 第1次追加後 |
|---|---:|---:|
| 実行文 | 63/136 (46.32%) | 136/136 (100%) |
| 分岐 | 32/62 (51.61%) | 62/62 (100%) |
| B5補助ランナー単体 | 3/3 | 7/7 |

元データのPython実検証に対して、外部Rustプローブ応答だけを制御する試験、実診断平坦化、CLI入口、異常応答と例外を追加した。別途、実プローブと550件を独立照合した結果もPASS。

### 回帰結果

| 対象 | 結果 |
|---|---|
| Rust通常workspace | 198/198 PASS |
| Rust検証featureありworkspace | 205/205 PASS |
| Python Schemaランナー単体（既存10+B5/B6 7） | 17/17 PASS |
| Python契約ランナー単体 | 10/10 PASS |
| 実138契約（二度観測） | 138/138 PASS |
| 実Schema対照・meta | 550/550・13/13 PASS、合否・正規化診断差異0 |
| Floor/Cube原本検査 | 26/26 PASS、SVRM-FILE-008 NOT_RUN |

## 次工程

B6-A（基準計測と第1次試験）を完了。B6全体の100%条件は未完了。B6-B候補は最大の未到達群であるaccessors、references、resourcesの追加番号付き試験を優先する。次いでlibrary・JSON・material・extensions・report・検証補助の残る経路を照合する。条件・期待の変更や除外はユーザー確認を要する。Windows、CI、Khronos比較、依存確認、後段Model/Physicsは未完了・未着手のまま。

---

[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [詳細設計](07_P1B-02_glb_read_validation_design.md) > カバレッジ
