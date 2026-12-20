# 制御・同期・計測の要求仕様案

各項目は ONM の設計案。関連資料は調査の起点であり、エラー条件や挙動の一致、特定機器の対応を意味しない。試験は未実施。時間は単位付き、機器は模擬アダプタを前提とする。

[機能台帳](feature-matrix.md) ・ [試験シナリオ](scenarios.md)

## CTL-001　回数指定ループ

回数 u64・初期値 S・処理領域→最終 S と出力列

異常・境界　負数と非整数は拒否

合格条件　0回なら初期値を返し副作用を起こさない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/for-loop.html)

## CTL-002　条件ループ

初期値 S・終了判定 Bool→最終 S

異常・境界　判定未配線は拒否、取消時は後始末へ

合格条件　初回の終了判定が真でも本体を一度だけ実行

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/while-loop.html)

## CTL-003　条件分岐

真偽値と二つの領域→同一型 T

異常・境界　片側の出力欠落を拒否

合格条件　偽側を選び、真側の記録が空である

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/case-structure.html)

## CTL-004　列挙分岐

列挙値・分岐表→T

異常・境界　網羅漏れで既定分岐もなければ拒否

合格条件　列挙に値を追加した際に不足を報告

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/case-structure.html)

## CTL-005　順次領域

順序付き領域列→完了通知

異常・境界　失敗後の通常領域を飛ばし後始末は実行

合格条件　最初の領域内の遅い枝も終わってから次を開始

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/flat-sequence.html)

## CTL-006　イベント待機

購読集合・期限→イベントまたは期限切れ

異常・境界　購読解除は閉鎖として返す

合格条件　無入力時に期限の処理を一度だけ呼ぶ

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/event-structure.html)

## CTL-007　早期終了

反復内の終了要求 Bool→完了した反復数

異常・境界　ループ外での使用を拒否

合格条件　終了要求を出した反復の値を含め、それ以後は記録しない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/for-loop.html)

## CTL-008　配列自動展開

配列列・回数上限→反復ごとの要素組

異常・境界　異なる長さは既定で拒否し最短打切りは明示指定

合格条件　空配列と上限ゼロで本体を実行しない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/for-loop.html)

## CTL-009　結果自動収集

反復値 T と採用フラグ→Array<T>

異常・境界　混在型を拒否

合格条件　全件不採用なら型のある空列を返す

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/conditionally-writing-values-to-loop-output-tunnels.html)

## CTL-010　ループ境界端子

境界IDと内外の型→領域の出入口

異常・境界　出力未定義の経路を報告

合格条件　内部ノードを移動しても外部の接続IDが不変

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/conditionally-writing-values-to-loop-output-tunnels.html)

## CTL-011　フィードバック

初期値と次の値 T→直前の T

異常・境界　遅延なしの循環を拒否

合格条件　初回は初期値、次回は直前の確定値を返す

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/feedback-nodes-storing-data-between-loop-iterations.html)

## CTL-012　条件付き無効化

ビルド条件と候補領域→有効な一領域

異常・境界　複数有効または不明条件を拒否

合格条件　無効側の外部資源を開かない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/diagram-disable-structure.html)

## CTL-013　タイミング指定領域

周期・位相・処理領域→実際の開始時刻列

異常・境界　未対応の厳密保証は拒否

合格条件　処理が遅れた際に超過を記録して次の未来境界へ進む

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/timed-loop.html)

## VAR-001　ローカル状態

スコープID・型付きキー・任意の更新値→現在値

異常・境界　スコープ外参照は拒否

合格条件　同名の別スコープへ変更が伝わらない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/local-variables.html)

## VAR-002　共有状態

共有キー・値・期待版→新しい版

異常・境界　更新競合を通知し上書きしない

合格条件　同じ版への競合更新は一方のみ成功

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/global-variables.html)

## VAR-003　初期化

初期値 S・実行ID→状態ハンドル

異常・境界　初期値の型不一致は拒否

合格条件　新しい実行で前回の値が混入しない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/resetting-the-initial-value-of-shift-registers.html)

## VAR-004　前回値保持

前回 S・次回 S→確定済み S

異常・境界　反復失敗時は更新を取り消す

合格条件　失敗後に直近の正常値が読める

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/shift-registers-passing-values-between-loop-iterations.html)

