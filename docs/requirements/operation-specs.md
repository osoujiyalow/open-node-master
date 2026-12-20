# ONM 機能別要求仕様案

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

## TYP-001　符号付き整数

整数値と幅 w ∈ {8,16,32,64} → iw。符号を含む w ビットで保持する。

異常・境界　範囲は −2^(w−1) 〜 2^(w−1)−1。演算結果も範囲外なら拒否する。

合格条件　i8 の −128 と 127 は保持し、127+1 はエラー。

ONM独自案・個別参照なし

## TYP-002　符号なし整数

整数値と幅 w ∈ {8,16,32,64} → uw。非負の整数を保持する。

異常・境界　上限は 2^w−1。負値と上限超過を拒否する。

合格条件　u8 の 255 は保持し、0−1 と 255+1 はエラー。

ONM独自案・個別参照なし

## TYP-003　単精度実数

実数リテラル → f32。IEEE 754 binary32 の最近接偶数丸めを使う。

異常・境界　符号付きゼロと非正規化数を保持し、有限値が無限大に丸まる場合は診断する。

合格条件　16777217 は 16777216 に丸まり、−0.0 の符号は負。

ONM独自案・個別参照なし

## TYP-004　倍精度実数

実数リテラル → f64。IEEE 754 binary64 の最近接偶数丸めを使う。

異常・境界　NaN と正負の無限大を区別し、有限値が無限大に丸まる場合は診断する。

合格条件　16777217 は正確に保持し、9007199254740993 は 9007199254740992 になる。

ONM独自案・個別参照なし

## TYP-005　複素数

実部 T、虚部 T → Complex<T>。T は f32 または f64 とし、成分を独立に保持する。

異常・境界　異なる成分型は共通型を決めてから構築し、非有限値は成分ごとに保持する。

合格条件　(3.0,−4.0) を分解すると実部 3.0、虚部 −4.0。

ONM独自案・個別参照なし

## TYP-006　固定小数点

符号付き整数 raw:iw、分数ビット数 f:u8 → Fixed<w,f>。値は raw × 2^(−f)。

異常・境界　0 ≤ f < w とし、格納範囲を超える結果を拒否する。

合格条件　Fixed<8,2> の raw=−5 は −1.25。raw=128 はエラー。

ONM独自案・個別参照なし

## TYP-007　真偽値

真偽リテラル → bool。true と false の二値を保持する。

異常・境界　数値、文字列、未設定値を暗黙変換しない。

合格条件　false は false として取り出せ、整数 1 の直接入力はエラー。

ONM独自案・個別参照なし

## TYP-008　文字列

UTF-8 の Bytes → String。位置は 0 始まりの Unicode スカラー単位とし、正規化せず保持する。

異常・境界　空文字を許可し、不正な UTF-8 は先頭の不正バイト位置を返す。

合格条件　「A😀B」は長さ 3、位置 1 は「😀」。[65,255] は位置 1 でエラー。

ONM独自案・個別参照なし

## TYP-009　バイト列

Array<u8,1> → Bytes。順序と各バイトをそのまま保持する。

異常・境界　空列、ゼロ、非 UTF-8 データを許可する。

合格条件　[0,255,0] を往復すると長さ 3、各要素は入力と一致。

ONM独自案・個別参照なし

## TYP-010　パス

文字列 String、書式 PathStyle → Path。指定書式で絶対・相対を識別し、ファイルにはアクセスしない。

異常・境界　空文字と NUL を拒否し、親ディレクトリ要素は保持する。

合格条件　POSIX の「../data」は相対、「/data」は絶対と判定。

ONM独自案・個別参照なし

## TYP-011　時刻

Unix 秒 i64、秒未満のナノ秒 u32 → Timestamp。UTC の瞬間を保持する。

異常・境界　ナノ秒は 0〜999999999。負の時刻は秒を負の方向へ切り下げる。

合格条件　(−1,500000000) は基準時刻の 0.5 秒前、(0,1000000000) はエラー。

ONM独自案・個別参照なし

## TYP-012　列挙体

型 ID TypeId、項目 ID u32 → Enum<TypeId>。表示名と独立に項目を識別する。

異常・境界　未登録 ID と定義内の重複 ID を拒否する。

合格条件　停止=0、運転=2 の型で 2 は運転、1 はエラー。

ONM独自案・個別参照なし

## TYP-013　ビット集合

幅 w:u32、位置 Array<u32,1> → BitSet<w>。最下位を位置 0 とし、指定ビットを立てる。

異常・境界　幅 0 と位置 ≥ w を拒否し、重複は一度だけ反映する。

合格条件　幅 4 の [0,2,2] は 0101、[4] はエラー。

ONM独自案・個別参照なし

## TYP-014　レコード

スキーマ TypeId、項目 ID と型付き値の列 → Record<TypeId>。ID で各値を対応付ける。

異常・境界　必須項目の欠落、重複、未知項目、型不一致を拒否する。

合格条件　{x:i32,y:bool} に {y:true,x:2} を与えると x=2。{x:2} はエラー。

ONM独自案・個別参照なし

## TYP-015　多次元配列

形状 [u64;N]、要素列 Array<T,1> → Array<T,N>。N ≥ 1 とし、末尾の軸を最速で進める。

異常・境界　次元長 0 を許可し、形状積の桁あふれ、要素数不一致を拒否する。

合格条件　形状 [2,3]、要素 0〜5 では位置 [1,0] が 3。[2,0] と空列は成功。

