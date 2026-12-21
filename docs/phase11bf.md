# 11BF　ループの停止条件 / Loop stop settings

展開したループの右側にある停止条件のボタンを押す。While と早期終了が有効な For は停止条件の選択欄を開く。早期終了が無効な For は早期終了のチェック欄を開く。条件が真になった回を最後まで実行してから終了する。

[early_exit](../examples/early_exit.onm) で早期終了を外して適用すると、完了回数は 3 回から 5 回、最終値は 5 から 7 に変わる。設定を開くだけでは実行結果は変わらない。

Use the stop control on the right of an expanded loop to focus the stop condition. If For early exit is disabled, the control focuses its checkbox instead. The iteration that makes the condition true completes before the loop exits.

In **early_exit**, turn off early exit and apply the change. The completed count increases from three to five and the final value changes from 5 to 7. Opening the settings alone has no effect on execution.
