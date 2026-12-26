# 11HC　展開した枠内の循環経路 / Cycle paths in expanded structures

For、While、真偽分岐、文字列分岐または順次領域を展開します。順次領域では対象の手順の「配線を表示」を選びます。「循環経路」を押して検査し、一覧を閉じると、枠内でも検出した経路を赤い破線でたどれます。線にポインターを合わせると、接続元・接続先と、入力または先行ノードの番号を確認できます。

検査は循環するグラフごとに1経路を報告します。同じノードを2つの入力につないでも、報告された入力だけを強調します。データを渡す線と実行順を決める線では、破線の間隔と番号の数え方が異なります。検査だけなら内部のスクロール位置を維持します。配線を修正した後はもう一度検査してください。

## English

Expand a loop, a Boolean or text branch, or a sequence step. Choose **Cycle paths**, then close the report. Red dashes mark one reported path per cyclic graph. Hover over a marked wire to see its input or run-after slot. The two lists are numbered independently. Only the exact definition version and reported slot are marked. Check again after editing.

[ED-008](requirements/operation-specs.md) · [回帰試験 / Regression test](../editor/test_inner_cycles.py)