ONM独自案・個別参照なし

## TYP-016　集合

Array<T,1> → Set<T>。等価判定が可能な要素の重複を除く。

異常・境界　空集合を許可し、同値関係を定義できない型を拒否する。

合格条件　[2,1,2] から作る集合は要素数 2、1 と 2 を含み 3 を含まない。

ONM独自案・個別参照なし

## TYP-017　辞書

Array<(K,V),1> → Map<K,V>。同値判定可能なキーに値を対応付ける。

異常・境界　構築時の重複キーを拒否し、未登録キーの検索は None を返す。

合格条件　[("a",0)] で a は Some(0)、b は None。a の二重登録はエラー。

ONM独自案・個別参照なし

## TYP-018　波形

開始 Timestamp、標本間隔 dt:f64 秒、標本 Array<T,1> → Waveform<T>。位置 i の相対時刻を i×dt とする。

異常・境界　dt は有限かつ正とし、空標本では開始と間隔のみ保持する。

合格条件　dt=0.25、[4,5,6] では位置 2 の相対時刻は 0.5 秒、値は 6。dt=0 はエラー。

ONM独自案・個別参照なし

## TYP-019　参照

資源 ID u64、世代 u64、型 TypeId → Ref<T>。登録済みの資源を型と世代で照合する。

異常・境界　解放済み、世代違い、型違いの参照は使用を拒否する。

合格条件　ID 7 を世代 2 で再登録すると世代 1 の参照は失敗し、同型の世代 2 は成功。

ONM独自案・個別参照なし

## TYP-020　動的値

値 T → Dynamic。実型 ID と値を対にして保持し、指定型 U と一致すれば U を返す。

異常・境界　取り出し時の暗黙変換を禁止し、不一致なら実型と要求型を報告する。

合格条件　i32 の 7 を格納し i32 で 7 を取得。f64 での取得はエラー。

ONM独自案・個別参照なし

## TYP-021　型定義

識別子 TypeId、版 u32、定義 TypeSpec → 型記述子。識別子と版で定義を一意に参照する。

異常・境界　同一 ID・同一版の異なる定義、未解決参照、値の無限再帰を拒否する。

合格条件　型 A 第1版を i32 で登録後、同版を bool で再定義すると失敗し、元の i32 が残る。

ONM独自案・個別参照なし

## TYP-022　型変換

数値 T、目標型 U、丸め方式 → U。明示変換は既定で正確な値のみ許し、指定時のみ丸める。

異常・境界　丸め後の範囲超過と非有限値の整数化を拒否する。

合格条件　2.5→i8 は既定でエラー、最近接偶数指定で 2。128→i8 は常にエラー。

ONM独自案・個別参照なし

## TYP-023　数値昇格

数値型 T、U → 共通型 C。両型の全値を正確に表せる最小型へ暗黙昇格し、整数同士は整数を優先する。

異常・境界　実際の入力値で型を変えず、共通型がなければ明示変換を求める。

合格条件　i8 と u8 は i16、i32 と f32 は f64、i64 と u64 はエラー。

ONM独自案・個別参照なし

## NUM-001　数値定数

十進リテラル String・指定型 T（整数または浮動小数点）→定数 T。整数は符号付き十進表記、実数は小数・指数も許可し最近接偶数に丸める

異常・境界　末尾の余分な文字、非有限値、型の範囲超過を編集時に拒否

合格条件　「255」を u8 に指定すると255、「256」は範囲エラー。「1.25e2」を f64 に指定すると125

ONM独自案・個別参照なし

## NUM-002　加算

整数または実数 a,b→TYP-023 の共通型 T で和 a+b を返す

異常・境界　共通型なし、整数桁あふれ、非有限の実数入力・結果はエラー

合格条件　i8(-1)+u8(255) は i16(254)。i8(127)+i8(1) はエラー

ONM独自案・個別参照なし

## NUM-003　減算

整数または実数 a,b→TYP-023 の共通型 T で差 a−b を返す

異常・境界　共通型なし、整数の範囲超過、非有限の実数入力・結果はエラー

合格条件　i16(2)−i16(5) は i16(-3)。u8(0)−u8(1) はエラー

ONM独自案・個別参照なし

## NUM-004　乗算

整数または実数 a,b→TYP-023 の共通型 T で積 a×b を返す

異常・境界　共通型なし、整数桁あふれ、非有限の実数入力・結果はエラー

合格条件　i16(-3)×i16(4) は i16(-12)。u8(16)×u8(16) はエラー

ONM独自案・個別参照なし

## NUM-005　除算

被除数 a・除数 b（ともに f64）→実数商 a/b（f64）。整数入力は TYP-023 で f64 に無損失昇格できる型のみ自動変換

異常・境界　除数が±0、非有限の入力・結果はエラー。i64 は明示変換が必要

合格条件　i32(7) と i32(2) から f64(3.5)。1.0 と -0.0 はゼロ除算エラー

ONM独自案・個別参照なし

## NUM-006　商と余り

整数 a,b→共通整数型 T の商 q と余り r。商はゼロ方向に切り、a=b×q+r を満たす

異常・境界　共通整数型なし、除数0、商が T の範囲外なら両出力を抑止

合格条件　i8(-7) と i8(3) で (-2,-1)。i8(-128) と i8(-1) は範囲エラー

ONM独自案・個別参照なし

## NUM-007　符号反転

符号付き整数または浮動小数点 x:T→同じ型 T の −x

