# 11AT　配列の先頭から指定件数まで積算 / Bounded array sum

例題 [energy](../examples/phase25/energy.onm) の「模擬電力」を右クリックし、「上限を指定して配列を積算」を選ぶ。2 を入力してループを作成し、ループ出力の右クリックで表示ノードを接続する。実行すると先頭の 10 と 12 を足した 22 が表示される。全件を使いたいときは従来の [配列を For で積算](phase11ar.md) も使える。

- 上限は 0～100000 の整数。配列長が上限より小さければ全件を使う。空配列や上限 0 では本体は実行されず、初期値がそのまま返る。
- 生成した回数の下限 0 と積算の初期値は別々の定数。初期値を変更しても反復回数は変わらない。
- 対象は単一の数値配列。複数の配列を同時に展開する機能は含まない。

In **energy**, right-click **Simulated power (W)**, choose **Sum array with a limit**, enter 2 and create the loop. Connect a display to the loop output. Running the example adds 10 and 12 to give 22.

The count is the smaller of the array length and the specified integer limit (0 to 100,000). Empty input or a zero limit returns the initial value without executing the body. The count uses a separate lower bound of zero, so changing the initial sum does not affect the number of iterations. This command handles one numeric array.
