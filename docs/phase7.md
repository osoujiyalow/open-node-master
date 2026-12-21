# Phase 7　コード変換 / Code conversion

このページはフェーズ7の基本構文を説明する。[フェーズ7.5の対応範囲](phase75.md) に反復、分岐、配列、文字列、複数関数の追加仕様がある。

エディターと CLI は同じ Rust 製の変換器を使う。ソースを構文解析し、名前と型を解決して検証済みの ONM v2 を生成する。取り込んだ関数はサブグラフになる。変換時にソースの実行、モジュールのロード、マクロの展開、ビルド、グラフの自動実行は行わない。

Open ONM-Phase11AN.html, select EN, then Convert. Pick Python or Rust, choose Use example and Import. Close the dialog, set the input constant to 20 and run the diagram to get 42. Double-click the function call to edit the body. Reopen Convert, choose the target language, export and download the generated function. For a flat graph, select the affine example. See [Phase 7.5](phase75.md) for additional supported forms.

## まず試す

1. `ONM-Phase11AN.html` を開き、上部の「変換」を選ぶ。Python を選び「例を入力」または [gain.py](../examples/conversion/gain.py) を開く。ファイルを開くだけでは取り込まない。
2. 「Python → ONM 取り込み」を押す。未保存の作業があれば置換前に確認する。未対応のコードには診断を表示し、現在の配線図を維持する。
3. ダイアログを閉じる。メインに入力定数 x、関数呼出、表示ノードが並ぶ。入力は初期値 0 で結果は 2。定数を 20 に変えて適用し、「実行」すると 42 になる。関数呼出をダブルクリックすると乗算と加算の配線を確認できる。
4. 「変換」で Rust を選択し「ONM → Rust 書き出し」を押す。生成コードを確認してダウンロードする。出力対象は現在の配線図。左のソース欄を編集した場合は再度取り込む。
5. 逆方向は [gain.rs](../examples/conversion/gain.rs) で試せる。関数を使わない例はサンプル選択の [affine](../examples/conversion/affine.onm) から両言語へ出力できる。初期例 bilingual は文字列やケース、複数の表示を含むため対象外。

## 対応範囲

| 項目 | フェーズ7の仕様 |
|---|---|
| Python 入力 | 引数と戻り値の型を付けた関数1個。float と bool の引数、代入、return。トップレベルは代入列と最後の式、または print に渡す式を結果として取り込む。標準出力への書込みは再現しない |
| Rust 入力 | fn または pub fn 1個。f64、bool、制約付きの i8 と i32。let、末尾式または return |
| 共通 | 有限の数値、真偽値、変数、括弧、負の数値リテラル、四則演算、数値の大なり比較。識別子は ASCII と日本語の一部。結合文字を含む識別子には未対応 |
| 出力 | 標準機能のみで使う Python 3.11+ または Rust 1.85+ 向けの関数 calculate。単一表示の平坦な数値・真偽値グラフ、または取り込んだ関数と所定の呼出構造に対応 |
| 未対応 | 任意の関数呼出、import、外部依存、一般のマクロ、再代入、分岐、反復、文字列、配列、任意のサブグラフ階層、複数表示、機器操作 |
| 上限 | ソースは UTF-8 で 64 KiB まで。先頭 BOM と CRLF を受理。引数64、代入512、関数内ノード1024まで。式の深さ、トークン数にも制限あり |

**書き出すのは関数本体と引数。** メインの arg0 などは試験用の入力値で、出力コードには埋め込まない。再取り込み時は数値 0、真偽値 false に戻る。呼出側の構造変更は対象外。引数名や変数名は自動生成し、ラベルやコメントをコードへ埋め込まない。元のコメント、書式、ノード ID、配置の復元は保証しない。

### 数値と失敗時の扱い

- ONM v2 の数値配線は f64。有限値で、各演算の中間結果も有限かつ除数がゼロでない範囲を変換対象とする。出力には非有限値の検査を含める。非有限値やゼロ除算に対する元言語の厳密な例外種別や失敗順序は保証しない。
- Python の整数式は各整数と中間結果の絶対値が 2 の 53 乗以下であることを確認する。2 + 3 は加算として残り、ONM の数値 5 になる。Python の任意精度整数型は保持しない。int 引数は拒否する。
- Rust の i8・i32 は恒等関数、比較、範囲を静的に確認できる加減乗算などを扱う。整数除算、127 + 1 を i8 に収める式、未知の i32 に 1 を足す式などは変換を止める。対応する固定幅演算の書き出しでは Rust の checked_add 等、Python の範囲検査を使う。固定幅の検査を含む Python 出力は再取り込みの対象外。
- 型の補助情報と式の位置は `layout.converter` に保存する。実行エンジンの数値型は変わらない。整数引数を持つグラフを編集・実行する際は元の整数範囲を守る。書き出し時に引数例と型の整合性を再検査する。
- 入力時の診断は原則として1始まりの行・列、出力時は対象のノード ID などを示す。安全に分離できない未対応構文は変換全体を停止する。非実行ノードへの原文埋め込みは未実装。元ファイルを保管すること。

## CLI で同じ変換を試す

リポジトリ直下で実行する。出力先は新規ファイルに限る。配布 ZIP では Windows は `.\onm-cli.exe`、Linux x64 は `./linux-x86_64/onm-cli` に読み替える。

```sh
cargo build --locked -p onm-cli
target/debug/onm-cli import python examples/conversion/gain.py gain.onm
target/debug/onm-cli check gain.onm
target/debug/onm-cli export rust gain.onm converted.rs
target/debug/onm-cli import rust converted.rs restored.onm
target/debug/onm-cli --lang en export python examples/conversion/affine.onm affine.py
```

## 再現試験

```sh
cargo test --workspace --locked
cargo build --locked -p onm-cli
python tools/test_convert.py
rustup target add wasm32-wasip1
python editor/build.py
python editor/test_convert.py
```

ブラウザー試験には Python Playwright と Chromium を使う。統合試験では両言語の計4経路で再取り込みし、固定した算術例に限って ONM 上の出力を比較する。外部言語の実行環境を使った等価性検証は含まない。
