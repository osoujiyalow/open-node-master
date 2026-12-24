# 11CD　分岐の枠内表示 / Preview branch diagrams

`conditional_regions` の「操作別の処理」で ＋ を押します。「測定開始」の内部が表示されます。一覧から「停止」を選び、実行しても状態は「測定中 / Running」のままです。表示の選択は入力を書き換えません。「開く」で分岐先へ移り、内部ノードを押すとそのノードを選択した状態で移ります。

In **conditional_regions**, expand **Command handler** with +. Choose 停止 in the preview. Running still shows 測定中 / Running because the actual input is 測定開始. Open enters the displayed subgraph. Clicking an inner node selects it there.

- 初期表示は直結した定数に合わせます。未知の文字列は既定、計算式などで値が未確定なら先頭を表示します。表示は実行履歴を表しません。
- A direct constant determines the initial preview. Unknown text selects the default. Computed conditions initially show the first choice. The preview does not report the executed path.
- 既定を含めて20件ずつ表示します。参照先が解決できない場合は開けません。切替はプロジェクトや編集履歴に保存されません。
- Pages contain at most 20 entries including the fallback. Unresolved references cannot be opened. Preview choices do not change the project or undo history.
