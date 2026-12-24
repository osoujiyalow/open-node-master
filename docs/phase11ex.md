# 11EX　入力端子ごとの通過回数 / Observed transfers per input

デバッグ中や終了後に、グラフ上の入力端子にカーソルを合わせます。端子の元の説明に、1から始まる入力番号と、そこまでに観測した転送の回数を追加します。[配線再生](phase11ew.md)で記録の時系列も確認できます。

同じ出力を2端子に配線した場合も別々に数えます。同じサブグラフの同じ版への呼び出しは合算します。実行順だけの線や未観測の線に回数を表示しません。記録上限に達した場合は「以上」と示し、打ち切り後の通過を推測しません。再実行で集計をリセットします。

Hover over an input socket with debugging open to see its original hint, one-based slot and observed count. [Replay wires](phase11ew.md) shows the timeline. Repeated connections count separately. Calls to the same graph version accumulate across frames. Order links and unobserved paths have no counts. Truncation marks observed totals as lower bounds. Starting a new run clears them.
