# 11BP　次回値と停止条件を枠内で指定 / Set the next value and stop condition

[early_exit](../examples/early_exit.onm) の For を展開し、反復番号 i の出力の丸を押して、枠の右側の「次回値」を選ぶ。前回値に渡す信号が加算の結果から反復番号に変わる。実行すると履歴は [0, 1, 2, 3, 4] になる。元の加算結果に戻すには取り消す。

While と早期終了が有効な For では、真偽値の出力を選んで「停止条件」を押すと、真になった回の最後に終了する。選択中は Esc で取り消せる。

単独で使うメイン画面のループが対象。次回値は初期状態と同じ型が必要。追加出力として公開済みの信号を主出力に変更することはできない。主出力を収集する設定は新しい主出力に追従する。

Expand **early_exit** and select the output circle on iteration index i. Choose **Next** on the right edge. The history becomes [0, 1, 2, 3, 4]. Undo to restore the addition as the next value.

For a While or a For with early exit enabled, choose a Boolean output and then **Stop**. The loop completes the iteration that makes the signal true. Press Escape to cancel a pending selection. This shortcut works for unshared top-level loops. Next requires the state type and cannot duplicate a published extra output. Collectors using the main output follow its new source.
