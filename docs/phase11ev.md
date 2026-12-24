# 11EV　記録した配線の通過を再生 / Replay observed transfers

プロジェクトツリーで「配線再生」を押し、[実行時に記録したJSON](phase11eu.md)または[サンプル](../examples/transfers.json)を開きます。プロジェクトを実行しません。記録のグラフ名と版を使い、開いている文書とは独立に表示します。

「再生」で時刻順に進み、「1件進む」で同時刻の入力も個別に確認できます。倍率を変えると先頭に戻ります。接続先の入力番号は1から表示します。配線ごとの合計は100件ずつ表示します。欠落の警告がある場合、記録された範囲のみの合計です。

画面更新の間隔より短い転送はまとめて進みます。現在の表示は最後に通った配線です。ナノ秒単位は記録の精度であり、ブラウザーの表示更新精度ではありません。記録と解析後の表示データの上限はそれぞれ8 MiBです。

Choose Replay wires in the project tree. Open a [CLI trace](phase11eu.md) or the [sample](../examples/transfers.json). The viewer uses the recorded graph and version without executing or changing the open document.

Play advances by recorded time. Step examines individual transfers even at identical timestamps. Changing speed rewinds. Slots start at one and counts appear in pages of 100. Incomplete traces show only observed totals. The browser may group events between updates and show the last wire reached. Nanosecond timestamps do not imply nanosecond display timing. Input and prepared data each have an 8 MiB limit.
