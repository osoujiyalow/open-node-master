# 11AM　時刻と基準年 / Timestamps and epochs

[例題 timestamp](../examples/timestamp.onm) を実行すると、1904年基準の 2082844800 秒と 500000000 ナノ秒が、1970年1月1日 00時00分00.5秒 UTC になる。分離ノードで1904年を選ぶと入力値に戻る。1970年に切り替えると秒は 0 になり、ナノ秒は変わらない。

時刻の内部表現は Unix 秒と、その秒からの経過ナノ秒。基準の 0.5 秒前は秒を −1、ナノ秒を 500000000 と指定する。秒は i64、ナノ秒は u32 の端子につなぐ。秒の範囲超過、基準年の指定漏れ、10億以上のナノ秒はエラーになる。

## English

Run `onm-cli run examples/timestamp.onm`. Choose an explicit UTC epoch on each node. The timestamp node subtracts 2,082,844,800 seconds only for a 1904 input. Splitting adds this offset only for a 1904 output. Connect the primary output for whole seconds and the nanos port for the remainder.

Seconds use decimal strings in JSON to preserve the full signed 64-bit range. Nanoseconds must be in the inclusive range 0 to 999,999,999. To pass a time into a subgraph, pass its two components and construct the timestamp inside.

## ループの枠と配線 / Loop terminals

例題 energy の「電力の矩形積分」をダブルクリックすると青い For 枠が開く。左上の N は親グラフの回数入力を選ぶ欄に移動する。左の前回値は初回のみ初期値を使い、左下の i は 0 から始まる。どちらも枠内のノード入力に配線できる。次回に渡す値を変更するには、ノードの出力から右の「次回値」に配線する。例えば「区間エネルギー」をつなぐと、出力履歴が積算値から各区間の値に変わる。

例題 warmup では順次領域 run の最初の手順で settled を開く。紫の While 枠の右下にある停止条件には真偽値を接続する。停止判定は各回の処理後に行う。反復回数の上限は上部で設定する。クリックで端子を順に選ぶか、出力から入力にドラッグできる。

枠は本体を編集するときに表示される。親グラフではループは一つのノードとして表示される。本体の定義を共有する場合、出力と停止条件の変更は同じ定義を参照するすべての呼び出しに反映される。親側の初期値や回数は個別に保持される。

Open integral in energy or run → settled in warmup. The left terminals provide the previous state and zero-based iteration index. Wire a body output to Next on the right. While also accepts a Boolean on Stop if true. N focuses the parent count selector. Click terminals in sequence or drag between them. Undo restores the prior wiring. Changes to the body affect all uses of that definition. The parent graph still shows one node per loop. The project format is unchanged.
