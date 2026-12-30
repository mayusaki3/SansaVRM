[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [テスト仕様](08_P1B-02_glb_read_validation_test_design.md) > 契約テストランナー

# P1B-02-04-A 契約テストランナー

基準は [develop 94eb7b6](https://github.com/mayusaki3/SansaVRM/commit/94eb7b62de1c1135b351f4ffe62e2d72feec27b7)。2026-12-31、P1B-02-03 のテスト仕様とデータを承認。今回の工程は読取器の契約テスト準備まで。

## 設計

既存 Phase 1A と同じ Python 環境で、全ケースを列挙し、入力準備、テスト専用の観測プログラム呼出し、期待照合、結果出力の順に処理する。既存の JSON 変更処理を再利用する。GLB は復号後のバイト数・ハッシュ、メタデータは既存の変更適用結果、初期化異常は試験用 Schema コピーを用いる。観測側へは操作・入力・上限を送る。期待結果はランナーが保持する。

各 GLB では同一入力を二度実行し、診断列の決定性、段階、ゲート、原本、後段状態を照合する。特定ケースの復号済みバッファ、未知 chunk の順序・範囲、画像・拡張の未実施範囲、診断位置・上限も照合する。単体シナリオでは分類結果・優先順位・診断件数・Schema 初期化の実測を照合する。

## ランナー単体テスト仕様

| 番号（HAR-） | 入力と期待 |
|---|---|
| 001 | 正本138件を準備。118 GLB、6メタデータ、14単体がすべて一意 |
| 002 | 欠番・重複・不正な形式版・未対応入力種別を拒否 |
| 003 | GLB長さ／ハッシュ／base64の異常を検出 |
| 004 | 既存メタデータ・実Schemaを複製し、変異と元ファイルの独立性を確認 |
| 005 | 全契約の自己試験。合致する模擬観測を受理し、観測欠落を検出 |
| 006 | ステージ・ゲート・型・診断の位置/重大度を個別に壊して不一致を確認 |
| 007 | 上限超過実測、打切り、未対応位置、Schemaの独立判定を確認 |
| 008 | 画像・BIN・拡張・原本、単体の診断分類に対する誤答を検出 |
| 009 | 正常・不一致・実行不能・非決定的な観測を識別 |
| 010 | CLIの入力準備、未接続、観測プロセス、終了コードと出力を確認 |


## 実行方法

リポジトリ直下で既存の tests/schema/requirements-phase1a.txt を導入する。Python 3.12 で確認。

```sh
python tests/validator/p1b02_runner.py --prepare
python -m coverage run --branch --include="*/tests/validator/p1b02_*.py" -m unittest discover -s tests/validator -p test_p1b02_runner.py
python -m coverage report --fail-under=100 -m
python tests/validator/p1b02_runner.py
```

入力準備は PREPARED、観測未接続は NOT_RUN として全IDを出力する。製品接続後は次の形式でテスト用実行ファイルを指定する。--probe 以降を実行ファイルとその引数に渡す。Gitメタデータのないコピーでは --revision に照合済みのコミットSHAを指定する。

```text
python tests/validator/p1b02_runner.py --probe <テスト用実行ファイル> [引数 ...]
```

終了コードは全件準備成功または全件合格が0、期待不一致が1、初期化異常・実行異常・未接続が2。出力は JSON Lines。先頭に Git SHA・環境、各行にケースID・入力SHA-256・結果・実測・差分、末尾に件数を記録する。観測側の終了異常・タイムアウト・JSON不成立は ERROR。検査が入力不正として返した診断が期待どおりなら当該テストは PASS。

## 製品接続時の観測形式

テスト専用プロセスは UTF-8 JSON 1件を標準入力から読み、観測オブジェクト1件を標準出力へ返す。処理時間等の変動情報は標準エラーへ出す。各入力を別プロセスで二度観測し、順序を含む診断と結果が再現することを比較する。運用時の読取上限は製品側が管理し、30秒のプロセスタイムアウトはテスト側の設定値。

| 操作 | 送信するもの | 観測するもの |
|---|---|---|
| inspect | 元バイト列の base64 と limits 上書き | reportの各段階と診断、parsed の有無・原本、into_prevalidated の実結果 |
| metadata | 既存正本に変更を適用したJSON | 既存stage/valid/ruleと必要なpath/severity、構造判定、GLB検査呼出し回数 |
| initialize_registry 系 | 固定13 Schemaの試験コピー。異常ケースでは指定変異適用済み | 実際に生成できたreader、初期化結果、メタ検査件数、未解決参照、取得回数 |
| report_aggregator / aggregate | 発行診断、上限または判定列 | 打切り、残った診断、全体判定、入力順の集約結果 |
| classify_library_diagnostic | 必須拡張名、ライブラリの診断とpath | 入力順の分類結果 |
| inject_internal_error_private_seam | 内部試験フックの対象段階、理由 | ERROR、ゲート、完全モデル状態、後段の実施状態 |

全観測に tool（ツール名と版）、diagnostics（順序付き配列）、external_reads（入力由来の外部取得回数）、full_model_returned（実測bool）を含める。GLB の stages は8個の段階名をキーとし outcome を値とする。各診断の stage、code、severity は観測側で正規化し、location に元入力の byte_offset/json_pointer、Schema違反では別項目 schema_path に Schema 文書内のJSON Pointerを記録する。構造検査が成立した読み取り結果については source_json、source_sha256、chunks の type_hex / offset（payload先頭）/ length / sha256 を取得する。

その他の項目とケースごとの条件は [契約照合コードの contract と compare](../../tests/validator/p1b02_contract.py) を正本とする。例えば GLB-008 は BIN padding を含む4バイトの実体に対し resolved_buffer_lengths が [2] となること、SCHEMA-008 は gltf_standard と svrm_schema の両方から対応する診断が得られることを要求する。値は観測プログラムが製品戻り値・試験計測から取り出す。期待を読めるのはテスト側だけとする。

## 実測と引継ぎ

| 対象 | 実測 |
|---|---|
| 入力準備 | PREPARED 138/138（GLB118、メタデータ6、内部単体14） |
| HAR-001〜010 | 10/10 PASS。HAR-005 は全138ケースで模擬観測の受理・必須項目を1個ずつ除去した場合の不一致を検査 |
| ランナー・契約照合の単体カバレッジ | Python 3.12.16、coverage.py 7.18.0、実行文240/240・分岐120/120 |
| 既存回帰 | Pythonランナー単体10件、構造550件、Floor/Cube 26件が合格 |
| 製品未接続での通常起動 | NOT_RUN 138件、終了コード2 |
| Rust製品での実行 | 製品APIとテストプローブの実装待ち。単体・結合実測は次工程 |
| SansaXRデモ連携 | SVRM-FILE-008 はSansaXR側で実施待ち |

作業対象をテスト用 Python コードに限定し、次工程で Rust の SvrmReader とテスト専用観測プログラムを接続する。OS別のプロセス起動・文字コードは Windows 側でも接続時に確認する。Pythonランナーの単体カバレッジおよび人工観測による合格は、Rust製品側の行・分岐カバレッジと別に記録する。既存 CI の Python ジョブにはランナー単体検査と入力準備を追加した。

---

[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [テスト仕様](08_P1B-02_glb_read_validation_test_design.md) > 契約テストランナー
