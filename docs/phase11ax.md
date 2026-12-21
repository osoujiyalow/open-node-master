# 11AX　For の早期終了 / Early exit from a For loop

例題 [early_exit](../examples/early_exit.onm) は初期値 2 に 1 を足し、結果が 4 を超えたら停止する。最大 5 回のうち 3 回で終了し、最終値 5、完了回数 3、履歴 [3, 4, 5] を返す。

1. For 本体を開き「早期終了」を有効にして真偽値の停止条件を選び、適用する。
2. 親の For 出力から iterations ノードに直接配線すると完了した回数を取得できる。停止した回も含む。
3. 早期終了を外すと停止条件の設定を本体に残したまま指定回数を実行する。例題では最終値 7、完了回数 5。回数 0 なら本体は実行せず初期値 2 と完了回数 0、空の履歴を返す。

設定は呼び出しごとに有効にできる。複数箇所で共有する本体の停止条件は変更・削除できない。新しい設定 early_exit と演算 iterations は v2 専用。以前の For は停止条件の定義があっても従来どおり指定回数を実行する。

In **early_exit**, the accumulator starts at 2 and increments until the updated value exceeds 4. The final value is 5, the completed count is 3 and the history is [3, 4, 5]. The stopping iteration is included.

Enable **Early exit** in the For body, choose a Boolean stop condition and apply. Connect the For output directly to iterations for the actual count. Turning early exit off preserves the stop definition and runs all five iterations. A count of zero skips the body. The new option and operation require v2. Earlier loops keep their behavior. Each caller can opt in separately, but changing the stop condition of a shared body is blocked.
