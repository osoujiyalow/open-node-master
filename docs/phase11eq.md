# 11EQ　既存のForに要素入力を追加 / Feed array elements into a For loop

メインの For を展開し、親の数値配列の出力を選びます。枠の左下で「要素入力」を選ぶと、本体に「今回の要素」が追加されます。その出力を使いたい演算へ配線します。既存の演算の入力に接続する場合は、先にその入力の配線を右クリックメニューから外します。

- 「固定入力」は毎回同じ配列を渡します。「要素入力」はさらに反復番号で1要素を取り出し、元の回数と配列長の小さい方まで繰り返します。既存の早期終了は維持します。空配列または上限0なら本体を実行しません。
- 対象は単独で使う本体、回数が0～100000の整数定数、既存の固定配列入力がない場合です。親と本体に追加したノードと配線は、取り消し1回で戻せます。

Expand a For loop in Main, select a numeric array output and choose Elements at the lower left of the frame. Wire Current element to the desired operation. To replace an occupied input, disconnect it first using the operation’s context menu.

Fixed input passes the entire array. Elements also indexes it by iteration and bounds the count by the smaller of the original count and current length. Early exit still works. An empty array or zero count skips the body. This first inlet requires an unshared body, an integer constant count from 0 through 100000 and no existing fixed array argument. Undo removes the generated parent and body edits together.
