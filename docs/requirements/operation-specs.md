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

## IDE-001　プロジェクト作成

保存先 Path、名称 String → ProjectId。新規 .onm に版、空の意味グラフと独立した配置を記録する。

異常・境界　空名と既存ファイルへの上書きを拒否する。

合格条件　空の作業先に A を作成すると A.onm のノード数は 0。再作成は失敗し ID は変わらない。

ONM独自案・個別参照なし

## IDE-002　再読込

文書 Path、現行 Revision → Project。読込候補の版と ID 参照を検証後に置き換える。

異常・境界　未保存変更は破棄確認まで保持し、解析失敗時も現行文書を残す。

合格条件　保存時のノード n7 が再読込後も n7。壊れた JSON の読込後も n7 が残る。

ONM独自案・個別参照なし

## IDE-003　対象環境切替

Project、対象 TargetId → BuildPlan。対象の対応機能を照合し実行計画を再生成する。

異常・境界　未対応のノード ID を報告し、機器を自動起動しない。

合格条件　模擬対象で n3 が未対応なら n3 を表示し、機器への書込は 0 件。

ONM独自案・個別参照なし

## IDE-004　依存関係表示

Project、起点 ModuleId → DependencyGraph。直接依存と推移依存を区別して表示する。

異常・境界　未解決参照は残し、既訪問 ID の再展開を止める。

合格条件　A→B→C→A で A 起点の直接依存は B、推移先に C があり、表示は 3 頂点で終了。

ONM独自案・個別参照なし

## IDE-005　相対パス解決

基準ディレクトリ Path、相対位置 Path → Path。基準から区切りと親要素を解決する。

異常・境界　絶対パスを相対指定として受け付けず、存在確認は別途行う。

合格条件　基準 /p/src と ../lib/a から /p/lib/a を得る。作業ディレクトリ変更後も一致。

ONM独自案・個別参照なし

## IDE-006　フォルダ移動

Project、移動元 Path、移動先 Path → ChangeSet。フォルダ移動と相対参照の更新をまとめて扱う。

異常・境界　移動先衝突時は開始せず、途中失敗時は復旧状況を報告する。

合格条件　lib を parts に移すと lib/a は parts/a を指し、対象の ModuleId は同一。

ONM独自案・個別参照なし

## IDE-007　参照先修復

欠落参照 RefId、候補 Path → ResolvedRef。候補の公開 ID と端子仕様を照合して参照先を更新する。

異常・境界　同名でも ID や型が異なれば自動修復しない。

合格条件　要求 ID m4 に対し m5 の同名ファイルは拒否し、互換な m4 を選ぶと欠落数が 1 減る。

ONM独自案・個別参照なし

## IDE-008　検索置換

対象範囲 Scope、検索語 String、置換語 String → ChangeSet。表示名と注釈の一致をプレビューし確定分だけ置換する。

異常・境界　空の検索語を拒否し、内部 ID と演算定義を除外する。

合格条件　表示名 A が 2 件のうち 1 件だけ B に変わり、両者の ID は不変。

ONM独自案・個別参照なし

## IDE-009　差分表示

旧版 Project、新版 Project → Diff。安定 ID で対応付けて意味変更と配置変更を分ける。

異常・境界　片側だけの ID は追加または削除として扱う。

合格条件　n1 の x を 10 から 20 に変えるだけなら配置差分 1 件、意味差分 0 件。

ONM独自案・個別参照なし

## IDE-010　競合検出

基準版、手元版、外部版の Project → Conflict[]。同じ ID の同一項目に対する異なる変更を検出する。

異常・境界　削除と編集の競合を残し、同じ値への変更は統合する。

合格条件　n2 の定数 1 を片方で 2、他方で 3 にすると競合 1 件。双方 2 なら 0 件。

ONM独自案・個別参照なし

## IDE-011　設定分離

共有 ProjectSettings、個人 UserSettings → EffectiveSettings。実行設定は共有、表示設定は個人領域から取得する。

異常・境界　個人設定にある実行設定は無視して診断する。

合格条件　共有周期 10 ms、個人倍率 150% で保存すると共有文書に倍率がなく、周期は 10 ms。

ONM独自案・個別参照なし

## IDE-012　無画面起動

引数 Array<String,1> → 終了コード i32、診断列。画面を生成せず指定文書を検証し、明示された許可範囲だけ実行する。

異常・境界　不正引数、検証失敗、未許可の実機操作は非ゼロで終了する。

合格条件　画面なしで正常文書の検証は 0、存在しない文書は非ゼロ。どちらも機器接続 0 回。

ONM独自案・個別参照なし

## UI-001　数値入力

入力 String、数値型 TypeId → 数値 T の確定イベント。確定時に構文と範囲を検査する。

異常・境界　編集中の負号だけでは更新せず、不正確定時は旧値を保持する。

合格条件　i8 に「-5」を確定すると −5、続く 128 は拒否され −5 が残る。

ONM独自案・個別参照なし

## UI-002　押しボタン

押下・解放 InputEvent → bool の変化列。押下中だけ true とする。

異常・境界　重複押下を無視し、操作取消やフォーカス喪失時は解除する。

合格条件　初期 false から押下、再押下、取消で通知は [true,false]。

ONM独自案・個別参照なし

## UI-003　トグル

状態 bool、確定操作 Activate → bool。操作 1 回で保持状態を反転する。

異常・境界　途中取消とキーの自動反復では反転しない。

合格条件　false から 1 回操作して離すと true、次の操作で false。

ONM独自案・個別参照なし

## UI-004　ランプ

状態 bool → LampView。点灯状態を色と文字の両方で示す。

異常・境界　値未着を消灯と区別し、表示操作で入力値を変更しない。

合格条件　未着、true、false の順に「未取得」「点灯」「消灯」を表示。

ONM独自案・個別参照なし

## UI-005　文字入力

編集 String、確定 InputEvent → String。入力方式の変換確定後に文字列を通知する。

異常・境界　変換途中の通知を抑え、空文字と改行を許可する。

合格条件　「か」を「蚊」に変換して確定すると「蚊」だけを 1 回通知。

ONM独自案・個別参照なし

## UI-006　列挙選択

項目列 Array<Item,1>、選択 ID u32 → Enum<T>。表示順に依存せず ID で選択する。

異常・境界　削除済み ID は未解決と表示し、先頭項目に切り替えない。

合格条件　ID 7 の「運転」を選択後に一覧を逆順にしても出力は 7。

ONM独自案・個別参照なし

## UI-007　スライダー

相対位置 f64、上下限 f64、刻み f64 → f64。範囲内の最寄りの目盛に合わせ、等距離なら大きい側を採る。

異常・境界　位置を 0〜1 に制限し、刻み 0 以下や逆転範囲は拒否する。

合格条件　範囲 0〜10、刻み 2、位置 0.5 で 6、位置 1.2 で 10。

ONM独自案・個別参照なし

## UI-008　ダイヤル

角度変化 f64 度、現在値 f64、感度 f64/度 → f64。時計回りを正として加算する。

異常・境界　角度境界は短い側の変化を採用し、上下限で停止する。

合格条件　現在値 5、感度 1、上限 10 で 359 度から時計回りに 1 度へ進むと 7。

ONM独自案・個別参照なし

## UI-009　ゲージ

値 f64、最小・最大 f64 → GaugeView。値を線形目盛に配置し、実値を併記する。

異常・境界　範囲外は針を端に留め超過を示し、同じ上下限を拒否する。

合格条件　0〜100 に 120 を与えると針は 100、表示値 120、上限超過表示あり。

ONM独自案・個別参照なし

## UI-010　表

セル Array<T,2>、列名 Array<String,1> → TableView。軸 0 を行、軸 1 を列として表示する。

異常・境界　列名数の不一致を報告し、0 行でも見出しを残す。

合格条件　[[1,2],[3,4]] の 2 行目左端は 3。形状 [0,2] では見出し 2 件。

ONM独自案・個別参照なし

## UI-011　タブ

ページ列 Array<Page,1>、選択 PageId → PageView。選択ページのみ表示し非表示ページの状態を保持する。

異常・境界　未知 ID は拒否し、空の一覧では未選択とする。

合格条件　A に 8 を入力して B へ移動し A に戻ると 8 が残る。

ONM独自案・個別参照なし

## UI-012　ツリー

親子関係 Array<TreeItem,1>、展開集合 Set<ItemId> → 可視行列 Array<ItemId,1>。展開した親の下に子を表示する。

異常・境界　親の循環と重複 ID を拒否する。

合格条件　A の子 B、B の子 C で A のみ展開すると可視行は [A,B]。

ONM独自案・個別参照なし

## UI-013　波形グラフ

Waveform<f64> → Plot。標本番号と間隔から時刻を算出し振幅を縦軸に描く。

異常・境界　空列では軸のみ表示し、非有限標本の前後を結ばない。

合格条件　開始 10 秒、間隔 0.5 秒、[1,NaN,3] で点 (10,1) と (11,3) の間に線がない。

ONM独自案・個別参照なし

## UI-014　履歴チャート

時刻付き標本 Sample、容量 u32 → HistoryView。受信順に追加し直近の指定件数を表示する。

異常・境界　容量 0 を拒否し、超過時は最古の標本から除く。

合格条件　容量 3 で値 1,2,3,4 を受け取ると表示順は [2,3,4]。

ONM独自案・個別参照なし

## UI-015　XYグラフ

X と Y の Array<f64,1> → Plot。同じ添字の値を組にし、入力順に描く。

異常・境界　長さ不一致を拒否し、空列同士なら軸のみ表示する。

合格条件　X=[2,1]、Y=[5,7] なら (2,5) から (1,7) に描画。

ONM独自案・個別参照なし

## UI-016　画像表示

幅と高さ u32、画素 Bytes → ImageView。左上から行順に RGBA8 を読み縦横比を保って表示する。

異常・境界　幅・高さ 0、必要バイト数の桁あふれ、長さ不一致を拒否する。

合格条件　2×1 の赤と青の 8 バイトで左が赤、右が青。7 バイトならエラー。

ONM独自案・個別参照なし

## UI-017　表示桁設定

値 f64、小数桁数 u8 → String。表示だけを最近接偶数丸めし、末尾の 0 を補う。

異常・境界　指定範囲 0〜15 を超えたら前の設定を保持する。

合格条件　1.125 を 2 桁で「1.12」、4 桁で「1.1250」と表示し、元値は 1.125。

ONM独自案・個別参照なし

## UI-018　単位表示

表示値 String、単位 String → Label。空でない単位を空白で区切って併記する。

異常・境界　空単位では空白も付けず、ラベル変更で数値を換算しない。

合格条件　「5」と「mV」は「5 mV」、単位を空にすると「5」。

ONM独自案・個別参照なし

## UI-019　値の上下限

値 T、下限 T、上限 T → 検査結果 Result<T>。同じ数値型で閉区間への所属を判定する。

異常・境界　逆転範囲と NaN を拒否し、上下限一致ならその値だけ許可する。

合格条件　範囲 [2,4] で 2 と 4 が成功、5 は失敗。

ONM独自案・個別参照なし

## UI-020　有効無効切替

対象 WidgetId、有効 bool → WidgetState。利用者の操作を許可または抑止する。

異常・境界　無効時も外部データの表示は更新し、操作途中の押下を解除する。

合格条件　無効のトグルをクリックしても通知 0 件。外部から true を渡すと表示はオン。

ONM独自案・個別参照なし

## UI-021　サイズ追従

親サイズ Size、余白 Insets、最小サイズ Size → Rect。両端に固定した部品を親の伸縮に合わせる。

異常・境界　最小サイズを下回る場合はスクロール可能にし、負の幅にしない。

合格条件　左右余白各 10、最小幅 80 で親幅 200 なら幅 180、親幅 70 なら幅 80。

ONM独自案・個別参照なし

## UI-022　操作画面分離

実行セッション SessionId、画面定義 Panel → PanelView。安定した端子 ID に結び付け、編集画面と別に表示する。

異常・境界　参照切れは該当部品だけを無効化し、画面を閉じても実行を暗黙停止しない。

合格条件　端子 p2 の値 9 が別画面に表示され、画面を閉じても実行中のセッション ID は変わらない。

ONM独自案・個別参照なし

## ED-001　ノード追加

ノード種別 TypeId、位置 Point → NodeId。新しい ID を意味グラフに登録し、座標は配置に記録する。

異常・境界　未知の種別は拒否し、片方だけに登録しない。

合格条件　同種を同位置に 2 回追加すると異なる ID が 2 個、配置も 2 件。

ONM独自案・個別参照なし

## ED-002　ノード削除

対象 NodeId → ChangeSet。ノード、接続線、対応する配置をまとめて取り除く。

異常・境界　未知 ID は変更せず診断し、無関係な線は残す。

合格条件　A→B、B→C、A→C から B を消すと A→C のみ残る。

ONM独自案・個別参照なし

## ED-003　位置変更

NodeId、移動量 Point → Layout。対象の座標だけを加算更新する。

異常・境界　非有限座標を拒否し、配線端点の ID は維持する。

合格条件　(2,3) に (5,−1) を加えると (7,2)。意味グラフは変更前と一致。

ONM独自案・個別参照なし

## ED-004　端子配線

出力 PortId、入力 PortId → EdgeId。向き、型、接続数、循環を検査して線を追加する。

異常・境界　単一入力の二重接続や不正な向きを拒否する。

合格条件　空の i32 入力に i32 出力をつなぐと 1 本。別出力で再接続しても 1 本で元の ID を維持。

ONM独自案・個別参照なし

## ED-005　配線削除

対象 EdgeId → ChangeSet。指定線とその経路情報を削除する。

異常・境界　必須入力が空になれば未接続と診断し、ノードは残す。

