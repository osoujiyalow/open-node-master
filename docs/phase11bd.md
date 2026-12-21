# 11BD　順次領域の展開 / Expand a sequence

[模擬加熱の例](../examples/phase25/warmup.onm) で加熱、計測、模擬停止をまとめた枠の ＋ を押す。heat と readout が順に並び、後始末の reset も表示される。readout を押すと、先頭の heat を経由せずに計測段を編集できる。表示の切り替えで実行順や保存位置は変わらない。

In **warmup**, expand the sequence with + to see heat, readout and the cleanup stage reset. Select readout to open its editor directly. Expanding a sequence leaves the execution order and saved positions unchanged.

後始末は元の入力を受け取るので、通常の手順との間に区切りを表示する。横に収まらない場合は枠内をスクロールする。後始末を含めて 100 件を超えるとページ送りが表示される。

A divider separates cleanup, which receives the original input. Scroll inside the frame to reach more steps. Paging appears for sequences with more than 100 entries, including cleanup.
