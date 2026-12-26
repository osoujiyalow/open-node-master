# 11FL　抜ける呼び出しを履歴から選択 / Step out of a selected call

サブグラフ内で一時停止し、「呼び出し履歴」を開きます。「抜けるフレーム」で現在の呼び出しか、その呼び出し元を選び、「選択フレームを抜ける」を押します。対象が終了した後、次に実行するノードの直前で入力を確認できます。メインを選ぶと終了まで進みます。途中の停止点、手動の一時停止、エラーは引き続き有効です。

番号は呼び出しごとに異なり、入れ子の深さとは独立しています。保存ファイルから開いた履歴、記録が打ち切られた履歴や以前の一時停止からは操作できません。操作中に記録の上限に達した場合は次のノードで停止します。

Pause in a subgraph, open Call history, choose the active call or a synchronous ancestor and press Step out of frame. Inspect the next node's inputs before it runs. Main continues to completion. Breakpoints, manual pause and errors remain in effect.

Invocation numbers are independent of depth. Imported, truncated and stale histories cannot resume a worker. Reaching the trace limit during the step pauses at the next node.

[DBG-008](requirements/operation-specs.md) · In the acceptance example, a child doubles 3. The parent receives 6 and the following addition has not yet run.
