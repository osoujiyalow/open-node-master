# 11HG　分岐と順次領域のデバッグ / Debug branches and sequence steps

真偽分岐・文字列分岐で確認する分岐先を選ぶか、順次領域で手順または後始末の「配線を表示」を押します。内部のノードにフォーカスして F9 で停止点、Shift+F9 でプローブを切り替えます。デバッグ表示では右クリックまたは Shift+F10 からも設定でき、プローブの履歴を開けます。

- 表示した分岐先の設定を変えても、実行する分岐は配線された条件で決まります。設定は定義 ID、版、ノード ID の組み合わせで管理します。
- 実行が表示中の専用の定義で止まると、親の配線図にとどまり、該当ノードを黄色で示します。プローブで記録した直近の値はノードの説明に表示します。
- 共有定義では、停止点・プローブ・履歴がすべての呼出元に共通であることをメニューに表示します。別の呼出元の値や停止箇所を、今見ている枠に結び付けません。

## English

Focus a node in a branch, sequence step or cleanup preview. Press F9 to toggle a breakpoint or Shift+F9 to toggle a probe. In debug view, right-click or press Shift+F10 for the menu and probe history. Execution follows the wired selector. Settings and history belong to one version of a definition. The current position and latest value appear inline only when a single call path identifies that preview.

[日英の試験 / Regression test](../editor/test_region_debug.py)
