"""Optional integration tests. Requires numpy, npTDMS and a debug CLI build."""
import csv
import io
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

from onm_tdms import convert, encode, decode, timestamp, utc, TdmsFile

ROOT=Path(__file__).resolve().parents[1]
CLI=ROOT/"target/debug"/("onm-cli.exe" if os.name=="nt" else "onm-cli")
SAMPLE=ROOT/"examples/bridge/typed.csv"


class TdmsTests(unittest.TestCase):
    def setUp(self):
        d=tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.root=Path(d.name)

    def test_tdms_onm_tdms(self):
        folder=self.root
        convert(SAMPLE, folder/"a.tdms")
        convert(folder/"a.tdms",folder/"in.csv")
        for a,b in [("in.csv","edit.onm"),("edit.onm","out.csv")]:
            subprocess.run([CLI,"bridge","convert",a.split(".")[1],a,b.split(".")[1],b],
                           check=True,cwd=folder,capture_output=True)
        convert(folder/"out.csv",folder/"b.tdms")
        ch=TdmsFile.read(folder/"b.tdms")["実験A"]["電圧 V"]
        self.assertEqual(ch.dtype.name,"int16")
        self.assertEqual(ch[:].tolist(),[1,2])
        self.assertEqual(ch.properties["unit_string"],"mV")
        self.assertEqual(ch.time_track().tolist(),[0.0,0.5])
        self.assertEqual(str(ch.properties["wf_start_time"]),"2026-01-02T03:04:05.000000")

    def test_all_numeric_widths(self):
        for dtype, value in [("i8",-128), ("u8",255), ("i16",-32768), ("u16",65535),
                             ("i32",-2**31), ("u32",2**32-1), ("i64",-2**63), ("u64",2**64-1),
                             ("f32",1.25), ("f64",0.1)]:
            with self.subTest(dtype=dtype):
                data = SAMPLE.read_bytes().replace(b"i16",dtype.encode()).replace(b",1,mV",f",{value},mV".encode())
                work = self.root
                (work/"in.csv").write_bytes(decode(encode(data)))
                for a,b in [("in.csv","data.onm"),("data.onm","out.csv")]:
                    subprocess.run([CLI,"bridge","convert",a.split(".")[1],a,b.split(".")[1],b],
                                   check=True,cwd=work,capture_output=True)
                ch=TdmsFile.read(io.BytesIO(encode((work/"out.csv").read_bytes())))["実験A"]["電圧 V"]
                self.assertEqual(ch.dtype.kind + str(ch.dtype.itemsize*8),dtype)
                self.assertEqual(ch[:].tolist(),[value,2])
                for name in ["data.onm","out.csv"]:
                    (work/name).unlink()

    def test_time_precision(self):
        t=timestamp("2026-12-01T01:01:01.123456789Z")
        self.assertEqual(timestamp(utc(t)),t)

    def test_unsupported(self):
        for text in ["i128","string","f16"]:
            with self.assertRaises(ValueError):
                encode(SAMPLE.read_bytes().replace(b"i16",text.encode()))
        with self.assertRaises((OverflowError,ValueError)):
            encode(SAMPLE.read_bytes().replace(b",2,mV",b",65536,mV"))
        with self.assertRaises(ValueError):
            encode(SAMPLE.read_bytes()+b"\n")

    def test_integer_precision(self):
        source = self.root / "measurements.csv"
        dest = self.root / "out.tdms"
        header = "task,channel,index,time_ms,value,unit\n"
        for bad in ("9007199254740993", "-9007199254740993.0", "9.007199254740993e15"):
            for time, value in (("0", bad), (bad, "1")):
                with self.subTest(time=time, value=value):
                    source.write_text(header + f"0,x,0,{time},{value},V\n0,x,1,1,0,V\n")
                    with self.assertRaisesRegex(ValueError, "PRECISION"):
                        convert(source, dest)
                    self.assertFalse(dest.exists())
        big = 2**80
        raw = (header + f"0,x,0,0,{big},V\n0,x,1,1,0.25,V\n").encode()
        first = decode(encode(raw))
        self.assertIn(str(big).encode(), first)
        self.assertEqual(decode(encode(first)), first)

    def test_irregular(self):
        raw=b"task,channel,index,time_ms,value,unit\n0,x,0,0,1,V\n0,x,1,3,2,V\n0,x,2,7,3,V\n"
        with self.assertRaises(ValueError):
            encode(raw)

    def test_previous_recording(self):
        converted=decode(encode((ROOT/"examples/bridge/synchronized.csv").read_bytes()))
        rows=list(csv.DictReader(io.StringIO(converted.decode())))
        self.assertEqual(len(rows),600)
        self.assertEqual(float(rows[-1]["time_ms"]),2000.)

    def test_no_overwrite_or_missing_adapter_write(self):
        out=self.root/"out.tdms"
        run=subprocess.run([sys.executable,"-I","-S",ROOT/"tools/onm_tdms.py",SAMPLE,out],
                           capture_output=True)
        self.assertNotEqual(run.returncode,0)
        self.assertFalse(out.exists())
        out.write_bytes(b"keep")
        with self.assertRaises(FileExistsError):
            convert(SAMPLE,out)
        self.assertEqual(out.read_bytes(),b"keep")


if __name__=="__main__":
    unittest.main()