## VAR-005　複数回前の参照

履歴長と初期列→指定遅延の値

異常・境界　履歴不足は欠損を返す

合格条件　保持長を超えると古い値から外れる

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/shift-registers-passing-values-between-loop-iterations.html)

## VAR-006　状態リセット

状態ID・既定値→初期化後の値

異常・境界　更新中なら確定境界まで待つ

合格条件　対象以外の状態が不変

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/resetting-the-initial-value-of-shift-registers.html)

## VAR-007　状態保持サブグラフ

インスタンスID・操作・引数→結果と次状態

異常・境界　不明操作で状態を変えない

合格条件　同じ呼出先で設定、読出、初期化、再読出を順に確認

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/reentrancy-allowing-simultaneous-calls-to-the-same-subvi.html)

## VAR-008　排他的更新

キー・更新関数→確定値

異常・境界　更新失敗時はロールバック

合格条件　同時加算で更新欠落がない

ONM独自案（個別参照なし）

## VAR-009　インスタンス分離

呼出先とインスタンスID→専用状態

異常・境界　終了済みIDを拒否

合格条件　並行した二つのサブグラフで履歴が独立

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/reentrancy-allowing-simultaneous-calls-to-the-same-subvi.html)

## TIM-001　相対待機

待機時間 Duration→実経過時間

異常・境界　負値は拒否、取消時は即時復帰

合格条件　模擬時計で呼出時から指定時間より前に完了しない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/wait-ms.html)

## TIM-002　周期境界待機

周期と基準時刻→次の境界時刻

異常・境界　周期ゼロを拒否

合格条件　途中から待っても同じ基準の別タスクと期限が揃う

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/wait-until-next-ms-multiple.html)

## TIM-003　経過時間

同じ時計の開始・終了 Instant→Duration

異常・境界　逆順や異種時計を拒否

合格条件　壁時計の修正が差分に影響しない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/tick-count-ms.html)

## TIM-004　単調時計

時計ID→Instant

異常・境界　再起動前の時刻との比較を拒否

合格条件　連続取得で値が逆行しない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/tick-count-ms.html)

## TIM-005　現在時刻

壁時計→UTC時刻

異常・境界　取得不能なら欠損を通知

合格条件　同じ瞬間に地域設定を変えてもUTC値は同じ

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/get-date-time-in-seconds.html)

## TIM-006　日時変換

UTC時刻・地域・書式→文字列

異常・境界　未知の地域と不正書式を拒否

合格条件　日付境界をまたぐ地域変換を既知データと照合

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/format-date-time-string.html)

## TIM-007　タイムアウト

待機対象・絶対期限→成功または期限切れ

異常・境界　取消と期限切れを区別

合格条件　再待機で元の期限を延長しない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/dequeue-element.html)

## TIM-008　期限超過検出

予定期限・完了時刻→超過時間

異常・境界　時刻基準の混在を拒否

合格条件　期限と同時なら超過なし

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/timed-loop.html)

## TIM-009　実測周期記録

開始時刻列→隣接する開始間隔列

異常・境界　逆順を検出し該当区間を無効化

合格条件　最初の時刻だけでは周期を生成しない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/controlling-the-timing-on-loops.html)

## TIM-010　ジッター集計

予定周期と実測周期列→偏差列・最大絶対偏差

異常・境界　有効標本ゼロなら未計測

合格条件　一定周期の列では偏差なし、外れ値が最大値に残る

ONM独自案（個別参照なし）

## SYN-001　依存順序判定

ノード集合と依存辺→実行段列

異常・境界　循環時は該当IDを返す

合格条件　節点の配置変更で順序が変わらない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/block-diagram-data-flow.html)

## SYN-002　並列候補の抽出

確定入力と使用資源→同時実行候補

異常・境界　同一排他資源なら直列化

合格条件　独立した入力処理は同じ段、合流点は次の段

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/block-diagram-data-flow.html)

## SYN-003　順序制約

完了元と開始先→制御辺

異常・境界　自己参照と逆向きの循環を拒否

合格条件　値の配線なしで先行処理の完了を待つ

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/flat-sequence.html)

## SYN-004　キュー生成

型 T と容量→Queue<T>

異常・境界　容量ゼロを拒否

合格条件　新規キューは空で異なる型の値を拒否

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/obtain-queue.html)

