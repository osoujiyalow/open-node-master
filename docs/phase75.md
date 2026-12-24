# Phase 7.5　コード変換の拡張

[基本の演算と型](phase7.md) に4種類の変換を追加した。各種類で対応する構文と配線の形を決めている。例えば文字列分岐を加算ループの中に置くような、種類をまたぐ任意の組み合わせには対応していない。

Open ONM-Phase11CF.html, choose EN, then Convert. Select Python or Rust and one of 14 examples. Choose Use example, then Import. Close the dialog to inspect the diagram. To convert between languages, reopen Convert, select the other language and export. Imported and generated source is never executed by the converter. These are separate restricted grammars. Arbitrary programs and combinations of features are unsupported.

## 日本語の分岐を試す

1. `ONM-Phase11CF.html` を開き、「変換」→「Python」→「文字列分岐・数値」→「例を入力」と進む。
2. 「取り込み」を押してダイアログを閉じる。未保存のプロジェクトを置き換える際は確認が出る。取り込みだけでは実行されない。
3. メインの文字列定数を「開始」に変え、適用して実行すると 1。「停止」では 2、それ以外では 0 になる。呼出ノードをダブルクリックするとサブグラフ内の Case を編集できる。
4. 「変換」で Rust を選んで「書き出し」を押す。現在の配線から生成した match 式を確認し、必要に応じて .rs をダウンロードする。メインの試験入力は関数の引数になる。ラベルや配置はソースに含まれない。

## 14種類の例と制約

| 種類 | 例 | 変換する内容 |
|---|---|---|
| 基本演算 | 四則演算 | [フェーズ7の計算関数](phase7.md) |
| 反復 | For、While | 定数の初期値に正の定数を加算し、最後の値を表示 |
| 文字列分岐 | 数値、真偽値、文字列 | Python の if / elif / else と Rust の match または if / else if / else を ONM の Case に変換 |
| 数値配列 | 配列、サイズ、合計 | 一次元の数値リテラル配列を返すか、要素数または合計を返す |
| 文字列 | 文字列、連結、文字数、バイト数 | リテラルの出力、2文字列の連結、Unicode スカラー値数、UTF-8 バイト数 |
| 複数関数 | 複数関数・複数出力 | 関数を個別のサブグラフに変換し、呼出ノードと追加の出力端子を配線 |

### 反復

[加算例](../examples/conversion/accumulate.rs) では 0 から 2 ずつ増やし、10 に達すると終了する。Python はトップレベルの代入、range(N) または while 変数 < 上限、加算代入、print の順。Rust は main 内の let mut、0..N または while、加算代入、println! の順。画面には計算値を渡し、コンソールの書式は再現しない。

回数は最大10万回。初期値、増分、しきい値、結果は絶対値が 2 の37乗未満で 1/65536 刻みの値に限定する。反復による丸め誤差と無限ループを避けるため、増分 0.1 などは診断して止める。ONM の While は後判定なので、最初から条件が偽なら0回の For を生成し、初期値をそのまま返す。初期値を変更して初回の条件が反転する場合はソース側で変更して再取り込みする。

### 文字列分岐とデータ

[分岐の例](../examples/conversion/commands.py) は文字列引数1個、文字列の完全一致、同じ型の定数結果、必須の既定値からなる。キーは重複不可。条件式の任意実行や数値の範囲分岐は対象外。

配列・文字列の例は引数のない関数でリテラルを使う。合計は途中の加算がすべて有限かつ正確に表現できる場合に限る。[測定😀の例](../examples/conversion/utf8.rs) は Unicode スカラー値で3個、UTF-8 では10バイト。見た目の文字のまとまりは数えない。文字列のエスケープは改行、復帰、タブ、引用符、バックスラッシュに限定する。

### 関数間の配線

[複数関数の例](../examples/conversion/measure.py) では scale が 2x と x+1 の2値を返す。measure で両者の差を取り、入力20なら 40 − 21 で 19 になる。最終関数が複数値を返す場合はメインに result、result1 などの表示ノードを作る。

1ファイルにつき最大64関数。最後の関数を入口にする。型は Python の float と Rust の f64、数値リテラルには小数点または指数を使う。引数は最大64、戻り値は1～32個。前方参照を許可し、再帰や未定義の関数、戻り値数の不一致は拒否する。書き出す関数名は calculate と helper0 などに置き換える。

## 変換時の確認

- ソースは UTF-8 で最大64 KiB。構文によりトークン数や式の深さにも上限がある。大きな配線図は生成後に再取り込みの上限を超える場合がある。
- ONM v2 のレイアウト内の converter.profile を変換方式の選択に使う。出力は現在のグラフを検証して生成する。対応する配線の形が変わった場合は診断する。元ソースの書式やコメントは保持しない。
- 変換では Python の実行、Rust のコンパイル、マクロ展開、機器操作を行わない。未対応の入力で変換に失敗した場合、現在のプロジェクトは維持される。
- `onm-cli languages` で言語 ID、拡張子、入出力の可否を JSON で取得できる。c、cpp、csharp は将来用の登録のみ。C・C++・C# の変換要求は拒否する。

## 再現手順

リポジトリ直下で実行する。出力には未使用のファイル名を指定する。配布 ZIP の Windows 版では target/debug/onm-cli を `.\onm-cli.exe` に、Linux 版では `./linux-x86_64/onm-cli` に読み替える。

```sh
cargo build --locked -p onm-cli
target/debug/onm-cli languages
target/debug/onm-cli import python examples/conversion/measure.py measure.onm
target/debug/onm-cli export rust measure.onm converted.rs
target/debug/onm-cli import rust converted.rs restored.onm
target/debug/onm-cli check restored.onm
```

単体・統合試験では Rust stable と rustfmt、Python 3.11 以上を使用する。ブラウザー試験には Playwright と Chromium が必要。

```sh
cargo test --workspace --locked
python tools/test_convert.py
python tools/test_convert75.py
rustup target add wasm32-wasip1
python editor/build.py
python editor/test_convert.py
python editor/test_convert75.py
```

統合試験は11例で両言語間の計44経路を確認する。生成ソースの構文を Python の ast.parse と rustfmt で確認し、再取り込み後の固定例を ONM 上で評価する。Python や Rust の実行結果との直接比較は行わない。
