"""Compile a disposable oracle from the exact locked libm source, offline."""

import json
import shutil
import subprocess
from pathlib import Path


def main() -> None:
    """Keep private Rust helpers outside the library API."""
    root = Path(__file__).resolve().parent.parent
    cargo = shutil.which("cargo")
    if cargo is None:
        message = "MISSING TOOL: cargo"
        raise RuntimeError(message)
    metadata = json.loads(
        subprocess.check_output(
            args=[
                "/usr/bin/env",
                cargo,
                "metadata",
                "--offline",
                "--locked",
                "--format-version",
                "1",
            ],
            cwd=root,
        )
    )
    package = next(p for p in metadata["packages"] if p["name"] == "libm")
    source = Path(package["manifest_path"]).parent / "src/math"
    target = Path(metadata["target_directory"])
    work = target / "blood-reference"
    work.mkdir(parents=True, exist_ok=True)
    # Only the assertion-free plain algorithms are compiled. Index macros retain
    # checked Rust indexing. No source file in the locked crate is changed.
    header = """extern crate libm;
macro_rules! i {
    ($a:expr, $i:expr) => { $a[$i] };
    ($a:expr, $i:expr, ==, $v:expr) => { $a[$i] == $v };
    ($a:expr, $i:expr, $op:tt, $v:expr) => { $a[$i] $op $v };
}
macro_rules! div { ($a:expr, $b:expr) => { $a / $b }; }
use libm::{floor, scalbn};
"""
    for name in (
        "k_cos",
        "k_cosf",
        "k_sin",
        "k_sinf",
        "rem_pio2_large",
        "rem_pio2",
        "rem_pio2f",
    ):
        path = source / f"{name}.rs"
        header += f"#[path = {json.dumps(str(path))}] mod source_{name};\n"
        header += f"use source_{name}::{name};\n"
    harness = work / "reference.rs"
    harness.write_text(
        header + (root / "examples/blood_support/reduction.rs").read_text()
    )
    manifest = work / "Cargo.toml"
    manifest.write_text(
        '[package]\nname = "blood-math-reference"\nversion = "0.0.0"\nedition = "2024"\n'
        '[workspace]\n[[bin]]\nname = "reference"\npath = "reference.rs"\n'
        "[dependencies]\nlibm = { path = "
        + json.dumps(str(source.parent.parent))
        + " }\n"
    )
    # The executable and source paths come from the local locked Cargo metadata.
    subprocess.run(
        args=[
            "/usr/bin/env",
            cargo,
            "run",
            "--offline",
            "--quiet",
            "--manifest-path",
            str(manifest),
        ],
        check=True,
        cwd=root,
    )


if __name__ == "__main__":
    main()