## SYN-005　キュー送信

Queue<T>・値・期限→受付結果

異常・境界　満杯時は期限まで待ち失敗時は未挿入

合格条件　複数送信で受付順を維持

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/enqueue-element.html)

## SYN-006　キュー受信

Queue<T>・期限→値または期限切れ

異常・境界　閉鎖時は待機解除

合格条件　空のままの期限切れと数値ゼロの受信を区別

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/dequeue-element.html)

## SYN-007　キュー破棄

所有ハンドル→閉鎖確認

異常・境界　二重解放は無操作

合格条件　待機中の送信者と受信者が閉鎖を検知

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/release-queue.html)

## SYN-008　キュー残数

Queue<T>→残数と容量

異常・境界　閉鎖後は無効を返す

合格条件　照会を繰り返しても要素が消えない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/get-queue-status.html)

## SYN-009　最新値通知

通知先と値 T→版付き最新値

異常・境界　切断済み購読者を除外

合格条件　遅い購読者は直近の値と版を受け取る

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/send-notification.html)

## SYN-010　セマフォ

許可枠と期限→利用権

異常・境界　期限切れでは枠を消費しない

合格条件　上限到達後は枠返却まで次を通さない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/utility/semaphor-llb/acquire-semaphore-vi.html)

## SYN-011　バリア

参加数と世代→合流完了

異常・境界　取消で同世代全員を解除

合格条件　最後の参加者が来るまで先行者を待機させる

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/vi-lib/utility/rendezvs-llb/wait-at-rendezvous-vi.html)

## SYN-012　排他区間

資源IDと処理→処理結果

異常・境界　異常終了でも占有を解除

合格条件　同じ資源に対する二処理の実行区間が重ならない

ONM独自案（個別参照なし）

## SYN-013　有界バッファ

容量・満杯方針→バッファ

異常・境界　上限超過は方針に従い待機または拒否

合格条件　負荷中も残数は設定容量以内

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/obtain-queue.html)

## SYN-014　過負荷時の破棄

キュー・新値→破棄した値の有無

異常・境界　破棄許可なしでは上書きしない

合格条件　満杯のときだけ最古の一件を通知付きで除く

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/lossy-enqueue-element.html)

## SYN-015　キャンセル合流

子タスク集合・取消通知・期限→終了内訳

異常・境界　未終了IDを報告

合格条件　一つが失敗しても他の後始末を待つ

ONM独自案（個別参照なし）

## EVT-001　イベント生成

型 T と発行元→Event<T>

異常・境界　未定義型を拒否

合格条件　同型でも別の発行元のイベントは独立

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/create-user-event.html)

## EVT-002　登録

イベントと受信先→購読ID

異常・境界　同じ購読の重複を拒否

合格条件　登録完了後の発火を一度だけ配送

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/register-for-events.html)

## EVT-003　登録解除

購読ID→解除結果

異常・境界　解除済みなら無操作

合格条件　解除後の新規発火が届かない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/unregister-for-events.html)

## EVT-004　発火

Event<T> と値→配送先数

異常・境界　型不一致は全配送を拒否

合格条件　二つの購読先へ同じイベントIDが届く

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/generate-user-event.html)

## EVT-005　値変更通知

部品ID・旧値・新値→変更イベント

異常・境界　通知の再帰を検出

合格条件　同値の再設定では発火しない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/configuring-events-handled-by-the-event-structure.html)

## EVT-006　キー入力

キーと修飾キー→入力イベント

異常・境界　IME変換中のショートカットを抑止

合格条件　文字入力中の削除キーでノードを消さない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/configuring-events-handled-by-the-event-structure.html)

## EVT-007　マウス入力

画面座標とボタン→キャンバス座標

異常・境界　範囲外のドロップを取消

合格条件　ズーム変更後も同じ端子を選択できる

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/configuring-events-handled-by-the-event-structure.html)

## EVT-008　終了要求

終了理由→承認または保留

異常・境界　資源解放に失敗したら未解放IDを示す

合格条件　終了の連打で後始末が重複しない

ONM独自案（個別参照なし）

## EVT-009　イベント抑止

対象IDと抑止範囲→通知状態

異常・境界　例外時にも元の状態を復元

合格条件　一括設定後の通常の編集だけが通知される

ONM独自案（個別参照なし）

