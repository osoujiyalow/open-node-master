# 11HQ　分岐・手順・後始末の枠内でノードを移動する

[移行 UI 要求](requirements/migration-ui.md)と ED-003・018、CTL-003・005 に沿って、ループと同じ配置操作を、単独で使っている分岐・手順・後始末にも追加した。

## 試し方

1. [文字列分岐](audit/phase11hq/text_branch.onm)の ＋ を押す。または[順次領域](audit/phase11hq/sequence.onm)を展開し、手順 1 の詳細を開く。
2. 加算ノードの中央を空きスペースへドラッグする。ドラッグ中の Esc で取り消せる。クリックだけなら内部の編集画面を開く。
3. Tab でノードにフォーカスを合わせ、Alt＋矢印で 4 px ずつ動かす。移動直後の Delete で親が消えないことも確認できる。
4. 「自動配置」を押すと、表示中の定義の枠内の配置だけが初期状態に戻る。Undo で手動配置に戻せる。
5. 保存して開き直し、同じ位置と結果が得られることを確認する。例の出力は文字列分岐が 12、順次領域が 11。

| 文字列分岐 | 順次領域 |
|---|---|
| ![選択中の加算ノードと入力配線](audit/phase11hq/text_branch-ja.png) | ![手順の配置変更](audit/phase11hq/sequence-ja.png) |

## 保存と制約

- [ループの枠内配置](phase11eh.md)と共通の `layout.loopPositions` に定義 ID・版・ノード ID ごとの座標を保存する。内部を開いたときの座標、実行順、端子 ID、別の版は変更しない。
- 枠外や別のノードと重なる位置には移せない。構造が変わって保存済みの位置が使えなくなった場合は自動配置を表示する。配線経路の調整は処理量を制限しており、密集した配線の交差をすべては解消できない。
- [日英の試験](../editor/test_region_move.py)で、4 種類の領域、変換中の保護、共有時の編集制限、ドラッグの取消、移動後の Delete、履歴と再読込を確認する。オフライン Chromium と模擬 IME を使用した。

## English

Drag a node inside a private [branch](audit/phase11hq/text_branch-en.png) or [step](audit/phase11hq/sequence-en.png). Press Esc to cancel or focus a node and use Alt + arrow keys to move it by four pixels. Auto layout clears only the current body's compact positions. The full editor layout and execution are unchanged.
