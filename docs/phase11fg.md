# 11FG　直前の実行時間を確認・保存 / Inspect and save the latest run timings

例の early_exit を実行し、ツリーから「実行別レポート」を開きます。正常に終了した通常実行またはデバッグの結果が残っていれば、実行全体の所要時間と経路ごとの時間を自動表示します。外部の[集計用ファイル](phase11fe.md)を開いた後でも「直前の実行に戻る」で戻せます。

- 「計測記録を保存」で run-profile.json を保存します。含まれるのは実行ID、経路IDを含む項目名、単位と時間です。ノードの値や表示ラベルは保存しません。IDに含まれる情報は共有前に確認してください。
- run は実行全体、path は記録された経路ごとの処理時間です。経路の表記が重複した場合は2件目以降に記録順（1始まり）を付けて区別します。親の時間は子の処理を含むため、各行の合計と全体時間は一致するとは限りません。単位は ns です。時計の分解能は実行環境に依存します。
- 実行IDはページ内の連番です。別ページや再読込後の番号は重複し得ます。試験の合否は自動生成しません。記録が1 MiBを超えた場合は保存せず警告します。

After running early_exit, open Run reports. The latest successful run or debug session supplies the timing profile while its result is available. After inspecting an external [report input](phase11fe.md), choose Last run to return. Save profile downloads run-profile.json containing run and path identifiers, units and timings. Check identifiers before sharing. Output values and display labels are excluded.

The run metric covers total time. Each path represents one trace event. Duplicate path labels after the first include the one-based trace position. Parent times include nested work, so avoid summing rows. Units are ns and clock resolution varies. IDs are page-local and may repeat across sessions. No test verdict is inferred. Reports exceeding 1 MiB show a warning and cannot be saved.
