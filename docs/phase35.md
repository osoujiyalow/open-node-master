# Phase 3.5　操作パネルと構造編集 / Front panel and structures

配布用の `ONM-Phase11GS.html` をデスクトップブラウザーで開く。[基本の配置・配線操作](phase3.md) と同じ日英のエディターで、旧版の UTF-8 JSON を読み込み、[Phase 4 の v2](phase4.md) で保存する。

Open the built HTML, choose EN and load **waveform** from the example menu. Select **Front panel**, then **Apply & run**. Change Amplitude from 4 to 8 and run again. Move over the plot or focus it and use the arrow keys to inspect individual values. In Diagram, double-click the RC model to edit its For body. Right-click a selection to duplicate its internal wiring or extract a subgraph.

## 波形を試す

1. 左上の例一覧から [waveform](../examples/phase35/waveform.onm) を選び、「操作パネル」→「適用して実行」を押す。
2. 模擬RC回路に矩形波を2周期入力する。初期電圧 0 V、振幅 4 V、応答係数 0.5 で先頭は 2、3、3.5、3.75 V、最後は約 0.2353 V になる。各回の電圧は「前回電圧 ＋ 応答係数 ×（入力電圧 − 前回電圧）」で計算する。
3. 振幅を 8 V に変えて再実行すると全16点が2倍になる。応答係数を 1 にすると矩形波がそのまま出力される。係数 0～1 はこの例の推奨範囲。
4. 横軸は 0 始まりの標本番号。時間間隔は仮定しない。ポインター、左右キー、Home、End で各点を読める。長い配列の線は区間の最小・最大を順番に描画する。カーソルと「配列の値」には元のデータを使う。グラフは実行ごとに更新する。実機からの連続収録は行わない。

## 操作パネルの値

メインの定数を数値、文字列、真偽値、数値配列の入力欄にし、表示ノードを出力欄にする。数値配列は `[1,2,3]` の形式で入力する。入力をまとめて検査し、1つでも不正な値があればどの定数も更新しない。「入力を戻す」は未適用の値を破棄する。適用済みの変更は配線図の「↶」で一括して戻せる。

操作パネルでの実行・保存・検証・配線図への移動・言語切替は入力を先に適用する。配線図のプロパティや構造の設定は「適用」を押してから画面を切り替える。ファイルを開いただけでは実行しない。

## 枠内での編集

ダブルクリックまたは右クリックの「内部を開く」で、キャンバスを対象の構造に切り替える。親へ戻るには枠左上の矢印を使う。共有定義の変更は同じ ID と版の全呼出に反映される。

| 構造 | 枠内での操作 |
|---|---|
| For | 回数・初期値の接続元、次の状態を返す出力を選ぶ。内部にノードを追加して配線できる |
| While | 初期値・出力・停止条件・反復上限を指定する。上限は 1～100000 |
| 順次領域 | タブで手順を選び、追加、並べ替え、取り外し、後始末の編集を行う。新しい手順は受け取った値をそのまま返す。取り外しても定義は保持する |
| ケース | 文字列キー、対応する同じ型の定数値、既定値を編集する。値は JSON 形式。列挙型やケースごとの任意の処理領域は未実装 |

## 右クリック

ノードはラベル変更、内部配線ごと複製、サブグラフ化、削除に対応する。複製時は選択範囲内の配線と順序指定を複製先に結び直し、選択外のノードとの線は複製しない。未接続の入力は必要に応じてつなぎ直す。入力端子では配線解除、出力端子では表示ノードの接続など、空白ではノード追加や全選択ができる。Ctrl+D で複製、Ctrl+A で全選択、F2 でラベル編集、Shift+F10 でメニューを開く。

## ビルドと試験 / Build and tests

Rust stable、Python 3.10 以降を使用する。試験には Python Playwright と Chromium が必要。配布 HTML は追加のインストールを必要としない。

```sh
rustup target add wasm32-wasip1
python3 editor/build.py
python3 editor/test_browser.py
python3 editor/test_frames.py
python3 editor/test_workbench.py
```

出力は `target/ONM-Phase11GS.html`。試験はオフラインの Chromium に HTML をメモリーから読み込む。日本語入力は合成イベントで検査する。Windows のファイル直接起動、日本語 IME の実際の候補選択と取消は [シナリオ11](requirements/scenarios.md) に沿った実機確認が残る。
