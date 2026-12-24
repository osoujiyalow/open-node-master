# 11BY　接続先の説明 / Connection hints on hover and focus

`early_exit` の For を展開し、反復番号の丸をクリックまたは Enter で選択します。次に「停止条件」にポインターを重ねるか Tab で移動すると、真偽値が必要と表示されます。「次回値」に移ると「選択して接続」に変わります。Enter で接続、Esc で取り消します。

Expand the For loop in **early_exit** and activate the iteration index output by click or Enter. Hover or tab to **Stop** to see why it requires a Boolean. Move to **Next** for **Select to connect**. Press Enter to connect or Escape to cancel.

対象端子と説明は aria-describedby で関連付けています。フォーカスに伴う自動スクロール時は説明位置を調整します。ドラッグ中はマウスを離すまで Enter で確定しません。サイズ上限は確定時に検査します。

Each tooltip describes its socket via aria-describedby. It is repositioned on keyboard scrolling. Enter cannot commit an active drag. Project size is checked at commit.
