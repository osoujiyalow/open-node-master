# 11CC　分岐の新規作成 / Create a branch

新規のメイン図で「制御」の「文字列分岐」をクリックするか、図へドラッグします。「実行」を押すと1が表示されます。左の定数を「停止」に変更すると0になります。中央の分岐を選び「分岐表を編集」で独自のキーを登録できます。

On a new main diagram, click **Text branch** under **Control** or drag it onto the canvas. Run to see 1. Change the constant to Stop to see 0. Select the middle node and choose **Edit branches** to add your own keys.

| 種類 / Template | 1 | 0 |
|---|---|---|
| 真偽分岐 / Boolean branch | true | false |
| 文字列分岐 / Text branch | 測定開始, Start | 停止, Stop, その他 / fallback |

1回の操作で入力定数、分岐、表示器、独立した二つのサブグラフを追加します。元に戻すとまとめて取り消せます。サブグラフ内で追加した場合、既存の主出力や停止条件は変更しません。内部の表示器はメイン図の結果一覧には追加されません。

One undoable edit adds the input, branch and display with two fresh subgraphs. In a subgraph, existing primary output and stop references are preserved. Internal displays do not become top-level results.

[分岐表の編集 / Edit mappings](phase11ca.md) · [検索 / Search](phase11cb.md) · [実行規則 / Execution](phase11bz.md)
