# 11FJ　ループ内の配線に通過回数を表示 / Show transfer counts inside expanded loops

For・While の枠を展開してデバッグすると、実際に入力が届いた線が緑に変わります。接続先のノードにカーソルを合わせると、入力ごとに何回届いたか確認できます。番号は1から始まります。同じ出力から複数の入力に配線しても区別します。停止点の直前に届いた入力も数えます。

順序だけの線や未観測の入力には回数が付きません。記録の打ち切り時は下限を表示します。共有本体を個々の呼び出し元に帰属させないため、枠内では共有本体の回数を表示しません。定義全体の合計は[配線再生](phase11ew.md)で確認できます。

While debugging an expanded For or While loop, observed wires turn green. Hover over a receiving node for counts per one-based slot, including inputs delivered just before a breakpoint. Repeated connections count separately. Order links and unobserved inputs have no count. Truncation marks totals as lower bounds. Shared bodies omit inline counts to avoid attributing another caller's observations to this loop. [Replay wires](phase11ew.md) shows totals by definition.
