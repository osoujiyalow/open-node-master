"""Refresh a local URL index from public NI help. No installed software is read."""
import argparse
import json
from pathlib import Path
from urllib.request import urlopen

BOOKS = {
    "API": "labview-api-ref",
    "USER": "labview",
    "DAQMX": "ni-daqmx-labview-api-ref",
    "VISA": "ni-visa-api-ref",
    "RTM": "labview-real-time-module",
    "FPGAM": "labview-fpga-module",
    "SV": "labview-sound-and-vibration-toolkit",
    "UNIT": "labview-unit-test-framework-toolkit",
    "SIM": "labview-control-design-and-simulation-module",
    "ANALYZER": "labview-vi-analyzer-toolkit",
}


def walk(entries):
    for entry in entries:
        yield entry
        yield from walk(entry.get("childEntries", []))


def index(entries):
    return sorted({entry["nav_path"] for entry in walk(entries) if entry.get("nav_path")})


def link(book, path):
    return f"https://www.ni.com/docs/en-US/bundle/{BOOKS[book]}/page/{path}"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("output", type=Path, help="New local output file")
    args = parser.parse_args()
    result = []
    for code, book in BOOKS.items():
        with urlopen(f"https://docs-be.ni.com/api/bundle/{book}/toc", timeout=30) as response:
            paths = index(json.load(response))
        if not paths:
            raise ValueError(book)
        print(code, len(paths))
        result.extend(link(code, path) for path in paths)
    with args.output.open("x", encoding="utf-8") as out:
        out.write("\n".join(result) + "\n")


if __name__ == "__main__":
    main()
