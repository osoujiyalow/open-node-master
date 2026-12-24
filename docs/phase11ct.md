# 11CT　XY グラフ / XY plots

## 日本語

[xy_cycle](../examples/xy_cycle.onm) は変位と荷重の模擬データです。操作パネルで実行し、荷重の「XY グラフ」を開きます。X に変位、Y に荷重を選ぶと、往路と復路が別々の線として現れます。丸が始点、四角が終点です。線の近くをクリックするかスライダーで標本を選ぶと、添字と値を確認できます。

通常の数値配列を同じ添字で組み合わせ、並べ替えずに全区間を描画します。長さが異なる場合はグラフを消して理由を表示します。空配列同士は軸のみです。大きなグラフは数回に分けて描き、軸の変更と画面を閉じる操作で中断します。

## English

Run [xy_cycle](../examples/xy_cycle.onm) on the front panel. Open XY plot on Force and select Displacement as X. Simulated loading and unloading follow different paths. The start is a circle and the end a square. Click near a sample or use the slider to inspect its original index and values.

The plot connects every pair of equally indexed ordinary numeric array values in input order. Unequal lengths clear the plot with an error. Two empty arrays show axes only. Large plots render incrementally. Closing or changing axes cancels the previous render.

`python3 editor/test_xy.py`
