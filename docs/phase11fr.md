# 11FR　自動配線の分岐点と交差を区別 / Distinguish wire junctions from crossings

同じ出力から伸びた自動配線が途中で分かれる位置に、配線と同じ型色の丸印を描きます。一本の線が直進し、もう一本が曲がる場合も対象です。複数の線が同じ点で分かれる場合は印を一つだけ描きます。

異なる出力から来た線の交差や、いったん分かれた線が再度交差する位置には印が付きません。手動経由点や展開中の構造枠は対象外です。自動配線で別々の線が重なる場合の位置調整は別途対応します。

On automatic diagram wires a dot in the data type's color marks the end of a shared run from one output. A straight continuation and a turn count as a split. Each branch point gets one dot.

Crossings between different outputs or paths already separated do not create junctions. Manual waypoints and expanded frames are excluded. Separating overlapping independent runs is pending.