合格条件　A→B と A→C から前者を削除すると A→C と 3 ノードが残る。

ONM独自案・個別参照なし

## ED-006　配線分岐

既存 EdgeId、新規入力 PortId → 新規 EdgeId。同一出力を共有する枝を追加する。

異常・境界　同一端点の重複を拒否し、元の枝を変更しない。

合格条件　A→B から C に分岐すると A→B と A→C が別 ID で存在し、A の値 4 が両方に届く。

ONM独自案・個別参照なし

## ED-007　型検査

出力型 TypeId、入力型 TypeId → 接続可否と診断。全値を正確に表せる昇格を許可する。

異常・境界　明示変換が必要な場合は両型を示し、自動で縮小しない。

合格条件　i16→f32 は許可、i32→f32 は拒否し診断に両型がある。

ONM独自案・個別参照なし

## ED-008　循環検出

意味グラフ Graph → 循環経路 Array<EdgeId,1>。同一実行段階の依存だけをたどる。

異常・境界　自己依存を検出し、明示した前回値からの読出しを同段階の依存から除く。

合格条件　A→B→A は 2 辺を報告。戻りを前回値経由にすると循環 0 件。

ONM独自案・個別参照なし

## ED-009　ズーム

倍率 f64、画面上の基点 Point → Viewport。基点の下の図面座標を固定して拡縮する。

異常・境界　非正または非有限の倍率を拒否し、配置は書き換えない。

合格条件　原点一致の等倍で画面 (40,20) を中心に 2 倍にしても同じ図面点が (40,20) に映る。

ONM独自案・個別参照なし

## ED-010　パン

画面移動量 Point → Viewport。表示原点を画面ピクセル単位で移動する。

異常・境界　移動量 0 は無変更とし、図面の保存座標を維持する。

合格条件　倍率 2 でも画面 (10,20) の点を (5,−3) パンすると (15,17) に映る。

ONM独自案・個別参照なし

## ED-011　検索

検索語 String、対象 Graph → Array<NodeId,1>。表示名の部分一致と ID の完全一致を集める。

異常・境界　空語では結果を解除し、両条件に一致しても重複を除く。

合格条件　n1「温度」、n2「温度差」、n3「圧力」に「温度」で n1 と n2 のみ返る。

ONM独自案・個別参照なし

## ED-012　取消

履歴 History → 直前の文書 Document。確定した編集を 1 操作単位で戻す。

異常・境界　履歴が空なら無変更。関連する意味と配置を同時に復元する。

合格条件　配線付き n2 を削除して 1 回取り消すと元の n2、位置、線 ID が戻る。

ONM独自案・個別参照なし

## ED-013　再適用

取消履歴 History → 再適用後の Document。直近に取り消した操作を元の ID で再現する。

異常・境界　取消後に新しい編集を確定したら再適用候補を破棄する。

合格条件　n4 追加を取り消して再適用すると n4 が 1 個。取消後に n5 を追加すると再適用不可。

ONM独自案・個別参照なし

## ED-014　全体表示

配置 Layout、表示サイズ Size、余白 f64 → Viewport。要素の外接矩形を縦横同倍率で中央に収める。

異常・境界　空図面は等倍で原点中心。余白で表示領域が消える指定を拒否する。

合格条件　外接 200×100、画面 120×120、余白 10 なら倍率 0.5、表示寸法 100×50。

ONM独自案・個別参照なし

## ED-015　複数選択

選択矩形 Rect、既存集合 Set<NodeId>、追加 bool → Set<NodeId>。矩形内に全体が収まるノードを選ぶ。

異常・境界　境界一致を含め、逆方向のドラッグでも同じ範囲を使う。

合格条件　A のみ全体が入り B は一部だけ入るとき、既存 C への追加結果は {A,C}。

ONM独自案・個別参照なし

## ED-016　複製

選択 Set<NodeId>、移動量 Point → ID 対応表 Map<NodeId,NodeId>。内部線と配置を新規 ID で複製する。

異常・境界　選択外につながる線を複製せず、空選択では何も作らない。

合格条件　A→B→C の A,B を複製すると新規ノード 2 個と新規内部線 1 本のみ増える。

ONM独自案・個別参照なし

## ED-017　自動整列

選択 Set<NodeId>、整列方式 Align → Layout。左揃えでは最小の左端位置に合わせる。

異常・境界　選択が 1 個以下なら無変更。端子と接続関係を維持する。

合格条件　左端 12,30,5 を左揃えすると全て 5 となり、各 y 座標は元のまま。

ONM独自案・個別参照なし

## ED-018　配線経路変更

線 EdgeId、中継点 Array<Point,1> → Layout。指定順で経路を置き換える。

異常・境界　非有限点を拒否し、空列なら自動経路へ戻す。

合格条件　e1 に [(1,2),(3,4)] を与えると同順で保存され、接続元と接続先の ID は変わらない。

ONM独自案・個別参照なし

## ED-019　注釈

本文 String、位置 Point → AnnotationId。注釈を配置領域に追加し、実行対象から除く。

異常・境界　空白だけの本文は拒否し、記号や改行は文字として保持する。

合格条件　「<A>」を追加して再読込しても同じ文字と ID が残り、実行ノード数は変わらない。

ONM独自案・個別参照なし

## ED-020　サブグラフ化

選択 Set<NodeId>、名称 String → SubgraphId と端子対応表。境界を横切る線を公開端子経由にし、内部ノード ID を維持する。

異常・境界　空選択や制御領域を不正に分断する選択は無変更で拒否する。

合格条件　入力 3→加算 2→乗算 4→出力の中央 2 ノードをまとめると公開入力 1、出力 1 で結果は 20。

ONM独自案・個別参照なし

## IO-001　ファイル作成

Path と作成権限 CreateGrant → Ref<File>。許可領域内に空のファイルを排他的に作成する。

異常・境界　同名既存、リンク経由の領域外参照、権限不足は作成前に拒否する。

合格条件　許可領域に a を作ると長さ0。1バイト書いた後の再作成は失敗し長さ1のまま。

ONM独自案・個別参照なし

## IO-002　読込

読取可能な Ref<File>、要求長 u64 → Bytes と終端検知 bool。現在位置から要求長または終端まで読み、実読取分だけ進む。

異常・境界　要求長0は空列と false。読取途中の障害は取得済みバイト数とエラーを返す。

合格条件　[7,8,9] の位置1から4バイト要求すると [8,9] と true、位置3になる。

ONM独自案・個別参照なし

## IO-003　書込

書込可能な Ref<File>、Bytes → 実書込長 u64。現在位置から上書きし、後続データを保持する。

異常・境界　容量不足時は反映済みの長さと失敗を返し、その分だけ位置を進める。

合格条件　[1,2,3] の位置1に [9] を書くと長さ1を返し、内容 [1,9,3]、位置2になる。

ONM独自案・個別参照なし

## IO-004　追記

追記可能な Ref<File>、Bytes → 追記開始位置 u64 と実書込長 u64。同一アダプタ内で末尾決定と追記を直列化する。

異常・境界　部分書込は実書込長付きの失敗とし、自動再送しない。

合格条件　長さ2のファイルで現在位置0から [3,4] を追記すると開始2、書込長2、全長4になる。

ONM独自案・個別参照なし

## IO-005　シーク

Ref<File>、基準 enum（先頭、現在、末尾）、変位 i64 → 新しい絶対バイト位置 u64。

異常・境界　先頭より前、末尾より後、移動不可なら元の位置を保持して失敗する。

合格条件　全長8で末尾から−3は位置5。続けて現在から−6は失敗し位置5を維持する。

ONM独自案・個別参照なし

## IO-006　閉じる

Ref<File> → 解放結果 CloseStatus。未送出分を書き出してから資源を解放して参照を無効化する。

異常・境界　書き出し失敗でも解放を試み、両方のエラーを保持する。二重解放は既に終了と返す。

合格条件　模擬書込失敗時も解放呼出は1回、再度閉じても1回のまま、以後の読取は失敗する。

ONM独自案・個別参照なし

## IO-007　フォルダ列挙

Path、列挙権限 ListGrant → Array<Entry,1>。直下の名前と種別を名前の UTF-8 バイト順に返す。

異常・境界　リンクは種別だけ返し追跡しない。列挙できない場合は空結果と区別して失敗する。

合格条件　b、a、d/x のあるフォルダでは a、b、d の3件をこの順に返す。

ONM独自案・個別参照なし

## IO-008　ファイル選択

選択モード enum（開く、保存）、拡張子候補 Array<String,1> → Option<Path>。UI で選んだ候補を返す。

異常・境界　取消は None、UI がない場合は利用不可。選択だけで作成や読書きの権限を付与しない。

合格条件　保存先に a.csv を選ぶと Some(a.csv) を返し、ファイル作成回数は0になる。

ONM独自案・個別参照なし

## IO-009　テキスト入出力

読取または書込可能な Ref<File>、操作 Read または Write(String) → 読取文字列 String または書込長 u64。UTF-8 で改行を保持する。

異常・境界　読取は現在位置から末尾まで。不正な符号列は開始位置からのバイト番号を返す。

合格条件　「あ」と改行 LF を書くと4バイト、先頭から読み戻すと同じ2文字になる。

ONM独自案・個別参照なし

## IO-010　CSV

Ref<File>、操作 Read または Write(Array<String,2>) → 文字列表または書込長 u64。空表・改行・引用は STR-014 と STR-015 に従い、UTF-8、カンマ区切りで引用符内のカンマと改行を保持する。

異常・境界　閉じない引用符や列数の不一致はレコード番号付きで拒否。引用符自体は二重化する。

合格条件　1行の a,"b,c" を読むと形状 [1,2]、第2セルは b,c。再出力を読むと同じ表になる。

ONM独自案・個別参照なし

## IO-011　バイナリ

数値型 TypeId、バイト順 enum、Bytes または数値列 Array<T,1> → 数値列または Bytes。固定幅の要素単位で変換する。

異常・境界　幅の整数倍でない入力は余った先頭バイトの位置を返す。可変長型は拒否する。

合格条件　[1,2] を u16 として読むと上位先頭で258、下位先頭で513。[1] は位置0で失敗する。

ONM独自案・個別参照なし

## IO-012　JSON

String または JsonValue → JsonValue または String。JSON 文書全体を解析し、数値の字句を保持して出力する。

異常・境界　同一オブジェクト内の重複キー、末尾の余分な値、非有限数は拒否する。

合格条件　{"n":9007199254740993} は往復後も数値字句が一致し、{"x":1,"x":2} は失敗する。

ONM独自案・個別参照なし

## IO-013　XML

String または XmlTree → XmlTree または String。要素、属性、テキストの順序を保ち特殊文字をエスケープする。

異常・境界　文書型宣言を拒否し、外部資源を取得しない。タグ不一致は行と列を返す。

合格条件　<r>A&amp;B</r> はテキスト A&B として読み戻せる。外部宣言付き入力では取得回数0で失敗する。

ONM独自案・個別参照なし

## IO-014　設定ファイル

設定スキーマ TypeId、既定値 Record<S>、JSON 設定 String → 検証済み Record<S>。指定キーだけ既定値を置換する。

異常・境界　未知キー、重複、型違いは適用前に拒否し、現行設定を維持する。

合格条件　既定値 {rate:10,save:false} に {"rate":20} を与えると rate=20、save=false。文字列の rate は拒否する。

ONM独自案・個別参照なし

## IO-015　測定データ記録

追記可能な Ref<File>、チャネル ID String、単位 String、Waveform<f64> → 確定標本数 u64。開始時刻と間隔を含む長さ付きブロックを追記する。

異常・境界　末尾の不完全なブロックは未確定として報告し、直前までの確定データを読めるようにする。

合格条件　時刻0秒、間隔0.5秒、値 [3,4] を記録すると2点確定し、第2点は0.5秒、値4で復元される。

ONM独自案・個別参照なし

## IO-016　TDMS連携

許可済み Ref<File>、変換アダプタ Ref<TdmsAdapter>、読込または書出対象 ChannelSet → チャネル群または変換報告。名称、単位、数値型を対応付ける。

異常・境界　アダプタ不在や未対応型は明示して中止し、無断で型を縮小しない。

合格条件　模擬アダプタで電圧 V、単位 mV、i16 値 [1,2] を往復して全項目が一致し、不在時は書込0回。

ONM独自案・個別参照なし

## IO-017　一時ファイル

許可された作業領域 TempGrant → 一時 Path と Ref<File>。専用名で排他的に作り、利用範囲の終了時に閉じて削除する。

異常・境界　名前衝突は別名で再試行し、削除失敗は残ったパスを報告する。

合格条件　同一領域で2回生成すると別パスになり、先の利用だけ終えると後のファイルだけが残る。

ONM独自案・個別参照なし

## IO-018　安全な置換

置換対象 Path、新内容 Bytes、置換権限 ReplaceGrant → 完了状態 ReplaceStatus。同じフォルダの一時ファイルに書き出し、同期後に原子的に置換する。

異常・境界　原子的置換を使えない場合は拒否する。切替前の失敗では旧内容を保持し、一時ファイルを片付ける。

合格条件　旧 [1] を [2,3] に変更する際、模擬同期失敗では [1] のまま、成功時は [2,3] だけを読める。

ONM独自案・個別参照なし

## MAT-001　平均

標本 f64[]→算術平均 f64。全要素の和を要素数 N で割る。

異常・境界　空列・非有限値は拒否し、欠測を黙って除外しない。

合格条件　[1,2,6] は3、[5] は5、[] はエラー。

ONM独自案・個別参照なし

## MAT-002　分散

標本 f64[]、補正 d:u8（既定0）→分散 f64。平均との差の二乗和を N−d で割る。

