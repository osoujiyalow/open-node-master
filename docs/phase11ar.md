# 11AR　配列を For で積算 / Sum an array in a For loop

例題 [energy](../examples/phase25/energy.onm) を開き、「模擬電力」を右クリックして「配列を For で積算」を選ぶ。追加されたループの最終値の出力を右クリックし、表示器を作って実行すると、10 ＋ 12 ＋ 14 の合計 36 を確認できる。もとの電力標本の配線はそのまま残る。

- 要素数が回数、0 が初期値になる。枠内では反復番号で要素を取り出し、前回の合計に加える。空配列なら本体は動かず 0 を返す。
- 生成したノードと配線は普通の For と同じように編集できる。生成した部分をまとめて取り消せる。表示器の追加は別の操作。
- 対象は単一の数値配列。型付きベクトル、テンソル、長さが異なる複数配列の扱い、回数上限の指定はこの操作に含まない。回数上限は 100000。実行時のデータ量によってはそれより小さい配列でも LIMIT が発生する。

In **energy**, right-click **Simulated power (W)** and choose **Sum array in For loop**. Add a display from the new loop output and run. The three samples total 36. Existing consumers remain wired.

The editor connects array length to the count, uses zero as the initial value, and indexes one element per iteration. An empty array returns zero. The generated graph is editable and can be undone as one action. A display is a separate edit. This operation accepts one numeric array and does not configure a shorter count, multiple arrays, typed vectors or tensors. The execution budget can be reached before the 100,000 iteration limit.
