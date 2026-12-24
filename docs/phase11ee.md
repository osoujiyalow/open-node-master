# 11EE　デバッグ画面の呼び出し履歴 / Debugger call history

デバッグの「呼び出し履歴」を開くと、開いた時点の記録を開始順に100件ずつ表示します。ステップ実行の途中でも確認できます。実行が進んだ場合は閉じて開き直すと更新されます。強制停止などで終了記録がない呼び出しは未完了です。ブラウザーでの収録は1万呼び出しまたは8 MiBまでで、上限による欠落は警告します。

「記録を開く」で[CLIで収録したJSON](phase11ed.md)を確認できます。上限は8 MiBです。読み込み時にグラフを実行しません。親と非同期起動元は別の列に表示し、開始記録が見つからないIDには ? を付けます。外部記録でグラフ指定がない場合は「指定なし」です。読み込みに失敗すると直前の表示が残ります。「デバッグ履歴に戻る」で元の記録に戻れます。

Open Call history in the debugger for a snapshot in start order, 100 calls per page. Reopen to refresh. A forced stop may leave calls incomplete. Browser capture warns when it cuts off at 10,000 calls or 8 MiB.

Open events reads a [CLI recording](phase11ed.md) up to 8 MiB without executing a graph. Parent and async origin are separate. A question mark identifies references with missing starts. Omitted graphs appear as Unspecified. A failed import keeps the previous view. Show debugger snapshot restores the original rows.