異常・境界　符号付き整数の最小値と非有限値はエラー。浮動小数点のゼロも符号を反転

合格条件　i8(-5) は i8(5)、f64(+0) は f64(-0)、i8(-128) はエラー

ONM独自案・個別参照なし

## NUM-008　絶対値

整数または浮動小数点 x:T→同じ型 T の絶対値

異常・境界　符号付き整数の最小値と非有限値はエラー。負のゼロは正のゼロへ変換

合格条件　i16(-42) は i16(42)、f64(-0) は f64(+0)、i16(-32768) はエラー

ONM独自案・個別参照なし

## NUM-009　逆数

x:f64→逆数 1/x（f64）

異常・境界　±0、非有限の入力・結果はエラー

合格条件　-4 で -0.25、+0 と -0 はともにゼロ除算エラー

ONM独自案・個別参照なし

## NUM-010　累乗

底 x・指数 y（ともに f64）→実数の累乗 x^y（f64）

異常・境界　0 の0乗と負数乗、負の底の非整数乗、非有限の入力・結果はエラー

合格条件　(-2,3) は -8、(0,2) は0、(-2,0.5) と (0,0) は定義域エラー

ONM独自案・個別参照なし

## NUM-011　平方根

x:f64→非負の平方根（f64）

異常・境界　負数と非有限値はエラー。±0 は +0 を返す

合格条件　2 の結果と1.4142135623730951の絶対差が1e-15以下。-1 は定義域エラー

ONM独自案・個別参照なし

## NUM-012　対数

引数 x・底 b（ともに f64、底省略時は自然対数）→底 b の対数（f64）

異常・境界　x≤0、b≤0、b=1、非有限の入力・結果はエラー

合格条件　(8,2) で3との絶対差が1e-12以下。底省略で1は0、(8,1) は定義域エラー

ONM独自案・個別参照なし

## NUM-013　指数

x:f64→自然指数関数 exp(x)（f64）

異常・境界　非有限の入力・結果はエラー。小さな正の結果が丸めで +0 になる場合は許容

合格条件　0 は1、1 は2.718281828459045との絶対差が1e-15以下、1000 は範囲エラー

ONM独自案・個別参照なし

## NUM-014　正弦

角度 x（f64、ラジアン）→sin(x)（f64）

異常・境界　非有限の角度はエラー。負角も許可

合格条件　-π/2 で -1、π で0との絶対差が各1e-15以下。NaN はエラー

ONM独自案・個別参照なし

## NUM-015　余弦

角度 x（f64、ラジアン）→cos(x)（f64）

異常・境界　非有限の角度はエラー。負角も許可

合格条件　0 は1、π/2 で0との絶対差が1e-15以下。+∞ はエラー

ONM独自案・個別参照なし

## NUM-016　正接

角度 x（f64、ラジアン）→tan(x)（f64）

異常・境界　非有限の入力・結果はエラー。極の近傍は有限なら値を切り詰めない

合格条件　π/4 で1との絶対差が1e-15以下。1.5707963267948966 では1e15を超える有限値

ONM独自案・個別参照なし

## NUM-017　逆三角関数

関数種別 enum（asin,acos,atan）・x:f64→主値の角度（f64、ラジアン）。asin は±π/2以内、acos は0～π、atan は±π/2の間

異常・境界　非有限値は全種で拒否。asin と acos は閉区間 [-1,1] 外を拒否

合格条件　asin(1)、acos(-1)、atan(1) が順にπ/2、π、π/4との絶対差1e-15以下。asin(1.01) はエラー

ONM独自案・個別参照なし

## NUM-018　丸め

x:f64→最も近い整数値（f64）。中間値は偶数側を採用

異常・境界　非有限値はエラー。整数型への変換は行わない

合格条件　2.5、3.5、-2.5 は順に2.0、4.0、-2.0

ONM独自案・個別参照なし

## NUM-019　切り上げ

x:f64→x 以上で最小の整数値（f64、正の無限大方向）

異常・境界　非有限値はエラー。整数値は変更しない

合格条件　1.2、-1.2、-2.0 は順に2.0、-1.0、-2.0

ONM独自案・個別参照なし

## NUM-020　切り捨て

x:f64→x 以下で最大の整数値（f64、負の無限大方向）

異常・境界　非有限値はエラー。整数値は変更しない

合格条件　1.2、-1.2、-2.0 は順に1.0、-2.0、-2.0

ONM独自案・個別参照なし

## NUM-021　乱数

シード u64 または前回の生成状態 RngState→一様擬似乱数 f64 と次状態。同じ方式・版と初期状態で再現可能な系列を生成

異常・境界　範囲は0以上1未満。シード0も有効。異なる方式・版の状態は拒否。暗号用途は対象外

合格条件　シード0から独立に生成した各1000個が全て範囲内で系列がビット一致し、500個後の状態から再開した500個が後半と一致

ONM独自案・個別参照なし

## NUM-022　複素数合成

実部 a・虚部 b（同じ浮動小数点型 F）→複素数 Complex<F>（a+bi）

異常・境界　成分型の混在は TYP-023 で揃える。非有限値とゼロの符号を成分ごとに保持

合格条件　f64(3) と f64(-4) は倍精度の3−4i。虚部が NaN の場合も実部の3を保持

ONM独自案・個別参照なし

## NUM-023　実虚部分離

複素数 z:Complex<F>（F は浮動小数点型）→実部 F・虚部 F の順で取り出す

