# 11GP　枠を横切る配線を迂回 / Route around expanded structures

枠を展開したときに、その枠と無関係な自動配線も直角と分岐点を維持します。重なった線を左右に振り分けた後の経路を調べ、枠と交差する線だけを外側へ迂回させます。分岐点は迂回後の経路で判定します。

経由点を指定した配線をそのまま残し、折り畳むと従来の配置に戻ります。端子そのものを別の枠で覆った配置や、図中の全障害物を回避する最適化には対応していません。

Automatic wires between other nodes retain their elbows and junctions when a structure expands. Each segment is checked after overlapping lanes have been separated. Wires that intersect the frame are rerouted before junction detection.

Manual waypoints stay intact and collapsing restores the original layout. The router cannot recover a covered endpoint and does not guarantee clearance from every obstacle.
