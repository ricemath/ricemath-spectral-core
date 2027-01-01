"""Compile a disposable oracle from the exact locked libm source, offline."""
import json
from pathlib import Path
import subprocess


def main():
    """Keep private Rust helpers outside the library API."""
    root = Path(__file__).resolve().parent.parent
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--offline", "--locked", "--format-version", "1"], cwd=root))
    package = next(p for p in metadata["packages"] if p["name"] == "libm")
    source = Path(package["manifest_path"]).parent / "src/math"
    target = Path(metadata["target_directory"])
    work = target / "blood-reference"
    work.mkdir(parents=True, exist_ok=True)
    # Only the assertion-free plain algorithms are compiled. Index macros retain
    # checked Rust indexing. No source file in the locked crate is changed.
    header = '''extern crate libm;
macro_rules! i {
    ($a:expr, $i:expr) => { $a[$i] };
    ($a:expr, $i:expr, ==, $v:expr) => { $a[$i] == $v };
    ($a:expr, $i:expr, $op:tt, $v:expr) => { $a[$i] $op $v };
}
macro_rules! div { ($a:expr, $b:expr) => { $a / $b }; }
use libm::{floor, scalbn};
'''
    for name in ("k_cos", "k_cosf", "k_sin", "k_sinf", "rem_pio2_large", "rem_pio2", "rem_pio2f"):
        path = source / f"{name}.rs"
        header += f'#[path = {json.dumps(str(path))}] mod source_{name};\n'
        header += f'use source_{name}::{name};\n'
    harness = work / "reference.rs"
    harness.write_text(header + (root / "examples/blood_support/reduction.rs").read_text())
    libraries = sorted((target / "debug/deps").glob("liblibm-*.rlib"))
    if not libraries:
        raise RuntimeError("locked libm rlib is absent; build blood_table first")
    subprocess.run(["rustc", "--edition=2024", "-C", "opt-level=0", "--extern",
                    f"libm={libraries[0]}", str(harness), "-o", str(work / "reference")],
                   check=True, cwd=root)
    subprocess.run([str(work / "reference")], check=True, cwd=root)


if __name__ == "__main__":
    main()
