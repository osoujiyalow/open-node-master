# 11HZ　移行 UI の受入シナリオを一括点検

[受入シナリオ 12](requirements/scenarios.md) の 4 課題について、日英の標準画面で操作を再現する試験をまとめた。経験者が初見で迷わず使えるかは、別途[日英の観察票](audit/phase11hz/experience.md)で記録する。

## 初期画面で見つかった問題

1440 × 940 の Chromium では、配線図を右クリックした直後の一覧で加算器が表示範囲の下に隠れていた。加算・減算を「基本」に置き、定数・表示器と一緒に見えるようにした。検索時は「数値」からも見つかる。枠内パレットの分類は従来どおり。

| 日本語 | English |
|---|---|
| ![加算と減算を表示](audit/phase11hz/menu-ja.png) | ![Addition and subtraction](audit/phase11hz/menu-en.png) |

[初期画面の試験](../editor/test_startup_workflow.py)では、ズームとパンの後で操作パネル・並列表示・配線図を往復する。配線図の中心にある座標と倍率、配線の端点と経路、選択、編集履歴を比較する。並列表示の確認画像は[日本語](audit/phase11hz/split-ja.png)・[英語](audit/phase11hz/split-en.png)を参照。

## 自動試験の範囲

| 課題 | 確認する操作 | 本数 |
|---|---|---:|
| 12.1 | 初期画面、実行・停止・一時停止、両パレット、並列表示、作業位置の保持 | 5 |
| 12.2 | 右クリック配置、分岐配線、誤配線の診断と修正、保存・再読込 | 2 |
| 12.3 | For の履歴 [3, 4, 5]、While の初回停止、文字列・真偽分岐、順次領域、キー編集 | 8 |
| 12.4 | サブグラフ化、端子型、定義と呼出元の往復、停止点とプローブで 40 と 42 を確認 | 3 |

[一括試験](../editor/check_migration.py)は Python、Playwright、Chromium を使う。ビルド環境は[開発手順](development.md)を参照。リポジトリ直下で実行する。

```sh
python3 editor/build.py
python3 editor/check_migration.py --jobs 3 > migration-results.json
```

並列数の既定は 1。標準出力は JSON、実行ログは標準エラー出力。各試験は 300 秒で打ち切る。失敗、時間切れ、開始時と終了時の HTML のハッシュ不一致は終了コードに反映する。[記録例](audit/phase11hz/results.json)には試験ごとの判定、OS、ブラウザーと対象 HTML の SHA-256 を含めた。

## 未評価の項目

画面配置の親しみやすさと説明なしでの完遂は[経験者の観察](audit/phase11hz/experience.md)で個別に判定する。日本語の変換は Chromium 上で模擬し、[Windows IME の実機評価](phase11hm.md)とは分けて扱う。物理機器への接続や動作を検証する試験は含まない。

## English

Run the commands above to check all four migration tasks with 18 offline browser scripts. The initial diagram menu now shows addition and subtraction alongside constants and displays. Searching for Math still finds them. The [automated report](audit/phase11hz/results.json) covers interactions. Use the [observation sheet](audit/phase11hz/experience.md) to evaluate visual familiarity and unassisted completion separately.
