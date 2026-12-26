# 11GX　枠内の配線の型 / Data types inside structures

For・While・真偽分岐・文字列分岐・順次領域を展開すると、内部のデータ線と分岐点も親と同じ色になります。数値は青、真偽値は緑、文字列は赤紫です。配列は線を太くします。マウスを線に合わせると、送信元、型、接続先と入力番号が分かります。ループ内の出力端子にも型を示します。

型の判定にはその領域の定義を使います。親に同じ ID があっても親の値や型を流用しません。順序だけを示す線は別に扱います。

Expanded loops, Boolean and text branches and sequence steps use the same type colors as the parent diagram. Arrays use thicker lines. Hover over a wire for its producer, type, destination and input number. Each region resolves types locally, even when IDs overlap. Order dependencies are excluded.
