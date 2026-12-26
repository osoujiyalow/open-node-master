# 11GH　操作パネルの作業位置を復元 / Restore the front panel viewport

自由配置の操作パネルでは、単独と「並べて表示」でスクロール位置を別々に記憶します。初めて一方に切り替えるときは、もう一方の位置を表示できる範囲で引き継ぎます。配線図、タブ、日英表示を切り替えても元の作業位置に戻れます。

記録は開いている文書ごとに限り、ファイルや取り消し履歴に追加しません。再読込や別文書の読み込みでリセットします。手編集で複数部品が重なった文書では、重なりを避けて表示している部品が別の部品の移動で元の座標へ飛ばないよう、位置を確定する際に表示中の配置を反映します。

Free layout remembers independent scroll positions for the full and paired views. The first visit inherits the other view's position within the available range. Returning from the diagram or tabs and switching languages preserve the work area.

Viewport state belongs to the open document. It creates no save data or undo entry and resets on reload. When saved cards overlap, an explicit positioning edit keeps displaced neighbors in their visible locations.