異常・境界　非有限値も成分ごとに出力。精度とゼロの符号を維持

合格条件　f32(-0) と f32(2.5) を NUM-022 で合成して分離すると、両成分が元の f32 とビット一致

ONM独自案・個別参照なし

## ARR-001　配列初期化

形状 [u64;N]・初期値 T→全要素を初期値で満たす Array<T,N>

異常・境界　長さ0の軸も保持する。要素数や必要バイト数が上限を超えたら確保前に失敗する

合格条件　形状 [2,3] と 7 で [[7,7,7],[7,7,7]]、[2,0] なら形状 [2,0] の空配列になる

ONM独自案・個別参照なし

## ARR-002　配列サイズ取得

Array<T,N>→軸順の長さ [u64;N] と総要素数 u64

異常・境界　空配列でも全軸の長さを返し、総要素数は0とする

合格条件　[[1,2,3],[4,5,6]] で [2,3] と6、形状 [0,4] で [0,4] と0を返す

ONM独自案・個別参照なし

## ARR-004　配列構築

要素列 T→Array<T,1>、または同形の配列列 Array<T,N>→先頭に新軸を加えた Array<T,N+1>。入力順に積む

異常・境界　型が異なる入力や形状の不一致は端子を示して拒否する。入力端子を1個以上必要とする

合格条件　[1,2] と [3,4] を積むと [[1,2],[3,4]] となり、2番目が [3] ならその端子で失敗する

ONM独自案・個別参照なし

## ARR-005　部分配列取得

Array<T,N>・開始位置 [i64;N]・長さ [u64;N]→各軸で開始位置から指定個数を取り出した Array<T,N>

異常・境界　負の位置や残りを超える長さは軸番号付きで拒否。軸末尾の直後は長さ0だけ許可する

合格条件　[[1,2,3],[4,5,6]] に開始 [0,1]、長さ [2,2] で [[2,3],[5,6]]、長さ [2,3] なら軸1のエラーになる

ONM独自案・個別参照なし

## ARR-006　配列要素置換

Array<T,N>・添字 [i64;N]・置換値 T→指定した1要素だけを変えた同形の Array<T,N>

異常・境界　負数または軸長以上の添字は該当軸を報告する。入力配列は変更しない

合格条件　[[1,2],[3,4]] の [1,0] に9を指定すると [[1,2],[9,4]] を返し、[1,2] は軸1で失敗する

ONM独自案・個別参照なし

## ARR-007　配列への挿入

Array<T,1>・位置 i64・挿入列 Array<T,1>→指定位置の直前に挿入した Array<T,1>

異常・境界　位置が軸長なら末尾に追加し、負数か軸長超過なら軸0を報告。結果の長さが上限を超えたら失敗する

合格条件　[1,4] の位置1に [2,3] で [1,2,3,4]、位置2なら [1,4,2,3] になる

ONM独自案・個別参照なし

## ARR-008　配列から削除

Array<T,1>・開始位置 i64・個数 u64→残った列と取り除いた列を元の順序の Array<T,1> として返す

異常・境界　開始位置は0から軸長まで許可し、範囲外や残数超過なら軸0を報告。個数0は変更なし

合格条件　[1,2,3,4] の位置1から2個で [1,4] と [2,3]、位置4から0個で元の列と [] を返す

ONM独自案・個別参照なし

## ARR-009　配列の転置

Array<T,2>→行と列を交換し、入力 [i,j] を出力 [j,i] に置く Array<T,2>

異常・境界　空の軸も交換する。2次元以外の入力は型検査で拒否する

合格条件　[[1,2,3],[4,5,6]] は [[1,4],[2,5],[3,6]]、形状 [0,3] は [3,0] になる

ONM独自案・個別参照なし

## ARR-010　配列の次元変更

Array<T,N>・新形状 [u64;M]→最終軸を最速で進めた要素順を保つ Array<T,M>

異常・境界　新形状の総要素数が一致しない場合や積が上限を超える場合は拒否。補充や切り捨ては行わない

合格条件　[[1,2,3],[4,5,6]] と [3,2] で [[1,2],[3,4],[5,6]]、[2,2] は失敗する

ONM独自案・個別参照なし

## ARR-011　配列の並べ替え

Array<T,1>・順序 enum（昇順、降順）→比較可能な要素を安定ソートした Array<T,1>

異常・境界　NaN を含む場合は最初の該当位置を報告。空列は空のまま返す

合格条件　[3,1,2,1] の昇順は [1,1,2,3]、降順は [3,2,1,1] 。[1,+0.0,−0.0] の昇順は [+0.0,−0.0,1] でゼロの符号順を保つ

ONM独自案・個別参照なし

## ARR-012　配列内検索

Array<T,1>・検索値 T・開始位置 i64→開始位置以降で LOG-001 が真になる最初の添字 Option<u64>

異常・境界　開始位置が軸長または一致なしなら None、負数か軸長超過なら軸0を報告する

合格条件　[4,2,4] で4を位置1から探すと Some(2)、位置3からなら None を返す

ONM独自案・個別参照なし

## ARR-013　連結

2つの Array<T,N>・軸 i64→指定軸方向に第1入力の後ろへ第2入力をつないだ Array<T,N>

異常・境界　軸が0以上 N 未満でない場合や他軸の長さが異なる場合は該当軸を報告。長さの加算あふれは拒否する

合格条件　[[1],[2]] と [[3],[4]] を軸1でつなぐと [[1,3],[2,4]]、軸0なら [[1],[2],[3],[4]] になる

