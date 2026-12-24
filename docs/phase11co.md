# 11CO　操作パネルの数値スライダー / Numeric slider

## 日本語

操作パネルで通常の数値定数の「スライダー」を開き、下限・上限・刻みを指定します。下限から数えて範囲内で最も近い目盛りに合わせます。中間なら大きい側を選びます。上限が目盛りに一致しない場合、最後の目盛りが最大値です。

ポインターは 10,001 段階の相対位置を使用します。矢印キーは1目盛りずつ移動します。初期値とキー操作はポインターの分解能に丸めません。「入力欄に反映」で下書きを更新し、操作パネルで適用または実行するとグラフに反映します。上下限と刻みはノードの表示中の設定で、ファイルには保存しません。型指定の数値と列挙値は対象外です。

## English

Open Slider for an ordinary numeric constant on the front panel. The nearest valid tick from the minimum wins. Ties go upward. A maximum between ticks stops at the last in-range tick.

Pointer input uses 10,001 positions. Arrow keys move one tick. Initial values and key navigation are independent of pointer resolution. Set input updates the draft. Apply or run to change the graph. Settings stay with the node instance and are excluded from the file. Typed numeric values and enumerations are excluded.

`python3 editor/test_slider.py`
