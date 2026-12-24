# Phase 4　プロジェクト管理 / Projects

配布版は `ONM-Phase11DP.html` をデスクトップブラウザーで開く。日英の操作パネルと配線図は [Phase 3.5](phase35.md) の手順で試せる。起動時に例を読み込む。ファイルを開いたとき、ライブラリを取り込んだとき、復元したときには自動実行しない。

Choose EN to switch languages. Open a v1 or v2 project, search its graph tree, then save a new UTF-8 v2 copy. The arrow next to a definition exports it with its dependencies. The plus next to the project name imports a library. The history button opens up to five local recovery snapshots. Always save a file for long-term use.

## プロジェクトツリー

- 左上のプロジェクト名を押してダウンロード名を変更する。プロジェクト名はファイル名に由来し、グラフの ID は変わらない。
- 「▸」でグラフを展開する。検索は日本語、英語、内部 ID に対応する。ノードを選ぶと該当グラフを開き、対象を中央に表示する。
- 例一覧の「新規」で空のプロジェクトを作る。設定やケースの編集は「適用」で確定する。保存するとダウンロードが始まる。ブラウザーで保存を取り消した場合は再度保存する。

## 温度判定を別のプロジェクトで再利用する

1. 新規プロジェクトで、プロジェクト名の横の「＋」から [temperature-check.onm](../libraries/temperature-check.onm) を取り込む。
2. ツリーの「温度判定 @1」の横の「＋」を押す。呼出ノードの第1入力に数値定数 27.5 を接続し、出力端子を右クリックして表示ノードを接続する。
3. 実行すると既定上限 25 との差 2.5 が表示される。上限は第2入力で変更できる。追加出力「超過」を含む配線は例一覧の inspection で確認できる。
4. 定義の横の「⇩」で書き出す。入れ子の呼出、ループ本体、順次領域の手順・後始末に必要な定義と各定義の配置を含める。例 warmup の heat を書き出すと heat、approach、setpoint の3定義になる。

ライブラリはメインが空の .onm。取り込み時に定義をコピーし、取り込み後は元ファイルを参照しない。ファイルの自動同期や外部パスの探索は行わない。同じ ID と版で内容も同じなら既存定義とその配置を使う。内容が異なる場合は取り込み全体を中止する。取り込み先に配線エラーが残っているときは先に修正する。取り込みは一度の「元に戻す」で取り消せる。

## 自動保存と復元

確定した編集の約600ミリ秒後、またはプロジェクト切替・ページ離脱時に保留中の編集をブラウザーの localStorage に記録する。履歴は同じ保存領域でプロジェクトをまたいで直近5件。左上の「↶」と件数を押し、日時と名前を確認して「復元」を選ぶ。復元後は必要な内容をファイルに保存する。「削除」は確認後にその履歴を消す。

未適用の入力、最後の書き込み前の異常終了、ブラウザーのデータ削除には復元できない場合がある。履歴は端末上に平文で残る。共有端末では取扱いに注意する。ブラウザーやプロファイル、HTML の場所によって保存領域が変わる。保存不可・容量不足・履歴破損のときは「!」から詳細を確認し、ファイル保存を使う。

## 保存形式と移行

[旧形式 v1](../schemas/onm-v1.schema.json) と [標準保存形式 v2](../schemas/onm-v2.schema.json) は JSON Schema Draft 2020-12。構造をスキーマで公開し、実行時は Rust の型付きデコーダーで構造と版を検査し、続けて参照、型、配線を検証する。配線途中の下書きはエディターで診断付き保存が可能。CLI の migrate は検証済み文書が対象。

| 項目 | 規則 |
|---|---|
| schema_version | 整数の 1 または 2。保存は 2。将来版は拒否 |
| graph | メインの nodes。ノード ID はグラフ内で一意 |
| subgraphs | ID と版で識別。v1 の省略時は空配列。v2 は必須 |
| layout | 処理と独立した配置情報。v1 の省略時は空オブジェクト。v2 は必須 |

UTF-8、改行 LF、2空白インデント。ノードは ID 順、定義は ID・版順に書く。入力、手順、配列値など順序に意味がある項目は維持する。保存時刻は記録しない。重複キー・未知の処理項目・不正な UTF-8 は拒否する。配置以外の未知の拡張フィールドの透過的な編集は未対応。ファイル上限は移行後を含め 8 MiB。旧エディターで開く必要がある場合は v1 原本を保管する。

リポジトリ直下で実行する。移行先は新しい名前を指定する。上書きや同一ファイルへの移行は拒否する。

```sh
cargo run --locked -p onm-cli -- migrate examples/bilingual.onm bilingual-v2.onm
cargo run --locked -p onm-cli -- check bilingual-v2.onm
cargo run --locked -p onm-cli -- run bilingual-v2.onm
```

## ビルドと試験

Rust stable、Python 3.10 以降を使う。スキーマ試験には jsonschema 4.18 以降、ブラウザー試験には Python Playwright と Chromium が必要。出力先は target/ONM-Phase11DP.html。

```sh
rustup target add wasm32-wasip1
cargo test --workspace --locked
python3 schemas/test_schema.py
python3 editor/build.py
python3 editor/test_projects.py
python3 editor/test_browser.py
python3 editor/test_frames.py
python3 editor/test_workbench.py
```

復元試験は外部通信を使わず、Chromium 内の模擬オリジンでページを再読み込みする。実際の Windows 日本語 IME とローカルファイル直接起動時の保存領域は実機確認が残る。