ONM独自案・個別参照なし

## ARR-014　反転

Array<T,N>・軸 i64→指定軸だけ添字 i を軸長−1−i に置き換えた Array<T,N>

異常・境界　負数か N 以上の軸は報告。軸長0または1では入力と同じ値を返す

合格条件　[[1,2],[3,4]] は軸0なら [[3,4],[1,2]]、軸1なら [[2,1],[4,3]] になる

ONM独自案・個別参照なし

## ARR-015　回転

Array<T,1>・移動量 i64→正で右、負で左へ循環移動した Array<T,1>

異常・境界　空列は剰余を求めず [] を返す。空でなければ軸長を法として移動量を正規化する

合格条件　[1,2,3] を4移動すると [3,1,2]、−1移動すると [2,3,1] になる

ONM独自案・個別参照なし

## ARR-016　重複除去

Array<T,1>→LOG-001 で既出の値と一致する要素を除き、初出順に並べた Array<T,1>

異常・境界　空列は [] を返す。NaN 同士は一致せず、正負のゼロは最初の一方を残す

合格条件　[3,1,3,2,1] は [3,1,2]、[−0.0,+0.0] は [−0.0] になる

ONM独自案・個別参照なし

## ARR-017　行列分離

Array<T,2>・方向 enum（行、列）・位置 i64→指定した行または列 Array<T,1> と残りの行列 Array<T,2>

異常・境界　行は軸0、列は軸1で負数と軸長以上を報告する。最後の1本を取り除いた軸は長さ0で保持する

合格条件　[[1,2,3],[4,5,6]] から列1を分けると [2,5] と [[1,3],[4,6]] を返す

ONM独自案・個別参照なし

## ARR-018　間引き

Array<T,1>・開始位置 i64・間隔 u64→開始位置から指定間隔ごとの要素を並べた Array<T,1>

異常・境界　間隔0は拒否。開始位置が軸長なら []、負数か軸長超過なら軸0を報告。次の位置が表現範囲を超える前に終了する

合格条件　[0,1,2,3,4,5] に開始1、間隔2で [1,3,5]、開始1、間隔8で [1] を返す

ONM独自案・個別参照なし

## ARR-019　最大最小

Array<T,1>→最大値 T とその添字 u64、最小値 T とその添字 u64。同値なら先頭を選ぶ

異常・境界　空列は極値なしのエラー。比較不能な型を拒否し、NaN は最初の該当位置を報告する

合格条件　[5,1,5,1] なら最大 (5,0)、最小 (1,1) を返し、[7] なら両方 (7,0) を返す

ONM独自案・個別参照なし

## ARR-020　抽出条件指定

Array<T,1>・選択マスク Array<bool,1>→真の位置にある値 Array<T,1> と元の添字 Array<u64,1> を入力順に返す

異常・境界　長さが異なる場合は両方の長さを示して拒否する。真がなければ両出力を空にする

合格条件　[7,8,7] と [true,false,true] で [7,7] と [0,2] を返し、マスク [true] は失敗する

ONM独自案・個別参照なし

## STR-001　連結

文字列列 Array<String,1>→String。入力順に区切りなしで連結し、Unicode正規化を行わない

異常・境界　空列は空文字。UTF-8の合計バイト数が出力上限を超える場合は生成前に拒否する

合格条件　["A","","計","測"]は"A計測"、上限6バイトなら7バイト必要と報告し部分出力しない

ONM独自案・個別参照なし

## STR-002　長さ取得

文字列 String→長さ u64。Unicodeスカラー値の個数を返す

異常・境界　空文字は0。結合文字を独立して数え、UTF-8のバイト数や表示幅は使わない

合格条件　"Aあ😀"は3、eに結合アクセントU+0301を続けると2、合成済みのéは1

ONM独自案・個別参照なし

## STR-003　部分文字列

文字列 String・開始位置 u64・個数 u64→String。0起点のUnicodeスカラー単位で開始位置から指定個数を取得する

異常・境界　開始位置が長さを超える場合や個数が残りを超える場合は範囲エラー。末尾から0個は許可する

合格条件　"A😀計"の開始1、個数2は"😀計"。開始3、個数0は空文字、開始3、個数1は範囲エラー

ONM独自案・個別参照なし

## STR-004　分割

文字列 String・区切り String→Array<String,1>。左から重ならない完全一致で分割し、空要素を保持する

異常・境界　空の区切りは拒否する。入力が空なら空文字1件を返す

合格条件　"::a::::b::"を"::"で分けると["","a","","b",""]、"abc"を","で分けると["abc"]

ONM独自案・個別参照なし

## STR-005　検索

文字列 String・検索語 String・開始位置 u64→Option<u64>。0起点のUnicodeスカラー位置で指定位置以降の最初の完全一致を返す

異常・境界　空の検索語と末尾を超える開始位置を拒否する。未検出はNoneとする

合格条件　"😀aあa"で"a"を開始2から探すとSome(3)、開始4ではNone、開始5は範囲エラー

ONM独自案・個別参照なし

## STR-006　置換

文字列 String・検索語 String・置換語 String→置換後 String と件数 u64。原文の左から重ならない一致を全置換する

異常・境界　空の検索語は拒否し、空の置換語は削除として扱う。置換後の語を再検索しない

合格条件　"aaa"の"aa"を"X"に置換すると"Xa"で1件、"a"の"a"を"aa"に置換すると"aa"で1件

