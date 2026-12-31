# Rule: an exact number stays exact. In the files of tools/exact_scope.txt a decimal literal
# must be an integer value or have a power of two as denominator, or carry a mark:
# `// cited: SRC` (or `// cited-begin: SRC` ... `// cited-end`) for a measured number,
# `// exact-ok: WHY` for a tolerance, `// exact-ok-begin: WHY` ... `// exact-ok-end` for a
# table of constants.
"""Check that decimal literals in the Rust files of the exact scope are exact or marked."""

import re
import sys
from fractions import Fraction
from pathlib import Path

SCOPE = "tools/exact_scope.txt"
IDENT = re.compile(r"[A-Za-z0-9_]")
DIGITS = re.compile(r"[0-9_]")
RAW_START = re.compile(r"(#*)\"")
MARKS = ("cited", "exact-ok")


class Lexer:
    """Blank strings and comments of Rust text; keep the `//` comment of each line."""

    def __init__(self, text: str) -> None:
        """Start at the first char with one empty line."""
        self.text = text
        self.i = 0
        self.depth = 0
        self.raw_end = ""
        self.in_str = False
        self.code = [""]
        self.comments = [""]

    def put(self, ch: str, *, keep: bool = False) -> None:
        """Add one char (blank unless keep) to the current line, or start a new line."""
        if ch == "\n":
            self.code.append("")
            self.comments.append("")
        else:
            self.code[-1] += ch if keep else " "

    def skip(self, length: int) -> None:
        """Blank length chars and move on."""
        for ch in self.text[self.i : self.i + length]:
            self.put(ch)
        self.i += length

    def run(self) -> None:
        """Lex the whole text."""
        while self.i < len(self.text):
            if self.depth:
                self.step_block()
            elif self.raw_end:
                self.step_raw()
            elif self.in_str:
                self.step_str()
            else:
                self.step_code()

    def step_block(self) -> None:
        """One step inside a (nested) block comment."""
        two = self.text[self.i : self.i + 2]
        if two == "/*":
            self.depth += 1
        elif two == "*/":
            self.depth -= 1
        self.skip(2 if two in ("/*", "*/") else 1)

    def step_raw(self) -> None:
        """One step inside a raw string."""
        if self.text.startswith(self.raw_end, self.i):
            self.skip(len(self.raw_end))
            self.raw_end = ""
        else:
            self.skip(1)

    def step_str(self) -> None:
        """One step inside a string."""
        ch = self.text[self.i]
        if ch == "\\":
            self.skip(2)
            return
        if ch == '"':
            self.in_str = False
        self.skip(1)

    def step_code(self) -> None:
        """One step in code."""
        text, i = self.text, self.i
        ch = text[i]
        raw = raw_open(text, i)
        if text.startswith("//", i):
            j = text.find("\n", i)
            j = len(text) if j < 0 else j
            self.comments[-1] = text[i + 2 : j]
            self.skip(j - i)
        elif text.startswith("/*", i):
            self.depth = 1
            self.skip(2)
        elif ch == '"':
            self.in_str = True
            self.skip(1)
        elif raw:
            self.raw_end = raw[1]
            self.skip(raw[0])
        elif ch == "'":
            self.skip(char_len(text, i))
        else:
            self.put(ch, keep=True)
            self.i += 1


def lex(text: str) -> tuple[list[str], list[str]]:
    """Return per line the code (strings and comments blanked) and the text of the `//` comment."""
    lexer = Lexer(text)
    lexer.run()
    return lexer.code, lexer.comments


def raw_open(text: str, i: int) -> tuple[int, str] | None:
    """Return the length of a raw string opener at i and its closer, or None."""
    if text[i] != "r":
        return None
    prev = text[i - 1] if i else ""
    before = text[i - 2] if i > 1 else ""
    if IDENT.match(prev) and not (prev == "b" and not IDENT.match(before)):
        return None
    m = RAW_START.match(text, i + 1)
    if not m:
        return None
    return 1 + m.end() - m.start(), '"' + m.group(1)


def char_len(text: str, i: int) -> int:
    """Return the length of a char literal at i, or 1 for a lifetime quote."""
    if text[i + 1 : i + 2] == "\\":
        j = text.find("'", i + 3)
        return 1 if j < 0 else j - i + 1
    if text[i + 2 : i + 3] == "'":
        return 3
    return 1


def scan_numbers(line: str) -> list[str]:
    """Return the decimal literals (as written) in one blanked code line."""
    found: list[str] = []
    i = 0
    n = len(line)
    while i < n:
        ch = line[i]
        if ch.isalpha() or ch == "_":
            while i < n and IDENT.match(line[i]):
                i += 1
        elif ch.isdigit():
            i = number_at(line, i, found)
        else:
            i += 1
    return found


def skip_run(line: str, i: int, pattern: re.Pattern[str]) -> int:
    """Return the index after the run of chars that match pattern."""
    while i < len(line) and pattern.match(line[i]):
        i += 1
    return i


def number_at(line: str, i: int, found: list[str]) -> int:
    """Read the number token at i; add it to found when decimal; return the next index."""
    n = len(line)
    if i and line[i - 1] == "." and not (i > 1 and line[i - 2] == "."):
        while i < n and line[i].isdigit():
            i += 1
        return i
    if line[i] == "0" and line[i + 1 : i + 2] in ("x", "o", "b"):
        return skip_run(line, i, IDENT)
    start = i
    i = skip_run(line, i, DIGITS)
    is_float = False
    if line[i : i + 1] == "." and not re.match(r"[.A-Za-z_]", line[i + 1 : i + 2]):
        is_float = True
        i = skip_run(line, i + 1, DIGITS)
    m = re.compile(r"[eE][+-]?_*\d[\d_]*").match(line, i)
    if m:
        is_float = True
        i = m.end()
    m = re.compile(r"[A-Za-z_][A-Za-z0-9_]*").match(line, i)
    suffix = ""
    if m:
        suffix = m.group(0)
        i = m.end()
    if is_float or suffix.lstrip("_") in ("f32", "f64"):
        found.append(line[start:i])
    return i


