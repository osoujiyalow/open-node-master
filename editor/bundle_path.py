"""Shared path for the versioned, offline ONM editor. Importing does not build it."""
from pathlib import Path

DEFAULT_HTML = Path(__file__).resolve().parents[1] / "target" / "ONM-Phase11HQ.html"
