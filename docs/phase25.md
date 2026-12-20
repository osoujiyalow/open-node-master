# Phase 2.5　再利用できるサブグラフと反復処理

[Phase 2の実行例](phase2.md) と同じRust環境で、次のコマンドをリポジトリ直下から実行する。入力はUTF-8 JSON。計算はすべて模擬データで、外部プログラムや機器にはアクセスしない。

```sh
cargo run --locked -p onm-cli -- check examples/phase25/inspection.onm
cargo run --locked -p onm-cli -- --trace run examples/phase25/inspection.onm
cargo run --locked -p onm-cli -- --lang en --jobs 4 run examples/phase25/calibration.onm
cargo run --locked -p onm-cli -- run examples/phase25/energy.onm
cargo run --locked -p onm-cli -- run examples/phase25/warmup.onm
```

## 温度判定を部品にする

[inspection.onm](../examples/phase25/inspection.onm) の「温度判定」には測定値と上限を入力する。出力「差」は数値、「超過」は真偽値。27.5 °C と 25 °C を渡した場合、表示ノードが次の結果を返す。

```json
{"difference_c":2.5,"over_limit":true}
```

呼出側の配線は次の2ノードで構成する。主出力は inspect 自身から取り出し、追加出力は port から取得する。port を増やしても同じ呼出は再実行されない。

```json
[
  {"id":"inspect","op":{"call":{"id":"温度判定","version":1}},"inputs":["reading","threshold"]},
  {"id":"alarm","op":{"port":{"id":"超過"}},"inputs":["inspect"]}
]
```

- プロジェクトの subgraphs 配列に id、version、graph、output を持つ定義を登録する。output は内部のノードID。exports は任意の追加出力ID列。公開していないノード、存在しないID、出力の重複は拒否する。
- param の index は0から連続する入力位置。ty は number、bool、text、array のいずれか。通常の call は末尾の引数を省略できるが、省略した位置には同型の default が必要。明示した0や false は上書きしない。ループと順次領域は全引数を必要とする。
- 呼出先はIDと版の完全一致で決まる。パラメータの位置と型は同一版で固定する。順番を変えるときは版を上げる。ラベルや表示言語を変更しても参照は変わらない。入力の名前付き配線、別ファイルの読込、動的呼出、再帰、GUIでの部品化は未対応。
- 定義ごとに実行計画を再利用し、各呼出で新しい局所値を使う。未使用の定義も check で検証する。内部の display は親の出力に混入しない。トレースの例は inspect/温度判定@1/超過。計測時間は呼出側が子の処理時間を含む。

## ほかの実行例

| 入力 | 検証できる動作 | 期待結果 |
|---|---|---|
| [calibration.onm](../examples/phase25/calibration.onm) | 圧力換算の版1・版2から共通の換算部品を呼び出す | 53.125 bar と 50 bar、差 −3.125 bar |
| [energy.onm](../examples/phase25/energy.onm) | 電力標本を0.5秒間隔で積算。前回値と追加引数を反復本体に渡す | 平均12 W、積算履歴 [5,11,18,24] J |
| [warmup.onm](../examples/phase25/warmup.onm) | 20 °C から目標28 °C との差を毎回半減。許容差未満で終了し、読出しと模擬後始末を行う | 4回で27.5 °C、残差0.5 °C |

## 実行規則と制限

- for_loop の入力順は回数、初期状態、追加引数。while_loop は初期状態、追加引数。両者の body は状態、0起点の反復番号、追加引数を受け、主出力を次の状態として渡す。反復を越えて保持する状態は1個で、実行間で共有しない。
- for_loop の回数は0〜100000の整数。0回なら初期値。数値状態の for_loop に直接 history をつなぐと反復後の値を配列で取得できる。初期値は含めない。while_loop は本体の stop が指す真偽値を実行後に判定する。max_iterations は1〜100000。上限で終了条件が偽なら ITERATION_LIMIT とし途中結果を公開しない。
- sequence は1入力で、空でない steps の各処理がすべて完了してから主出力を次へ渡す。処理が失敗したら後続を飛ばす。任意の cleanup には元の入力を渡して一度呼び出す。後始末も失敗した場合は先行エラーを優先する。資源上限やプロセス停止時の完遂を保証しない。
- array は数値入力列から1次元配列を作る。size、index、append、sum は長さ、0起点の要素取得、末尾追加、総和。配列は有限の f64 を最大100万個。空配列の総和は0、範囲外や小数の添字は INDEX。subtract は左から右を引く。
- ルートの通常演算だけの段階で並列処理を行う。サブグラフ呼出や反復を含む段階とその内部は逐次処理する。入れ子は32段、全実行の記録上限は100万ノード。配列や文字列の結果・トレースID等の累積予算は64 MiB。実メモリ全体の上限ではない。
- schema_version は暫定版1を継続する。subgraphs 省略時は空として以前の例を読める。旧エンジンに新しい定義を渡すと拒否される。正式な保存形式と移行はフェーズ4で扱う。

## English

Use the commands above with `--lang en` before the command. Run `search subgraph` or `search SUB-002` to find nodes. A call resolves a local definition by exact ID and version. Inputs bind by zero-based parameter index. Trailing defaults apply only to missing arguments. Wire the call directly for its main result or use a port to read another exported node from the same invocation.

Loops pass state, index and extra arguments to their body. While stops after a true condition. Sequence passes each step's result forward and invokes cleanup with the original input. Use `--trace` to inspect nested paths. This version supports pure computation with simulated data. It does not load LabVIEW files or control devices.
