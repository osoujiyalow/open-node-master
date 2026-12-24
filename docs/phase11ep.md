# 11EP　循環経路から接続先へ移動 / Go to cycle targets

プロジェクトツリーで「循環経路」を開きます。配線図を実行せず、入力と先行ノードの指定を各グラフ内で調べます。循環しているグラフごとに1経路を取り出し、100辺ずつ表示します。各行の「接続先へ」で対応する版とノードを開きます。

番号は画面上では1から、[CLIのJSON](phase11eo.md)では0から数えます。参照先が欠けて解析できない場合は診断を表示します。サブグラフ間の再帰は検査対象外です。移動で編集画面が変わるため、必要な下書きは先に適用してください。

Choose Cycle paths in the project tree. The viewer inspects input and run-after dependencies without executing the document, showing one cycle per affected graph and up to 100 edges per page. Go to target selects the matching graph version and node.

Slots start at one in the UI and zero in [CLI JSON](phase11eo.md). Missing references produce a diagnostic. Cross-graph recursion is outside this check. Apply drafts before navigating away.
