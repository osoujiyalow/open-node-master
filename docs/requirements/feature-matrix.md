# ONM 機能台帳｜フェーズ1.5
対象は実装候補。全454件に個別の合格条件を定義。実装状況は別途評価する。P0 基盤、P1 計測の基本、P2 応用、P3 専用環境。分類内の番号は永続IDで、実装順を表さない。
[調査記録・確認範囲](../research/labview/README.md) ・ [機械可読データ](feature-list.json) ・ [優先順位](priorities.md)

[個別仕様と合格条件](operation-specs.md) ・ [計測シナリオ](scenarios.md)

## IDE　開発環境　P2

代表入出力　プロジェクトと環境設定→解決した参照一覧

代表試験　参照切れを含むフォルダを移動し、欠落IDを示し正常な参照は維持する

調査の起点　[U11](https://www.ni.com/docs/en-US/bundle/labview/page/working-with-projects-and-targets.html) [U12](https://www.ni.com/docs/en-US/bundle/labview/page/using-source-control-in-labview.html) [U10](https://www.ni.com/docs/en-US/bundle/labview/page/headless-mode.html)

ID | 要求候補 | ONM状態
---|---|---
IDE-001 | プロジェクト作成 | 未評価
IDE-002 | 再読込 | 未評価
IDE-003 | 対象環境切替 | 未評価
IDE-004 | 依存関係表示 | 未評価
IDE-005 | 相対パス解決 | 未評価
IDE-006 | フォルダ移動 | 未評価
IDE-007 | 参照先修復 | 未評価
IDE-008 | 検索置換 | 未評価
IDE-009 | 差分表示 | 未評価
IDE-010 | 競合検出 | 未評価
IDE-011 | 設定分離 | 未評価
IDE-012 | 無画面起動 | 未評価

## UI　操作画面　P1

代表入出力　操作イベントと表示データ→状態と表示

代表試験　操作画面を閉じて再表示しても計測処理を二重起動しない

調査の起点　[U15](https://www.ni.com/docs/en-US/bundle/labview/page/building-the-front-panel.html) [U22](https://www.ni.com/docs/en-US/bundle/labview/page/graphs-and-charts.html) [P11](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/timedlg-mnu.html)

ID | 要求候補 | ONM状態
---|---|---
UI-001 | 数値入力 | 未評価
UI-002 | 押しボタン | 未評価
UI-003 | トグル | 未評価
UI-004 | ランプ | 試作あり
UI-005 | 文字入力 | 未評価
UI-006 | 列挙選択 | 未評価
UI-007 | スライダー | 未評価
UI-008 | ダイヤル | 未評価
UI-009 | ゲージ | 未評価
UI-010 | 表 | 未評価
UI-011 | タブ | 未評価
UI-012 | ツリー | 未評価
UI-013 | 波形グラフ | 未評価
UI-014 | 履歴チャート | 未評価
UI-015 | XYグラフ | 未評価
UI-016 | 画像表示 | 未評価
UI-017 | 表示桁設定 | 未評価
UI-018 | 単位表示 | 未評価
UI-019 | 値の上下限 | 未評価
UI-020 | 有効無効切替 | 未評価
UI-021 | サイズ追従 | 未評価
UI-022 | 操作画面分離 | 未評価

## ED　グラフ編集　P0

代表入出力　編集操作→グラフ差分と座標

代表試験　接続中のノードを削除して戻し、ID・座標・配線が一致する

調査の起点　[U14](https://www.ni.com/docs/en-US/bundle/labview/page/building-the-block-diagram.html) [U17](https://www.ni.com/docs/en-US/bundle/labview/page/customizing-labview-palettes.html)

ID | 要求候補 | ONM状態
---|---|---
ED-001 | ノード追加 | 試作あり
ED-002 | ノード削除 | 試作あり
ED-003 | 位置変更 | 試作あり
ED-004 | 端子配線 | 試作あり
ED-005 | 配線削除 | 試作あり
ED-006 | 配線分岐 | 試作あり
ED-007 | 型検査 | 試作あり
ED-008 | 循環検出 | 試作あり
ED-009 | ズーム | 試作あり
ED-010 | パン | 試作あり
ED-011 | 検索 | 試作あり
ED-012 | 取消 | 試作あり
ED-013 | 再適用 | 試作あり
ED-014 | 全体表示 | 試作あり
ED-015 | 複数選択 | 未評価
ED-016 | 複製 | 未評価
ED-017 | 自動整列 | 未評価
ED-018 | 配線経路変更 | 未評価
ED-019 | 注釈 | 未評価
ED-020 | サブグラフ化 | 未評価

## TYP　型と値　P0

代表入出力　型宣言と値→型付き値または診断

代表試験　整数の範囲外や暗黙に精度を失う変換を端子単位で通知する

調査の起点　[U13](https://www.ni.com/docs/en-US/bundle/labview/page/data-types-in-labview.html) [U21](https://www.ni.com/docs/en-US/bundle/labview/page/grouping-data-using-strings-clusters-arrays-and-collections.html) [P2](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/cluster-mnu.html) [P8](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/collections-mnu.html)

ID | 要求候補 | ONM状態
---|---|---
TYP-001 | 符号付き整数 | 未評価
TYP-002 | 符号なし整数 | 未評価
TYP-003 | 単精度実数 | 未評価
TYP-004 | 倍精度実数 | 未評価
TYP-005 | 複素数 | 未評価
TYP-006 | 固定小数点 | 未評価
TYP-007 | 真偽値 | 未評価
TYP-008 | 文字列 | 未評価
TYP-009 | バイト列 | 未評価
TYP-010 | パス | 未評価
TYP-011 | 時刻 | 未評価
TYP-012 | 列挙体 | 未評価
TYP-013 | ビット集合 | 未評価
TYP-014 | レコード | 未評価
TYP-015 | 多次元配列 | 未評価
TYP-016 | 集合 | 未評価
TYP-017 | 辞書 | 未評価
TYP-018 | 波形 | 未評価
TYP-019 | 参照 | 未評価
TYP-020 | 動的値 | 未評価
TYP-021 | 型定義 | 未評価
TYP-022 | 型変換 | 未評価
TYP-023 | 数値昇格 | 未評価

## CTL　制御構造　P0

代表入出力　制御条件と子グラフ→選択領域の出力

代表試験　非選択分岐に記録ノードを置き、実行履歴に現れないことを確認する

調査の起点　[U18](https://www.ni.com/docs/en-US/bundle/labview/page/loops-and-other-structures.html) [P0](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/default/plat/structs-mnu.html)

ID | 要求候補 | ONM状態
---|---|---
CTL-001 | 回数指定ループ | 未評価
CTL-002 | 条件ループ | 未評価
CTL-003 | 条件分岐 | 未評価
CTL-004 | 列挙分岐 | 未評価
CTL-005 | 順次領域 | 未評価
CTL-006 | イベント待機 | 未評価
CTL-007 | 早期終了 | 未評価
CTL-008 | 配列自動展開 | 未評価
CTL-009 | 結果自動収集 | 未評価
CTL-010 | ループ境界端子 | 未評価
CTL-011 | フィードバック | 未評価
CTL-012 | 条件付き無効化 | 未評価
CTL-013 | タイミング指定領域 | 未評価

## NUM　数値演算　P0

代表入出力　数値と演算種別→数値

代表試験　整数のゼロ除算と浮動小数点の非有限値を別々にテストする

調査の起点　[P3](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/mathematics/annumeric-mnu.html)

ID | 要求候補 | ONM状態
---|---|---
NUM-001 | 数値定数 | 試作あり
NUM-002 | 加算 | 試作あり
NUM-003 | 減算 | 未評価
NUM-004 | 乗算 | 試作あり
NUM-005 | 除算 | 未評価
NUM-006 | 商と余り | 未評価
NUM-007 | 符号反転 | 未評価
NUM-008 | 絶対値 | 未評価
NUM-009 | 逆数 | 未評価
NUM-010 | 累乗 | 未評価
NUM-011 | 平方根 | 未評価
NUM-012 | 対数 | 未評価
NUM-013 | 指数 | 未評価
NUM-014 | 正弦 | 未評価
NUM-015 | 余弦 | 未評価
NUM-016 | 正接 | 未評価
NUM-017 | 逆三角関数 | 未評価
NUM-018 | 丸め | 未評価
NUM-019 | 切り上げ | 未評価
NUM-020 | 切り捨て | 未評価
NUM-021 | 乱数 | 未評価
NUM-022 | 複素数合成 | 未評価
NUM-023 | 実虚部分離 | 未評価

## ARR　配列　P0

代表入出力　配列と軸・添字→要素または配列

代表試験　空配列、非正方形、境界外添字で次元とエラーが仕様通りになる

調査の起点　[P1](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/array-mnu.html) [U21](https://www.ni.com/docs/en-US/bundle/labview/page/grouping-data-using-strings-clusters-arrays-and-collections.html)

ID | 要求候補 | ONM状態
---|---|---
ARR-001 | 配列初期化 | 未評価
ARR-002 | 配列サイズ取得 | 未評価
ARR-003 | 配列要素取得 | 未評価
ARR-004 | 配列構築 | 未評価
ARR-005 | 部分配列取得 | 未評価
ARR-006 | 配列要素置換 | 未評価
ARR-007 | 配列への挿入 | 未評価
ARR-008 | 配列から削除 | 未評価
ARR-009 | 配列の転置 | 未評価
ARR-010 | 配列の次元変更 | 未評価
ARR-011 | 配列の並べ替え | 未評価
ARR-012 | 配列内検索 | 未評価
ARR-013 | 連結 | 未評価
ARR-014 | 反転 | 未評価
ARR-015 | 回転 | 未評価
ARR-016 | 重複除去 | 未評価
ARR-017 | 行列分離 | 未評価
ARR-018 | 間引き | 未評価
ARR-019 | 最大最小 | 未評価
ARR-020 | 抽出条件指定 | 未評価

## STR　文字列　P1

代表入出力　文字列とパターン→文字列または位置

代表試験　日本語、空欄、改行を含む入力で文字位置とバイト位置を混同しない

調査の起点　[P5](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/string-mnu.html)

ID | 要求候補 | ONM状態
---|---|---
STR-001 | 連結 | 未評価
STR-002 | 長さ取得 | 未評価
STR-003 | 部分文字列 | 未評価
STR-004 | 分割 | 未評価
STR-005 | 検索 | 試作あり
STR-006 | 置換 | 未評価
STR-007 | 正規表現 | 未評価
STR-008 | 大小変換 | 未評価
STR-009 | 空白除去 | 未評価
STR-010 | 数値化 | 未評価
STR-011 | 書式化 | 未評価
STR-012 | バイト変換 | 未評価
STR-013 | 文字コード変換 | 未評価
STR-014 | 区切り表読込 | 未評価
STR-015 | 区切り表出力 | 未評価

## LOG　比較と論理　P0

代表入出力　同型の値またはビット列→判定または選択値

代表試験　等値と端点を含むデータで厳密比較と境界を含む比較を区別する

調査の起点　[P4](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/boolfunc-mnu.html) [P6](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/compare-mnu.html)

ID | 要求候補 | ONM状態
---|---|---
LOG-001 | 一致 | 未評価
LOG-002 | 不一致 | 未評価
LOG-003 | より大きい | 試作あり
LOG-004 | より小さい | 未評価
LOG-005 | 以上 | 未評価
LOG-006 | 以下 | 未評価
LOG-007 | 範囲判定 | 未評価
LOG-008 | 範囲制限 | 未評価
LOG-009 | 条件選択 | 未評価
LOG-010 | 論理積 | 未評価
LOG-011 | 論理和 | 未評価
LOG-012 | 排他的論理和 | 未評価
LOG-013 | 否定 | 未評価
LOG-014 | ビットシフト | 未評価
LOG-015 | ビット回転 | 未評価
LOG-016 | ビット抽出 | 未評価
LOG-017 | 全要素判定 | 未評価

## VAR　状態管理　P0

代表入出力　初期値と更新値→次の状態

代表試験　独立した二つの呼出元で状態が混ざらず、リセット対象だけ初期化する

調査の起点　[U14](https://www.ni.com/docs/en-US/bundle/labview/page/building-the-block-diagram.html) [U18](https://www.ni.com/docs/en-US/bundle/labview/page/loops-and-other-structures.html) [P0](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/default/plat/structs-mnu.html)

ID | 要求候補 | ONM状態
---|---|---
VAR-001 | ローカル状態 | 未評価
VAR-002 | 共有状態 | 未評価
VAR-003 | 初期化 | 未評価
VAR-004 | 前回値保持 | 未評価
VAR-005 | 複数回前の参照 | 未評価
VAR-006 | 状態リセット | 未評価
VAR-007 | 状態保持サブグラフ | 未評価
VAR-008 | 排他的更新 | 未評価
VAR-009 | インスタンス分離 | 未評価

## TIM　時間管理　P0

代表入出力　時計と期限→経過と遅延

代表試験　模擬時計を巻き戻しても単調時計ベースの待機が延びない

調査の起点　[P10](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/timing-mnu.html) [P0](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/default/plat/structs-mnu.html)

ID | 要求候補 | ONM状態
---|---|---
TIM-001 | 相対待機 | 未評価
TIM-002 | 周期境界待機 | 未評価
TIM-003 | 経過時間 | 未評価
TIM-004 | 単調時計 | 未評価
TIM-005 | 現在時刻 | 未評価
TIM-006 | 日時変換 | 未評価
TIM-007 | タイムアウト | 未評価
TIM-008 | 期限超過検出 | 未評価
TIM-009 | 実測周期記録 | 未評価
TIM-010 | ジッター集計 | 未評価

## SYN　並列処理と同期　P0

代表入出力　依存辺とメッセージ→実行候補と受信値

代表試験　独立処理を同じ段に置き、合流処理が全入力より先に始まらない

調査の起点　[P12](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/synch-mnu.html) [F6](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/data-communication/dir-mnu.html)

ID | 要求候補 | ONM状態
---|---|---
SYN-001 | 依存順序判定 | 試作あり
SYN-002 | 並列候補の抽出 | 試作あり
SYN-003 | 順序制約 | 試作あり
SYN-004 | キュー生成 | 未評価
SYN-005 | キュー送信 | 未評価
SYN-006 | キュー受信 | 未評価
SYN-007 | キュー破棄 | 未評価
SYN-008 | キュー残数 | 未評価
SYN-009 | 最新値通知 | 未評価
SYN-010 | セマフォ | 未評価
SYN-011 | バリア | 未評価
SYN-012 | 排他区間 | 未評価
SYN-013 | 有界バッファ | 未評価
SYN-014 | 過負荷時の破棄 | 未評価
SYN-015 | キャンセル合流 | 未評価

## EVT　イベント　P1

代表入出力　イベントと購読先→処理対象とデータ

代表試験　登録を解除したハンドラへ次の通知が渡らない

調査の起点　[U18](https://www.ni.com/docs/en-US/bundle/labview/page/loops-and-other-structures.html) [P0](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/default/plat/structs-mnu.html)

ID | 要求候補 | ONM状態
---|---|---
EVT-001 | イベント生成 | 未評価
EVT-002 | 登録 | 未評価
EVT-003 | 登録解除 | 未評価
EVT-004 | 発火 | 未評価
EVT-005 | 値変更通知 | 未評価
EVT-006 | キー入力 | 未評価
EVT-007 | マウス入力 | 未評価
EVT-008 | 終了要求 | 未評価
EVT-009 | イベント抑止 | 未評価
EVT-010 | 待機解除 | 未評価

## SUB　再利用と関数化　P0

代表入出力　呼出契約と引数→型付き戻り値

代表試験　必須端子の未接続を実行前に検出し、再入時は作業領域を分離する

調査の起点　[U16](https://www.ni.com/docs/en-US/bundle/labview/page/creating-vis-and-subvis.html) [U20](https://www.ni.com/docs/en-US/bundle/labview/page/labview-object-oriented-programming.html)

ID | 要求候補 | ONM状態
---|---|---
SUB-001 | サブグラフ定義 | 未評価
SUB-002 | 入出力宣言 | 未評価
SUB-003 | 必須端子 | 未評価
SUB-004 | 既定値 | 未評価
SUB-005 | 型別実装 | 未評価
SUB-006 | 再入呼出 | 未評価
SUB-007 | 非再入呼出 | 未評価
SUB-008 | 動的呼出 | 未評価
SUB-009 | 再帰 | 未評価
SUB-010 | 制御された終了 | 未評価
SUB-011 | ヘルプ生成 | 未評価

## IO　ファイルと永続化　P1

代表入出力　パスとデータ→内容または書込結果

代表試験　書込失敗時は旧ファイルを保持し、ハンドルを解放する

調査の起点　[U23](https://www.ni.com/docs/en-US/bundle/labview/page/file-io.html) [P9](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/file-mnu.html)

ID | 要求候補 | ONM状態
---|---|---
IO-001 | ファイル作成 | 未評価
IO-002 | 読込 | 未評価
IO-003 | 書込 | 未評価
IO-004 | 追記 | 未評価
IO-005 | シーク | 未評価
IO-006 | 閉じる | 未評価
IO-007 | フォルダ列挙 | 未評価
IO-008 | ファイル選択 | 未評価
IO-009 | テキスト入出力 | 未評価
IO-010 | CSV | 未評価
IO-011 | バイナリ | 未評価
IO-012 | JSON | 未評価
IO-013 | XML | 未評価
IO-014 | 設定ファイル | 未評価
IO-015 | 測定データ記録 | 未評価
IO-016 | TDMS連携 | 未評価
IO-017 | 一時ファイル | 未評価
IO-018 | 安全な置換 | 未評価

## MAT　数学と統計　P2

代表入出力　数列または行列→統計量または推定結果

代表試験　欠損値、空列、特異行列の扱いを明示し既知データで許容誤差を比較する

調査の起点　[F4](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/mathematics/dir-mnu.html) [U19](https://www.ni.com/docs/en-US/bundle/labview/page/formulas-and-equations.html)

ID | 要求候補 | ONM状態
---|---|---
MAT-001 | 平均 | 未評価
MAT-002 | 分散 | 未評価
MAT-003 | 標準偏差 | 未評価
MAT-004 | 中央値 | 未評価
MAT-005 | 分位点 | 未評価
MAT-006 | ヒストグラム | 未評価
MAT-007 | 相関 | 未評価
MAT-008 | 共分散 | 未評価
MAT-009 | 乱数分布 | 未評価
MAT-010 | 行列積 | 未評価
MAT-011 | 連立方程式 | 未評価
MAT-012 | 固有値 | 未評価
MAT-013 | 補間 | 未評価
MAT-014 | 外挿 | 未評価
MAT-015 | 最小二乗 | 未評価
MAT-016 | 曲線近似 | 未評価
MAT-017 | 数値積分 | 未評価
MAT-018 | 数値微分 | 未評価
MAT-019 | 最適化 | 未評価
MAT-020 | 微分方程式 | 未評価
MAT-021 | 多項式 | 未評価
MAT-022 | 幾何演算 | 未評価

## SIG　波形と信号　P1

代表入出力　開始時刻・標本間隔・標本列→処理済み波形

代表試験　既知の正弦波でピーク周波数と時間軸の保持を確認する

調査の起点　[F5](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/signal-processing/dir-mnu.html) [P7](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/waveforms-mnu.html) [U32](https://www.ni.com/docs/en-US/bundle/labview/page/signal-processing-and-analysis.html)

ID | 要求候補 | ONM状態
---|---|---
SIG-001 | 波形構築 | 未評価
SIG-002 | 時間軸抽出 | 未評価
SIG-003 | 正弦波 | 試作あり
SIG-004 | 方形波 | 未評価
SIG-005 | 三角波 | 未評価
SIG-006 | 雑音生成 | 未評価
SIG-007 | リサンプリング | 未評価
SIG-008 | 波形連結 | 未評価
SIG-009 | 窓関数 | 未評価
SIG-010 | FFT | 未評価
SIG-011 | 逆FFT | 未評価
SIG-012 | スペクトル | 未評価
SIG-013 | 位相抽出 | 未評価
SIG-014 | 位相展開 | 未評価
SIG-015 | 畳み込み | 未評価
SIG-016 | 相互相関 | 未評価
SIG-017 | FIR | 未評価
SIG-018 | IIR | 未評価
SIG-019 | ピーク検出 | 未評価
SIG-020 | 移動平均 | 未評価
SIG-021 | 実効値 | 未評価
SIG-022 | 逐次処理 | 未評価

## IMG　画像取得と処理　P2

代表入出力　模擬フレームと領域→画像と時刻

代表試験　連番の欠落を通知し元の画素深度を保持する

調査の起点　[VISION](https://knowledge.ni.com/KnowledgeArticleDetails?id=kA00Z000000P6OASA0&l=en-US) [P13](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/plat-graphics-mnu.html)

ID | 要求候補 | ONM状態
---|---|---
IMG-001 | カメラ列挙 | 未評価
IMG-002 | 画像取得 | 未評価
IMG-003 | 露光設定 | 未評価
IMG-004 | トリガ設定 | 未評価
IMG-005 | フレーム番号取得 | 未評価
IMG-006 | 欠落検知 | 未評価
IMG-007 | 画素型変換 | 未評価
IMG-008 | 濃淡化 | 未評価
IMG-009 | 切出し | 未評価
IMG-010 | 二値化 | 未評価
IMG-011 | 輪郭抽出 | 未評価
IMG-012 | 画像表示 | 未評価
IMG-013 | 画像保存 | 未評価

## NET　通信と計測器　P1

代表入出力　通信先と要求→受信データと状態

代表試験　分割受信、無応答、途中切断でも待機が解除される

調査の起点　[F2](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/instrument/dir-mnu.html) [F6](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/data-communication/dir-mnu.html) [VISA](https://www.ni.com/docs/en-US/bundle/ni-visa-api-ref/page/ni-visa-api-ref/ni-visa-api-ref.html)

ID | 要求候補 | ONM状態
---|---|---
NET-001 | TCP接続 | 未評価
NET-002 | TCP待受 | 未評価
NET-003 | TCP送受信 | 未評価
NET-004 | UDP送受信 | 未評価
NET-005 | シリアル設定 | 未評価
NET-006 | 終端文字指定 | 未評価
NET-007 | GPIB | 未評価
NET-008 | VISAセッション | 未評価
NET-009 | 資源列挙 | 未評価
NET-010 | デバイス照会 | 未評価
NET-011 | ネットワークストリーム | 未評価
NET-012 | 共有変数 | 未評価
NET-013 | HTTP要求 | 未評価
NET-014 | Webサービス | 未評価
NET-015 | Modbus候補 | 未評価
NET-016 | 再接続 | 未評価

## DAQ　計測と機器制御　P1

代表入出力　模擬機器と設定→標本列・実行状態

代表試験　非対応設定を開始前に拒否し、途中失敗でも模擬資源を一度だけ解放する

調査の起点　[DAQMX](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/api-reference.html) [F1](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/measurement/dir-mnu.html)

ID | 要求候補 | ONM状態
---|---|---
DAQ-001 | タスク生成 | 未評価
DAQ-002 | チャンネル生成 | 未評価
DAQ-003 | アナログ入力 | 未評価
DAQ-004 | アナログ出力 | 未評価
DAQ-005 | デジタル入力 | 未評価
DAQ-006 | デジタル出力 | 未評価
DAQ-007 | カウンタ入力 | 未評価
DAQ-008 | カウンタ出力 | 未評価
DAQ-009 | 標本クロック | 未評価
DAQ-010 | 有限収録 | 未評価
DAQ-011 | 連続収録 | 未評価
DAQ-012 | 単点入出力 | 未評価
DAQ-013 | 開始トリガ | 未評価
DAQ-014 | 再トリガ | 未評価
DAQ-015 | バッファ設定 | 未評価
DAQ-016 | タスク開始 | 未評価
DAQ-017 | 読取 | 未評価
DAQ-018 | 書込 | 未評価
DAQ-019 | 完了待機 | 未評価
DAQ-020 | 停止 | 未評価
DAQ-021 | 解放 | 未評価
DAQ-022 | 機器能力照会 | 未評価

## EXT　外部言語　P1

代表入出力　署名と型付き引数→戻り値と例外

代表試験　ライブラリ欠落や型不一致を呼出前に報告し、許可前には起動しない

調査の起点　[F7](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/computer/dir-mnu.html) [U26](https://www.ni.com/docs/en-US/bundle/labview/page/windows-connectivity.html) [U31](https://www.ni.com/docs/en-US/bundle/labview/page/lv-sl-overview.html)

ID | 要求候補 | ONM状態
---|---|---
EXT-001 | Python環境選択 | 未評価
EXT-002 | Python呼出 | 未評価
EXT-003 | 共有ライブラリ呼出 | 未評価
EXT-004 | C型変換 | 未評価
EXT-005 | .NETオブジェクト生成 | 未評価
EXT-006 | .NETメソッド呼出 | 未評価
EXT-007 | .NETプロパティ操作 | 未評価
EXT-008 | .NETイベント購読 | 未評価
EXT-009 | 参照解放 | 未評価
EXT-010 | ActiveX連携 | 未評価
EXT-011 | MATLAB連携 | 未評価
EXT-012 | 別プロセス実行 | 未評価

## OBJ　オブジェクト指向　P2

代表入出力　型とオブジェクト→解決した操作

代表試験　基底型経由で派生型の操作を選び、不正な変換を拒否する

調査の起点　[U20](https://www.ni.com/docs/en-US/bundle/labview/page/labview-object-oriented-programming.html) [P2](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/programming/cluster-mnu.html)

ID | 要求候補 | ONM状態
---|---|---
OBJ-001 | クラス定義 | 未評価
OBJ-002 | データ隠蔽 | 未評価
OBJ-003 | 継承 | 未評価
OBJ-004 | インターフェース | 未評価
OBJ-005 | 動的ディスパッチ | 未評価
OBJ-006 | 上位型変換 | 未評価
OBJ-007 | 下位型変換 | 未評価
OBJ-008 | オーバーライド | 未評価
OBJ-009 | アクセス範囲 | 未評価

## ERR　エラー処理　P0

代表入出力　診断と実行位置→処理結果と原因列

代表試験　同時失敗で情報を失わず、後始末失敗でも最初の原因が残る

調査の起点　[A5](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/errors/error-codes-and-messages.html) [U29](https://www.ni.com/docs/en-US/bundle/labview/page/debugging-optimization.html)

ID | 要求候補 | ONM状態
---|---|---
ERR-001 | エラー生成 | 未評価
ERR-002 | エラー伝播 | 未評価
ERR-003 | 警告 | 未評価
ERR-004 | エラー統合 | 未評価
ERR-005 | 原因追跡 | 未評価
ERR-006 | 発生位置 | 未評価
ERR-007 | 診断文生成 | 未評価
ERR-008 | 回復処理 | 未評価
ERR-009 | 後始末 | 未評価
ERR-010 | 例外境界 | 未評価

## DBG　デバッグ　P1

代表入出力　実行履歴と停止条件→停止位置と値

代表試験　停止中にプローブを追加しても実行が進まず、再開時に同じ処理を繰り返さない

調査の起点　[U29](https://www.ni.com/docs/en-US/bundle/labview/page/debugging-optimization.html) [Q1](https://forums.ni.com/t5/LabVIEW/Announcing-LabVIEW-2026-Q1/td-p/4468102)

ID | 要求候補 | ONM状態
---|---|---
DBG-001 | 実行停止 | 未評価
DBG-002 | 一時停止 | 未評価
DBG-003 | 再開 | 未評価
DBG-004 | ブレークポイント | 未評価
DBG-005 | 条件付き停止 | 未評価
DBG-006 | ステップ実行 | 未評価
DBG-007 | ステップイン | 未評価
DBG-008 | ステップアウト | 未評価
DBG-009 | 値の監視 | 未評価
DBG-010 | 実行経路表示 | 未評価
DBG-011 | 呼出履歴 | 未評価
DBG-012 | デバッグ設定分離 | 未評価

## PERF　性能と品質　P2

代表入出力　記録イベントと試験条件→集計

代表試験　既知の模擬記録で呼出回数と入れ子の時間を別集計する

調査の起点　[U29](https://www.ni.com/docs/en-US/bundle/labview/page/debugging-optimization.html) [UNIT](https://www.ni.com/docs/en-US/bundle/labview-unit-test-framework-toolkit/page/user-manual-welcome.html) [ANALYZER](https://www.ni.com/docs/en-US/bundle/labview-vi-analyzer-toolkit/page/373631d.pdf)

ID | 要求候補 | ONM状態
---|---|---
PERF-001 | 実行時間計測 | 未評価
PERF-002 | 呼出回数 | 未評価
PERF-003 | メモリ計測 | 未評価
PERF-004 | バッファ割当確認 | 未評価
PERF-005 | トレース | 未評価
PERF-006 | 静的解析 | 未評価
PERF-007 | 単体テスト | 未評価
PERF-008 | 回帰比較 | 未評価
PERF-009 | レポート | 未評価

## BLD　ビルドと配布　P2

代表入出力　対象OSと構成→成果物と依存一覧

代表試験　空の環境で起動検証し、欠落依存を名前付きで報告する

調査の起点　[U27](https://www.ni.com/docs/en-US/bundle/labview/page/building-and-distributing-applications.html) [U24](https://www.ni.com/docs/en-US/bundle/labview/page/running-operations-using-the-command-line-interface-for-labview.html) [Q1](https://forums.ni.com/t5/LabVIEW/Announcing-LabVIEW-2026-Q1/td-p/4468102)

ID | 要求候補 | ONM状態
---|---|---
BLD-001 | 実行可能形式 | 未評価
BLD-002 | 共有ライブラリ | 未評価
BLD-003 | 配布パッケージ | 未評価
BLD-004 | インストーラー | 未評価
BLD-005 | 依存物収集 | 未評価
BLD-006 | バージョン指定 | 未評価
BLD-007 | CLIビルド | 未評価
BLD-008 | コンテナ実行 | 未評価
BLD-009 | ビルドログ | 未評価

## RT　リアルタイム　P3

代表入出力　対象能力と周期要求→期限実績

代表試験　通常OSで保証のない期限指定には保証不可を返す

調査の起点　[RTM](https://www.ni.com/docs/en-US/bundle/labview-real-time-module/page/user-manual-welcome.html) [U33](https://www.ni.com/docs/en-US/bundle/labview/page/lv-io-scan-overview.html)

ID | 要求候補 | ONM状態
---|---|---
RT-001 | ターゲット列挙 | 未評価
RT-002 | 遠隔配置 | 未評価
RT-003 | 優先度指定 | 未評価
RT-004 | 周期タスク | 未評価
RT-005 | 期限監視 | 未評価
RT-006 | 遠隔ログ | 未評価
RT-007 | ウォッチドッグ | 未評価
RT-008 | 起動時実行 | 未評価

## FPGA　ハードウェア実装　P3

代表入出力　回路記述と対象→検証結果

代表試験　未対応の動的操作は合成前にエラーにする

調査の起点　[FPGAM](https://www.ni.com/docs/en-US/bundle/labview-fpga-module/page/user-manual-welcome.html)

ID | 要求候補 | ONM状態
---|---|---
FPGA-001 | ターゲット構成 | 未評価
FPGA-002 | クロック領域 | 未評価
FPGA-003 | 固定小数点演算 | 未評価
FPGA-004 | 並列回路 | 未評価
FPGA-005 | FIFO転送 | 未評価
FPGA-006 | ホスト通信 | 未評価
FPGA-007 | 合成 | 未評価
FPGA-008 | 資源見積り | 未評価
FPGA-009 | シミュレーション | 未評価

## ADD　拡張と専門分野　P2

代表入出力　拡張宣言と要求能力→利用可能な機能

代表試験　非対応拡張を読んでも元の設定を消去せず、実行を止める

調査の起点　[U28](https://www.ni.com/docs/en-US/bundle/labview/page/version-independent-add-ons.html) [F8](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/design-simulation/dir-mnu.html) [F9](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/express/dir-mnu.html) [F10](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/menus/categories/addons/dir-mnu.html) [SIM](https://www.ni.com/docs/en-US/bundle/labview-control-design-and-simulation-module/page/lvsimconcepts/sim_c_intro.html) [SV](https://www.ni.com/docs/en-US/bundle/labview-sound-and-vibration-toolkit/page/user-manual-welcome.html)

ID | 要求候補 | ONM状態
---|---|---
ADD-001 | 拡張登録 | 未評価
ADD-002 | 互換性判定 | 未評価
ADD-003 | ユーザーライブラリ | 未評価
ADD-004 | 設定式ノード | 未評価
ADD-005 | PID制御 | 未評価
ADD-006 | ファジー制御 | 未評価
ADD-007 | 制御系シミュレーション | 未評価
ADD-008 | 音響分析 | 未評価
ADD-009 | 振動分析 | 未評価
ADD-010 | レポート生成 | 未評価

## DEV　開発支援　P2

代表入出力　選択対象と編集文脈→候補または差分

代表試験　提案を拒否した場合はファイルに一切変更を加えない

調査の起点　[U6](https://www.ni.com/docs/en-US/bundle/labview/page/finding-your-way-in-labview.html) [U8](https://www.ni.com/docs/en-US/bundle/labview/page/examples-vi-templates-project-templates-and-sample-projects.html) [U17](https://www.ni.com/docs/en-US/bundle/labview/page/customizing-labview-palettes.html) [A3](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/environment/intro.html) [Q1](https://forums.ni.com/t5/LabVIEW/Announcing-LabVIEW-2026-Q1/td-p/4468102)

ID | 要求候補 | ONM状態
---|---|---
DEV-001 | テンプレート | 未評価
DEV-002 | サンプル検索 | 未評価
DEV-003 | 文脈ヘルプ | 未評価
DEV-004 | ショートカット | 未評価
DEV-005 | パレット編集 | 未評価
DEV-006 | お気に入り | 未評価
DEV-007 | 参照元検索 | 未評価
DEV-008 | 変更比較 | 未評価
DEV-009 | AI候補表示 | 未評価
DEV-010 | 依存関係説明 | 未評価
DEV-011 | 機器候補表示 | 未評価

## ONM　ONM独自要件　P0

代表入出力　グラフと権限→変換結果または拒否理由

代表試験　配置変更で処理情報が変わらず読取権限だけでは機器を操作できない

調査の起点　ONM構想

ID | 要求候補 | ONM状態
---|---|---
ONM-001 | 永続ID | 未評価
ONM-002 | 版付きJSON | 未評価
ONM-003 | UTF8保存 | 未評価
ONM-004 | JSONスキーマ | 未評価
ONM-005 | 配置と処理の分離 | 未評価
ONM-006 | 移行テスト | 未評価
ONM-007 | 不明項目保持 | 未評価
ONM-008 | Git差分 | 未評価
ONM-009 | 型付きIR | 未評価
ONM-010 | Python出力 | 未評価
ONM-011 | Python入力 | 未評価
ONM-012 | Rust出力 | 未評価
ONM-013 | Rust入力 | 未評価
ONM-014 | 未対応構文保持 | 未評価
ONM-015 | MCPサーバー | 未評価
ONM-016 | MCPクライアント | 未評価
ONM-017 | 読取権限 | 未評価
ONM-018 | 編集権限 | 未評価
ONM-019 | 実行権限 | 未評価
ONM-020 | 機器権限 | 未評価
ONM-021 | 模擬機器 | 未評価
ONM-022 | SDKアダプタ | 未評価
