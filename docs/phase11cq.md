# 11CQ　出力ゲージ / Output gauges

## 日本語

操作パネルで実行し、通常の数値出力の「ゲージ」を選びます。初期範囲は0〜100です。針は範囲の端で止まりますが、数値は実際の値を表示します。下限未満と上限超過は色と文字で区別します。

出力ごとに上下限を指定できます。下限が上限以上の場合はゲージを消し、実値とエラーを表示します。同じ表示ノードで再実行すると、最後に有効だった設定を使用します。ファイルや編集履歴は変更しません。

## English

Run from the front panel and select Gauge on an ordinary numeric output. The initial range is 0 to 100. The needle stays within bounds while the readout shows the actual value. Color and text indicate values below or above the range.

Each display has independent limits. Invalid bounds hide the meter and leave the raw output and error visible. The same display node retains its last valid settings across runs. These preferences do not modify the file or edit history.

`python3 editor/test_gauge.py`