ONM独自案・個別参照なし

## STR-007　正規表現

文字列 String・パターン String→Option<Range<u64>>。Unicode対応の正規表現で左端の最初の一致を0起点スカラーの半開区間で返し、同位置は選択肢の記述順を優先する

異常・境界　不正構文や未対応の後方参照は診断し、未検出のNoneと区別する。長さ0の一致も許可する

合格条件　"測12V"と"[0-9]+"では[1,3)、"測"と"^"では[0,0)、"("は構文エラー

ONM独自案・個別参照なし

## STR-008　大小変換

文字列 String・変換方向 Upper/Lower→String。ロケールに依存しないUnicodeの標準大文字・小文字変換を行う

異常・境界　変換で長さが増える場合も全結果を保持し、出力上限を超えたら切り詰めず拒否する

合格条件　"Straße"の大文字化は"STRASSE"、"ABC測"の小文字化は"abc測"、空文字は空文字

ONM独自案・個別参照なし

## STR-009　空白除去

文字列 String・対象端 Start/End/Both→String。指定した端からUnicode White_Spaceに該当する文字を連続して除去する

異常・境界　内部の空白を保持し、全て空白なら空文字を返す

合格条件　"　A B "をBothで処理すると"A B"、Startでは"A B "、全角空白だけなら空文字

ONM独自案・個別参照なし

## STR-010　数値化

文字列 String・目標型 i64/u64/f64→指定型の値。ASCII十進数字列に任意の先頭符号を許し、実数のみ小数部と符号付きまたは符号なしの指数部を許す

異常・境界　空白・桁区切り・末尾の余分な文字・符号なし型の負号・範囲超過・非有限値を拒否する。小数部と指数部は指定時にそれぞれ1桁以上の数字を必要とする

合格条件　"-1.25e2"をf64にすると-125、"12V"をi64にすると位置2で失敗、"-1"をu64にすると失敗

ONM独自案・個別参照なし

## STR-011　書式化

数値 f64・小数部桁数 u8→String。十進固定小数点で最近接偶数丸めを行い、小数点はピリオド、指定桁まで末尾を0で埋める

異常・境界　非有限値、桁数18超を拒否する。桁数0では小数点を付けない

合格条件　2.5の0桁は"2"、3.5の0桁は"4"、1.25の3桁は"1.250"、19桁はエラー

ONM独自案・個別参照なし

## STR-012　バイト変換

文字列 String→バイト列 Bytes、またはBytes→String。UTF-8で相互変換し、終端バイトやBOMを自動付加・削除しない

異常・境界　不正なUTF-8は最初の不正列の開始バイト位置を0起点で報告し、代替文字に置き換えない

合格条件　"あ"は16進[E3,81,82]に変換でき、逆変換でも"あ"。16進[41,FF]は位置1で失敗

ONM独自案・個別参照なし

## STR-013　文字コード変換

バイト列 Bytes・変換元 Encoding・変換先 Encoding→Bytes。UTF-8、UTF-16LE、UTF-16BE間で厳密に復号し再符号化する

異常・境界　符号化方式は明示しBOMを文字として保持する。未対応方式、奇数長のUTF-16、孤立サロゲートを拒否する

合格条件　UTF-8の16進[E3,81,82]はUTF-16LEで[42,30]、BEで[30,42]。LEの[00,D8]は失敗

ONM独自案・個別参照なし

## STR-014　区切り表読込

表テキスト String・区切り char→Array<String,2>。引用外のLFまたはCRLFで行を分け、二重引用符で囲ったセル内の改行を保持し二重の引用符を1個に戻す

異常・境界　空入力は0行0列。末尾改行で余分な行を作らない。区切りに引用符・CR・LFは不可。閉じ忘れ、不正な引用や列数不一致には行と列を報告する

合格条件　カンマ区切りの「a,"b,c"」と「d,」の2行は[["a","b,c"],["d",""]]。2行目が「d」だけなら2行目の列不足を報告する

ONM独自案・個別参照なし

## STR-015　区切り表出力

表 Array<String,2>・区切り char→String。行末にLFを付け、区切り・二重引用符・CR・LFを含むセルを二重引用符で囲み、内部の二重引用符を2個にする

異常・境界　区切りに二重引用符・CR・LFは不可。0行0列は空文字、片方の次元だけが0の表は形状を復元できないため拒否する

合格条件　[["a","b,c"],["d",""]]をカンマ区切りで出力すると「a,"b,c"」と「d,」の各末尾にLFが付き、STR-014で元の表に戻る

ONM独自案・個別参照なし

## LOG-001　一致

a,b:T（等値比較可能な型）→bool。値の一致を返す。LOG-001〜009の異種数値は入力各型の全値を正確に表現可能な最小共通型に昇格する。

異常・境界　共通型を一意に決められない場合は明示変換を要求。浮動小数点の比較に許容差を設けず、NaNは自身とも一致しない。

合格条件　−0.0と+0.0はtrue、NaNとNaNはfalse。i8の7とu8の7はtrue、i64の7とf64の7.0は暗黙比較を拒否。

ONM独自案・個別参照なし

## LOG-002　不一致

a,b:T（等値比較可能な型）→bool。LOG-001の結果を反転する。

異常・境界　型エラーはそのまま報告。片方でもNaNならtrue。

合格条件　3と3はfalse、3と4はtrue、NaNとNaNはtrue、−0.0と+0.0はfalse。

