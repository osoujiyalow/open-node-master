# 11AO　選択範囲のループ化と集合 / Wrap in a loop and create sets

[例題 set](../examples/set.onm) で整数の配列 [2,1,2] を集合にすると、要素数は 2 になる。1 と 2 は含まれ、3 は含まれない。入力 source を空配列にし、array の形状を [0] に変更すると要素数は 0 になり、どの検索結果も偽になる。

| 操作 / Operation | 入力 | 出力 |
|---|---|---|
| make_set | 1 次元の整数配列または真偽値配列 | 重複を除いた集合 |
| set_count | 集合 | 要素数 u64 |
| set_contains | 集合と、その要素と同じ型の値 | 含まれていれば真 |

表示順は数値の昇順、真偽値では偽から真。表示順を添字としては使えない。整数の幅と符号を維持する。浮動小数点の配列は対象外。

## English

Run `onm-cli run examples/set.onm`. The set constructor accepts a rank-one integer or Boolean tensor. Equal values collapse into one member. Membership requires the same element type, including integer width and signedness. To try an empty set, clear the values on source and set the shape on array to [0]. Integer output uses decimal strings so even 64-bit values remain exact.

The editor shows the first and last eight members of long sets. Sets, byte sequences and Boolean tensors share a one-million-element budget across displayed outputs. Debug runs with nonempty set outputs use the same limit. Direct set literals and subgraph parameters are not supported.

## 既存の配線を活かして囲む / Wrap existing nodes

例題 [wrap_loop](../examples/wrap_loop.onm) は、初期値 2 に 1 を足して 3 を表示する。次の手順はそれぞれ元の例題から始める。

- **For**　「次の値」を右クリックして「For ループで囲む」を選ぶ。初期値に initial、回数に count を指定する。3 回加算して 5 になる。回数を 0 にすると初期値 2 を返す。
- **While**　「次の値」をクリックし、Shift を押しながら「停止判定」をクリック。選択したノードを右クリックして「While ループで囲む」を選ぶ。初期値に initial、停止条件に done、上限に 3 を指定する。各回の加算後に 4 を超えたか調べ、3 回目に 5 で停止する。上限は 1～100000 回。

外から渡す増分やしきい値は固定入力になる。外側に渡す数値が一つで、状態として引き継ぐ数値も一つの処理が対象。対応する演算に限り、順序線や履歴をまたぐ変換は行わない。出力 ID と接続先を維持し、本体を新しいサブグラフにする。取り消し一回で元に戻る。枠を横切る配線から新規端子を作る操作は未対応。

Start each exercise from **wrap_loop**. The unmodified graph displays 3.

- **For** — Right-click Next and choose **Wrap in For loop**. Select initial and count. Three iterations return 5. Zero iterations return 2.
- **While** — Select Next and Shift-click Stop test. Right-click either and choose **Wrap in While loop**. Select initial and done, with a limit of 3. Each iteration adds one before testing whether the result exceeds four. The third iteration returns 5. The iteration limit ranges from 1 to 100,000.

The editor moves supported operations into a new subgraph, preserves the numeric output ID and its consumers, and keeps other inputs constant across iterations. One numeric state and one outgoing numeric value are supported. History and order links cannot cross the selection. Undo restores the original in one step. Drawing new wires across the frame does not yet create terminals.
