"""Optional TDMS waveform adapter. Read and validate before creating output."""
import argparse
import csv
from datetime import datetime, timedelta
from decimal import Decimal
from fractions import Fraction
import io
import math
from pathlib import Path
import re
import sys

try:
    import numpy as np
    from nptdms import ChannelObject, TdmsFile, TdmsWriter
    from nptdms.timestamp import TdmsTimestamp
except ImportError:
    raise SystemExit("TDMS アダプター未導入 / Install npTDMS==1.14.0 and numpy")

HEADER = "task,channel,index,time_ms,value,unit,dtype,start_utc".split(",")
TYPES = {"i8":"int8", "u8":"uint8", "i64":"int64", "u64":"uint64", "f32":"float32", "i16":"int16", "i32":"int32", "u16":"uint16", "u32":"uint32", "f64":"float64"}
LIMIT = 8 * 1024 * 1024
EPOCH = datetime(1904, 1, 1)


def timestamp(text):
    match = re.fullmatch(r"(\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d)(?:\.(\d{1,64}))?Z", text)
    if not match:
        raise ValueError("start_utc must be ISO 8601 UTC ending in Z")
    delta = datetime.fromisoformat(match[1]) - EPOCH
    ticks = round(Fraction("0." + (match[2] or "0")) * 2**64)
    if ticks >= 2**64:
        raise ValueError("timestamp precision")
    return TdmsTimestamp(delta.days * 86400 + delta.seconds, ticks)


def utc(t):
    dt = EPOCH + timedelta(seconds=int(t.seconds))
    digits = str(int(t.second_fractions) * 5**64).zfill(64).rstrip("0").ljust(6, "0")
    return dt.isoformat() + "." + digits + "Z"


def check_labels(group, name, unit):
    if not group.strip() or not name.strip():
        raise ValueError("empty group/channel")
    for field in (group, name, unit):
        if (len(field.encode()) > 256 or field.lstrip().startswith(("=", "+", "-", "@"))
                or any(ord(c) < 32 or 127 <= ord(c) <= 159 for c in field)):
            raise ValueError("unsupported label")


def precise_float(text, number, field):
    """Never silently round an integral decimal to a different f64 integer."""
    value = float(text)
    if not math.isfinite(value):
        raise ValueError(f"non-finite record {number}")
    decimal = Decimal(text)
    if decimal == decimal.to_integral_value() and decimal != Decimal.from_float(value):
        raise ValueError(f"PRECISION: record {number} {field} / 整数の精度を保持できません")
    return value


def number_text(value):
    # A shortest decimal representation can itself denote a different integer.
    if isinstance(value, float) and value.is_integer():
        return format(value, ".0f")
    return str(value)


def decode(data):
    text = io.StringIO(newline="")
    writer = csv.writer(text)
    writer.writerow(HEADER)
    total = count = 0
    with TdmsFile.open(io.BytesIO(data), raw_timestamps=True) as file:
        if file.file_status.incomplete_final_segment:
            raise ValueError("incomplete TDMS segment")
        for group in file.groups():
            for ch in group.channels():
                total += len(ch)
                count += 1
                if not len(ch) or total > 100000 or count > 64:
                    raise ValueError("empty or oversized data")
                props = ch.properties
                if "NI_Scale[0]_Scale_Type" in props or "NI_Number_Of_Scales" in props:
                    raise ValueError("scaled TDMS is unsupported")
                dtype = next((k for k, v in TYPES.items() if v == ch.dtype.name), None)
                if not dtype:
                    raise ValueError(f"unsupported dtype {ch.dtype}")
                unit = props.get("unit_string", "")
                check_labels(group.name, ch.name, unit)
                start = utc(props["wf_start_time"]) if "wf_start_time" in props else ""
                step = float(props["wf_increment"]) * 1000
                origin = float(props.get("wf_start_offset", 0)) * 1000
                if not math.isfinite(step) or step <= 0:
                    raise ValueError("invalid wf_increment")
                prev = -math.inf
                for i, value in enumerate(ch[:]):
                    t = origin + i * step
                    if not math.isfinite(t) or t <= prev or not math.isfinite(value):
                        raise ValueError("invalid value or time")
                    prev = t
                    writer.writerow([group.name, ch.name, i, number_text(t),
                                     number_text(value.item()), unit, dtype, start])
                other = sorted(set(props) - {"unit_string", "wf_start_time", "wf_increment", "wf_start_offset"})
                if other:
                    print("Skipped channel properties", repr(other), file=sys.stderr)
    if not total:
        raise ValueError("no waveforms")
    return text.getvalue().encode("utf-8")