def literal_value(token: str) -> Fraction:
    """Return the exact decimal value of a literal token."""
    body = re.sub(r"_?f(32|64)$", "", token).replace("_", "")
    return Fraction(body)


def is_dyadic(value: Fraction) -> bool:
    """Tell whether the denominator is a power of two."""
    d = value.denominator
    return d & (d - 1) == 0


def mark_of(comment: str) -> tuple[str, str] | None:
    """Return (mark, text) when the comment starts with a mark, else None."""
    names = "cited-begin|cited-end|exact-ok-begin|exact-ok-end|cited|exact-ok"
    m = re.match(rf"\s*({names})\b(:?)(.*)$", comment)
    if not m:
        return None
    return m.group(1), m.group(3).strip() if m.group(2) else ""


def check_text(name: str, text: str) -> list[str]:
    """Return the error messages for the code of one file text."""
    lines = text.split("\n")
    for k, raw in enumerate(lines):
        if raw.strip() == "#[cfg(test)]":
            lines = lines[:k]
            break
    code, comments = lex("\n".join(lines))
    errors: list[str] = []
    active = ""
    for k, (line, comment) in enumerate(zip(code, comments, strict=False), start=1):
        mark = mark_of(comment)
        covered = bool(active)
        if mark:
            active, cover, err = apply_mark(mark, active)
            covered = covered or cover
            if err:
                errors.append(f"{name}:{k}: {err}")
        if not covered:
            errors += bad_literals(name, k, line)
    if active:
        errors.append(f"{name}: {active}-begin has no {active}-end")
    return errors


def apply_mark(mark: tuple[str, str], active: str) -> tuple[str, bool, str]:
    """Apply one mark; return the open range, whether it covers its line, an error text or empty."""
    kind, why = mark
    if kind.endswith("-end"):
        return "", False, ""
    if not why:
        return active, False, f"mark {kind} has no text"
    if kind.endswith("-begin"):
        return kind[:-6], True, ""
    return active, True, ""


def bad_literals(name: str, k: int, line: str) -> list[str]:
    """Return the error messages for the literals of one line."""
    return [
        f"{name}:{k}: literal {tok} is not exact; use a fraction or mark"
        for tok in scan_numbers(line)
        if not is_dyadic(literal_value(tok))
    ]


PASS_CASES = [
    "let a = 1.0 / 3.0;",
    "let a = 0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1;",
    "let a = 0.1; // cited: Smith 1990",
    "// cited-begin: Smith 1990\nlet a = 0.1;\nlet b = 0.2;\n// cited-end",
    "let a = 1e-18; // exact-ok: stop limit",
    "// exact-ok-begin: formula 4/405\nconst A: f64 = 0.3;\n// exact-ok-end",
    "let a = [7, 0xFF, 0b1, 0o7, 1_000];",
    "let a = pair.0 + pair.1.0; let r = 1..2; let m = 1.max(2); let u = 3u8;",
    'let s = "0.1"; // 0.1\n/* a /* 0.1 */ 0.2 */ let r = r#"0.3"#;',
    "let a = 3f64 + 2_f32 + 1_000.5;",
    "fn f() {}\n#[cfg(test)]\nlet a = 0.3;",
    "fn f<'a>(x: &'a f64) {}",
    "let c = '0'; let d = '\\''; let e = 0.5;",
]
FAIL_CASES = [
    "let a = 0.3333333333333333;",
    "let a = 0.1_f64;",
    "let a = 0.1f32;",
    "let a = 1e-7;",
    "let a = 2.5e-3;",
    "let a = 3.1_41;",
    "let a = 1_000.1;",
    "let a = 1.1e0;",
    "let a = 0.1; // cited:",
    "let a = 0.1; // exact-ok:",
    "// cited-begin:\nlet a = 0.1;\n// cited-end",
    "// cited-end\nlet a = 0.1;",
    "let a = 0.1; // note: cited: x",
    "// cited-begin: x\n// cited-end\nlet a = 0.1;",
]


def self_test() -> int:
    """Run the in-memory cases; return the exit code."""
    bad = [f"should pass: {c!r}" for c in PASS_CASES if check_text("t.rs", c)]
    bad += [f"should fail: {c!r}" for c in FAIL_CASES if not check_text("t.rs", c)]
    msg = check_text("t.rs", "\n\nlet a = 0.3333333333333333;")
    if msg != ["t.rs:3: literal 0.3333333333333333 is not exact; use a fraction or mark"]:
        bad.append(f"message form: {msg}")
    for line in bad:
        print(line)
    if bad:
        return 1
    print("check_exact_numbers self-test: ok")
    return 0


def check_scope() -> int:
    """Check each file of the scope; return the exit code."""
    errors: list[str] = []
    for path in Path(SCOPE).read_text(encoding="utf-8").splitlines():
        if not path.strip():
            continue
        if not Path(path).is_file():
            print(f"{SCOPE}: {path} is not a file")
            return 1
        errors += check_text(path, Path(path).read_text(encoding="utf-8"))
    for line in errors:
        print(line)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(self_test() if "--self-test" in sys.argv[1:] else check_scope())
