# Phase 3　ノードエディター / Graph editor

[Phase 3.5 の追加機能](phase35.md) も参照。配布用の `ONM-Phase3.5.html` をデスクトップブラウザーで開く。外部サーバー、追加の実行環境、ネット接続は不要。ソース側の `editor/index.html` は組み立て用のテンプレート。

Open the built `ONM-Phase3.5.html` in a desktop browser. Choose EN, drag nodes from the palette, click an output and then an input, and press Run. Use Apply before leaving the inspector. Shift-select nodes and right-click to extract a subgraph. Double-click a call to edit it. Save downloads a UTF-8 project. Files never run on import.

## 最初に試す操作

1. 「実行」を押す。初期例 bilingual では「測定開始」に対応する 20 を 2 倍し、2 を足して 42 を表示する。文字数は 4、UTF-8 で 12 バイト。実行履歴には経過時間、依存段階、内部ノードの ID が出る。緑の線は成功後の経路表示で、実行時刻に合わせた再生ではない。茶色の破線は順序制約。
2. 左端の「操作」をクリックし、値を「校正」に変更して「適用」後に実行すると 22 になる。「模擬測定値」のケース名はそのまま入力し、対応する値は JSON で指定する。文字列の値は二重引用符で囲む。重複キーは適用できない。ラベル・キーには自動正規化をかけない。
3. 乗算・加算を Shift で複数選択し、右クリックで「サブグラフ化」。名前を付けると外部入力から型付き引数を生成し、外部へ出る値の ID を保持する。複数出力は追加端子に変換する。表示と引数は外に残す。順序線、反復履歴や追加端子との直接接続を境界で切る操作は拒否する。
4. 呼出をダブルクリックすると定義を編集できる。同じ ID・版を呼ぶ全箇所に反映される。上部のグラフ一覧でメインへ戻る。新しい呼出は一覧から定義を選んで適用する。定義がない場合は加算の例を生成する。
5. 新規グラフは上部の例一覧から作成する。クリックまたはドラッグでノードを追加する。右端の端子から左端の入力へ順にクリックして配線し、入力を右クリックし、配線解除を選ぶ。先行 ID は JSON 配列で設定する。背景をドラッグして移動、ホイールで拡大縮小、F で全体表示。Delete で削除、Ctrl+Z / Ctrl+Y で取消・やり直し。
6. 「検証」は実行しない。設定は「適用」で確定する。別のノードへの移動や言語切替で未適用の入力は破棄される。保存すると UTF-8 の .onm がダウンロードされる。未配線の下書きは診断付きで保存・再読込できる。不明な演算や重複 ID など、解釈が曖昧なデータは拒否する。

## 制御構造

- For は反復回数、初期値、追加入力の順。While は初期値、追加入力の順。内部の引数は状態、反復番号、追加入力の順で、主出力を次の状態とする。While は停止条件 ID と反復上限を使う。追加時に編集可能な数値例を生成する。
- 順次領域は steps の定義を順に呼ぶ。ダブルクリックで先頭、プロパティから各段と cleanup を開ける。定義参照や上限などの詳細設定は JSON で編集する。各段の中身は配線で編集する。
- [energy、warmup、inspection、calibration の入出力](phase25.md) も確認できる。ケースは文字列キーと定数値の対応に限る。列挙型やケースごとの任意グラフは未実装。

## ビルド・検証 / Build and test

Rust stable と Python 3.10 以降を使う。ブラウザー試験には Python Playwright と Chromium が必要。

```sh
rustup target add wasm32-wasip1
python3 editor/build.py
python3 editor/test_browser.py
```

生成先は `target/ONM-Phase3.5.html`。任意の出力先を第1引数に指定できる。CLI から操作一覧を取得し、Rust エンジン、例、ライセンスを単一 HTML に含める。Rust の依存は追加していない。

Phase 1 の Dioxus 試作は旧グラフを別途変換していた。今回は同じ .onm とエンジンをブラウザーで直接検証できるよう、DOM・SVG で画面を作り、WASI 版 CLI を専用 Worker に分離した。Dioxus のデスクトップ実測と採否は保留。Phase 1 の波形表示など旧試作専用の演算は対象外。

- 読込と保存は editor-draft、検証は editor-check、実行は editor-run。標準入力と出力、時計に限定したホストを使い、機器・ファイルシステムを公開しない。実行は単一ジョブ、15 秒で打ち切る。計時はブラウザーの分解能に依存し、0 µs の表示もあり得る。履歴表示は先頭 1000 件まで。
- スキーマは既存の暫定版 1。座標は layout.onm3 に分離する。エディターのファイルは 8 MiB 以内、定義 256 件、各グラフは 1024 ノード・4096 接続以内。正式な移行処理は Phase 4 で扱う。
- Chromium のオフライン試験では生成 HTML をメモリーから読み、日英各 100 回の変換イベントとフォーカス移動、重複修正、結合文字、取消・再適用、保存・再読込、部品化、配線、制御例を検査する。実際の Windows 日本語 IME、候補選択、Esc 取消、ファイル直接起動は別途 [シナリオ 11](requirements/scenarios.md) に沿って確認する。
