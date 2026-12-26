"""Build a dedicated, offline manual IME check from the local editor bundle."""
from pathlib import Path

if __package__:
    from .bundle_path import DEFAULT_HTML
else:
    from bundle_path import DEFAULT_HTML


def build_check():
    root = Path(__file__).resolve().parent
    original = DEFAULT_HTML.read_text(encoding="utf-8")
    marker = 'load(examples.bilingual, "bilingual");</script>'
    if original.count(marker) != 1:
        raise ValueError("Build the current ONM editor with editor/build.py first")
    script = (root / "ime_check.js").read_text(encoding="utf-8")
    style = (root / "ime_check.css").read_text(encoding="utf-8")
    return original.replace(marker, script + "\n</script>").replace(
        "</style>", "\n" + style + "\n</style>", 1)


if __name__ == "__main__":
    output = DEFAULT_HTML.with_name(DEFAULT_HTML.stem + "-IME.html")
    output.write_text(build_check(), encoding="utf-8")
    print(output)
