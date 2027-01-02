# Blood: mandatory step. The compiler must be on PATH; a missing compiler stops the gate.
printf '\n== %s\n' "Blood package: check, test, lint, build and bit-for-bit replay"
if ! command -v blood >/dev/null 2>&1; then echo "MISSING TOOL: blood" >&2; exit 1; fi

python3 -I tools/check_blood_page.py --self-test
python3 -I tools/check_blood_page.py names

# Rules for the sources (manifest, version, capabilities, forbidden words).
python3 -I - <<'PY'
import re, sys
from pathlib import Path

root = Path("blood")
bad = []
def code(text):
    return "\n".join(re.sub(r"//.*", "", l) for l in text.splitlines())
ws = (root / "workspace.blood").read_text()
if ws.strip() != 'Workspace { members: ["spectral_core", "check", "example", "bench"], toolchain: "0.0.25" }':
    bad.append("blood/workspace.blood: workspace or compiler pin differs")
lib = (root / "spectral_core/package.blood").read_text()
cargo = re.search(r'(?m)^version\s*=\s*"([^"]+)"', Path("Cargo.toml").read_text())[1]
if lib.strip() != 'Package { name: "ricemath_spectral_core", version: "%s", caps: [] }' % cargo:
    bad.append("blood/spectral_core/package.blood: package line differs (version, caps or deps)")
if re.search(r"\b(deps|test_deps)\b", lib):
    bad.append("blood/spectral_core/package.blood: deps or test_deps")
bench_pkg = (root / "bench/package.blood").read_text()
if re.sub(r"\s+", " ", bench_pkg.strip()) != 'Package { name: "bench" deps: [Dep { name: "ricemath_spectral_core" }] caps: [] }':
    bad.append("blood/bench/package.blood: manifest differs (name, deps or caps)")
for p in root.rglob("package.blood"):
    if re.search(r"\b(ffi|link|link_libs|libs)\b", code(p.read_text())):
        bad.append(f"{p}: ffi entry")
banned = "exp exp2 expm1 ln log1p log2 log10 pow sin cos sin_cos tan asin acos atan atan2 sinh cosh tanh cbrt hypot erf erfc".split()
call = re.compile(r"(?<![\w])(?:std\.\w+\.)?(" + "|".join(banned) + r")\s*\(")
for p in root.rglob("*.blood"):
    t = code(p.read_text())
    if re.search(r"\bextern\b", t):
        bad.append(f"{p}: extern")
    if p.parent.name == "spectral_core" and p.name != "package.blood":
        if "_tests" not in p.name and "std.sys." in t:
            bad.append(f"{p}: std.sys. access")
        m = re.search(r"\bstd\.(?:math|f64|f32|float)\.(" + "|".join(banned) + r")\b", t)
        if m:
            bad.append(f"{p}: standard math function {m[1]}")
# The private ports retain their source notice and expose no library helper.
for name in ("k_cos", "k_cosf", "k_sin", "k_sinf", "rem_pio2_large", "rem_pio2", "rem_pio2f", "atan", "atanf", "atan2", "atan2f", "exp", "expf", "hypot", "hypotf", "log", "logf", "cos", "cosf", "sincos", "sincosf"):
    p = root / "spectral_core" / f"math_{name}.blood"
    text = p.read_text()
    omitted = text.startswith(f"// Not ported: {name}:")
    if omitted:
        if name not in ("atan2", "atan2f") or not all(k in text.splitlines()[0] for k in ("y=0x", "x=0x", "libm=0x", "Blood=0x")):
            bad.append(f"{p}: omission evidence is incomplete")
        if re.search(r"\bfn\b", code(text)):
            bad.append(f"{p}: omitted helper is still implemented")
    if not omitted and not re.search(r"\bpriv fn " + name + r"\(", text):
        bad.append(f"{p}: private helper is absent")
    if omitted:
        uses = re.compile(r"\b" + name + r"\s*\(")
        for other in root.rglob("*.blood"):
            if uses.search(code(other.read_text())):
                bad.append(f"{other}: uses omitted helper {name}")
    if re.search(r"\bpub\b", code(text)):
        bad.append(f"{p}: exported math item")
    head = text.split("namespace", 1)[0]
    if name not in ("hypot", "hypotf") and ("Sun Microsystems, Inc." not in head or "is preserved." not in head):
        bad.append(f"{p}: source notice is absent")
