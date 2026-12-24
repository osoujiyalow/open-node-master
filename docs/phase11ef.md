# 11EF　デバッグ履歴をJSONで保存 / Save debugger events as JSON

[呼び出し履歴](phase11ee.md)を開き、「履歴を保存（JSON）」を押します。開いた時点の開始・終了イベントを発生順に保存します。サブグラフのIDと版、呼び出しID、親・起動元、終了状態を含みます。端子値、ノードのラベル、プロジェクト名は含めません。グラフIDに機密情報がないか共有前に確認してください。

一時停止などで未完了の呼び出しがある場合や記録上限に達した場合、ファイル名に partial が付きます。記録していない終了イベントは補いません。上限による打ち切りはJSON内に記載されないため、ファイル名と画面の警告を確認してください。空の履歴、外部記録を表示中、8 MiB超では保存できません。

保存したファイルは同じ画面で開くか、次のコマンドで確認できます。

```sh
onm-cli call-history call-history.json
```

In [Call history](phase11ee.md), select Save events (JSON) to download the events captured when the dialog opened. The file preserves event order, invocation IDs, graph IDs and versions, parent and origin links, and recorded outcomes. Port values, node labels and document names are excluded. Check graph IDs before sharing.

An unfinished call or a capture limit adds partial to the filename. Missing ends remain absent. Truncation is indicated by the warning and filename only. Saving is disabled for empty snapshots, imported views and files over 8 MiB. Reopen the download in the dialog or use the command above.
