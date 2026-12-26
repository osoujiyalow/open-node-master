# 11GV　ループの枠内に部品を置く / Drop nodes inside a loop

For・While の枠を展開し、左側のパレットから定数、加算、比較などを内部の空白へドラッグします。親の配線図を開いたまま、置いた部品を選択して配線できます。倍率と枠内のスクロールを考慮し、置ける場所ではマウスを離した位置に部品の中心を合わせます。既存の部品と重なるときは自動配置を使います。追加と配置を一度に取り消せます。

対象は枠内追加に対応する演算と数値定数です。ほかの部品は従来どおり内部の編集画面で追加します。共有されたループ、実行・デバッグ中、文字変換中、配線先の選択中にはドロップで変更しません。

Expand a For or While loop, then drag a supported operation or numeric constant from the palette into an empty space. The editor keeps the parent diagram open, accounts for zoom and scrolling, and uses automatic placement if the drop would overlap another node. Undo removes the node and its placement together.

Other node kinds still open the body editor. Shared loops, live runs, active debugging, composition and unfinished wiring block the drop.