if "libm 0.2.16" not in Path("PROVENANCE.d/blood-reduction.libm.md").read_text():
    bad.append("Blood reduction provenance is absent")
if "---- libm 0.2.16 (MIT) ----" not in Path("NOTICE").read_text():
    bad.append("libm licence text is absent from NOTICE")
if bad:
    print("\n".join(bad), file=sys.stderr)
    sys.exit(1)
PY

count=$(python3 -I -c 'from pathlib import Path; print(sum(line.lstrip().startswith("test \"" ) for p in Path("blood").glob("*/*.blood") for line in p.read_text().splitlines()))')
[ "$count" -gt 0 ] || { echo "Blood: no tests counted" >&2; exit 1; }

python3 -I -c 'import shutil; shutil.rmtree("target/blood", ignore_errors=True)'
mkdir -p target/blood
cargo run --offline --locked --quiet --example blood_table > target/blood/table.tsv
cargo run --offline --locked --quiet --example blood_table > target/blood/table-again.tsv
cmp target/blood/table.tsv target/blood/table-again.tsv
mkdir -p target/blood/work
(cd blood && tar --exclude=.blood -cf - .) | (cd target/blood/work && tar -xf -)
python3 -I tools/blood_stage.py target/blood/work target/blood/table.tsv
blood_run() { (cd target/blood/work && ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 blood "$@"); }
blood_run check
blood_run check bench
blood_run test > target/blood/test.out 2>&1 || { cat target/blood/test.out >&2; exit 1; }
cat target/blood/test.out
if grep -Eq 'cached=[1-9]' target/blood/test.out; then echo "Blood: cached-only test run" >&2; exit 1; fi
want="picked=$count executed=$count passed=$count failed=0 skipped=0 refused=0"
grep -Fq "$want" target/blood/test.out || { echo "Blood: test summary differs from: $want" >&2; exit 1; }
blood_run lint
blood_run build example.main -o "$PWD/target/blood/example"
(ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 "$PWD/target/blood/example") > target/blood/example.out
python3 -I tools/check_blood_page.py page target/blood/example.out
blood_run build check.main -o "$PWD/target/blood/check"
replay() { (ulimit -v 8388608 && BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1 nice -n 10 "$PWD/target/blood/check" "$1"); }
replay target/blood/table.tsv > target/blood/replay.out
cat target/blood/replay.out
grep -Eq '^compared [1-9][0-9]* lines$' target/blood/replay.out || { echo "Blood: no replay count" >&2; exit 1; }

# Disposable damaged tables: each replay must fail with the named line.
n=$(wc -l < target/blood/table.tsv)
sed '2d' target/blood/table.tsv > target/blood/damaged-removed.tsv
{ head -n 2 target/blood/table.tsv; sed -n '2p' target/blood/table.tsv; tail -n +3 target/blood/table.tsv; } > target/blood/damaged-repeated.tsv
python3 -I - <<'PY'
lines = open("target/blood/table.tsv").read().split("\n")
f = lines[1].split("\t")
last = f[-1]
f[-1] = last[:-1] + ("1" if last[-1] == "0" else "0")
lines[1] = "\t".join(f)
open("target/blood/damaged-bit.tsv", "w").write("\n".join(lines))
PY
for d in removed repeated bit; do
  if replay "target/blood/damaged-$d.tsv" > "target/blood/damaged-$d.out" 2>&1; then
    echo "Blood: damaged table ($d) was accepted" >&2; exit 1
  fi
  grep -q '^ERROR: the Blood functions and the table' "target/blood/damaged-$d.out" || { echo "Blood: damaged table ($d) has no diagnostic" >&2; exit 1; }
done
echo "Blood: gate step done ($n table lines)"
