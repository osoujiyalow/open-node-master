# 11BZ　選択した領域の実行 / Conditional regions (CTL-003)

[conditional_regions.onm](../examples/conditional_regions.onm) は独立した2種類の分岐を含みます。機器は使いません。実行履歴で分岐先の名前を確認できます。
This offline example contains two independent branches. Trace entries show which subgraphs ran.

```sh
cargo run --locked -p onm-cli -- --trace run examples/conditional_regions.onm
```

| 操作 / Input | 呼出先 / Called | 結果 / Result |
|---|---|---|
| 測定開始, Start | start | 測定中 / Running |
| 停止, Stop | stop | 停止 / Stopped |
| その他 / Other | unknown | 不明 / Unknown |
| 除数 / Divisor = 0 | fallback | 12 |
| 除数 / Divisor = 3 | ratio | 4 |

- v2 の `branch` は入力0の真偽値で `when_true` または `when_false` を選びます。`text_branch` は入力0の文字列を `arms` のキーと完全一致で比較し、一致しない場合は必須の `default` を使います。空白や結合文字を変換しません。
- Both operations take a selector on input 0. Boolean selection calls one of two references. Text selection uses exact UTF-8 keys with a required fallback. Whitespace and combining sequences are significant.
- 残りの入力は全分岐先に共通の引数です。既定引数も含めすべて配線します。全候補の参照と引数型、主出力型の一致を実行前に検査します。選択したサブグラフの主出力だけを返します。
- Wire the complete shared argument list, including parameters with defaults. All references, argument types and matching primary result types are checked before execution. Only the chosen subgraph runs and returns its primary result.
- 共通引数の計算は分岐前です。条件付きで実行したい処理は必ず分岐先に置きます。既存の固定値ケース、計算済み値の選択、v1 の形式は変更しません。
- Shared arguments are evaluated first. Put conditional work inside the branch definitions. Existing literal cases, selection of precomputed values and v1 remain unchanged.

この版では分岐先をプロパティから開けます。対応表の編集と新規作成は未対応です。
The properties panel opens target definitions. The mapping is read-only in this version. New branch creation is pending.
