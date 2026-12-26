# 11FK　ループ内の右クリックでデバッグ / Debug loop nodes from the context menu

デバッグを有効にし、For・While の枠を展開します。枠内のノードを右クリックするか、フォーカスして Shift+F10 を押すと、停止点とプローブを切り替えられます。プローブを付けたノードでは記録した値も確認できます。共有本体ではすべての呼び出し元に同じ設定が適用されます。

実行中はメニューを開けません。一時停止中は配線の解除やノード削除ができません。デバッグを閉じると従来の編集操作に戻ります。入力を外した後は同じ子ノードにフォーカスが戻ります。

With debugging enabled, right-click a node inside an expanded For or While loop or press Shift+F10 on it. Toggle breakpoints and probes or inspect recorded probe values. Shared definitions use the same settings for all callers.

The menu is unavailable while running. Disconnect and remove actions are unavailable while paused. Closing the debugger restores the original editing gestures. Disconnecting an input returns focus to the same child.
