def scale(x: float) -> tuple[float, float]:
    return x * 2.0, x + 1.0


def measure(x: float) -> float:
    倍率適用後, 基準値 = scale(x)
    return 倍率適用後 - 基準値