異常・境界　d は0か1に限定し、N≤d または非有限値は拒否。

合格条件　[1,3] は d=0 で1、d=1 で2。[1] と d=1 はエラー。

ONM独自案・個別参照なし

## MAT-003　標準偏差

標本 f64[]、補正 d:u8（既定0）→標準偏差 f64。MAT-002 の分散の非負平方根を返す。

異常・境界　MAT-002 の失敗を伝播し、定数列は有効な標本数なら0。

合格条件　[2,4,6] は d=1 で2、[4,4] は d=0 で0。

ONM独自案・個別参照なし

## MAT-004　中央値

標本 f64[]→中央値 f64。昇順の中央1値、偶数件は中央2値の平均を返す。

異常・境界　空列・非有限値は拒否。入力順は変更しない。

合格条件　[7,2,1,4] は3、[5,1,5] は5。

ONM独自案・個別参照なし

## MAT-005　分位点

標本 f64[]、確率 p:f64→分位点 f64。昇順の0始まり位置 (N−1)p の両隣を線形補間する。

異常・境界　空列・非有限値・区間 [0,1] 外の p は拒否。整数位置ではその値を返す。

合格条件　[0,10,20,30] は p=0.25 で7.5、p=1 で30。

ONM独自案・個別参照なし

## MAT-006　ヒストグラム

標本 f64[]、境界 f64[]→各階級の度数 u64[] と下限未満・上限超の件数 u64。左閉右開とし最終階級だけ右端を含む。

異常・境界　境界は2個以上かつ狭義昇順。非有限値は拒否し、空標本は全度数0。

合格条件　境界 [0,1,2] に [-1,0,1,2,3] で度数 [1,2]、下側1、上側1。

ONM独自案・個別参照なし

## MAT-007　相関

対標本 x,y:f64[]→Pearson 相関係数 f64。偏差積和を両列の偏差二乗和の積の平方根で割る。

異常・境界　長さ違い、2点未満、非有限値、いずれかの分散が0なら拒否。

合格条件　[1,2,3] と [6,4,2] は −1 との絶対差が1e-12以下。[1,1] と [2,3] はエラー。

ONM独自案・個別参照なし

## MAT-008　共分散

対標本 x,y:f64[]、補正 d:u8（既定0）→共分散 f64。各平均との差の積和を N−d で割る。

異常・境界　長さ違い、非有限値、d が0と1以外、N≤d を拒否。

合格条件　[1,3] と [2,6] は d=0 で2、d=1 で4。

ONM独自案・個別参照なし

## MAT-009　乱数分布

分布 enum（一様・正規）、パラメータ a,b:f64、件数 n:u64、状態 RngState→標本 f64[] と次状態。NUM-021 を使い一様は [a,b)、正規は平均 a、標準偏差 b。

異常・境界　非有限パラメータ、一様の a≥b、正規の b<0 は拒否。正規の b=0 は乱数を消費しない。

合格条件　正規 (3,0) と n=3 は [3,3,3] で状態不変。一様 (2,4) で一様乱数列 [0,0.5] を与えると [2,3]。

ONM独自案・個別参照なし

## MAT-010　行列積

行列 A:f64[m,k]、B:f64[k,n]→積 C:f64[m,n]。各成分は A の行と B の列の内積。

異常・境界　内側次元の不一致と非有限値を拒否。k=0 の内積は0。

合格条件　[[1,2],[3,4]] と [[5],[6]] は [[17],[39]]。

ONM独自案・個別参照なし

## MAT-011　連立方程式

正方行列 A:f64[n,n]、右辺 b:f64[n]→Ax=b の一意解 x:f64[n]。部分ピボット選択で消去する。

異常・境界　n=0、形状不一致、非有限値、ゼロピボットでは解を出さない。

合格条件　[[0,2],[1,1]] と [4,3] で [1,2]、[[1,2],[2,4]] と [1,2] は特異行列エラー。

ONM独自案・個別参照なし

## MAT-012　固有値

実正方行列 A:f64[n,n]→全固有値 Complex<f64>[]。代数的重複度を含む順不同の n 個を返す。

異常・境界　n=0、非正方、非有限値を拒否。未収束時は成功扱いにしない。

合格条件　[[0,-1],[1,0]] の2根が +i と −i に1対1で対応し各絶対誤差1e-10以下。単位行列2次では1が2個。

ONM独自案・個別参照なし

## MAT-013　補間

節点 x,y:f64[]、照会位置 t:f64→線形補間値 f64。隣接点を直線で結び、節点上は元の値。

異常・境界　2点未満、長さ違い、x が狭義昇順でない場合、非有限値、範囲外を拒否。

合格条件　[0,2,3] と [0,6,8] で t=1 は3、t=3 は8、t=4 はエラー。

ONM独自案・個別参照なし

## MAT-014　外挿

節点 x,y:f64[]、外部位置 t:f64→線形外挿値 f64。左側は先頭2点、右側は末尾2点の直線を延長する。

異常・境界　MAT-013 と同じ節点条件。非有限の位置と端点を含む内部位置は拒否。

合格条件　[0,2,3] と [0,6,8] で t=−1 は−3、t=4 は10、t=2 はエラー。

ONM独自案・個別参照なし

## MAT-015　最小二乗

設計行列 A:f64[m,n]、観測 b:f64[m]→残差二乗和を最小化する係数 x:f64[n] と残差二乗和 f64。

異常・境界　列独立かつ m≥n≥1 を要求し、非有限値と形状違いを拒否。

合格条件　[[1],[1],[1]] と [1,2,3] では係数 [2]、残差二乗和2。各絶対誤差1e-12以下。

ONM独自案・個別参照なし

## MAT-016　曲線近似

観測 x,y:f64[]、次数 d:u32→多項式近似係数 f64[]。定数項から d 次までのべき列で MAT-015 を適用する。

異常・境界　長さ違い、相異なる x が d+1 個未満、非有限値と計算の桁あふれは拒否。

合格条件　[-1,0,1] と [2,1,6]、d=2 で [1,2,3]。各絶対誤差1e-10以下。

ONM独自案・個別参照なし

## MAT-017　数値積分

座標 x:f64[]、値 y:f64[]→積分値 f64。隣接点ごとに区間幅と両端値の平均を掛けて合計する。

異常・境界　2点未満、長さ違い、非有限値、狭義昇順でない x は拒否。

合格条件　[0,1,3] と [0,2,6] の台形和は9。x=[0,0] はエラー。

ONM独自案・個別参照なし

## MAT-018　数値微分

等間隔標本 y:f64[]、間隔 h:f64→導関数近似 f64[]。内部は中央差分、端は片側の一次差分。

異常・境界　非有限値、h≤0、2点未満を拒否。2点なら同じ傾きを両端に返す。

合格条件　[0,1,4,9] と h=1 は [1,2,4,5]、[1,5] と h=2 は [2,2]。

ONM独自案・個別参照なし

## MAT-019　最適化

最小点まで狭義減少し、その後狭義増加する目的関数 f:f64→f64、区間 a,b:f64、許容幅 ε:f64、反復上限 k:u32→最小点候補と関数値 f64、収束 bool。三等分点を比較して高い側の外側1区間を除き、同値なら中央を残す。幅≤ε で中点を返す。

異常・境界　a≥b、ε≤0、非有限値は拒否。上限到達時に幅が大きければ中点と未収束を返す。

合格条件　f(x)=(x−2)²、[0,4]、ε=1e-6、k=50 で収束し位置誤差≤1e-6、値≤1e-12。k=0 なら未収束。

ONM独自案・個別参照なし

## MAT-020　微分方程式

右辺 g:(f64,f64)→f64、初期 t,y:f64、刻み h:f64、回数 n:u64→初期点を含む (t,y)[]。陽的オイラー法で旧値から y+h×g(t,y)、t+h に更新する。

異常・境界　h≤0 と非有限値は拒否。n=0 では右辺を呼ばない。

合格条件　g(t,y)=y、初期 (0,1)、h=0.5、n=2 で [(0,1),(0.5,1.5),(1,2.25)]。

ONM独自案・個別参照なし

## MAT-021　多項式

定数項から昇べき順の係数 f64[]、評価点 x:f64→多項式値 f64。最高次数から x 倍と次係数の加算を繰り返す。

異常・境界　空係数列と非有限の入力・結果は拒否。末尾のゼロ係数は許可。

合格条件　[1,2,3] と x=2 は17、[4,0] と x=0 は4。

ONM独自案・個別参照なし

## MAT-022　幾何演算

二次元の点 p,a,b:f64[2]→線分 ab 上で p に最も近い点 f64[2] と距離 f64。直交射影の線分パラメータを [0,1] に制限する。

異常・境界　非有限座標は拒否。a=b ならその点との距離を返す。

合格条件　a=(0,0)、b=(2,0) で p=(1,3) は (1,0) と3、p=(5,4) は (2,0) と5。

ONM独自案・個別参照なし

## SIG-001　波形構築

開始 t0:Timestamp、間隔 dt:f64 秒、値 f64[]→Waveform<f64>。TYP-018 に従い標本順・開始・間隔を保持する。

異常・境界　dt は正かつ有限。空列では時刻情報のみ保持する。

合格条件　t0=Unix 10秒、dt=0.5、[2,4] で2点目は10.5秒の4。dt=0 は拒否。

ONM独自案・個別参照なし

## SIG-002　時間軸抽出

Waveform<T>→開始 Timestamp と相対秒 f64[]。各位置 i に i×dt を割り当てる。

異常・境界　空波形は開始と空列。非有限になる時刻は拒否し、ナノ秒への丸めは行わない。

合格条件　開始 Unix 7秒、dt=0.25、3点で開始7秒と [0,0.25,0.5]。

ONM独自案・個別参照なし

## SIG-003　正弦波

振幅 A、周波数 f（Hz）、初期位相 φ（rad）、間隔 dt（秒）は f64、点数 N:u64、開始 Timestamp→Waveform<f64>。位置 i は A sin(2πfi dt+φ)。

異常・境界　非有限値、dt≤0、A<0、f<0、f≥1/(2dt) を拒否。N=0 は空波形。

合格条件　A=2、f=1、φ=0、dt=0.25、N=4 で [0,2,0,−2]。各絶対誤差1e-12以下。

ONM独自案・個別参照なし

## SIG-004　方形波

振幅 A、周波数 f（Hz）、デューティ比 d、間隔 dt（秒）は f64、点数 N:u64、開始 Timestamp→Waveform<f64>。fi dt の小数部が d 未満なら +A、他は −A。

異常・境界　非有限値、dt≤0、A<0、d が [0,1] 外、f が [0,1/(2dt)) 外なら拒否。高調波の帯域制限はしない。

合格条件　A=1、f=1、dt=0.25、N=4 で d=0.5 は [1,1,−1,−1]、d=0 は全点−1。

ONM独自案・個別参照なし

## SIG-005　三角波

振幅 A、周波数 f（Hz）、間隔 dt（秒）は f64、点数 N:u64、開始 Timestamp→Waveform<f64>。fi dt の小数部を u とし A×(1−4|u−0.5|) を出力。

異常・境界　非有限値、dt≤0、A<0、f が [0,1/(2dt)) 外なら拒否。高調波の帯域制限はしない。

合格条件　A=2、f=1、dt=0.25、N=5 で [−2,0,2,0,−2]。

ONM独自案・個別参照なし

## SIG-006　雑音生成

振幅 A:f64、状態 RngState、開始 Timestamp、間隔 dt:f64 秒、点数 N:u64→一様雑音 Waveform<f64> と次状態。NUM-021 の各値 u を A×(2u−1) に写す。

異常・境界　非有限の A・dt、A<0、dt≤0 は拒否。A=0 でも N 回進め、N=0 なら状態不変。

合格条件　A=2、dt=1、N=3 で乱数列 [0,0.5,0.75] を与えると [−2,0,1]、状態は3回更新。

ONM独自案・個別参照なし

## SIG-007　リサンプリング

Waveform<f64>、新間隔 h:f64 秒→開始を維持した Waveform<f64>。元の最終時刻を超えない i×h に線形補間する。

異常・境界　非有限値と h≤0 は拒否。空入力は空、1点は1点。間引き時の折り返し防止フィルタは別工程とする。

合格条件　dt=1、[0,2,4] を h=0.5 で [0,1,2,3,4]、h=1.5 で [0,3]。

ONM独自案・個別参照なし

## SIG-008　波形連結

波形 a,b:Waveform<T>→先頭開始を持つ連結 Waveform<T>。同じ dt で b の開始が a の開始から Nₐ×dt 秒後のとき順に結合。

異常・境界　開始差はナノ秒単位で比較し、期待差は最近接偶数に丸める。不連続・重複・間隔違いを拒否。

合格条件　dt=0.5 で Unix 1秒の [2,3] と2秒の [4] は [2,3,4]。後者が1.5秒なら拒否。

ONM独自案・個別参照なし

## SIG-009　窓関数

標本 x:f64[]、種別 enum（矩形・対称 Hann）→窓適用後 f64[]。矩形は重み1、Hann は位置 i に 0.5−0.5cos(2πi/(N−1)) を掛ける。

異常・境界　非有限値は拒否。空列は空、1点は重み1。

合格条件　[2,2,2,2,2] に Hann で [0,1,2,1,0]、矩形で元の列。各絶対誤差1e-12以下。

ONM独自案・個別参照なし

## SIG-010　FFT

標本 x:Complex<f64>[]→周波数ビン X:Complex<f64>[]。長さ N のまま位置 k に Σₙ x[n] exp(−2πi kn/N) を返す。i は虚数単位。

異常・境界　空列と非有限成分を拒否。長さを自動拡張せず、1点なら恒等変換。

