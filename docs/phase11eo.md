# 11EO　循環する配線と順序指定を特定 / Trace dependency cycles

```sh
onm-cli cycles examples/early_exit.onm
```

文書を読み取り、メイン、次にID・版の順で各サブグラフを調べます。計算や機器操作は実行しません。上の例ではループの前回値は反復をまたぐので、同じ反復内の循環はなく、結果は [] です。

循環があるグラフごとに代表的な閉路を1本、接続元から接続先の順で示します。graph が null ならメイン、各辺の source と target はノードID、kind は入力線 input または順序指定 after、index は接続先の各リストで0から始まる位置です。自己参照は1辺です。単に後続で待つノードは含みません。

読取と解析の成功時は循環があっても終了コード0です。重複IDや接続先から参照される不明なノードなどはエラーになります。型、必須入力、グラフをまたぐ再帰などは別途 check で検証してください。

The command inspects one directed cycle per affected graph, in main then subgraph ID/version order. It never executes nodes. The example has no same-iteration dependency cycle and returns an empty array. Graph null denotes main. Each edge gives source and target IDs, kind (input or after), and the zero-based slot in the target list. Blocked consumers outside the cycle are omitted.

A successful inspection exits zero even if a cycle exists. Duplicate IDs and unknown references are errors. Use check for full validation, including types, required inputs and recursion across graph calls.