def encode(data):
    rows = csv.reader(io.StringIO(data.decode("utf-8-sig"), newline=""), strict=True)
    header = next(rows, None)
    if header not in (HEADER, HEADER[:6]):
        raise ValueError("expected ONM long CSV")
    groups = {}
    for number, row in enumerate(rows, 2):
        if number > 100001 or len(row) != len(header):
            raise ValueError(f"record {number}")
        if len(header) == 6:
            row.extend(["f64", ""])
        group, name, index, t, value, unit, dtype, start = row
        check_labels(group, name, unit)
        if dtype not in TYPES:
            raise ValueError(f"unsupported dtype {dtype}")
        meta = unit, dtype, start
        first, times, values = groups.setdefault((group, name), (meta, [], []))
        if len(groups) > 64 or first != meta or int(index) != len(values):
            raise ValueError(f"inconsistent record {number}")
        point = precise_float(value, number, "value") if dtype == "f64" else value
        if dtype == "f32":
            with np.errstate(over="ignore"):
                point = np.float32(value)
            if not np.isfinite(point):
                raise ValueError(f"non-finite f32 at record {number}")
        elif dtype != "f64":
            point = int(value)
            bounds = np.iinfo(TYPES[dtype])
            if not bounds.min <= point <= bounds.max:
                raise ValueError(f"out of range for {dtype} at record {number}")
        times.append(precise_float(t, number, "time_ms"))
        values.append(point)
    if not groups:
        raise ValueError("no samples")
    objects = []
    for (group, name), ((unit, dtype, start), times, values) in groups.items():
        if len(times) < 2:
            raise ValueError("need two samples for waveform timing")
        step = times[1] - times[0]
        if (not math.isfinite(step) or step / 1000 <= 0 or
                any(not math.isclose(b-a, step, rel_tol=1e-9) for a, b in zip(times, times[1:]))):
            raise ValueError("irregular time axis")
        props = {"wf_increment":step/1000, "wf_start_offset":times[0]/1000, "unit_string":unit}
        if start:
            props["wf_start_time"] = timestamp(start)
        arr = np.array(values, dtype=TYPES[dtype])
        objects.append(ChannelObject(group, name, arr, properties=props))
    output = io.BytesIO()
    with TdmsWriter(output) as writer:
        writer.write_segment(objects)
    return output.getvalue()


def convert(source, dest):
    operation = {(".csv", ".tdms"): encode, (".tdms", ".csv"): decode}.get(
        (source.suffix.lower(), dest.suffix.lower()))
    if not operation:
        raise ValueError("expected .csv to .tdms or .tdms to .csv")
    with source.open("rb") as file:
        data = file.read(LIMIT + 1)
    if len(data) > LIMIT:
        raise ValueError("input > 8 MiB")
    result = operation(data)
    if len(result) > LIMIT:
        raise ValueError("output > 8 MiB")
    with dest.open("xb") as file:
        file.write(result)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("dest", type=Path)
    args = parser.parse_args()
    try:
        convert(args.source, args.dest)
    except Exception as exc:
        parser.exit(2, f"変換失敗 / Conversion failed: {exc}\n")
