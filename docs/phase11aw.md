# 11AW　2 配列の積和 / Dot product loop

例題 [array_pairs](phase11av.md) で「測定値」をクリックし、Shift を押して「重み」をクリックする。選択したノードを右クリックして「2配列の積和を For で計算」を選ぶ。新しいループの出力を右クリックし、表示ノードを接続して実行すると 200 になる。既存の配線は残り、生成したループの内部を編集できる。

既定のコマンドは長さの違いを実行時に報告する。「短い方に合わせて積和を計算」を選んだ場合だけ余った要素を使わない。この選択は新しく追加したループに適用される。既存のループの長さ設定は変わらない。

In **array_pairs**, click Readings, then Shift-click Weights. Right-click the selection and choose **Dot product in For loop**. Connect a display to the new loop output and run to see 200. The new loop can be edited independently.

The default checks both lengths at runtime. Choose **Dot product using shorter length** to skip unmatched elements in the new loop. The command preserves all existing consumers and their length policies.
