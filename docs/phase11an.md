# 11AN　バイト列の往復 / Byte sequences

[例題 bytes](../examples/bytes.onm) では、1 次元の u8 配列 [0,255,0] をバイト列にまとめて配列に戻す。長さは 3 のまま、先頭と末尾のゼロも残る。文字として解釈しないので、UTF-8 として無効な 255 もそのまま扱える。空配列も使用できる。

画面のプレビューでは長い列の先頭と末尾を表示する。結果を表示する端子を複数設けた場合、ブラウザーへの出力でバイト列と真偽値配列の要素を合計し、100 万を超えると LIMIT を返す。空でないバイト列を出力するデバッグ実行にも同じ上限がある。

## English

Run `onm-cli run examples/bytes.onm`. Use `to_bytes` to pack a rank-one u8 tensor and `from_bytes` to restore the tensor. This operation preserves order, embedded zeros and all 256 byte values. It performs no text decoding or file access. Existing UTF-8 operations keep their original input types.

Long byte previews show the first and last 32 bytes. Browser output counts every displayed copy toward the combined one-million-element limit for byte sequences and Boolean tensors. Debug sessions with nonempty byte outputs use the same limit.

## 親画面でループを展開する / Expand a loop in its parent graph

1. 例題 energy で「電力の矩形積分」の ＋ を押す。親グラフの入力と出力をつないだまま、枠の中に実際の処理と依存線が表示される。
2. 左端の N、初期値、追加の入力と、右端の最終値は親グラフの端子。通常のノードと同じ操作でつなぎ替えられる。
3. 枠内の処理を押すと、その処理を選択して本体の編集画面が開く。パレットから枠内の図へノードをドロップすると本体の編集画面に追加する。定義を共有しているループにも編集が反映される。
4. 例題 warmup では順次領域 run を開き、昇温モデルの ＋ を押す。停止判定と次回に渡す値を確認できる。

展開できるのは一度に 1 つ。大きな図は内部をスクロールできる。図の配置は依存関係から自動で決める。開閉だけではノード位置、保存内容、取り消し履歴は変わらない。経路編集時には折り畳み、保存された座標を使う。

Choose **+** on a For or While node to inspect the loop alongside its parent wiring. The inner diagram shows the body in dependency order. Click a child to edit it in the focused loop editor. Drop a palette node on the inner diagram to open the body and add the node there. Editing a shared body affects all its callers. The outer pins remain available for wiring in the parent.

Use **−** to collapse the diagram. Expansion is a local view setting and does not modify the project. Large bodies scroll within the diagram. Editing route coordinates closes the expanded view. The editor does not yet create new tunnels by dragging a wire across a loop boundary.