ONM独自案・個別参照なし

## LOG-003　より大きい

a,b:T（整数または実数）→bool。共通型でaがbより大きいかを返す。

異常・境界　複素数は拒否。等値または片方でもNaNならfalse。

合格条件　5と4はtrue、5と5はfalse、NaNと0.0はfalse。

ONM独自案・個別参照なし

## LOG-004　より小さい

a,b:T（整数または実数）→bool。共通型でaがbより小さいかを返す。

異常・境界　複素数は拒否。等値または片方でもNaNならfalse。

合格条件　i8の−1とu8の1はtrue、0と0はfalse、1.0とNaNはfalse。

ONM独自案・個別参照なし

## LOG-005　以上

a,b:T（整数または実数）→bool。共通型でaがb以上かを返す。

異常・境界　複素数は拒否。片方でもNaNならfalse。

合格条件　−0.0と+0.0はtrue、2と3はfalse、NaNとNaNはfalse。

ONM独自案・個別参照なし

## LOG-006　以下

a,b:T（整数または実数）→bool。共通型でaがb以下かを返す。

異常・境界　複素数は拒否。片方でもNaNならfalse。

合格条件　−3と−3はtrue、−2と−3はfalse、1.0とNaNはfalse。

ONM独自案・個別参照なし

## LOG-007　範囲判定

値x・下限L・上限H:T（整数または実数）、両端の包含指定:各bool（既定は両方true）→bool。上下の条件をともに満たす場合にtrue。

異常・境界　L>Hまたは端点がNaNならエラー。xがNaNならfalse。L=Hでは両端を含む場合だけ一致値を許容。

合格条件　x=5は[2,5]でtrue、[2,5)でfalse。[5,5]でtrue、(5,5]でfalse。

ONM独自案・個別参照なし

## LOG-008　範囲制限

値x・下限L・上限H:T（整数または実数）→共通型T。xが下限未満ならL、上限超ならH、閉区間内ならxを返す。

異常・境界　L>HまたはいずれかがNaNならエラー。L=Hを許可。

合格条件　[0,10]で−2、4、11をそれぞれ0、4、10に変換。[3,3]で9は3。下限10・上限0は拒否。

ONM独自案・個別参照なし

## LOG-009　条件選択

条件:bool、真側・偽側の値:T→T。両値の到着後、条件がtrueなら真側、falseなら偽側を共通型で返す。

異常・境界　両値の型が両立しなければ拒否。選択しない側の実行も省略せず、入力エラーは伝播する。

合格条件　falseと真側7・偽側9で9。trueで真側7が届いても偽側が未着なら出力せず、偽側が失敗したらエラー。

ONM独自案・個別参照なし

## LOG-010　論理積

a,b:bool→bool。両方がtrueのときだけtrue。

異常・境界　数値からの暗黙変換を拒否。aがfalseでもbの到着を待ち、入力エラーを伝播する。

合格条件　(true,true)はtrue、(true,false)、(false,true)、(false,false)はすべてfalse。

ONM独自案・個別参照なし

## LOG-011　論理和

a,b:bool→bool。少なくとも一方がtrueならtrue。

異常・境界　数値からの暗黙変換を拒否。aがtrueでもbの到着を待ち、入力エラーを伝播する。

合格条件　(false,false)はfalse、(true,false)、(false,true)、(true,true)はすべてtrue。

ONM独自案・個別参照なし

## LOG-012　排他的論理和

a,b:bool→bool。ちょうど一方がtrueならtrue。

異常・境界　整数のビット演算には転用せず、bool以外は拒否。

合格条件　(true,false)、(false,true)はtrue、(false,false)、(true,true)はfalse。

ONM独自案・個別参照なし

## LOG-013　否定

a:bool→bool。真偽を反転する。

異常・境界　0、1や文字列を真偽値とみなさず型エラーを報告。

合格条件　trueはfalse、falseはtrue、u8の1は拒否。

ONM独自案・個別参照なし

## LOG-014　ビットシフト

x:幅Wの符号なし整数、方向:左または右、移動量k:u64→元の整数型。kビット移動し、空いた位置を0で埋め、幅外のビットを捨てる。

異常・境界　k=0で元の値。k≥Wは拒否し、移動量を自動で剰余化しない。

合格条件　u8の0x81を左に1で0x02、右に1で0x40。移動量8はエラー。

ONM独自案・個別参照なし

## LOG-015　ビット回転

x:幅Wの符号なし整数、方向:左または右、回転量k:u64→元の整数型。端から出るビットを反対端へ戻す。

異常・境界　回転量はkをWで割った余り。0または幅の倍数なら元の値。

合格条件　u8の0x81を左に9で0x03、右に1で0xC0、右に8で0x81。

ONM独自案・個別参照なし

## LOG-016　ビット抽出

x:幅Wの符号なし整数、開始位置p・長さn:u64→元の整数型。最下位を0番とし、p番から上位へnビットを取り出して右詰めし、上位を0で埋める。

異常・境界　p≥W、n=0、n>W−pは拒否。全幅の抽出を許可。

合格条件　u8の0xB6で(p,n)=(2,3)は5、(0,8)は0xB6、(7,2)はエラー。

ONM独自案・個別参照なし

## LOG-017　全要素判定

入力:Array<bool,N>→bool。全軸を対象に、すべての要素がtrueならtrueを返す。

異常・境界　要素数0はtrue。真偽値以外の要素型を拒否。

