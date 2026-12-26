# 11HI　枠内の配線からデバッグする / Debug a wire inside an expanded structure

ループ・真偽分岐・文字列分岐・順次領域の内部配線を表示します。データが通る線を右クリックし、「プローブを追加」または「ブレークポイントを設定」を選びます。接続元のノードに印が付きます。キーボードでは[接続元のノードを選んで操作](phase11hg.md)できます。

同じ出力を複数の入力に渡している場合、設定は接続元に1つです。通過回数は[入力ごと](phase11hh.md)に確認できます。複数の接続元の線が重なる場所では ID を確認して選んでください。共有する定義ではほかの呼出箇所にも設定が適用されます。

実行順を指定する線や、接続元が不明な赤い短線は対象外です。メニューを開いた後に表示先や接続先が変わった場合は、対象の線をもう一度選びます。

## English

Right-click a data wire in an expanded loop, branch or sequence step to add a probe or breakpoint on its source node. At a crossing, choose the source ID. Settings belong to the definition version and apply to all its callers. Run-after edges and missing-source stubs have no probe action.

[日英の試験 / Regression test](../editor/test_region_wire_menu.py)
