# 11AS　For の固定配列 / Fixed arrays in For loops

[配列の積算](phase11ar.md)で、ループ内の要素取得だけに配列を渡す場合、反復中は元の配列を読み取る。3,000 要素を 3,000 回複製すると要素だけで 72,000,000 バイトとなり、従来の累積 64 MiB 制限に達していた。今回、その複製と反復ごとの全要素検査を省く。

- 回数が 0 なら要素を読まない。添字が不正なときは該当する反復とノードを報告する。
- 配列全体を別の処理に渡す場合や、配列そのものを本体の出力に指定する場合は通常の複製と容量計算を維持する。While は対象外。
- 検査結果の共有範囲は一つの For 呼び出し。同じ配列を複数のループに渡す場合はそれぞれで検査する。実行回数、容量、実行ノード数の上限は変わらない。

When a For body uses a fixed numeric array only as the array operand of Index, the engine checks the array once per loop invocation and borrows it across iterations. It still checks each requested index. Zero iterations skip element access. Whole-array consumers, returned arrays and While loops retain their usual allocation accounting. The document format and execution limits are unchanged.
