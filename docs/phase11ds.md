# 11DS　呼び出しノードの端子ヘルプ / Port help on call nodes

[typed_call](../examples/typed_call.onm) を開き、「計測 / Measure」の呼び出しノードを選びます。右の選択欄で版2に切り替え、「端子ヘルプ」を押します。適用前でも版2の i32 入出力が表示されます。Esc で閉じ、別の版と比較できます。

Open typed_call, select the Measure call and choose version 2 in the inspector. Open **Port help** to see its i32 ports before applying the change. Press Escape to return and compare another version.

- [ヘルプ生成](phase11dr.md)には、定義内の端子ノードのラベルを説明文として使います。ラベルなしは「未記入」、タグはそのままの文字で表示します。
- 閲覧では実行・保存・履歴の追加を行いません。編集中の文書を切り替えると閉じます。
- The viewer uses labels from the selected definition’s port nodes. Missing labels show “Not provided”. Markup stays literal.
- Viewing help does not execute, save or add undo history. Loading another document closes the viewer.