## EVT-010　待機解除

待機IDと取消要求→解除理由

異常・境界　解除済みの場合は無操作

合格条件　無期限の待機でも終了要求に応答する

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/structures/event-structure.html)

## ERR-001　エラー生成

分類・発生元・原因→診断

異常・境界　空の分類を拒否

合格条件　識別子が表示言語で変わらない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/using-error-clusters.html)

## ERR-002　エラー伝播

診断と次の処理→伝播結果

異常・境界　通常処理を飛ばし後始末は実行

合格条件　入力異常時に機器出力が呼ばれない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/using-error-clusters.html)

## ERR-003　警告

注意事項と値→警告付き結果

異常・境界　重大な失敗を警告へ格下げしない

合格条件　有効な値は下流へ渡る

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview/page/using-error-clusters.html)

## ERR-004　エラー統合

診断列→主原因と関連原因

異常・境界　同一IDの重複を除く

合格条件　並列の終了順にかかわらず両方の失敗を保持

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/merge-errors.html)

## ERR-005　原因追跡

原因IDと上位エラー→原因列

異常・境界　参照循環を打ち切る

合格条件　入れ子の最初の機器異常まで追える

ONM独自案（個別参照なし）

## ERR-006　発生位置

グラフID・ノードID・端子ID→位置

異常・境界　削除済みなら元IDを表示

合格条件　配置変更後も対象に移動できる

ONM独自案（個別参照なし）

## ERR-007　診断文生成

診断コード・言語→説明と対策

異常・境界　未翻訳ならコードを保持

合格条件　秘密情報や生の認証値を含めない

ONM独自案（個別参照なし）

## ERR-008　回復処理

失敗分類と再試行上限→回復結果

異常・境界　結果が不確定な外部出力を自動再送しない

合格条件　再試行不可なら最初の失敗で終了

ONM独自案（個別参照なし）

## ERR-009　後始末

取得済み資源列→解放結果列

異常・境界　解放失敗を主原因に追加

合格条件　途中失敗時も残りの資源を逆順に解放

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/task-llb/daqmx-clear-task-vi.html)

## ERR-010　例外境界

外部呼出結果→成功値または診断

異常・境界　プロセス異常終了を呼出失敗に変換

合格条件　失敗した子の例外で編集画面が終了しない

ONM独自案（個別参照なし）

## DAQ-001　タスク生成

機器IDとタスク名→Task

異常・境界　未接続や予約競合を拒否

合格条件　生成だけでは入出力が開始しない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/task-llb/daqmx-create-task-vi.html)

## DAQ-002　チャンネル生成

Task と端子定義列→構成済みTask

異常・境界　物理端子の重複と混在不可の種別を拒否

合格条件　複数端子指定で登録順を保持

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/channels-llb/daqmx-create-virtual-channel-vi.html)

## DAQ-003　アナログ入力

Task・入力端子・測定範囲→電圧入力定義

異常・境界　上下限の逆転を拒否

合格条件　既知の模擬標本を単位付きで受け取る

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/channels-llb/daqmx-create-channel-ai-voltage-basic-vi.html)

## DAQ-004　アナログ出力

Task・出力端子・許容範囲→電圧出力定義

異常・境界　範囲外と非有限値を拒否

合格条件　不正な値を含む列を一件も送信しない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/channels-llb/daqmx-create-channel-ao-voltage-basic-vi.html)

## DAQ-005　デジタル入力

Task・ライン一覧→論理入力定義

異常・境界　存在しないラインを拒否

合格条件　ラインごとに異なる模擬値が指定順で返る

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/channels-llb/daqmx-create-channel-di-digital-input-vi.html)

## DAQ-006　デジタル出力

Task・ライン一覧→論理出力定義

異常・境界　ライン数と値の幅の不一致を拒否

合格条件　未指定ラインの状態を変更しない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/channels-llb/daqmx-create-channel-do-digital-output-vi.html)

## DAQ-007　カウンタ入力

Task・信号源・エッジ種別→計数入力定義

異常・境界　対応しない信号経路を拒否

合格条件　指定した向きの変化だけ数える

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/channels-llb/daqmx-create-channel-ci-count-edges-vi.html)

## DAQ-008　カウンタ出力

Task・周波数・デューティ比→パルス定義

異常・境界　実現不能な設定を開始前に拒否

