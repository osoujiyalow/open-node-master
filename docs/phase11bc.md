# 11BC　文字列ケースの展開 / Inspect string cases in place

例題 [bilingual](../examples/bilingual.onm) の「模擬測定値」の ＋ を押す。親画面の配線を見ながら「測定開始」なら 20、「校正」なら 10、既定なら 0 と確認できる。

ケースを切り替えても入力は変わらない。「操作」が「測定開始」のときは、画面で「校正」を確認していても実行結果は 20 × 2 ＋ 2 で 42。キーや値を変更するときはケースの編集画面を開く。

Open **bilingual** and expand **Simulated reading** with +. Inspect the entry for Start (20), Calibrate (10) or the default (0) without leaving the parent graph. The preview is independent of the selector input. With the original input, running the graph still gives 42. Use the editor to change keys or values.

左右の矢印で前後のケースへ移動する。選択欄には 100 件ずつ表示し、Page Up と Page Down でまとめて移動できる。長いキーの表示は省略するが、判定と保存には元の文字列を使う。

Use the left and right arrow keys to move between cases. The list shows up to 100 entries per page. Page Up and Page Down move by 100 entries. Shortening long labels for display preserves the original keys for matching and saving.
