# 11FI　For・Whileの枠内で停止点とプローブを設定 / Debug inside expanded For and While loops

1. For または While を展開します。Tab キーで本体のノードにフォーカスを移します。
2. F9 で停止点（赤）、Shift+F9 でプローブ（青）を切り替えます。設定は本体の定義ID・版・ノードIDごとに管理します。
3. デバッグを開始して続行します。単独で使用される本体の内部で止まったときは枠を開いたまま停止位置を黄色で表示します。プローブを設定したノードにカーソルを合わせると直近の確定値を確認できます。ウォッチの位置ボタンで本体の定義画面に移れます。

同じ本体を共有するループには同じ設定が適用されます。どの呼び出しで止まったかを取り違えないよう、共有時は本体の定義画面に移動し、親の枠では停止位置と直近値を表示しません。プロジェクト文書は変更しません。

Expand For or While and use Tab to focus a child. F9 toggles a red breakpoint, Shift+F9 a blue probe. Start debugging and continue. A pause in an unshared body keeps the expanded loop visible and marks the current node in yellow. Hover over a probe for the latest completed value. Locate in Watch opens the full definition.

Settings belong to the body ID, version and node. Shared calls use the same settings. Pauses in shared definitions open the definition view. The parent frame suppresses current position and latest value to avoid attributing them to the wrong caller. The project stays unchanged.
