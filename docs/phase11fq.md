# 11FQ　配線と端子から型を読む / Read types from wires and terminals

配線図で、数値は青、真偽値は緑、文字列は赤紫で表示します。配列は太線と白い印のある端子で区別します。端子にポインターを合わせると入出力の方向と型を確認できます。未接続や型を判断できない配線と、専用色がない型は中立色です。色は接続元の型を示します。接続先に渡せるかは「検証」で確認してください。

デバッグで値が通った線は通過表示を優先します。順序線と枠内の縮小図は対象外です。重複したノード ID があると配置が終わらなくなる不具合を修正しました。重複は自動改名せず、型不明として扱います。

Numbers use blue, Booleans green and strings magenta. Arrays use thicker wires and marked pins. Hover over a pin for direction and type. Unknowns, disconnected pins and types without a dedicated color stay neutral. Colors describe the source. Use Check to validate compatibility.

Observed transfers override the type style in debug mode. Order edges and miniature loop diagrams are unchanged. Duplicate node IDs no longer stall layout. They remain ambiguous without automatic renaming.
