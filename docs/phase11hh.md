# 11HH　枠内の配線で通過回数を確認 / Data transfers in expanded regions

[デバッグ実行](phase11hg.md)で値が渡った配線は、ループ・分岐・順次手順・後始末の中でも緑色になります。線にポインターを合わせると、接続先の入力番号と通過回数が分かります。接続先のノードの説明でも入力別の回数を確認できます。

同じ出力を2つの入力に接続すると、入力ごとに数えます。実行順の指定、未解決の参照、未通過の線は含めません。分岐先や手順の表示を切り替えると、その定義に対応する記録を表示します。

同じ定義を複数の手順で再利用する場合など、どの呼出元での記録か特定できないときは枠内に回数を表示しません。記録の上限に達した場合は表示された回数を下限として扱ってください。

## English

During debugging, green wires show recorded data transfers. Hover over a wire or inspect its target node to read the count for each input slot. Order constraints and missing sources have no count. A repeated or shared definition may combine observations from multiple calls, so its counts are omitted from the preview. Truncated counts are lower bounds.

[分岐と順次領域の試験](../editor/test_region_counts.py) · [ループの試験](../editor/test_inner_counts.py)
