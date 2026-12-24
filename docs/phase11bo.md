# 11BO　枠内の孤立ノードを削除 / Remove an unused child

[early_exit](../examples/early_exit.onm) の For を展開し、「＋ 枠内に追加」で定数を追加する。まだ配線していない定数を右クリックし、対象を確認して「削除」を押す。キーボードでは定数にフォーカスして Shift＋F10 を押す。最初は「取消」にフォーカスがある。

対象は単独使用のメイン画面の For・While にある通常の数値定数と、枠内に追加できる 19 演算。入出力、停止条件、順序線、収集、手動経路、デバッグ設定などで使用中のノードは保護される。配線がある演算を右クリックすると入力の解除を選べる。削除を取り消すと配置も戻る。追加前の配置情報が空の場合、追加と削除を順に行うと空の配置欄が残ることがある。追加そのものを戻す場合は追加直後に「取り消し」を使う。

Expand the For in **early_exit**, add a constant and right-click it before wiring it. Alternatively focus the node and press Shift+F10. Verify the node ID before choosing Remove. Cancel has initial focus.

Only unused numeric constants and the 19 supported operations in unshared top-level loops can be removed here. The action checks for references again on confirmation. Undo restores the removed node and its position. Adding then removing a node can leave an empty layout entry. To restore the exact previous layout, undo the addition.
