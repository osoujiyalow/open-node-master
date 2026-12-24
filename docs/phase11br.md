# 11BR　条件でプロジェクトを選択 / Select a project by condition

リポジトリのルートで実行します。次の例では「模擬」のみが真なので、A の日英サンプルを実行します。B のファイルは存在しなくても動きます。
Run from the repository root. Only the simulation condition is true. A runs, even if B's file is absent.

```sh
cargo run --locked -p onm-cli -- --lang ja run-region --define 模擬 true --define alternate false --region A 模擬 examples/bilingual.onm --region B alternate missing.onm
```

期待値 / Expected output

```json
{"show_bytes":12.0,"show_length":4.0,"show_value":42.0}
```

- 検証だけなら `check-region`、英語表示なら `--lang en` を指定します。通常の `run` と同じく `--trace` と `--jobs` はコマンドの前です。
- Define each name once with `--define NAME true|false`. Repeat `--region ID NAME FILE` per candidate. Use `check-region` for validation only. Global options such as `--lang en`, `--trace` and `--jobs` precede the command.

両方を true に変えると、ファイルを開く前に REGION エラーで A と B の両方を報告します。条件名を省略しても false にはなりません。
Setting both to true reports A and B before any project is opened. Undefined conditions are errors. See [11BQ](phase11bq.md) for diagnostic fields.

対象はプロジェクト全体です。グラフ内の部分領域の切替や保存形式の変更はありません。
Each candidate is a whole project. This does not switch subregions within a graph or change the file format.

空白のみの条件名・パスや二重定義は ARGUMENT、空白のみの ID・重複 ID は REGION です。REGION 行の末尾は JSON です。
Blank condition names or paths and repeated definitions yield ARGUMENT. Blank or duplicate IDs yield REGION with a trailing JSON object.
