# 11CP　ダイヤル / Rotary dial

## 日本語

操作パネルの通常の数値定数で「ダイヤル」を開きます。下限、上限、1度当たりの感度を入力し、外周をドラッグします。時計回りで増加し、逆方向で減少します。359度から1度へ動かした場合は2度分増加します。中心を横切るときは急変を避けるため回転を一時保留します。

矢印キーは1度、Home は下限、End は上限です。「入力欄に反映」後、操作パネルで適用または実行します。ダイヤル設定はファイルには保存しません。

## English

Open Dial for an ordinary number on the front panel. Enter limits and positive units per degree. Drag clockwise to increase. A move from 359° to 1° adds two degrees of motion. Crossing the center suspends rotation to prevent jumps.

Arrows adjust by one degree. Home and End select the limits. Set input updates the draft. Apply or run to commit. Dial settings are excluded from the document.

`python3 editor/test_dial.py`
