# 11BH　展開枠を避ける自動配線 / Route automatic wires around expanded frames

[bilingual](../examples/bilingual.onm) の「模擬測定値」を展開する。倍率から乗算への配線は枠の外を通り、折り畳むと元の曲線に戻る。表示の切り替えだけでは保存内容や実行順は変わらない。

対象は親画面の自動データ配線。手動の中継点、展開枠自身に接続した線、順序線、枠内の配線には適用しない。

Expand **Simulated reading** in **bilingual**. The wire from gain to multiplication takes a detour around the frame. Collapse the frame to restore the original curve. This affects only the view of automatic data wires. Manual routes, wires connected to the frame, ordering edges and the inner diagram retain their existing routing.

枠の近くにある最大 64 個のノードを考慮し、重なりが少ない候補を優先する。すべてのノードとの重なりを解消できるとは限らない。端子が枠の内側に隠れている場合は元の経路を使う。

Detours favor paths that cross fewer of the 64 closest nodes. Overlap with other nodes is still possible. A pin inside the frame retains its original path.