合格条件　[[true,true],[true,false]]はfalse、[true,true]と空の真偽値配列はtrue。

ONM独自案・個別参照なし

## SUB-001　サブグラフ定義

定義ID・版 u32・公開端子列 Port[]・本体 Graph→固定版の参照 GraphRef。呼出側はIDと版で解決する。自己・相互再帰は同時登録する定義群内で参照を解決し、全件成功時だけ一括確定する

異常・境界　同一ID・版の二重登録と未解決の内部参照を拒否し、登録済み定義を維持する

合格条件　増幅器gの版1を2倍、版2を3倍で登録し、版1への入力4は8、版2では12。版1の再登録後も元の8を返す

ONM独自案・個別参照なし

## SUB-002　入出力宣言

端子ID・表示名 String・方向 Direction・型 TypeId の列→入出力署名 Signature。配線は端子IDで照合する

異常・境界　ID重複、型不明、内部配線との方向不一致は公開前に端子IDを報告する

合格条件　入力pの表示名を「温度」から「試料温度」に変更してもpのf64配線は残り、出力にもpを指定すると拒否する

ONM独自案・個別参照なし

## SUB-003　必須端子

署名 Signature・端子別の配線表 Bindings→検証済み呼出 Call。全必須入力に型適合する供給元を要求する

異常・境界　未接続の必須入力は端子IDを列挙して起動を阻止する。値0やfalseも接続済みとして扱う

合格条件　必須入力enableにfalseを接続すれば検証成功。切断するとenableの診断が出て本体の実行回数は0

ONM独自案・個別参照なし

## SUB-004　既定値

任意入力 Port<T>・既定値 T・接続情報 Binding<T>→引数 T。未配線のときだけ既定値を採用する

異常・境界　既定値の型不一致は定義時に拒否し、配線元の失敗を既定値で隠さない

合格条件　既定値5のi32端子は未配線で5、0を接続すると0、供給元が失敗すると本体を起動しない

ONM独自案・個別参照なし

## SUB-005　型別実装

型別候補 GraphRef[]・入力型列 TypeId[]→選択した GraphRef。完全一致を優先し、次に損失のない暗黙昇格だけで適合する候補を探す

異常・境界　最優先の候補が複数なら曖昧、0件なら非対応と診断し、登録順に依存させない

合格条件　i32版とf64版にi32を与えるとi32版、i16なら両方へ昇格できるため曖昧、Stringなら非対応

ONM独自案・個別参照なし

## SUB-006　再入呼出

再入可能な GraphRef・引数 Args・呼出ID→呼出ID付き結果 Result<T>。各呼出に独立したローカル状態を確保する

異常・境界　失敗した呼出の領域を破棄し、別の呼出のローカル状態を変更しない。明示的な共有資源は別途同期する

合格条件　ローカル変数に入力を保存してから読み戻す処理にA=2、B=9を同時投入し、Bが先に終了してもAは2、Bは9

ONM独自案・個別参照なし

## SUB-007　非再入呼出

非再入の GraphRef・引数 Args・受付順 u64→結果 Result<T>。同一定義ID・版の呼出を受付順に直列化する

異常・境界　待機中の取消はキューから除外し、実行中の失敗でも後始末後に占有を解く。待ちの循環は診断して拒否する

合格条件　A、B、Cの順に受け付け、A実行中にBを取り消しAが失敗すると、Aの後始末後にCだけが開始し最大同時実行数は1

ONM独自案・個別参照なし

## SUB-008　動的呼出

実行時参照 GraphRef・期待署名 Signature・引数 Args・権限集合 Permissions→結果 Result<T>。登録済みの固定版を解決し署名と実行権限を検査する

異常・境界　参照切れ、署名不一致、権限不足なら本体を起動しない。機器操作には別途機器権限を要求する

合格条件　登録済み倍算器i32→i32に実行権限付きで3を渡すと6。期待出力をStringに変えると拒否し実行回数は増えない

ONM独自案・個別参照なし

## SUB-009　再帰

再入可能な GraphRef・引数 Args・深さ上限 u32→結果 Result<T>。初回を深さ1とし相互再帰も同じ呼出経路で数える

異常・境界　上限0は設定エラー。上限超過は次の本体に入る前に停止し、確保済み領域を内側から解放する

合格条件　0で1を返す再帰階乗に3を入力し、上限4では6、上限3では4回目に入らず深さ超過を返す

ONM独自案・個別参照なし

## SUB-010　制御された終了

呼出ID・停止要求 CancelToken→終了状態 Status と後始末診断 Diagnostic[]。新規処理を止め、進行中の子の終了を待って資源を解放する

異常・境界　停止要求は重複しても解放は1回。後始末の失敗を記録し、停止時に未確定の正常出力を公開しない

合格条件　模擬資源を確保した呼出に停止要求を2回送り、子の終了後に解放を1回だけ試みる。解放失敗時も取消理由と失敗診断を両方保持する

ONM独自案・個別参照なし

## SUB-011　ヘルプ生成

固定版 GraphRef・署名 Signature・端子説明 Map<PortId,String>→ヘルプ String。宣言順に方向、型、必須性、既定値を展開する

異常・境界　欠けた説明には「未記入」を表示し、説明内のマークアップを文字として表示する。本体を起動しない

合格条件　説明のない任意入力gain:f64、既定値1.5を含む版2から生成すると、版2・入力・gain・f64・任意・1.5・未記入が表示され実行回数は0

ONM独自案・個別参照なし