合格条件　実部 [0,1,0,0]、虚部全て0で [1,−i,−1,i]。各複素絶対誤差1e-12以下。

ONM独自案・個別参照なし

## SIG-011　逆FFT

ビン X:Complex<f64>[]→標本 Complex<f64>[]。位置 n は (1/N)Σₖ Xₖ exp(+2πi kn/N) とし虚部も保持する。

異常・境界　空列・非有限成分を拒否。共役対称でない入力も許可。

合格条件　[1,−i,−1,i] から [0,1,0,0]、[0,2i] から [i,−i]。各複素絶対誤差1e-12以下。

ONM独自案・個別参照なし

## SIG-012　スペクトル

実波形 Waveform<f64>→周波数 Hz と片側振幅の f64[] 対。無窓の SIG-010 から k=0～floor(N/2) に k/(N dt) と絶対値/N を返し、直流と偶数長の最終ビン以外は振幅を2倍する。

異常・境界　空波形・非有限標本は拒否。奇数長は最終の非直流ビンも2倍する。

合格条件　dt=0.25、[2,0,0,2] で周波数 [0,1,2]、振幅 [1,√2,0]。各絶対誤差1e-12以下。

ONM独自案・個別参照なし

## SIG-013　位相抽出

複素列 Complex<f64>[]→位相 Option<f64>[]（rad）。各要素の atan2(虚部,実部) を (−π,π] に揃える。

異常・境界　大きさ0は None、非有限成分は拒否。負の実軸は虚部の符号を問わず π。

合格条件　[1,i,−1,−i,0] は [0,π/2,π,−π/2,None]。有効角の絶対誤差1e-12以下。

ONM独自案・個別参照なし

## SIG-014　位相展開

位相 Option<f64>[]（rad）→展開位相 Option<f64>[]。連続区間の先頭を保持し、以降は2πの整数倍を加えて直前出力との差を (−π,π] に収める。

異常・境界　None はそのまま残し次から再開。非有限値は拒否。差が −π なら +π を選ぶ。

合格条件　[0.9π,−0.9π,None,−0.9π] は [0.9π,1.1π,None,−0.9π]。有効角の絶対誤差1e-12以下。

ONM独自案・個別参照なし

## SIG-015　畳み込み

実列 x,h:f64[]→線形畳み込み f64[]。範囲外を0とし位置 n は Σₖ h[k]x[n−k]、長さは両列長の和から1を引く。

異常・境界　一方が空なら空列。非有限値と出力長の桁あふれは拒否。

合格条件　[1,2,3] と [1,−1] は [1,1,1,−3]。

ONM独自案・個別参照なし

## SIG-016　相互相関

実列 x,y:f64[]→ラグ i64[] と相互相関 f64[]。ラグ l を 1−len(x) から len(y)−1 まで動かし、重なる位置の Σₙ x[n]y[n+l] を正規化せず返す。

異常・境界　一方が空なら両出力を空にする。非有限値は拒否。

合格条件　[1,2] と [0,1,2] でラグ [−1,0,1,2]、相関 [0,2,5,2]、最大はラグ1。

ONM独自案・個別参照なし

## SIG-017　FIR

標本 x、係数 b、過去入力はいずれも f64[]→等長の出力 f64[] と次の過去入力。y[n]=Σₖ b[k]x[n−k]。履歴は新しい順に係数数−1点保持する。

異常・境界　履歴省略時はゼロ。空係数、履歴長不一致、非有限値は拒否。空標本では履歴を維持。

合格条件　履歴省略、b=[0.5,0.5]、x=[2,4,8] で [1,3,6] と履歴 [8]。

ONM独自案・個別参照なし

## SIG-018　IIR

標本 x、分子 b、分母 a、入出力履歴は各 f64[]→出力 f64[] と次履歴。y[n]=(Σₖ b[k]x[n−k]−Σₖ a[k]y[n−k])/a[0]。後者は k≥1。各履歴は対応する係数数−1点を新しい順に保持する。

異常・境界　履歴省略時はゼロ。空係数、a[0]=0、履歴長不一致、非有限の入力・結果は拒否し状態を更新しない。

合格条件　b=[1]、a=[1,−0.5]、初期履歴なしで [1,0,0] は [1,0.5,0.25]、出力履歴は [0.25]。

ONM独自案・個別参照なし

## SIG-019　ピーク検出

標本 x:f64[]、下限 h:f64→ピークの (位置 u64,値 f64)[]。両隣より高く h 以上の点を昇順に返し、等高の連続区間は両外側と比べ先頭だけ採用。

異常・境界　端に接する区間を除外し、3点未満は空。非有限値を拒否。

合格条件　[0,2,2,0,3,1,4]、h=2 で [(1,2),(4,3)]。末尾4は含めない。

ONM独自案・個別参照なし

## SIG-020　移動平均

標本 f64[]、窓幅 w:u64→同じ長さの後方移動平均 f64[]。現在点を含め直近最大 w 点の実数平均を取る。

異常・境界　w=0 と非有限値を拒否。先頭は存在する点数で割り、空入力は空。

合格条件　[2,4,9,8]、w=3 で [2,3,5,7]。w=1 は入力と一致。

ONM独自案・個別参照なし

## SIG-021　実効値

標本 f64[]→実効値 f64。直流成分を含む二乗平均の非負平方根を計算する。

異常・境界　空列と非有限値は拒否。全点ゼロなら0。

合格条件　[3,−4] で √12.5 との絶対差1e-12以下、[−2,−2] は2。

ONM独自案・個別参照なし

## SIG-022　逐次処理

波形ブロック Waveform<f64>、FIR/IIR 設定、前回状態 Option<FilterState>→同じ時間軸の出力波形と次状態。SIG-017/018 の履歴、設定、開始基準、累積点数を保持する。

異常・境界　初回はゼロ履歴。設定変更、間隔違い、累積点数から求めた次開始の不一致は SIG-008 の時刻規則で検査し、失敗時は前状態を保持。

合格条件　dt=0.5、FIR [0.5,0.5]、開始0秒の [2,4] と1秒の [8] で出力は [1,3] と [6]。一括処理と一致し、次開始は1.5秒。

ONM独自案・個別参照なし

## IMG-001　カメラ列挙

カメラ列挙権限 DeviceListGrant、カメラアダプタ Ref<CameraAdapter> → Array<CameraInfo,1>。模擬を既定に許可済み ID と対応画素型を返す。

異常・境界　実機列挙には別の実機権限を必要とし、列挙時は撮影を始めない。

合格条件　模擬 A、B のうち B だけ許可すると B の1件だけ返り、実機アクセス0回、撮影0回になる。

ONM独自案・個別参照なし

## IMG-002　画像取得

取得許可済み Ref<Camera>、期限 Duration → Frame。次の完全な画像、撮影時刻 Timestamp、連番 u64 をまとめて返す。

異常・境界　期限切れ、不完全な画素列、権限失効ではフレームを返さず、前回画像で代替しない。

合格条件　模擬カメラの次画像が連番7、2行3列なら画素6個と連番7が返り、次画像なしなら期限切れになる。

ONM独自案・個別参照なし

## IMG-003　露光設定

設定可能な Ref<Camera>、要求露光時間 u64 µs → 読み戻した露光時間 u64 µs。機器の範囲と刻みに合う値だけ設定する。

異常・境界　範囲外や刻み違反では書き込まない。読み戻し不一致は実測された設定値付きで報告する。

合格条件　模擬範囲100〜500 µs、刻み50 µs なら250は成功、275は失敗して250を保持する。

ONM独自案・個別参照なし

## IMG-004　トリガ設定

設定可能な Ref<Camera>、方式 enum（連続、ソフトウェア、外部）、外部入力 Option<Line> とエッジ Option<Edge> → 確定 TriggerConfig。

異常・境界　外部方式は端子とエッジを必須とし、未対応端子と取得中の変更を拒否する。

合格条件　模擬端子0の立上りを指定し、立下り1回と立上り2回を十分な間隔で与えると2フレーム取得できる。

ONM独自案・個別参照なし

## IMG-005　フレーム番号取得

撮影済み Frame → 元の撮影連番 u64。表示回数や処理回数から番号を生成しない。

異常・境界　連番のない外部画像は取得不可とし、番号0と区別する。

合格条件　連番0の模擬フレームを2回参照しても両方0で、追加撮影は0回になる。

ONM独自案・個別参照なし

## IMG-006　欠落検知

同一取得セッションの前回連番 u64 と今回連番 u64 → 欠落数 u64 と状態 enum。増加時は差から1を引く。

異常・境界　同値は重複、減少は順序異常として欠落数0を返す。再開時は最初の番号を基準にし直す。

合格条件　7から10は欠落2、10から10は重複、10から8は順序異常になり巨大な欠落数を返さない。

ONM独自案・個別参照なし

## IMG-007　画素型変換

画像 Image<P>、変換先 PixelType → 同形の Image<Q>。Gray8 から Gray16 は257倍、逆は257で割り最近接整数に丸める。

異常・境界　未対応の組合せは変換前に拒否し、同一型は画素を保持する。

合格条件　Gray8 の [0,128,255] は Gray16 の [0,32896,65535] となり逆変換で元に戻る。

ONM独自案・個別参照なし

## IMG-008　濃淡化

Image<RGB8> → Image<Gray8>。各画素で (299R+587G+114B)/1000 を最近接整数に丸め、ちょうど半分は切り上げる。

異常・境界　アルファ付き画像は事前の合成を要求し、暗黙に透過情報を捨てない。

合格条件　赤 (255,0,0) は76、白 (255,255,255) は255、黒は0になる。

ONM独自案・個別参照なし

## IMG-009　切出し

Image<P>、左上 (x,y):i64 ペア、幅と高さ u64 → Image<P>。左上を原点として右、下へ指定画素数を切り出す。

異常・境界　負座標、幅または高さ0、画像外へのはみ出しは該当軸を示して拒否する。

合格条件　[[1,2,3],[4,5,6]] を (1,0)、幅2、高さ2で切ると [[2,3],[5,6]]、幅3では横軸エラー。

ONM独自案・個別参照なし

## IMG-010　二値化

Image<Gray8>、しきい値 u8 → Image<bool>。しきい値以上の画素を true とする。

異常・境界　しきい値0は全画素 true、255は255の画素だけ true。型外の値は拒否する。

合格条件　[99,100,101] と100から [false,true,true] が得られる。

ONM独自案・個別参照なし

## IMG-011　輪郭抽出

Image<bool> → Array<Point,1>。上下左右のいずれかが false の前景画素を上から行順、各行で左から返す。

異常・境界　画像外を false として扱い、孤立点は1回だけ返す。前景なしは空列になる。

合格条件　全画素 true の3×3画像では中央を除く8点、先頭 (0,0)、末尾 (2,2) になる。

ONM独自案・個別参照なし

## IMG-012　画像表示

表示先 Ref<ImageView>、Frame、倍率 f64 → 表示済み連番 u64。最近傍で拡縮し、表示完了後に応答する。

異常・境界　非有限または0以下の倍率、閉じた表示先では更新しない。撮影権限や保存権限を付与しない。

合格条件　連番4の2×3画像を倍率2で表示すると4×6となり、応答は4、元画像は2×3のまま。

ONM独自案・個別参照なし

## IMG-013　画像保存

Image<P>、保存先 Path、作成権限 CreateGrant → 保存バイト数 u64。Gray8 と RGB8 を可逆 PNG として新規保存する。

異常・境界　既存ファイルは上書きしない。未対応型、保存権限不足、符号化失敗では完成ファイルを公開しない。

合格条件　Gray8 の [[0,255]] を保存し復号すると形状 [1,2] と両値が一致し、同名への再保存は失敗する。

ONM独自案・個別参照なし

## NET-001　TCP接続

接続先 Endpoint、接続権限 ConnectGrant、期限 Duration → Ref<Tcp>。既定は模擬接続とし、実通信は解決後の宛先も照合する。

異常・境界　許可範囲外は接続前に拒否。期限切れは未確立の資源を解放する。

合格条件　模擬 A:9000 のみ許可すると同宛先は接続成功、A:9001 は接続試行0回になる。

ONM独自案・個別参照なし

## NET-002　TCP待受

新規の待受先 Endpoint または既存の Ref<Listener>、待受権限 ListenGrant、待機期限 Duration → Ref<Listener> と Option<Ref<Tcp>>。接続を1件受理する。

異常・境界　接続権限だけでは待受不可。待機期限切れは待受を維持して None を返す。

合格条件　模擬待受で期限10 ms に到着なしなら None、次の待機中に1件到着すると接続参照が1個得られる。

ONM独自案・個別参照なし

## NET-003　TCP送受信

Ref<Tcp>、送信 Bytes または受信要求長 u64、期限 Duration → 送信済み長 u64 または受信 Bytes と状態。要求長まで分割受信をまとめる。

異常・境界　途中切断と期限切れを区別し、処理済み分を返す。未送信分を自動再送しない。

合格条件　模擬受信 [1] と [2,3] に要求3で [1,2,3] と完了、要求4で直後に切断なら同じ3バイトと切断を返す。

ONM独自案・個別参照なし

## NET-004　UDP送受信

許可済み Ref<Udp>、宛先 Endpoint と送信 Bytes または受信上限 u64、期限 Duration → 送信長または送信元と1個のデータグラム Bytes。

異常・境界　宛先を権限照合し、上限超過は切詰めエラーにする。長さ0の到着も期限切れと区別する。

合格条件　模擬入力 [1,2] と [3] を上限4で2回受信すると別々に返り、最初の結果に3は含まれない。

ONM独自案・個別参照なし

## NET-005　シリアル設定

