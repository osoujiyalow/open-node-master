# 11AP　範囲選択 / Rectangle selection

例題 **wrap_loop** で、キャンバスの空白から Shift を押してドラッグし、「次の値」と「停止判定」の両方を完全に囲む。選択したノードを右クリックし、[While ループで囲む](phase11ao.md) を選ぶ。初期値 initial、停止条件 done、上限 3 で結果は 5。取り消すと元の 3 に戻る。

- 一部だけが枠内に入るノードは選択されない。Ctrl または Command も押すと既存の選択に追加する。
- ドラッグ中に Esc で中止できる。範囲選択だけでは保存内容や取り消し履歴は変わらない。
- 展開したループは一つのノードとして扱う。内部の処理をまとめて選ぶ場合は先に本体を開く。

In **wrap_loop**, hold Shift and drag from empty canvas space until the rectangle fully encloses Next and Stop test. Right-click the selection and choose [Wrap in While loop](phase11ao.md). Set initial, done and a limit of 3. Run to obtain 5, or undo and run to obtain 3.

Hold Ctrl or Command with Shift to add to the current selection. Esc cancels a drag. Selection changes leave the document and undo history untouched. An expanded loop counts as one card. Open its body to select individual operations inside it.

## エンジンの読み込み / Engine startup

実行や検査を開始するたび、ワーカーは HTML に埋め込まれたエンジンをバイト列に戻す。ブラウザーに Uint8Array.fromBase64 があればそれを使う。未対応の場合も atob とバイトごとの代入で同じデータを読み込む。入力テキストの UTF-8 処理と実行ごとのワーカー分離は従来どおり。

Workers decode the bundled engine with Uint8Array.fromBase64 when available. Older browsers use atob and an indexed copy. The same bilingual example runs through both paths in the offline test.
