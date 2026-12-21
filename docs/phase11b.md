# 11B　診断と通信の回復 / Diagnostics and recovery

## 読み取りの再試行

既存の `Instrument::query` は再試行しない。再試行を許す呼出元は、ホスト側で読み取り期限を設定し、`query_with_read_retries` の最後の引数に追加回数を指定する。例えば 2 なら最初の読み取りと合わせて最大 3 回の試行になる。コマンドの送信は最初の 1 回に限定する。短い書込みを完了するための続きの送信は、先頭からの再送とは区別する。

- 読み取りのタイムアウトまたは一時的な読み取り不可だけを再試行する。未完のバイト列を保持するため、UTF-8 の途中で分割されても同じフレームとして復元できる。
- フレーム全体で改行込み 4,096 バイトまで。上限まで改行が届かなければ打ち切る。途中の再試行で上限をリセットしない。
- 送信やフラッシュに失敗した場合、または最終的に応答を復元できない場合は、次の問い合わせの前に再接続する。許可のない問い合わせは機器に送らない。

The default query has no retries. Set a host read deadline before opting into `query_with_read_retries`. A limit of two permits two extra read attempts after a timeout or WouldBlock. Only the remaining response is read. The command is never replayed. Partial UTF-8 bytes count towards the same 4,096-byte frame limit including the newline. Reconnect after a failed write, flush or incomplete reply.

## 診断 API / Diagnostic API

- `onm_core::diagnostics::Failures::merge_indexed` に元の入力番号を渡す。完了順に依存せず、同一発生 ID の最初の診断を残す。同じ分類でも別の発生 ID は別件として扱う。
- `trace` は原因列を返し、根本原因、参照先なし、循環を区別する。`Failure::locate` は元のグラフ版とノードを検索する。削除後も元の ID は参照可能。
- `with_warnings` は失敗を成功扱いにしない。`Lang::explain` は診断コードと定型文を使い、任意の生データやノード文字列を含めない。コードには固定の識別子を使う。
- `onm_core::recovery::cleanup` は取得順を逆にたどり、各資源の解放結果と、主原因・関連失敗を保持する。

Use original input indices for deterministic error merging. Occurrence IDs distinguish independent failures with the same code. Cause traversal stops at the root, a missing ID or a cycle. Warnings preserve errors. Use fixed error codes with localized explanations. Cleanup attempts each release in reverse acquisition order and retains all outcomes.

これらは追加 API であり、従来のグラフ実行 API は引き続き先頭の診断を返す。実機は使用せず模擬ストリームで検証する。

These APIs are additive. Existing graph execution still returns a single primary diagnostic. Instrument tests use simulated streams.
