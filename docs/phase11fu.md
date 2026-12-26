# 11FU　重なる縦配線を接続元ごとに分離 / Separate overlapping vertical wire runs

配線図で異なる出力から来た線の縦区間が同じ位置に重なったとき、左右にずらして区別します。「bilingual」の乗算・加算への入力で確認できます。同じ出力から伸びる線は一緒に動くため、分岐前の区間を共有します。

対象は構造枠を閉じた図で右へ向かう自動配線です。手動経由点、逆向き配線や単なる交差はそのままです。狭い隙間では配線間隔も狭くなります。自動調整の結果は保存ファイルには書き込みません。

In the bilingual example, inspect the inputs of Multiply and Add. Overlapping vertical segments from different producers are separated horizontally. A shared trunk from one producer moves as a unit.

This applies to forward automatic wires with frames collapsed. Explicit waypoints, reverse paths and simple crossings are unchanged. Spacing is constrained by the available gap. The adjustment is display-only.
