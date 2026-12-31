"""Check five reversible definition faults without reading or writing test logfiles.

Run from the repository root with python3 -I tools/sverif/defining_faults.py.
The generated report contains only outcomes from this run. Source is restored
in a finally block after every focused test. A compile error is not a catch.
"""

import hashlib
import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def run() -> subprocess.CompletedProcess[str]:
    """Run the focused verification tests and return their direct process output."""
    return subprocess.run(
        ["/usr/bin/env", "mw-test", "--full", "tests/sverif.rs"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=False,
        timeout=60,
    )


def main() -> None:
    """Record the actual catches and restore every changed source."""
    baseline = run()
    if baseline.returncode:
        raise SystemExit(baseline.stdout + baseline.stderr)
    records = []
    faults = (
        (
            "fourier",
            "fft",
            "let norm = if norm == Norm::Forward { Norm::Backward } else { Norm::Forward };",
            "normalization scale",
        ),
        (
            "fourier",
            "rfft",
            "let norm = if norm == Norm::Forward { Norm::Backward } else { Norm::Forward };",
            "normalization scale",
        ),
        (
            "cosine",
            "real_transform",
            "let norm = if norm == Norm::Forward { Norm::Backward } else { Norm::Forward };",
            "normalization scale",
        ),
        ("axes", "fftshift", "let axes = &axes[..0];", "identity in place of shift"),
        (
            "uncertainty",
            "polar",
            "let value = Complex::new(-value.re, value.im);",
            "real component sign",
        ),
    )
    for module, function, change, description in faults:
        path = ROOT / "src" / (module + ".rs")
        original = path.read_bytes()
        source = original.decode()
        start = source.index("pub fn " + function + "<")
        result = source.index(") -> Result", start)
        brace = source.index("{", result) + 1
        altered = source[:brace] + "\n    " + change + source[brace:]
        try:
            path.write_text(altered)
            outcome = run()
        finally:
            path.write_bytes(original)
        text = outcome.stdout + outcome.stderr
        failed = sorted(set(re.findall(r"test ([a-zA-Z0-9_:]+) \.\.\. FAILED", text)))
        if "failures:\n" in text:
            failure_list = text.rsplit("failures:\n", 1)[1].split("test result:", 1)[0]
            failed = sorted(
                set(
                    failed
                    + re.findall(r"^    ([a-zA-Z0-9_:]+)$", failure_list, re.MULTILINE)
                )
            )
        caught = (
            outcome.returncode != 0 and bool(failed) and "could not compile" not in text
        )
        records.append(
            {
                "function": function,
                "fault": description,
                "source_sha256": hashlib.sha256(original).hexdigest(),
                "outcome": "caught" if caught else "unproved",
                "failing_tests": failed,
            }
        )
        print(function + ": " + records[-1]["outcome"], flush=True)
        if not caught:
            print(text, flush=True)
    final = run()
    if final.returncode:
        raise SystemExit(final.stdout + final.stderr)
    report = {"baseline": "passed", "restored": "passed", "faults": records}
    destination = ROOT / "docs/sverif/defining-faults.json"
    destination.write_text(json.dumps(report, indent=2) + "\n")
    if any(record["outcome"] != "caught" for record in records):
        raise SystemExit(1)


def check() -> None:
    """Check generated catches against the exact current source files."""
    report = json.loads((ROOT / "docs/sverif/defining-faults.json").read_text())
    assert report["baseline"] == report["restored"] == "passed"
    modules = {
        "fft": "fourier",
        "rfft": "fourier",
        "real_transform": "cosine",
        "fftshift": "axes",
        "polar": "uncertainty",
    }
    records = report["faults"]
    assert len(records) == len(modules)
    assert {record["function"] for record in records} == set(modules)
    for record in records:
        source = ROOT / "src" / (modules[record["function"]] + ".rs")
        assert (
            record["source_sha256"] == hashlib.sha256(source.read_bytes()).hexdigest()
        )
        assert record["outcome"] == "caught"
        assert record["failing_tests"]
    print("definition faults: 5 caught, current source verified")


if __name__ == "__main__":
    if sys.argv[1:] == ["--check"]:
        check()
    else:
        main()
