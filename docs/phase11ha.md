# 11HA　ブラウザー版のビルドと試験 / Building and testing the offline editor

[ビルド](../editor/build.py)とエディターのブラウザー試験は、[共通の出力先](../editor/bundle_path.py)を使います。生成した HTML の絶対パスはビルドの最後に表示されます。以前の版が同じフォルダーに残っていても、更新日時から試験対象を推測しません。対象が存在しないときは、ビルドしてから再試験してください。

## 最初の確認

Rust stable、Python 3.10 以降、Python Playwright、Chromium を用意して、リポジトリのルートで実行します。

```sh
rustup target add wasm32-wasip1
python3 editor/build.py
python3 editor/test_browser.py
```

[基本試験](../editor/test_browser.py)では、初期例の結果 42、文字数 4、UTF-8 のバイト数 12 を確認し、日英で日本語入力のイベントを模擬します。Windows の日本語 IME の候補選択や、実機の動作は別途確認が必要です。[受入シナリオ](requirements/scenarios.md)を参照してください。

## 試験を追加する場合

エディターの HTML を読む試験には次のインポートを使います。ファイルを直接実行するときと、リポジトリのルートからモジュールとして実行するときの両方に対応します。

```python
if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML
```

ビルドと一部の試験は、第1引数で別の HTML を指定できます。指定したファイルをほかの試験の既定値にする機能はありません。独立したタイミング表示ツールの試験は、引き続き専用の HTML を使います。

## English

Build from the repository root with Rust stable and Python 3.10 or newer. The browser checks use Python Playwright and Chromium. Run the three commands above. The build prints the exact HTML path. Tests use the same path, even if a newer file exists alongside it. Only scripts that explicitly support a path argument use that override. The offline tests simulate composition events. Native Windows IME and physical devices require separate checks.
