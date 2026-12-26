# 11HP　分岐・手順・後始末の枠内にノードを追加する

[移行 UI 要求](requirements/migration-ui.md)と ED-001・002、CTL-003・005 に沿って、分岐や手順を開いたまま定数や演算を追加し、未使用のノードを削除できるようにした。

## 「停止」の計算を 10 + 2 から 10 + 9 に変える

1. [最初の例](audit/phase11hp/start.onm)を開き、文字列分岐の ＋ を押す。「停止」が選ばれ、出力は 12 になる。
2. 右上の「＋ 枠内に追加」を押し、定数を選んで追加する。新しい 0 の鉛筆ボタンで値を 9 に変える。
3. 加算を右クリックし、[入力 2 を外す](phase11ho.md)。定数 9 の右端と加算の入力 2 を順にクリックする。
4. 未使用になった定数 2 を右クリックするか、フォーカスして Shift+F10 を押す。削除対象を確認し、「削除」を選ぶ。
5. 実行すると 19 になる。[完成例](audit/phase11hp/done.onm)と比較できる。保存時にキーが並び替わっても、「停止」は「処理」第 2 版を呼ぶ。「測定開始」は第 1 版のまま。

| 追加前 | つなぎ直して未使用の定数を削除した後 |
|---|---|
| ![追加前](audit/phase11hp/start-ja.png) | ![変更後](audit/phase11hp/done-ja.png) |

## 操作範囲と確認

- 真偽分岐、文字列分岐、順次領域の各手順と後始末が対象。数値・真偽値・文字列・数値配列の定数と、[枠内で配線できる演算](../editor/loop_input.js)を追加できる。追加位置は自動。共有定義は枠内で変更できない。
- 接続済み、出力に指定されたノードや停止点・プローブの対象は直接削除できない。追加・値編集・削除は各 1 回の Undo で取り消せる。確認中に同じ ID の別のノードへ差し替わった場合は削除しない。
- [日英の試験](../editor/test_region_nodes.py)で入力変換中の保護、表示中の版、親と共有の保護、履歴、保存後の実行先と結果を検証した。日本語入力は Chromium の模擬イベントを使った。日英の保存データが一致し、完成例は CLI でも 19 を返した。

## English

Open the [starting example](audit/phase11hp/start-en.png) and expand the text branch. Use **+ Add inside** to create a constant, set it to 9 and reconnect input 2 of Add. Right-click the unused 2 and choose Remove. The [finished branch](audit/phase11hp/done-en.png) returns 19 after reloading. The same actions work in a private sequence step or cleanup.