設定可能な Ref<Serial>、速度 u32 bps、データ幅 u8、パリティ enum、停止ビット数 u8 → 確定 SerialConfig。

異常・境界　組合せの対応可否を反映前に検証し、実機設定には機器操作権限を要する。

合格条件　模擬機器で 9600、8、なし、1 を設定後に速度0を指定すると失敗し、速度9600を維持する。

ONM独自案・個別参照なし

## NET-006　終端文字指定

Ref<Stream>、終端 Bytes、上限 u64、期限 Duration → 終端直前までの Bytes。最初の終端を消費し、後続は次回へ残す。

異常・境界　空の終端は拒否。上限超過と期限切れを区別し、読み取った未完の列を報告する。

合格条件　終端 [13,10]、模擬入力 [65,13] と [10,66,13,10] で順に [65] と [66] を返す。

ONM独自案・個別参照なし

## NET-007　GPIB

機器操作権限 DeviceGrant、バス ID String、宛先 u8、送信 Bytes、期限 Duration → GPIB アダプタからの応答 Bytes。

異常・境界　模擬を既定とし、未登録の宛先と制御器自身のアドレスは送信前に拒否する。

合格条件　模擬バスの宛先5で [1] に [9] が返る設定なら応答 [9]、未登録の6には送信0回。

ONM独自案・個別参照なし

## NET-008　VISAセッション

資源 ID String、利用権限 DeviceGrant、アダプタ Ref<VisaAdapter> → Ref<Session>。指定した許可資源だけを開き、終了時に閉じる。

異常・境界　アダプタ不在、権限不足、排他利用中は失敗し、別の実機へ切り替えない。

合格条件　模擬排他資源 A の二重オープンは2回目が失敗し、解放後は新世代の参照で開ける。

ONM独自案・個別参照なし

## NET-009　資源列挙

列挙権限 DeviceListGrant、種類 Option<BusKind> → Array<ResourceInfo,1>。登録済みかつ許可された資源を ID 順に返す。

異常・境界　未登録機器の探索や自動接続は行わない。列挙権限不足は空一覧と区別する。

合格条件　模擬 A がシリアル、B が GPIB のとき GPIB 指定で B だけ返り、セッション作成は0回。

ONM独自案・個別参照なし

## NET-010　デバイス照会

照会可能な Ref<Session>、照会項目 QueryId、期限 Duration → 型付き応答 Record<S>。アダプタに登録された読取専用照会を使う。

異常・境界　未登録項目は送信前に拒否し、応答型が違えば不正応答とする。設定変更権限は与えない。

合格条件　模擬機器で型名照会が M1 を返すと model="M1" が得られ、未登録項目では送信0回。

ONM独自案・個別参照なし

## NET-011　ネットワークストリーム

Ref<Stream<T>>、送信値 T または受信操作、期限 Duration → 送信連番 u64 または連番付きの T。有界キューを先入れ先出しで処理する。

異常・境界　満杯なら期限まで待ち、期限切れで未送信を報告。型不一致時にキューを消費しない。

合格条件　容量2の模擬系で A、B を送り、受信前に C が期限切れになると受信順は A、B のみ。

ONM独自案・個別参照なし

## NET-012　共有変数

変数 ID String、読取権限 ReadGrant または書込権限 WriteGrant と期待版 u64・新値 T → 値 T と版 u64。版一致時だけ更新する。

異常・境界　古い版、型違い、権限不足では変更しない。版の上限到達時は更新を拒否する。

合格条件　模擬値5・版2を期待版2で7にすると版3。再び期待版2で9を送ると競合し、読取値7・版3を保つ。

ONM独自案・個別参照なし

## NET-013　HTTP要求

許可先 URL、メソッド enum、本文 Bytes、要求権限 HttpGrant、期限 Duration → 応答コード u16、ヘッダと本文 Bytes。

異常・境界　実通信は HTTPS の証明書を検証し、転送先を自動追跡しない。HTTP 応答と通信障害を区別する。

合格条件　模擬 GET に404と本文 [65] が返れば両方を取得でき、302応答でも次の送信は0回。

ONM独自案・個別参照なし

## NET-014　Webサービス

待受権限 ListenGrant、待受先 Endpoint、経路表 Map<Route,Handler> → Ref<Service>。許可した経路とメソッドに認証済み要求を割り振る。

異常・境界　認証失敗は401、認証後の未知経路は404。機器権限を暗黙に継承せず、停止後は新規受付しない。

合格条件　模擬 GET /status の認証成功で200、無認証では401となり、処理呼出は合計1回。

ONM独自案・個別参照なし

## NET-015　Modbus候補

読取許可済み Ref<Modbus>、装置 ID u8、開始番号 u16、個数 u16 → Array<u16,1>。模擬保持レジスタを0起点の連続番号で読み取る。

異常・境界　個数0、範囲外、応答長不一致は失敗。書込機能は本案の対象外とする。

合格条件　模擬装置1で番号10、11の値が 100、200 なら開始10、個数2で [100,200]。個数0では要求0回。

ONM独自案・個別参照なし

## NET-016　再接続

接続設定 ConnectionConfig、再試行上限 u32、待機間隔 Duration、総期限 Duration → 新しい接続参照と試行回数 u32。切断後に間隔ごとに権限を再確認して接続する。

異常・境界　上限0、取消、権限失効、総期限到達で打ち切る。切断前の操作を自動再実行しない。

合格条件　模擬切断後に間隔10 ms、上限3、総期限50 ms で初回失敗、次回成功なら10 ms と20 ms に試行し、再送0回。

ONM独自案・個別参照なし

## EXT-001　Python環境選択

登録環境 EnvInfo[]・版制約 VersionRange・環境ID→固定環境 EnvRef。保存済みメタデータだけで選択する

異常・境界　版不一致や未登録IDは診断し、別環境に切り替えない。検索時に処理系を起動しない

合格条件　環境Aが3.11、Bが3.12で3.12を指定しAを選ぶと拒否、BならBを返し起動回数は0

ONM独自案・個別参照なし

## EXT-002　Python呼出

EnvRef・関数参照 FunctionRef・型付き引数 Args・実行許可 RunGrant・期限 Duration→結果 Result<T>。隔離ワーカーで署名を検証して呼ぶ

異常・境界　許可なしではモジュールも読込実行しない。例外は診断、期限超過はワーカー停止。機器・外部通信は既定で遮断する

合格条件　許可済み模擬倍算関数にi32の4を渡すと8。許可なしでは読込回数0、期限超過時は正常出力なし

ONM独自案・個別参照なし

## EXT-003　共有ライブラリ呼出

登録ライブラリ LibRef・ABI署名 Signature・引数 Args・実行許可 RunGrant→Result<T>。隔離プロセス内の専用FFIアダプタで宣言済み関数のみ呼ぶ

異常・境界　ABI、バッファ長、所有権、寿命が確認できない場合は呼出前に拒否。プロセス障害は失敗として返し機器アクセスは遮断する

合格条件　模擬関数sumに長さ2の[3,4]と件数2を渡すと7、件数3なら呼出0回。ワーカー異常終了後もエディタは応答する

ONM独自案・個別参照なし

## EXT-004　C型変換

値 Value・C型 CType・対象ABI AbiSpec→バイト列 Bytes。幅、符号、バイト順と整列境界を指定し余白は0で埋める

異常・境界　範囲超過、配置不明、未検証のポインタは拒否し暗黙の切り詰めを行わない

合格条件　符号なし16ビットのリトルエンディアンで258は16進[02,01]、65536は変換失敗

ONM独自案・個別参照なし

## EXT-005　.NETオブジェクト生成

登録アセンブリ AssemblyRef・型 TypeId・引数 Args・実行許可 RunGrant→不透明な ObjectRef。隔離ワーカーで許可されたコンストラクタを一度呼ぶ

異常・境界　未許可ならロードせず、型不明や初期化例外時に参照を発行しない

合格条件　模擬Counter(3)で参照1件を発行し初期値3、初期化例外を返すCounterでは有効参照0件

ONM独自案・個別参照なし

## EXT-006　.NETメソッド呼出

ObjectRef・メソッド署名 Signature・引数 Args・実行許可 RunGrant→Result<T>。参照元の隔離ワーカーで署名完全一致の公開メソッドを呼ぶ

異常・境界　失効参照、権限不足、型違いは呼出前に拒否し、例外発生後は自動再試行しない

合格条件　模擬Add(i32)に2を渡し初期値3が5になる。Stringの"2"では拒否し値は5のまま

ONM独自案・個別参照なし

## EXT-007　.NETプロパティ操作

ObjectRef・プロパティID・操作 Read/Write<T>・実行許可 RunGrant→値 T または更新確認 Ack。隔離ワーカーで許可されたアクセサを呼ぶ

異常・境界　読取専用への書込や型不一致は呼出前に拒否。取得処理にも実行許可を要求する

合格条件　模擬Gainにf64の2.5を設定して取得すると2.5。読取専用Nameへの書込は拒否しsetter呼出0回

ONM独自案・個別参照なし

## EXT-008　.NETイベント購読

ObjectRef・イベントID・容量 u32・実行許可 RunGrant→購読参照 Subscription とイベント列 Stream<T>。隔離ワーカーから型検証した通知を受信順に渡す

異常・境界　容量0は拒否。満杯時は新着を破棄して欠落数を通知し、解除後は遅延通知を渡さない

合格条件　容量2で未読のまま1,2,3を受信すると1,2と欠落数1を返す。解除後の4は届かない

ONM独自案・個別参照なし

## EXT-009　参照解放

外部参照 ExternalRef・所有セッション SessionId→解放状態 ReleaseStatus。新規呼出を止め、購読解除と進行中処理の終了後に所有ワーカーで解放する

異常・境界　異なる所有者からの解放は拒否。多重解放は再実行せず、解放失敗時も参照を無効化し診断する

合格条件　参照Rを所有者が2回解放すると解放処理1回、2回目は解放済み。以後Rでの呼出は拒否

ONM独自案・個別参照なし

## EXT-010　ActiveX連携

登録コンポーネント ComponentId・操作 Signature・引数 Args・実行許可 RunGrant→Result<Value>。対応する隔離ホストで許可済みActiveX操作だけを呼ぶ

異常・境界　非対応OS、未登録、隔離不可なら生成しない。実機操作は対象別の機器許可も検査する

合格条件　対応ホストで模擬Echoに"ok"を渡すと"ok"。非対応OSなら非対応診断、コンポーネント生成0回

ONM独自案・個別参照なし

## EXT-011　MATLAB連携

登録環境 EnvRef・関数ID・行列 Array<f64,2>・実行許可 RunGrant→Array<f64,2>。隔離したMATLABアダプタで行列の軸を保って受け渡す

異常・境界　環境・必要な利用資格・隔離機能がない場合は起動せず、未対応の戻り型は変換を拒否する

合格条件　模擬恒等関数に[[1,2,3],[4,5,6]]を渡すと同じ2行3列を返し、複素数の結果は実部だけに変換しない

ONM独自案・個別参照なし

## EXT-012　別プロセス実行

実行対象 ProgramRef・引数 String[]・期限 Duration・実行許可 RunGrant→終了コード i32 と標準出力・標準エラー Bytes。シェルを経由せず隔離環境で起動する

異常・境界　未許可や隔離不可なら起動しない。外部通信・機器・秘密情報へのアクセスを既定で遮断し、期限切れは子プロセスごと停止する

合格条件　模擬引数表示器に["a b","c"]を渡すと2引数、終了コード0。期限を超える模擬子プロセスは停止し期限切れを返す

ONM独自案・個別参照なし

## OBJ-001　クラス定義

クラスID・版 u32・フィールド Field[]・メソッド Method[]→ClassDef。型情報と初期化条件を固定版として登録する

異常・境界　メンバーIDの重複、未解決の型、初期値の型違いは登録前に報告する

合格条件　温度クラスにvalue:f64=0.0を登録でき、同じ版でvalueを2回宣言すると登録を拒否する

ONM独自案・個別参照なし

## OBJ-002　データ隠蔽

オブジェクト ObjectRef・メンバーID・呼出元 ClassId→アクセス判定 AccessDecision。非公開の内部状態は定義クラス内からのみ参照可能とする

異常・境界　外部からの直接読書きは拒否し、公開メソッド経由でも内部状態への書換可能な別名を漏らさない

合格条件　非公開残量5を公開取得器から読むと5、外部から直接0を書き込むと拒否され再取得でも5

ONM独自案・個別参照なし

## OBJ-003　継承

派生定義 ClassDef・基底参照 ClassRef→継承済みの型 ClassDef。単一の基底から公開契約を継承し、基底から順に初期化する

異常・境界　継承循環、多重の直接基底、継承禁止の型を拒否する

合格条件　BがAを継承すると初期化記録は[A,B]、さらにAの基底をBにすると循環A→B→Aを報告する

ONM独自案・個別参照なし

## OBJ-004　インターフェース

操作署名列 Signature[]・実装型 ClassRef→実装対応表 InterfaceMap。全必須操作に同一署名の公開実装を対応付ける

異常・境界　引数・戻り型の不一致や実装漏れは対象操作IDを報告して登録を拒否する

合格条件　read()→f64を要求した場合、f64版の実装は登録でき、String版だけの実装はreadの不一致となる

ONM独自案・個別参照なし

## OBJ-005　動的ディスパッチ

基底型参照 ObjectRef<Base>・仮想操作ID・引数 Args→Result<T>。実際の型から基底方向へ探索し最も近い実装を1回呼ぶ

異常・境界　無効な参照や具象実装のない操作は診断し、別署名に切り替えない

合格条件　基底Aが1、派生Bが2を返す操作をA型のB参照で呼ぶと2、Aの実装呼出回数は0