合格条件　模擬クロックで周期と高レベル時間を照合

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/create/channels-llb/daqmx-create-channel-co-pulse-generation-frequency-vi.html)

## DAQ-009　標本クロック

Task・クロック源・周波数・エッジ→有効な設定

異常・境界　非正の周波数や経路不一致を拒否

合格条件　指定値と採用値の差を明示

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/timing-llb/daqmx-timing-sample-clock-vi.html)

## DAQ-010　有限収録

Task・各チャンネルの標本数→有限設定

異常・境界　ゼロ件を拒否

合格条件　全チャンネルが規定数へ達した時点で完了

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/timing-llb/daqmx-timing-sample-clock-vi.html)

## DAQ-011　連続収録

Task・バッファ容量→連続設定

異常・境界　溢れを通知し無断で欠落を隠さない

合格条件　容量に到達しても自動完了せず停止を待つ

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/timing-llb/daqmx-timing-sample-clock-vi.html)

## DAQ-012　単点入出力

Task・単点モード→単一標本の操作

異常・境界　クロック同期の要否を曖昧にしない

合格条件　要求駆動の単点操作で連続収録が始まらない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/timing-llb/daqmx-timing-vi.html)

## DAQ-013　開始トリガ

Task・トリガ源・条件→待受設定

異常・境界　無効な経路を拒否

合格条件　対象外のエッジでは開始しない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/trigger-llb/daqmx-trigger-vi.html)

## DAQ-014　再トリガ

Task・再待受フラグ→再待受設定

異常・境界　機器が未対応または能力不明なら拒否

合格条件　対応する模擬機器で完了後の次の信号を受理し実行中の重複を報告

[関連する公開資料](https://www.ni.com/en/support/documentation/supplemental/21/retriggerable-tasks-in-ni-daqmx.html)

## DAQ-015　バッファ設定

Task・方向・各チャンネルの容量→実容量

異常・境界　開始後の再構成を拒否

合格条件　要求容量と実容量が違えば通知する

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/buffer-llb/daqmx-configure-input-buffer-vi.html)

## DAQ-016　タスク開始

構成済みTask→待受中または実行中

異常・境界　二重開始を拒否

合格条件　トリガ指定時は開始呼出直後に収録済みと扱わない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/task-llb/daqmx-start-task-vi.html)

## DAQ-017　読取

Task・要求件数・期限→標本行列と実件数

異常・境界　部分読取は未取得数と理由を返す

合格条件　欠損を数値ゼロで埋めない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/read-llb/daqmx-read-vi.html)

## DAQ-018　書込

Task・チャンネル別標本列→受付件数

異常・境界　部分受付時は件数を返し全件再送しない

合格条件　クロック出力は受付だけで完了にせず、要求駆動では機器が確定した完了を反映

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/write-llb/daqmx-write-vi.html)

## DAQ-019　完了待機

有限Taskと期限→完了・期限切れ・失敗

異常・境界　連続モードを拒否、期限切れで自動再開しない

合格条件　未完了時は正常な次工程へ進まず、停止と解放へ移る

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/task-llb/daqmx-wait-until-done-vi.html)

## DAQ-020　停止

実行または待受中Task→停止済みTask

異常・境界　停止失敗を残し解放を試行

合格条件　停止後の再開始は可能、設定は維持

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/task-llb/daqmx-stop-task-vi.html)

## DAQ-021　解放

所有Task→解放結果

異常・境界　解放失敗は未解放として記録

合格条件　成功後は再利用を拒否し二重解放を機器へ送らない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/task-llb/daqmx-clear-task-vi.html)

## DAQ-022　機器能力照会

機器IDと機能キー→対応・非対応・不明

異常・境界　問合せ失敗を対応済みと扱わない

合格条件　未知の機能を選んでも出力を開始しない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/ni-daqmx-labview-api-ref/page/vi-lib/daqmx/configure/system-llb/daqmx-device-property-node-vi.html)

## ARR-003　配列要素取得

Array<T,N>と軸ごとの添字→Tまたは部分配列

異常・境界　負数と範囲外は該当軸を報告

合格条件　先頭は0、空配列参照は既定値で代替しない

[関連する公開資料](https://www.ni.com/docs/en-US/bundle/labview-api-ref/page/functions/index-array.html)
