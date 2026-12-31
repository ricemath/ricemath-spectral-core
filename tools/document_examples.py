"""Run the Rust and Python code blocks of the task guides, including result assertions."""

from __future__ import annotations

import asyncio
import os
import re
import sys
import tempfile
import textwrap
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def guide_blocks() -> dict[str, list[str]]:
    """Read linked task guides and require a complete example in each language."""
    folder = ROOT / "docs/guide"
    index = (folder / "index.md").read_text(encoding="utf-8")
    links = set(re.findall(r"\]\(([a-z-]+\.md)\)", index))
    assert "numbers-with-an-uncertainty.md" in links
    pages = links - {"numbers-with-an-uncertainty.md"}
    assert 4 <= len(pages) <= 8
    blocks: dict[str, list[str]] = {"rust": [], "python": []}
    for name in sorted(pages):
        text = (folder / name).read_text(encoding="utf-8")
        assert len(text.splitlines()) <= 70, name
        for heading in (
            "# ",
            "## Inputs",
            "## Errors and pitfalls",
            "## Related pages",
        ):
            assert heading in text, (name, heading)
        found = re.findall(r"```([^\n]*)\n(.*?)```", text, re.DOTALL)
        assert {language for language, _ in found} == set(blocks), name
        for language, code in found:
            assert "assert" in code, name
            if language == "rust":
                assert "fn main()" in code, name
            blocks[language].append(code)
    return blocks


async def run(*words: str, env: dict[str, str] | None = None) -> tuple[int, str]:
    """Run a local program without a shell and capture its diagnostic output."""
    pipe = asyncio.subprocess.PIPE
    child = await asyncio.create_subprocess_exec(
        *words,
        cwd=ROOT,
        env=env,
        stdout=pipe,
        stderr=pipe,
    )
    out, err = await asyncio.wait_for(child.communicate(), timeout=45)
    return child.returncode or 0, (out + err).decode()


def rust_source(blocks: list[str]) -> str:
    """Wrap each complete example in its own module and call its main function."""
    modules = []
    calls = []
    for number, code in enumerate(blocks):
        public_code = code.replace("fn main()", "pub fn main()", 1)
        modules.append(f"mod example_{number} {{\n{public_code}\n}}")
        calls.append(f"example_{number}::main()?;")
    return "\n".join(
        [
            *modules,
            "fn main() -> Result<(), ricemath_spectral_core::Error> {",
            *calls,
            "Ok(())",
            "}",
        ]
    )


async def rust_examples(folder: Path, source: str) -> tuple[int, str]:
    """Compile and run the exact page code through a temporary Cargo package."""
    (folder / "src/main.rs").write_text(source, encoding="utf-8")
    return await run(
        "cargo",
        "run",
        "--offline",
        "--quiet",
        "--manifest-path",
        str(folder / "Cargo.toml"),
        "--target-dir",
        str(ROOT / "target/guide-examples"),
    )


async def python_examples(folder: Path, source: str) -> tuple[int, str]:
    """Run page code against the repository Python binding and built C library."""
    path = folder / "example.py"
    path.write_text(source, encoding="utf-8")
    env = os.environ.copy()
    env["PYTHONPATH"] = str(ROOT / "python")
    libraries = list(
        (ROOT / "target/guide-examples/debug").glob("*spectral_core_capi.*")
    )
    library = next(p for p in libraries if p.suffix in {".so", ".dylib", ".dll"})
    env["PYRMATHSPECTRALCORE_LIB"] = str(library)
    return await run(sys.executable, str(path), env=env)


async def check_examples(*, self_test: bool) -> None:
    """Check all examples, then show that wrong Rust and Python results fail."""
    blocks = guide_blocks()
    target = str(ROOT / "target/guide-examples")
    status, output = await run(
        "cargo",
        "build",
        "--offline",
        "--quiet",
        "--target-dir",
        target,
        "-p",
        "ricemath-spectral-core-capi",
    )
    assert status == 0, output
    with tempfile.TemporaryDirectory(prefix="spectral-guide-") as temporary:
        folder = Path(temporary)
        (folder / "src").mkdir()
        manifest = (
            '[package]\nname = "guide-examples"\nversion = "0.0.0"\nedition = "2024"\n'
            f'[dependencies]\nricemath-spectral-core = {{ path = "{ROOT.as_posix()}" }}\n'
            "[patch.crates-io]\n"
            f'ricemath-core = {{ path = "{ROOT.as_posix()}/vendor/generated/num-core" }}\n'
        )
        (folder / "Cargo.toml").write_text(manifest, encoding="utf-8")
        rust = rust_source(blocks["rust"])
        python = "\n".join(
            f"def example_{number}():\n{textwrap.indent(code, '    ')}\n"
            f"example_{number}()\n"
            for number, code in enumerate(blocks["python"])
        )
        for result in (
            await rust_examples(folder, rust),
            await python_examples(folder, python),
        ):
            status, output = result
            assert status == 0, output
        if self_test:
            wrong_rust = rust.replace(
                "Complex::new(10.0, 0.0)", "Complex::new(11.0, 0.0)"
            )
            wrong_python = python.replace("abs(out[0] - 10.0)", "abs(out[0] - 11.0)")
            assert wrong_rust != rust
            assert wrong_python != python
            for result in (
                await rust_examples(folder, wrong_rust),
                await python_examples(folder, wrong_python),
            ):
                status, output = result
                assert status != 0, output
                assert "assertion" in output.lower(), output
    print(
        f"guide examples: {len(blocks['rust'])} Rust and "
        f"{len(blocks['python'])} Python blocks passed"
    )
    if self_test:
        print("guide examples: wrong Rust and Python results rejected")


if __name__ == "__main__":
    asyncio.run(check_examples(self_test="--self-test" in sys.argv))
