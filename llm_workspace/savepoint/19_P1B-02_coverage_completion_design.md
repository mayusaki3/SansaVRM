[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [カバレッジ](15_P1B-02_coverage_checkpoint.md) > カバレッジ完了に向けた追加試験設計

# P1B-02-04-B6-E-A 個別評価・追加試験設計

- WORK。ユーザーの「B」により [B6-D §3](18_P1B-02_coverage_reachability_review.md#3-扱いの方針案要承認) の推奨方針を承認。個別評価、設計・番号付き試験仕様を以下に提示する。B6-D末尾で定めた個別試験仕様の確認後にテストコード作成、実装、再計測へ進む。
- 正本基準: [develop 805eb188](https://github.com/mayusaki3/SansaVRM/commit/805eb18822711a2d193234f7e269fca098ad88cc)。[06 要件](06_P1B-02_glb_read_validation.md)、[07 設計](07_P1B-02_glb_read_validation_design.md)、[08 試験](08_P1B-02_glb_read_validation_test_design.md)、[17 B6-C](17_P1B-02_remaining_coverage_checkpoint.md)、[18 B6-D](18_P1B-02_coverage_reachability_review.md) と現在のソースに基づく。Linux x86_64上の既存計測のみ。新規試験は未実行。

## 1. 個別扱いと計測判定

| B6-D ID | 64bit評価の候補 | 行 / 分岐結果 | 根拠 |
|---|---|---:|---|
| R01 | 不変条件 | 1 / 0 | 成功したAccessor生成時の型限定 |
| R02 | 不変条件 | 1 / 0 | 検証済みview、同一document・resources |
| R03 | 不変条件 | 0 / 1 | strideとcomponent_sizeの倍数関係 |
| R04 | 不変条件 | 1 / 0 | 解決済み画像viewの範囲 |
| R05 | 不変条件 | 0 / 1 | 打切りgateとmanifest間の状態不変 |
| R06 | 不変条件 | 0 / 1 | 打切り時のresource-limit診断保持 |
| R07 | 試験対象。除外しない | 0 / 1 | 入力変化検出の局所判定 |
| R08 | 固定依存契約 | 1 / 1 | base64 0.22.1 canonical復号長 |
| R09 | 固定依存契約 | 0 / 1 | serde_json 1.0.149、arbitrary_precisionなし |
| R10 | 固定依存契約 | 0 / 1 | 同上、material数値 |
| R11 | 固定依存契約 | 1 / 0 | gltf-json 1.4.1のUnsupported発行位置 |
| R12 | 64bit環境外 | 1 / 0 | usize幅、32bit NOT_RUN |
| R13 | 64bit環境外 | 1 / 0 | usize幅、32bit NOT_RUN |
| R14 | 試験対象。除外しない | 1 / 1 | validator二APIの観測矛盾検出 |

- I/D候補は5行・6分岐結果、T候補は2行・0分岐結果。R07/R14は1行・2分岐結果の補強対象。共有のエラー行を重複計上しない。証明・対応試験の詳細は18 §1、対象spanは18 §1の表を正本とする。
- 既存の生の公式LLVM値（行4343/4375、分岐463/478）、固定実装範囲の値（行2371/2379、分岐430/438）、region/function/instantiation値を維持し、新しい計測結果とは分けて保存する。
- 個別行・分岐の承認後、新しい計測に対してIDとソースspan・根拠を再照合する。実際に未到達で根拠に一致したものだけを対象範囲の分母から控除する。個別行・結果を重複控除しない。到達済みだったものは除外しない。
- 根拠付き対象範囲の到達率 = 実測到達数 / (固定範囲総数 - 承認済みの一致した未到達数)。行・分岐別に集計。新規/変更コードも再計測範囲に入れる。調整後の100%は未計測・未証明・不明な残件がない場合に限り、対象環境・除外根拠とともに表記する。無条件の実測100%とは表記しない。
- 依存バージョン・feature・対象幅・コードの前提が変化した場合、関連IDを再評価する。条件付き計測結果が32bit、Windows、他のfeature構成の合格を意味しない。32bit対応可否は今回確定しない。同環境の2件の試験は維持する。
- regionは補助指標として全0カウントを再確認し、意味のある異常伝搬を試す。region100%を新規要求にはしない。固定依存の故障や不変条件違反を捏造することで数値を上げない。

## 2. 局所設計：検証専用観測結果の整合確認

対象: [differential.rs](../../crates/sansavrm-validator/src/svrm_schema/differential.rs) の observe() L82–90（基準コミット）。製品読取器、公開API、Schema、依存、契約入力、通常の実validator利用は変更しない。

private関数 checked_observation(valid: bool, diagnostics: Vec<Value>, before: &Value, after: &Value) -> Result<Value, SvrmInitError> を同モジュールに追加する案。引数は二APIの実観測、観測前後のJSON値。正常時は既存と同一のJSON（valid、diagnostics、input_unchanged=true）を返す。valid != diagnostics.is_empty() または before != after なら既存と同じ SvrmInitError（inconsistent validation or changed input）を返す。observe() は従前どおりclone、iter_errors、is_valid を実行した後、この関数の結果を ? で伝搬し push する。外部に試験用注入口を追加しない。検証結果の判定自体の単体試験であり、実validatorが異常を起こした/共有借用の値が変化したという主張はしない。

## 3. 番号付き追加試験仕様

すべて P1B02-B6E-UNIT- の接頭辞。表の番号は一意の試験識別子。複数入力は番号内の枝番をassertに表示し、各入力ごとにfreshな状態を使用する。正常/異常時に戻り結果を照合し、単なるis_errだけで済ませない。既存ケースと同じ判定を再現するだけの重複試験は追加しない。各モジュール直接実行は、そのモジュールの入力契約で実施し、製品Reader全体の前段gateによる拒否順序と区別する。

| 番号 | 対象・入力 | 期待結果 |
|---|---|---|
| 001 | checked_observation: true+空診断、false+空でない診断、同内容のbefore/after | 対応するvalid、診断そのまま、input_unchanged=true |
| 002 | 同: true+空でない診断、false+空診断、同一内容のbefore/after | 両方向とも既存の矛盾エラー |
| 003 | 同: true+空診断かつbefore/afterが異なる値、およびfalse+適切な診断かつ異なる値 | 既存の入力変化エラー（R07）。002/003でR14と共有エラー行を確認 |
| 004 | resources::resolve: buffers/bufferViews/imagesの各ルート値null | FAIL、READ_GLTF_STRUCTURE、該当キーを指すPointer |
| 005 | resources::resolve: buffers、bufferViews、imagesの要素null、またはbuffer宣言のbyteLength異型 | FAIL、READ_GLTF_STRUCTUREまたはREAD_BUFFER_RANGE、該当要素Pointer |
| 006 | resources::resolve: 有効bufferに対しviewのbyteOffset/byteLength/byteStrideを各1種類異型にする | FAIL、offset/lengthはREAD_BUFFER_RANGE /bufferViews/0、strideはREAD_ACCESSOR_RANGE /bufferViews/0/byteStride |
| 007 | references::check: nodes/scenes/meshes/materials/textures/samplers/images/cameras/accessors/bufferViews/skins/animations それぞれ単独null | FAIL、READ_GLTF_STRUCTURE、各ルートキーPointer |
| 008 | references::check: nodes/scenes/accessors/meshes/textures/materials/skins/animationsの要素null、primitivesの要素null | FAIL、READ_GLTF_STRUCTURE、当該要素の完全Pointer（例 /meshes/0/primitives/0） |
| 009 | materials::check: materials/textures/samplersの各配列異型・要素null、pbrMetallicRoughness異型 | FAIL、READ_GLTF_STRUCTURE、各該当位置 |
| 010 | materials::check: baseColorFactorの長さ不足、baseColorTexture異型、normalTexture異型 | FAIL、長さ不足READ_GLTF_VALUE、texture異型READ_GLTF_STRUCTURE、該当Pointer |
| 011 | accessors::check: 正常資源をresolveした同じ入力上でaccessors/skins/animations/meshesの各配列異型、accessor byteOffset異型 | FAIL、配列READ_GLTF_STRUCTURE、offset READ_ACCESSOR_RANGE /accessors/0/byteOffset |
| 012 | accessors::check: 既存正常fixtureを用い正当なaccessor形状だがPOSITION等の属性が不適合になる入力。解決後のデータは改変しない | FAIL、READ_GLTF_VALUE、該当属性Pointer。scan()のattribute_format呼出しエラー伝搬を確認 |
| 013 | extensions::manifest: extensionsUsed正常でextensionsRequired欠落/異型/重複、両リスト正常でassetまたはmaterialの子object異型 | READ_GLTF_STRUCTURE、/extensionsRequiredまたは当該nested Pointer。reportを経由した場合もFAIL |
| 014 | json::parse: 有効な先行キーの後に不正なキー（例 {"ok":0,1:2}） | FAIL、READ_JSON_SYNTAX、解析結果なし |
| 015 | contract_probe::observe: report_aggregatorのmax_diagnostics欠落、emitted欠落、既知eventのpath欠落 | それぞれmissing diagnostic limit、missing events、missing diagnostic path。正常観測形式を返さない |
| 016 | 同: aggregateでoutcome_lists欠落、内部リスト異型、未知outcome | それぞれmissing lists、missing outcome list、unknown outcome |
| 017 | 同: classify_library_diagnosticでrequired、diagnostics、path_builder欠落、prefix index異型、最後のpath value異型 | それぞれmissing required names、missing library diagnostics、missing path parts、invalid path index、missing path value |
| 018 | Schemaのcheck_refs: 固定inventoryは保持し、配列内に登録外refを含む独立試験用Valueを使用 | 登録外参照エラー、該当refを含む。外部アクセスしない |
| 019 | differential::observe: cases内でschema欠落、またはschema文字列異型 | missing schema target。正常観測は返さない |

補足:
- 004–012の不正入力は、それぞれに到達する前提を先に満たす（例えばview試験では正常bufferを準備）。011ではresources::resolveに渡すJSONとaccessors::checkに渡すJSONは同一、不正strideのようにresolveが先に失敗する場合に解決済みresourcesを別入力から転用しない。skin非空時の再読取の失敗などはその前段の保証を検査する。
- probeの入力は既存operation名およびevent kind/severityを維持。既に試験された入力と重なる場合は既存試験IDを対応づけ、未到達の呼出箇所や追加oracleを持つもののみ追加する。
- 新測定のregion一覧が上記で網羅されない場合、通常入力で実到達し得る残件の試験仕様を追加してからテスト作成する。シリアライズの固定型エラー、固定inventoryの構築失敗、前段の保証済み値の再検査等は個別の伝搬条件を明記する。regionの見かけの不足を無条件に除外扱いしない。
- 001–003を含む追加テストコードの作成を補助関数実装より先に行い、実装接続後に単体・回帰・契約照合を実行する。既存の検証ロジックと観測形式の差異が発生した場合は不合格。

## 4. DISCOVERY（再構成・追加試験とは区別）

D-B6E-01: references::check() L308/L318の animations内のsamplers/channels配列の型不一致に対して、resources::array(item, key) が /samplers または /channels を生成する。08 §3の「JSON Pointer は元入力を指す」との不整合候補。静的照合による発見で、製品経路の一次診断や影響範囲は未実測。B6-Eの試験で意図せず不正位置を期待値として固定しない。正常な他ルートの異常伝搬を試験しつつ、この2箇所は既存の契約期待と実測を別途照合する。修正が必要な場合は既存の診断位置要件を基準に差分設計・試験仕様を提示する。ここでは製品修正・新規要件の確定は行わない。

## 5. 実施順序・終了条件

1. 今回: B案の承認記録、個別扱い・局所設計と試験仕様提示。
2. 個別扱い・試験仕様確認後: 番号付き試験コードを先に作成。既存ソースの異常伝搬試験は先に実測し、001–003を用いて局所設計の実装・接続。
3. 固定toolchain・依存feature・対象バイナリを再照合。Rust単体、workspace通常/feature、138契約、Schema 550+13独立対照、既存コンテンツ26件を再実行。計測・ログ・SHA-256、未到達行/分岐/regionを別々に保全。既存の正式試験閾値と前段gateを緩めない。
4. 最新生実測・根拠付き対象範囲評価を別掲し、未解決残件がある場合はB6完了としない。Windows、CI、Khronos比較、32bit、SVRM-FILE-008、後段Model/Physicsは従前の別工程/未実施状態を維持する。

今回、製品コード・テストコード・正式仕様・Schema・コンテンツ・依存は無変更。除外実施0、新規試験NOT_RUN、B6完了未判定。

---

[作業記録](./) > [コンテンツ先行再構成](05_content_first_reconstruction_work.md) > [カバレッジ](15_P1B-02_coverage_checkpoint.md) > カバレッジ完了に向けた追加試験設計
