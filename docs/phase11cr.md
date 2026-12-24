# 11CR　小数桁数 / Decimal places

## 日本語

操作パネルの通常の数値出力ごとに「自動」または小数0〜15桁を指定します。保存されている浮動小数点数を最も近い値へ丸め、ちょうど中間の場合は末尾の桁が偶数になる方を選びます。1.125 は2桁で 1.12、4桁で 1.1250 です。

ゲージの数値も同じ書式で表示します。針と上下限の判定には丸める前の値を使います。表示値にポインターを重ねると元の値を確認できます。設定は表示ノードごとに保持し、文書には保存しません。

## English

Choose Auto or 0–15 decimal places for each ordinary numeric output. Rounding uses the stored binary64 value, with ties going to the nearest even last digit. For example, 1.125 displays as 1.12 or 1.1250 at two or four places.

Gauges share the display format. Needle position and range checks use the original value. Hover over the readout for that value. Preferences are local to the output node and excluded from the document.

`python3 editor/test_digits.py`