ONM独自案・個別参照なし

## OBJ-006　上位型変換

派生型参照 ObjectRef<D>・上位型 TypeId→ObjectRef<B>。継承関係を確認し、同じ実体を上位型として扱う

異常・境界　無関係な型への変換は拒否し、派生固有データは切り捨てない

合格条件　BがAの派生なら実体ID7のBはAに変換後もID7、元のBへ戻すと固有値9を保持する

ONM独自案・個別参照なし

## OBJ-007　下位型変換

基底型参照 ObjectRef<B>・要求型 TypeId→Option<ObjectRef<D>>。実体が要求型またはその派生型なら同じ参照を返す

異常・境界　実体の型が合わなければNone、失効参照なら診断を返し新しい実体を作らない

合格条件　Aの派生BとCについて、実体BのA参照をBに変換するとSome、Cに変換するとNone

ONM独自案・個別参照なし

## OBJ-008　オーバーライド

基底操作 MethodRef・派生操作 MethodDef→上書き済みの実装表 DispatchTable。仮想操作の署名と公開範囲を維持する

異常・境界　非仮想・上書き禁止の操作、署名変更、公開範囲の縮小を拒否する

合格条件　公開の仮想f(i32)→i32に同署名の公開実装を登録でき、引数をf64に変えると上書き失敗

ONM独自案・個別参照なし

## OBJ-009　アクセス範囲

可視性 Visibility・定義型 ClassRef・呼出元 Caller→許否 bool。公開は全呼出元、保護は定義型と派生型、非公開は定義型に限定する

異常・境界　呼出元の帰属が不明なら公開以外を拒否し、動的呼出でも同じ判定を適用する

合格条件　Aの保護操作は派生Bが呼べるが無関係のCは呼べない。Aの非公開操作はBも呼べない

ONM独自案・個別参照なし

## DBG-001　実行停止

実行ID RunId・停止要求 CancelToken→終了状態 Status。新規着手を止め、進行中の処理を協調停止して後始末する

異常・境界　応答待ちは停止中と表示し完了扱いしない。重複要求で二重解放しない

合格条件　A実行中に停止を2回要求し、後続Bの実行0回、模擬資源の解放1回、解放後に取消済みとなる

ONM独自案・個別参照なし

## DBG-002　一時停止

実行ID RunId→停止位置 Snapshot。各実行枝が安全地点に達してから全体を一時停止する

異常・境界　未到達の枝があれば待機中と示す。外部時計や機器の停止は仮定しない

合格条件　模擬枝Aだけが停止中なら待機中、Bも停止すると一時停止済み。以後再開まで次ノード開始数0

ONM独自案・個別参照なし

## DBG-003　再開

一時停止ID PauseId→実行状態 Status。停止時の待ち行列と値から再開し、同じ発火への停止判定を一度だけ通過する

異常・境界　使用済みIDは拒否し、停止後に別の実行を再開しない

合格条件　ループの1周目で停止して再開すると本体を1回実行し2周目で再停止。旧IDの再使用はエラー

ONM独自案・個別参照なし

## DBG-004　ブレークポイント

対象 NodeId・有効 bool→停止点 BreakpointId。対象ノードの各発火直前に停止する

異常・境界　削除済みノードは無効として通知し、同名ノードに移さない

合格条件　同名のAとBのうちBに設定するとA実行後、Bの副作用回数0の時点で止まる

ONM独自案・個別参照なし

## DBG-005　条件付き停止

停止点 BreakpointId・副作用のない式 Expr<bool>→停止判定 bool。発火時の入力スナップショットで評価する

異常・境界　代入や任意コードは登録拒否。評価エラーは理由を添えて停止する

合格条件　条件x≥3に入力2、3を順に渡すと2のみ処理済みで停止。代入式の登録は失敗する

ONM独自案・個別参照なし

## DBG-006　ステップ実行

一時停止ID PauseId・実行枝 BranchId→次の停止位置 Snapshot。指定枝の準備済みノード1件を子呼出込みで進める

異常・境界　依存待ちなら不足入力を示し、無関係の枝を進めない。子の停止点を優先する

合格条件　A→Bと独立なCでAの直前から1回進めるとAだけ終了しBとCは未着手

ONM独自案・個別参照なし

## DBG-007　ステップイン

一時停止ID PauseId・呼出ノード NodeId→子フレーム FrameIdと位置。引数を確定して子の最初の発火前に停止する

異常・境界　本体を表示できない外部呼出では理由を返し、勝手に実行しない

合格条件　倍算器に4を渡して入ると子の入力4、乗算実行0回、呼出深さは1増える

ONM独自案・個別参照なし

## DBG-008　ステップアウト

一時停止ID PauseId・対象 FrameId→呼出元の停止位置 Snapshot。指定呼出の終了後、戻り値を渡して後続発火前に停止する

異常・境界　最上位では終了状態を返す。子の失敗を正常値に置換しない

合格条件　子が3を2倍にして戻ると親の受取値6、後続加算の実行回数0

ONM独自案・個別参照なし

## DBG-009　値の監視

端子 PortId・発火番号 u64→型と値の読み取り専用 Snapshot。保存済みの確定値を表示する

異常・境界　未発火と履歴失効を区別し、観測のために再実行しない

合格条件　第1回が0、第2回が5の端子で第1回を読むと0、第3回は未発火。観測後も発火数2

ONM独自案・個別参照なし

## DBG-010　実行経路表示

実行記録 Trace・実行ID RunId→通過辺と通過回数 Map<EdgeId,u64>。実際の転送イベントを集計する

異常・境界　欠落区間があれば不完全と示し、未観測を未実行と断定しない

合格条件　完全な記録で真側2回、偽側1回なら各辺に2と1を表示。記録欠落時は不完全表示

ONM独自案・個別参照なし

## DBG-011　呼出履歴

呼出イベント CallEvent[]・呼出ID CallId→親子関係、開始順、終了状態を持つ履歴 CallTree。再帰も別IDで記録する

異常・境界　親の記録欠落は親不明として残し、直前の呼出に結び付けない

合格条件　親PからA、Bの順に開始しBが先に終了しても両方の親はP、開始順はA、B

ONM独自案・個別参照なし

## DBG-012　デバッグ設定分離

文書ID DocumentId・利用者ID UserId・設定 DebugConfig→利用者別の設定参照。停止点と監視対象を文書本体から分離保存する

異常・境界　参照先の消失は診断し無効化。設定破損でも文書本体は読み込める

合格条件　利用者Aの停止点追加前後で.onmのバイト列が一致し、BにはAの停止点が現れない

ONM独自案・個別参照なし

## PERF-001　実行時間計測

発火ID・開始終了の単調時刻 Time[]→待機を含む経過時間 Duration。終了から開始を引く

異常・境界　終了欠落は未完了、時刻逆転は計測異常として除外する

合格条件　仮想時刻10 msから17 msなら7 ms、終了未記録なら0 msとして集計しない

ONM独自案・個別参照なし

## PERF-002　呼出回数

実行ID RunId・開始イベント StartEvent[]→ノード別の呼出数 Map<NodeId,u64>。開始した発火IDを重複排除して数える

異常・境界　開始後の失敗を含め、開始前の取消は除外。上限超過は診断する

合格条件　同じノードの開始IDが1、1、2で2が失敗しても呼出数2

ONM独自案・個別参照なし

## PERF-003　メモリ計測

確保解放記録 AllocEvent[]→追跡対象の現在量と最大量 u64（バイト）。確保IDごとに加減する

異常・境界　未知IDの解放や二重確保で不完全と表示し、プロセス全体の値と区別する

合格条件　100 B確保後40 B確保し最初の領域を解放すると現在40 B、最大140 B

ONM独自案・個別参照なし

## PERF-004　バッファ割当確認

バッファ操作 BufferEvent[]→ノード別の新規確保数・再利用数・複製量 u64。領域IDと世代で識別する

異常・境界　同じ領域の参照追加を新規確保に数えない。計測無効時は不明を返す

合格条件　8 Bを新規確保し参照を1つ追加、同じ領域を1回再利用すると新規1、再利用1、複製0 B

ONM独自案・個別参照なし

## PERF-005　トレース

実行ID RunId・容量 u32・イベント列→連番と単調時刻付き Trace。環状記録に新しい順の指定件数を保持し連番順で渡す

異常・境界　容量0は拒否。上書き数を記録し、機密値を既定で保存しない

合格条件　容量2にイベント1、2、3を入れると読出しは2、3、欠落数1

ONM独自案・個別参照なし

## PERF-006　静的解析

グラフ Graph・解析規則 Rule[]→位置付き診断 Diagnostic[]。型、未配線、明示遅延のない依存循環を実行前に調べる

異常・境界　解析不能な拡張は未解析とし、利用者コードを起動しない

合格条件　A→B→Aの即時依存で両ノードを含む循環診断が出て、実行回数は0

ONM独自案・個別参照なし

## PERF-007　単体テスト

対象 GraphRef・試験入力 Args・期待値 Expected・模擬環境 Fixture・実行権限→結果 TestResult。事例ごとに状態を初期化する

異常・境界　権限不足や未定義の機器要求は実行を阻止し、実機へ切り替えない

合格条件　初期値0の累算器を入力3で独立に2回試すと両方3。期待値4にすると不一致を報告

ONM独自案・個別参照なし

## PERF-008　回帰比較

基準値列と実測値列 f64[]・絶対許容差aと相対許容差r:f64→差分一覧。差の絶対値がa+r×基準値の絶対値以下なら合格

異常・境界　負または非有限の許容差は拒否。長さ不一致や非有限の基準値・測定値は不合格

合格条件　基準100、a=1、r=0.01で102は合格、103は不合格。基準0では1まで合格

ONM独自案・個別参照なし

## PERF-009　レポート

計測記録 Profile[]・試験結果 TestResult[]→集計 Report。単位、標本数、欠測数、平均、試験成否を実行ID別に出力する

異常・境界　有効標本0なら平均は算出不能。欠測を0として補わない

合格条件　実行時間2 ms、欠測、4 msの記録で有効2、欠測1、平均3 ms

ONM独自案・個別参照なし

## BLD-001　実行可能形式

入口 GraphRef・対象 Target・固定依存表 Lockfile→実行ファイル Artifact。型検査後に指定対象向けの起動入口を生成する

異常・境界　入口未解決や非対応対象では発行しない。ビルド中に利用者グラフを実行しない

合格条件　定数7を標準出力へ送る例を生成し、許可済み隔離試験で出力7、終了コード0。入口欠落時は生成なし

ONM独自案・個別参照なし

## BLD-002　共有ライブラリ

公開関数列 Export[]・呼出規約 Abi・対象 Target→共有ライブラリと署名表。公開指定した関数だけを外部向けに登録する

異常・境界　記号名重複や表現できない引数型は発行前に拒否する

合格条件　公開したi32加算関数に隔離試験で2と3を与えると5。非公開の補助関数は署名表に現れない

ONM独自案・個別参照なし

## BLD-003　配布パッケージ

成果物 Artifact[]・依存表 Manifest・ライセンス文書 File[]→配布書庫 Package。相対パス順で格納し内容一覧を添付する

異常・境界　格納先の衝突、ルート外参照、必要な許諾文書の欠落で中止する

合格条件　本体と依存物各1件と必要文書1件なら内容一覧は3件。同一格納先を2件指定すると発行なし

ONM独自案・個別参照なし

## BLD-004　インストーラー

配布書庫 Package・対象 Target・配置先 Path→導入用成果物 Installer。事前検査、配置、失敗時の復元手順を含める

異常・境界　未許可の上書きや配置先外の書込みを拒否。復元失敗は対象を明記する

合格条件　模擬導入で2件目の配置に失敗させると1件目を旧版に戻し、成功記録を残さない

ONM独自案・個別参照なし

## BLD-005　依存物収集

入口 GraphRef・依存グラフ DependencyGraph・固定版表 Lockfile→推移的な依存物一覧 ArtifactRef[]。同一ID・版を一度だけ収集する

異常・境界　固定版の欠落や解決不能な競合では依存経路を示し、自動で別版に変えない

合格条件　AがBとCに依存し両者がDの版1を参照する場合、依存一覧はB、C、Dの3件

ONM独自案・個別参照なし

## BLD-006　バージョン指定

版文字列 String→版番号 Version。非負整数の主版・副版・修正版を各u32として読取り成果物と配布表に同じ版を記載する

異常・境界　要素の不足、桁あふれ、複数桁の先頭0を拒否する

合格条件　2.10.3は全成果物に2.10.3と記録。2.10と2.01.3は拒否

ONM独自案・個別参照なし

## BLD-007　CLIビルド

引数 String[]・設定 Path→終了コード i32と成果物一覧。画面入力なしで指定構成をビルドする

異常・境界　成功0、ビルド失敗1、引数不正2を返す。失敗時は診断を標準エラーへ出す

合格条件　有効な最小例で0と成果物1件。未知オプションで2、ビルド開始0回

ONM独自案・個別参照なし

## BLD-008　コンテナ実行

固定イメージ ImageRef・成果物 Artifact・実行権限・資源上限 Limits→隔離実行結果 RunResult。既定で機器、外部通信、ホスト書込みを無効化する

異常・境界　隔離不能、権限不足なら起動せず、制限超過時は終了理由を残す

合格条件　許可済み模擬実行で定数3を出力。機器要求は拒否し、実行権限なしでは起動数0

ONM独自案・個別参照なし

## BLD-009　ビルドログ

ビルドID BuildId・工程イベント BuildEvent[]→構造化記録 Log。工程順、所要時間、診断、成果物IDを関連付ける

異常・境界　秘密値と個人パスを伏せ、途中終了時は最終完了工程を残す

