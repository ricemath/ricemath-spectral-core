"""Check the form of each user page (a page with the user-page mark)."""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
MARK = "<!-- user-page -->"
NEEDED = (
    "README.md",
    "docs/pages/functions.md",
    "docs/pages/examples.md",
    "docs/pages/under-construction.md",
)
FOLDERS = {
    "capi": ("docs/c-api.md",),
    "wasm": ("wasm/js/README.md",),
    "python": ("python/README.md",),
    "go": ("go/README.md",),
    "ada": ("ada/README.md", "docs/ada.md"),
    "r": ("r/README.md",),
    "java": ("java/README.md",),
    "csharp": ("csharp/README.md",),
    "fortran": ("fortran/README.md",),
    "cobol": ("cobol/README.md",),
    "perl": ("perl/README.md", "docs/perl.md"),
    "matlab": ("matlab/README.md", "docs/matlab.md"),
    "excel": ("excel/README.md", "docs/excel.md"),
    "excel-xll": ("excel-xll/README.md", "docs/excel-xll.md"),
    "kotlin": ("kotlin/README.md",),
    "php": ("php/README.md",),
    "swift": ("swift/README.md",),
    "vb": ("vb/README.md",),
    "blood": ("blood/README.md",),
}
PREP = "<!-- package: in preparation -->"
PREP_PAGES = ("kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md")
FULL = ("\n## Functions", "\n## Example")
PARTS = ("**Languages:**", "justanyone.com", "LICENSE-MIT", "LICENSE-APACHE")
BANNED = re.compile(r"factory-progress|\bdev-0\d\d\b|PLAN\.md|/home/")
REGISTRY_ABSENCE = re.compile(
    r"(?:\b(?:not\s+(?:yet\s+)?(?:on|in)|not\s+published(?:\s+yet)?|until\s+then|when\s+the\s+package\s+is\s+on|not\s+yet\s+available\s+from|does\s+not\s+have\s+this\s+version)\b.{0,160}\b(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b|\b(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b.{0,160}\bnot\s+(?:yet\s+)?(?:on|in|published)\b)",
    re.IGNORECASE | re.DOTALL,
)


def faults(label: str, text: str) -> list[str]:
    """Return the faults of one page."""
    out = [f"{label}: missing: {part}" for part in (MARK, *PARTS) if part not in text]
    out += [f"{label}: not for a user page: {m}" for m in sorted(set(BANNED.findall(text)))]
    out += [
        f"{label}: registry availability must not be stated: {m}"
        for m in REGISTRY_ABSENCE.findall(text)
    ]
    if not label.startswith("docs/pages/") and "\n## Release notes" not in text:
        out.append(f"{label}: missing: ## Release notes")
    if label in PREP_PAGES and PREP not in text:
        out += [f"{label}: missing: {part.strip()}" for part in FULL if part not in text]
    return out


def self_test() -> None:
    """Check the rule for a package that is in preparation."""
    base = "\n".join((MARK, *PARTS, "## Release notes")).replace("\n## R", "\n\n## R")
    page = "kotlin/README.md"
    assert not faults(page, base + "\n" + PREP), "prep page must pass"
    assert faults(page, base), "page with no mark and no functions must fail"
    assert not faults(page, base + "\n## Functions\n## Example\n"), "full page must pass"
    registry_page = base + "\nThe package is not on NuGet yet.\n"
    assert any(
        "not on NuGet" in fault for fault in faults("test.md", registry_page)
    ), "registry absence must fail"
    for wording in (
        "The package is not on NuGet yet.",
        "The package is not on npm.",
        "The package is not published yet on CPAN.",
        "The registry does not have this version of the Maven Central package.",
        "The package is not yet available from PyPI.",
        "The crate is not in crates.io yet.",
    ):
        assert faults("test.md", base + "\n" + wording), f"registry absence must fail: {wording}"
    print("check_pages self-test: ok")


def main() -> None:
    """Check the needed pages and the page of each language folder."""
    pages = list(NEEDED)
    out = []
    for folder, names in FOLDERS.items():
        if (ROOT / folder).is_dir():
            here = [name for name in names if (ROOT / name).is_file()]
            pages += here[:1]
            if not here:
                out.append(f"{names[0]}: missing: the page of {folder}/")
    for name in pages:
        path = ROOT / name
        if path.is_file():
            out += faults(name, path.read_text(encoding="utf-8"))
        else:
            out.append(f"{name}: missing")
    if out:
        sys.exit("\n".join(out))
    print(f"user pages: ok, {len(pages)} pages")


if "--self-test" in sys.argv:
    self_test()
else:
    main()
