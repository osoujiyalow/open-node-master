# 11EH　展開したループ内でノードを移動 / Move nodes inside expanded loops

For または While を展開し、ノードの中央を枠内の空き場所までドラッグします。離すと端子と配線が移動します。通常のクリックで本体を開き、端子からのドラッグで配線します。移動途中の Esc で中止できます。大きな図では移動前のスクロール位置を維持します。

枠内の座標は layout.loopPositions に本体IDと版ごとに記録します。本体を別画面で開いたときの位置や実行順には影響しません。共有本体や実行中は移動できません。構造の変更で保存位置が重なった場合は自動配置を表示し、次の移動でその自動配置を基準に保存し直します。配線は簡易経路で、密集した図で他のノードや線との交差をすべて避ける機能はありません。

Expand a For or While frame and drag a node by its center into free space. Pins and wires follow on release. Click to open the body, drag a pin to wire, or press Escape to cancel a move. Large diagrams preserve their scroll position.

The compact coordinates in layout.loopPositions are keyed by body ID and version. They leave execution and the separate body canvas unchanged. Shared bodies and running graphs cannot be moved. If a structural edit makes positions overlap, the next move starts from automatic layout. Simple routing can still cross other wires or nodes in dense diagrams.