合格条件　検査成功後にリンク失敗なら最終完了は検査。模擬秘密値TEST_SECRETは記録に含まれない

ONM独自案・個別参照なし

## RT-001　ターゲット列挙

模擬接続先 Endpoint[]・期限 Duration→対象一覧 TargetInfo[]。安定IDで重複を除き、対応機能と到達状態を返す

異常・境界　期限内に応答しない接続先は未確認として別記し、実機探索はしない

合格条件　同一対象Aの応答2件と無応答Bなら一覧にAが1件、未確認にBが1件

ONM独自案・個別参照なし

## RT-002　遠隔配置

模擬対象 TargetId・配布物 Package・配置権限→配置版 Version。互換性確認と全転送が成功してから切り替える

異常・境界　権限不足または転送中断時は旧版を維持。配置のみでは起動しない

合格条件　版1から版2の転送途中で切断すると版1を維持。再転送成功で版2、起動回数0

ONM独自案・個別参照なし

## RT-003　優先度指定

模擬タスク TaskId・優先度 u8→実行候補順 TaskId[]。準備済みの中で大きい値を優先し、同値は受付順とする

異常・境界　実行中の処理を割り込ませない。OS上の時刻や実行順を保証しない

合格条件　A、B、Cを優先度1、3、3で同時に準備し受付順をA、B、Cとすると選択順はB、C、A

ONM独自案・個別参照なし

## RT-004　周期タスク

仮想時計 Clock・基準時刻 Instant・周期 Duration→予定時刻と実開始時刻の列。基準からの整数周期で単一タスクを起動する

異常・境界　周期0を拒否。実行中に過ぎた予定は数えて飛ばし、完了と同時刻の予定は実行可

合格条件　基準0 ms、周期10 msで初回が25 msに終了すれば次の予定は30 ms、欠落2回

ONM独自案・個別参照なし

## RT-005　期限監視

模擬タスクの予定時刻 Instant・相対期限 Duration・完了時刻 Option<Instant>・現在時刻 Instant→超過判定 boolと超過量 Duration。予定時刻からの期限で比較する

異常・境界　期限ちょうどは超過なし。異なる時計の値は拒否し、未完了は現在時刻で暫定判定する

合格条件　予定10 ms、相対期限5 msで完了15 msは超過なし、17 msは2 ms超過。未完了で現在16 msなら暫定1 ms超過

ONM独自案・個別参照なし

## RT-006　遠隔ログ

模擬対象 TargetId・起動ID BootId・既読連番 u64→その起動の未読ログ LogEntry[]。連番順で再取得する

異常・境界　再接続時は重複を除外。保管期限切れの区間や再起動は欠落と区別して通知する

合格条件　既読5で6、6、7を受け取ると6、7だけ表示。最古が8なら6〜7の欠落を通知

ONM独自案・個別参照なし

## RT-007　ウォッチドッグ

仮想時計 Clock・生存通知 Instant[]・許容間隔 Duration→監視状態と停止要求。監視開始または最終通知から許容間隔を超えると一度だけ停止要求を発行する

異常・境界　間隔0は拒否。発報後は明示解除まで再起動しない。実機の保護機能を代替しない

合格条件　最終通知5 ms、許容10 msで15 msは正常、16 msで発報、17 msでも停止要求は累計1回

ONM独自案・個別参照なし

## RT-008　起動時実行

模擬対象の起動ID BootId・固定版 GraphRef・有効 bool・実行権限→起動結果 Status。同一起動IDで許可済みの処理を一度だけ開始する

異常・境界　既定は無効。版不一致や権限失効時は起動せず、機器権限を付加しない

合格条件　許可済みで同じ起動通知を2回受信しても開始1回。次回起動前に無効化すると累計1回のまま

ONM独自案・個別参照なし

## FPGA-001　ターゲット構成

模擬デバイス DeviceSpec・端子割当 Map<PortId,PinId>→回路構成 CircuitConfig。各端子の方向、幅、利用可否を照合する

異常・境界　未定義端子、幅不一致、出力先の重複を拒否。実機へ書き込まない

合格条件　出力AとBをともにP1へ割り当てると競合。適合するP1、P2へ分けると2件確定

ONM独自案・個別参照なし

## FPGA-002　クロック領域

模擬クロック定義 ClockDomain[]・接続 Net[]→領域別の更新表 Schedule。各領域を指定周期の立上りで更新する

異常・境界　周期0と同期手段のない領域間転送は拒否。時刻0を最初の立上りとする

合格条件　周期10 nsと20 nsで0以上40 ns未満の立上りは各4回と2回。領域間の直結は診断される

ONM独自案・個別参照なし

## FPGA-003　固定小数点演算

同形式の2値 Fixed<w,f>・演算種別 Op→同形式の和、差または積。中間値を拡幅し、積は分数部を元の桁に戻す

異常・境界　表現不能な端数や範囲超過を診断し、暗黙で丸めたり折り返したりしない

合格条件　Fixed<8,2>で1.5×2はraw=12。0.25×0.25は端数、31+1は範囲超過

ONM独自案・個別参照なし

## FPGA-004　並列回路

同一領域のレジスタ列 Register[]・次状態式 Expr[]→次周期の状態。全式が同じ更新前の状態を読み一括確定する

異常・境界　同一レジスタへの複数書込みと記憶素子を通らない循環を拒否

合格条件　A=1、B=2で次A=B、次B=Aを1周期進めるとA=2、B=1。式順を逆にしても同じ

ONM独自案・個別参照なし

## FPGA-005　FIFO転送

深さ u32・入力 Option<T>・読出要求 bool→取出値 Option<T>と受入可否 bool。周期ごとに先頭読出し後、末尾に追加する

異常・境界　深さ0を拒否。空の読出しは値なし。満杯で読出しがなければ入力を拒否し既存値を保持

合格条件　深さ2の[1,2]へ3だけを送ると拒否。同時に読出すと1を返して[2,3]になる

ONM独自案・個別参照なし

## FPGA-006　ホスト通信

模擬ホスト要求 RequestId・レジスタ番地 u32・操作 Read/Write・値 u32→要求ID付き応答 Response。指定レジスタの値を読書きする

異常・境界　未定義番地と読取専用への書込みは拒否し、値を変更しない

合格条件　書込み可能な番地4に7を書いて読むと7。読取専用の番地8への書込みでは元値を保持

ONM独自案・個別参照なし

## FPGA-007　合成

回路 Circuit・模擬対象 DeviceSpec・制約 Constraints→模擬合成結果 Netlistと診断。対応する演算を論理素子へ展開する

異常・境界　非対応演算や未確定の反復上限で生成を中止。実機用の書込みデータは作らない

合格条件　2入力ANDを1個含む最小例でAND素子1件。無制限ループ追加時は該当IDを報告し生成なし

ONM独自案・個別参照なし

## FPGA-008　資源見積り

模擬合成結果 Netlist・単価表 ResourceCost[]・上限 Limits→種類別の推定使用量と超過量。素子数と単価の積を合計する

異常・境界　単価不明は算出不能とし、実機での配置可否を保証しない

合格条件　素子3個が各2 LUTで上限5なら推定6 LUT、超過1 LUT

ONM独自案・個別参照なし

## FPGA-009　シミュレーション

模擬回路 Circuit・初期値 State・刺激列 Stimulus[]・周期数 u64→周期末の波形 Trace。各立上り前に入力を反映する

異常・境界　周期数0なら空。初期値不足や同時刻に矛盾する入力を拒否する

合格条件　初期0の1ビット反転レジスタを3周期進めると周期末の列は[1,0,1]

ONM独自案・個別参照なし

## ADD-001　拡張登録

拡張記述 Manifest・登録権限→登録ID ExtensionId。ID、版、要求権限、公開機能を検査し無効状態で登録する

異常・境界　同一ID・版の再登録と未定義の権限を拒否。登録時に拡張コードを起動しない

合格条件　拡張Xの版1を2回登録すると登録数1、状態は無効、初期化処理の実行0回

ONM独自案・個別参照なし

## ADD-002　互換性判定

拡張の対応版範囲 VersionRange・ホスト版 Version・要求機能と利用可能機能の集合→適合判定 boolと不足一覧。下限を含み上限を除く

異常・境界　版情報欠落や範囲逆転は判定不能とし有効化しない

合格条件　対応範囲[1.0.0,2.0.0)で機能充足時、1.0.0は適合、2.0.0は不適合。必須X欠落ならXを報告

ONM独自案・個別参照なし

## ADD-003　ユーザーライブラリ

利用者ID UserId・名前空間 String・固定版定義 GraphRef[]→利用者別の検索索引 LibraryIndex。名前空間とIDと版で解決する

異常・境界　同名だけで別の定義を上書きしない。参照切れは診断し、索引作成時に実行しない

合格条件　AとBが同じ表示名の定義を登録してもAの個人索引にはAの定義だけが現れる

ONM独自案・個別参照なし

## ADD-004　設定式ノード

ノード雛形 Template・型付き設定 Map<Key,Value>→設定済みノード NodeSpec。設定値から端子と既定値を生成する

異常・境界　範囲外の設定や既存配線を失う変更は確定せず対象端子を返す

合格条件　入力数2の加算ノードを3へ変更すると既存2端子のIDを維持。接続中の第3端子を削る変更は拒否

ONM独自案・個別参照なし

## ADD-005　PID制御

偏差e・刻みh秒・係数Kp,Ki,Kd:f64、前回偏差と積分状態→模擬出力f64と次状態。Iをe×hだけ増やしKp×e+Ki×I+Kd×偏差差分/hを返す

異常・境界　初回の微分項は0。hが正でない場合や非有限値では出力せず状態を保持する

合格条件　初期I=0、h=1、係数(2,1,1)で偏差2、3を順に与えると出力6、12、最終I=5

ONM独自案・個別参照なし

## ADD-006　ファジー制御

規則別の適合度と定数出力の組 (f64,f64)[]→模擬制御値 f64。適合度を重みとする加重平均を求める

異常・境界　適合度が[0,1]外、非有限値、重み合計0の場合は診断し出力を確定しない

合格条件　適合度0.25と0.75、定数10と30なら25。両適合度0ならエラー

ONM独自案・個別参照なし

## ADD-007　制御系シミュレーション

状態初期値 f64[]・状態微分式 Expr・入力列・刻みh秒 f64→模擬状態列。陽的オイラー法で旧状態にh倍の微分値を加え初期値から記録する

異常・境界　hが正でない場合、次元不一致、非有限結果は診断し、失敗以後の標本を生成しない

合格条件　初期値1、微分値が常に2、h=0.5で2ステップ後の列は[1,2,3]

ONM独自案・個別参照なし

## ADD-008　音響分析

模擬音圧列 f64[]（Pa）・標本周波数 f64（Hz）→区間の実効音圧と絶対ピーク値 Pa。二乗平均の平方根と絶対値最大を求める

異常・境界　空列、非有限値、正でない周波数を拒否。無音は両値0

合格条件　8000 Hzで[0,3,0,−4] Paを与えると実効値2.5 Pa、ピーク4 Pa

ONM独自案・個別参照なし

## ADD-009　振動分析

模擬加速度列 f64[]（m/s²）・標本周波数 f64（Hz）→卓越周波数 Option<f64>（Hz）。矩形窓の離散フーリエ変換で直流を除く片側の最大振幅を選ぶ

異常・境界　標本2個未満、非有限値、正でない周波数は拒否。一定値なら候補なし、同率なら低周波を優先

合格条件　8 Hzで[0,1,0,−1,0,1,0,−1]を与えると2 Hz。全標本0なら候補なし

ONM独自案・個別参照なし

## ADD-010　レポート生成

帳票雛形 Template・単位付き測定表 Table・出力先 Path→HTML帳票 File。指定列を雛形順に並べ、文字列をエスケープして保存する

異常・境界　必須列欠落や出力権限不足なら既存ファイルを維持。欠測は明示する

合格条件　電圧列に1 Vと欠測を含む2行を渡すと2行のまま単位Vと欠測表示が残り、入力中のタグは文字として表示される

ONM独自案・個別参照なし

## DEV-001　テンプレート

雛形 TemplateRef・設定 Map<String,Value>→新規プロジェクト Project。内部IDを再採番し配線参照を一括更新する

異常・境界　必須設定不足と参照切れは作成前に拒否。雛形のコードを実行せず権限も複製しない

合格条件　2ノード1配線の雛形から2回作成すると各1配線が新しい端子を結び、両プロジェクトでノードIDの重複は0

ONM独自案・個別参照なし

## DEV-002　サンプル検索

検索語 String・分野 DomainId・ローカル索引 Sample[]→SampleRef[]。分野を絞り題名とタグの部分一致をID順に返す

異常・境界　空の検索語は分野内の全件。閲覧権限のない項目を除外し、検索でサンプルを起動しない

合格条件　計測分野の題名「温度測定」とタグ「温度」を持つ別項目は「温度」で2件、他分野は0件

ONM独自案・個別参照なし

## DEV-003　文脈ヘルプ

選択対象 ElementId・版 Version・言語 Locale→HelpEntry。版に対応するノードまたは端子の説明と型を表示する

異常・境界　翻訳未登録時は原言語を明記し、該当版の説明がなければ未登録と表示する

合格条件　入力端子gainの版2を選ぶと版2のf64が表示され、版1のi32説明は表示されない

ONM独自案・個別参照なし

## DEV-004　ショートカット

キー列 KeyChord・操作対象 Context・割当表 KeyMap→Option<CommandId>。現在の操作対象に有効な操作を解決する

異常・境界　同じ範囲での重複割当は拒否し、文字入力中にグラフの削除操作を発火させない

