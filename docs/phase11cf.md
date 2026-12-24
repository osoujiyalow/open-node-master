# 11CF　ブラウザーの停止ボタン / Browser Stop button

## 日本語

JSPI 対応ブラウザーで通常の「実行」中に「停止」を押すと、処理中のノードが終わった後、確認点で実行を取り消します。開始済みの順次領域に後始末を設定してあれば内側から実行します。停止処理中は編集や保存を一時的に抑止します。取り消しを受理したときは CANCELLED に加えて後始末のエラーも表示します。完了と行き違っても、停止を押した実行の出力は表示しません。

実行開始時と履歴64件ごとに停止要求を読みます。即時停止や実機の安全停止は保証しません。JSPI 非対応環境、収録モニター、デバッガ切断、プロジェクト置換や時間切れによる強制終了では後始末を保証しません。通常の実行時間上限は後始末を含め15秒です。

## English

During an ordinary run on JSPI browsers, Stop asks the worker to cancel at a checkpoint. Entered sequences finish their cleanup inside out. A modal blocks editing and saving during shutdown. Accepted cancellation reports CANCELLED and any secondary cleanup errors. Output is discarded even if completion races with Stop.

The internal worker protocol sends a little-endian u32 byte count, a UTF-8 document and one byte at startup and every 64 committed measurements. Zero continues. Any other byte or disconnection requests cancellation. An active node may finish first. The 15-second normal timeout includes cleanup. Forced termination, project replacement, non-JSPI fallback, acquisition monitoring and debugger disconnects do not guarantee cleanup. This is no hardware safety mechanism.

`python3 editor/test_run_cancel.py`
