# 11GB　サブグラフから元の呼び出し位置に戻る / Return from a subgraph to its exact call site

呼び出しノードをダブルクリックするか、右クリックで「内部を開く」を選びます。プロパティの ↗ からも同じ定義を開けます。配線図の上にある左矢印で呼び出し元に戻ると、元のノードが選択され、倍率と表示位置が戻ります。ウィンドウ幅が変わって元のノードが隠れる場合は、見える位置に移動します。

呼び出しが入れ子になっている場合は一段ずつ戻ります。複数の呼び出し元や同じ名前の別バージョンを区別します。呼び出し元の記録は画面内だけに保持し、保存文書には書き込みません。直接別のグラフを選択した場合、無関係な戻り先は表示しません。

Open a call by double-clicking it, choosing Open inside or using the inspector arrow. The back button above the diagram returns to the selected call with its zoom and position restored. Resizing can recenter the node to keep it visible.

Nested calls return one level at a time. The trail distinguishes multiple callers and definition versions, stays out of saved files and drops unrelated destinations when navigating directly to another graph.