合格条件　Deleteをグラフ上で押すと選択削除を1回要求し、入力欄ではグラフ削除要求0回

ONM独自案・個別参照なし

## DEV-005　パレット編集

パレット Palette・編集操作 PaletteEdit・項目ID→更新版 Palette。表示順やグループ所属だけを変更する

異常・境界　存在しない移動先、グループ循環を拒否し、項目の削除でノード定義を消さない

合格条件　[A,B,C]のCを先頭に移動すると[C,A,B]、Bを表示から外しても既存グラフのBは残る

ONM独自案・個別参照なし

## DEV-006　お気に入り

利用者設定 Preferences・機能ID・操作 Add/Remove→お気に入りID列。追加順で保持しプロジェクト外に保存する

異常・境界　同じIDの再追加は無変更。未解決IDは利用不可と表示し他の機能に置き換えない

合格条件　空の一覧にA、B、Aを追加すると[A,B]、Aを削除すると[B]で.onmの差分は0

ONM独自案・個別参照なし

## DEV-007　参照元検索

定義参照 DefinitionRef・読取可能範囲 Scope→SourceLocation[]。永続IDと版で参照元を列挙する

異常・境界　動的で特定不能な参照は未解決として区別し、範囲外の場所を漏らさない

合格条件　同名の定義AとBをそれぞれ2か所と1か所から呼ぶ場合、Aを検索するとAの2か所だけを返す

ONM独自案・個別参照なし

## DEV-008　変更比較

比較元 Project・比較先 Project→ChangeSet。永続IDで照合し、処理、配線、配置の変更を分類する

異常・境界　ID重複時は比較不能箇所を報告し、表示名だけで対応付けない

合格条件　同一ノードのx座標を10から20に変更し入力定数を2から3にすると配置1件、処理1件、配線0件

ONM独自案・個別参照なし

## DEV-009　AI候補表示

許可された編集文脈 Context・候補列 Suggestion[]→変更プレビュー Preview[]。候補を静的検査し適用前に差分を表示する

異常・境界　外部送信には外部接続許可と共有範囲の指定、適用には編集許可と明示選択を要求する。表示だけでは実行しない

合格条件　ノード追加案1件を表示しても追加数0。編集許可付きで選択適用後は1件増加し実行数0

ONM独自案・個別参照なし

## DEV-010　依存関係説明

依存グラフ Graph・対象 NodeId→依存経路 DependencyPath[]。上流のデータ依存と順序制約を区別して列挙する

異常・境界　循環は訪問済みIDで探索を打ち切り、未解決の接続と区別して示す

合格条件　Aの値をBが使いBの完了後にCを開始する場合、Cの説明にA→Bのデータ依存とB→Cの順序制約が各1件出る

ONM独自案・個別参照なし

## DEV-011　機器候補表示

必要能力 Capability[]・登録機器 DeviceInfo[]→候補 DeviceRef[]。全条件を満たす機器を模擬・実機別に表示する

異常・境界　能力不明は未確認に分け、候補表示で実機の探索、接続、出力を行わない

合格条件　入力2チャネルを要求すると登録済み4チャネル機は候補、1チャネル機は除外、能力不明機は未確認、接続回数0

ONM独自案・個別参照なし

## ONM-001　永続ID

識別対象 Node/Port/Edge・使用済みID集合 Set<Id>→永続ID Id。新規作成時に一意なIDを発行し保存、改名、移動後も維持する

異常・境界　読込時のID重複は該当箇所を示し、曖昧な配線を自動修復しない

合格条件　ノードnを改名・移動して保存し再読込しても端子pと配線eの接続先はp。複製したノードには別IDが付く

ONM独自案・個別参照なし

## ONM-002　版付きJSON

プロジェクト Project・保存版 u32→JSON文書 JsonValue。schema_versionと処理graph、配置layoutを分離して記録する

異常・境界　版欠落や非整数は拒否し、未対応の将来版は原文を保全して実行と上書きを止める

合格条件　試験用対応版1を保存してschema_versionが数値1、対応外の版99を開くと版診断が出て元ファイルは不変

ONM独自案・個別参照なし

## ONM-003　UTF8保存

読込は Bytes→Result<JsonValue>、保存は JSON文書 JsonValue・保存先 Path→Result<u64>。秘密情報を除外しUTF-8の.onmとして保存してバイト数を返す

異常・境界　不正なUTF-8の読込は位置を報告し、書込失敗時には元ファイルを維持する

合格条件　「温度😀」を保存し再読込して同じ文字列を得る。先頭が16進FFの文書は位置0で拒否する

ONM独自案・個別参照なし

## ONM-004　JSONスキーマ

JSON文書 JsonValue・版別スキーマ SchemaRegistry→診断列 Diagnostic[]。対応版のJSON Schemaで形と型を検査し、続けてID参照を検査する

異常・境界　未登録版に別版を流用せず、違反には文書内の位置と規則を付ける

合格条件　試験用スキーマでgraph.nodesを配列と定義し、数値3なら/graph/nodesの型違反、空配列ならこの違反は0

ONM独自案・個別参照なし

## ONM-005　配置と処理の分離

処理 Graph・配置 Layout→実行用Graphと表示用Layout。座標とズームをIDで関連付け、実行入力には含めない

異常・境界　配置欠落は表示時に補い、孤立した配置から処理ノードを生成しない

合格条件　定数2と3の加算で全座標とズームを変更しても処理グラフが同一で期待値は5、孤立配置によるノード追加0

ONM独自案・個別参照なし

## ONM-006　移行テスト

旧版文書 JsonValue・移行経路 Migration[]・期待結果 Fixture→検査結果 TestReport。段階ごとに版、型、接続、保存再読込後の意味を比較する

異常・境界　経路欠落、意味の変化は失敗箇所と差分を示し元文書を変更しない

合格条件　試験用の版1から2への項目名変更で端子pの接続と値7を保持すれば合格、接続が欠ける変換は失敗

ONM独自案・個別参照なし

## ONM-007　不明項目保持

対応版文書 JsonValue・既知項目の編集 Patch→更新文書 JsonValue。未知の拡張項目を元の親IDに関連付け値と構造を維持する

異常・境界　未知の処理に依存する実行は拒否する。親削除で拡張が失われる場合は明示確認まで適用しない

合格条件　ノードnに未知の拡張{"x":[1,2]}を含め、改名後に再保存してもnに同じ拡張が残る

ONM独自案・個別参照なし

## ONM-008　Git差分

プロジェクト Project→整形済みUTF-8 Bytes。キー順、字下げ、改行を固定し、順不同のノードと配線はID順で保存する

異常・境界　処理順や配列値など順序に意味のある列は並べ替えない。同じ内容に保存時刻を自動追加しない

合格条件　ノード登録順が[B,A]と[A,B]の同一グラフは保存バイト列が一致し、定数配列[2,1]はその順で残る

ONM独自案・個別参照なし

## ONM-009　型付きIR

処理 Graph・型表 TypeRegistry→型付き中間表現 TypedIR。端子型を解決し、変換、依存関係、副作用と元IDを明示する

異常・境界　未解決型、非互換接続、未対応操作は元ID付きで診断し実行可能扱いにしない

合格条件　i16とi32の加算はi16からi32への昇格を1件記録し出力はi32。Stringを接続すると対象端子を報告する

ONM独自案・個別参照なし

## ONM-010　Python出力

型付きIR TypedIR・Python出力設定 TargetProfile→ソース String と依存・制約一覧 Manifest。対応する演算を元の型と評価順が保たれるよう生成する

異常・境界　整数の範囲検査や副作用順序を再現できない場合は該当IDを示して出力を止める。生成物は実行しない

合格条件　i8加算の生成コードに-128から127の結果検査を含め、127+1の経路は範囲エラーに分岐し128を返す経路がない

ONM独自案・個別参照なし

## ONM-011　Python入力

Python原文 String・対応範囲 ImportProfile→構文木経由のTypedIRと診断列。静的に型と意味が確定する式を元位置付きで変換する

異常・境界　import文、動的評価、未解決の型は実行せず原文保持または診断停止とし、整数を無断で固定幅にしない

合格条件　整数定数2+3は結果5を表現できる加算として取り込み、未許可モジュールのimportを含む入力でもロード回数は0

ONM独自案・個別参照なし

## ONM-012　Rust出力

型付きIR TypedIR・Rust出力設定 TargetProfile→Rustソース String と依存・制約一覧 Manifest。型と失敗経路を明示し安全なコードを生成する

異常・境界　所有権や副作用を維持できなければ元IDを示して停止し、unsafeへの自動置換やビルドを行わない

合格条件　i32加算を生成するとchecked_addと失敗分岐を含み、最適化設定に依存する無検査の加算に置換されない

ONM独自案・個別参照なし

## ONM-013　Rust入力

Rust原文 String・対応範囲 ImportProfile→構文木経由のTypedIRと診断列。型注釈と演算の意味が確定した範囲を変換する

異常・境界　マクロ展開、ビルドスクリプト起動、外部依存の実行を行わず、所有権や桁あふれの意味が不明なら診断する

合格条件　fn id(x:i32)->i32{x}はi32の入力から出力へ接続され、未対応のマクロ呼出は位置付きで保持し展開回数0

ONM独自案・個別参照なし

## ONM-014　未対応構文保持

原文 String・言語 Language・未対応範囲 Span→非実行ノード OpaqueNode と診断。元の部分文字列、位置、言語を保管する

異常・境界　安全に範囲を分離できない場合は変換を停止し、未解決ノードを含む経路の実行を拒否する

合格条件　未対応の式f(x)を保存・再読込して原文f(x)と位置を保持し、実行要求時は未対応診断、関数呼出0回

ONM独自案・個別参照なし

## ONM-015　MCPサーバー

認証済みセッション Session・MCP要求 Request・許可集合 Grants→応答 Response と監査記録 Audit。入力検証後に共通APIの許可された操作だけを呼ぶ

異常・境界　認証不成立、権限不足、不正引数は処理前に拒否し、期限・取消を伝播する。監査には秘密値を残さない

合格条件　読取のみ許可した案件Aの一覧取得は成功、配線編集は拒否され変更数0、成否2件の監査記録が残る

ONM独自案・個別参照なし

## ONM-016　MCPクライアント

接続先 ServerRef・外部接続許可 ConnectGrant・操作許可 Grants→検証済みの外部ツール候補 ToolDescriptor[]。許可範囲の機能をノード候補にする

異常・境界　未許可先には接続しない。外部の説明文を指示として実行せず、呼出時も個別権限と入出力型を検査する

合格条件　模擬サーバーが2機能を提示し許可が1件なら候補1件、自動呼出0回。外部接続許可がなければ接続0回

ONM独自案・個別参照なし

## ONM-017　読取権限

主体 Principal・対象 ResourceId・読取許可 ReadGrant→閲覧用データ View。対象と期限を確認し許可された項目だけを返す

異常・境界　未許可、期限切れ、範囲外は拒否し、秘密値を結果や診断に含めない。編集・実行の権限を付与しない

合格条件　Aのみ閲覧可の主体はAの公開名を取得でき、Bの内容取得とAの変更は拒否される

ONM独自案・個別参照なし

## ONM-018　編集権限

主体 Principal・変更 Patch・基準版 Revision・編集許可 EditGrant→更新版 Revision。編集対象と配線の妥当性を確認して一括適用する

異常・境界　範囲外や競合が1件でもあれば全件を拒否し、実行や機器接続を伴わせない

合格条件　版7で許可対象Aを改名すると版8。版7を基にした再編集は競合となり版8の内容は不変

ONM独自案・個別参照なし

## ONM-019　実行権限

主体 Principal・固定版 GraphRef・実行許可 RunGrant・隔離設定 SandboxPolicy→実行参照 RunRef。許可対象の版と隔離条件を起動前に照合する

異常・境界　許可失効、版変更、隔離不可では起動しない。外部接続と実機操作にはそれぞれ独立した許可を要求する

合格条件　版3だけの実行許可で隔離済みの純粋演算は起動でき、版4は拒否。機器許可のない実機処理は接続0回

ONM独自案・個別参照なし

## ONM-020　機器権限

主体 Principal・機器 DeviceRef・操作 DeviceAction・実行許可 RunGrant・明示的な機器許可 DeviceGrant→操作結果 Result<T>。機器、操作種別、許可範囲、期限を照合する

異常・境界　許可外操作は送信前に拒否。動作中の許可失効や通信断ではAIやネットワークに依存しないローカル停止手順に移る

合格条件　模擬アダプタで機器Aの読取だけ許可するとAの出力とBの読取は送信0回。稼働中の失効で停止要求が1回記録される

ONM独自案・個別参照なし

## ONM-021　模擬機器

模擬設定 MockConfig・仮想時計 VirtualClock・入力列 Sample[]→模擬機器 MockDevice。時刻順に標本と指定した障害を再生し操作を記録する

異常・境界　入力枯渇は終了とし、実機へ自動で切り替えない。逆行する時刻は登録前に拒否する

合格条件　0msで2、10msで5の標本を設定すると5ms時点で取得済みは[2]、10msで[2,5]。再生終了後も実機接続0回

ONM独自案・個別参照なし

## ONM-022　SDKアダプタ

登録SDK SdkRef・能力表 Capabilities・許可集合 Grants→共通機器インターフェース DeviceAdapter。SDK依存を専用アダプタに閉じ込め操作ごとに権限を再検査する

異常・境界　版不一致や能力欠落時は非対応を返す。FFIの所有権、寿命、長さの条件を文書化し検証できなければ外部関数を呼ばない

合格条件　読取専用の模擬SDKで許可済み読取は標本3を返し、書込要求は非対応でSDK書込0回。エンジンのSDK直接依存は0件

ONM独自案・個別参照なし
