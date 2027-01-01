//! The user pages: the check passes on the repository, fails for a page without the footer,
//! and the quick start of `README.md` gives the output that the page shows.

use std::fs;
use std::process::Command;

use ricemath_spectral_core::{Complex, Direction, Norm, dft_direct};

#[cfg(test)]
fn root() -> &'static str {
    env!("CARGO_MANIFEST_DIR")
}

#[test]
fn check_pages_passes_on_the_repository() {
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(root())
        .output()
        .expect("python3 starts");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn check_pages_fails_for_a_page_without_the_footer_and_names_it() {
    let dir = std::env::temp_dir().join(format!("user_pages_{}", std::process::id()));
    fs::create_dir_all(dir.join("tools")).expect("dir");
    fs::create_dir_all(dir.join("docs/pages")).expect("dir");
    let src = fs::read_to_string(format!("{}/tools/check_pages.py", root())).expect("script");
    fs::write(dir.join("tools/check_pages.py"), src).expect("write");
    fs::write(
        dir.join("README.md"),
        "# t\n\n**Languages:** x\n\n<!-- user-page -->\n",
    )
    .expect("write");
    let out = Command::new("python3")
        .args(["-I", "tools/check_pages.py"])
        .current_dir(&dir)
        .output()
        .expect("python3 starts");
    let _ = fs::remove_dir_all(&dir);
    assert!(!out.status.success());
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("README.md: missing: justanyone.com"), "{err}");
}

#[test]
fn readme_has_its_sections_and_no_work_text() {
    let text = fs::read_to_string(format!("{}/README.md", root())).expect("README");
    assert!(text.starts_with("# ricemath-spectral-core\n"));
    for part in [
        "\n## Install",
        "\n## Quick start",
        "\n## Functions",
        "\n## Release notes",
    ] {
        assert!(text.contains(part), "missing {part}");
    }
    assert!(!text.contains("PLAN.md") && !text.contains("## Status"));
}

#[test]
fn quick_start_prints_what_the_readme_shows() {
    let x = [Complex::new(1.0, 0.0), Complex::new(2.0, 0.0)];
    let mut out = [Complex::ZERO; 2];
    dft_direct(&x, Direction::Forward, Norm::Backward, &mut out).expect("transform");
    let shown: Vec<String> = out
        .iter()
        .map(|v| format!("{:.3} {:.3}", v.re, v.im))
        .collect();
    assert_eq!(shown, ["3.000 0.000", "-1.000 -0.000"]);
    let text = fs::read_to_string(format!("{}/README.md", root())).expect("README");
    assert!(text.contains("```text\n3.000 0.000\n-1.000 -0.000\n```"));
}

#[cfg(test)]
fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", root())).expect("file is readable")
}

#[test]
fn public_function_docs() {
    let src = read("src/trig.rs");
    for name in [
        "hartley",
        "inverse_hartley",
        "hartley_u",
        "mdct",
        "imdct",
        "walsh_hadamard",
        "inverse_walsh_hadamard",
    ] {
        let at = src
            .find(&format!("pub fn {name}<"))
            .expect("function is in the module");
        let doc: Vec<&str> = src[..at]
            .lines()
            .rev()
            .take_while(|l| l.starts_with("///"))
            .collect();
        let doc = doc.join("\n");
        for part in ["# Units", "# Float rule", "# Errors", "```"] {
            assert!(doc.contains(part), "{name} doc has no {part}");
        }
        assert!(
            doc.contains("unchanged"),
            "{name} doc does not say that out is unchanged"
        );
    }
    assert!(src.contains("# Uncertainty assumptions"));
    assert!(src.contains("independent"));
}

#[test]
fn scope_and_binding_docs() {
    let readme = read("README.md");
    let plan = read("PLAN.md");
    for name in [
        "hartley",
        "inverse_hartley",
        "hartley_u",
        "mdct",
        "imdct",
        "walsh_hadamard",
        "inverse_walsh_hadamard",
    ] {
        assert!(readme.contains(&format!("`{name}`")), "README lacks {name}");
        assert!(plan.contains(name), "PLAN lacks {name}");
    }
    for name in ["hfft", "ihfft", "fht", "ifht", "prev_fast_len"] {
        assert!(plan.contains(name), "PLAN scope inventory lacks {name}");
    }
    assert!(!plan.contains("Status: seeded"));
}

#[test]
fn document_wording() {
    for path in ["README.md", "PLAN.md"] {
        let text = read(path);
        assert!(!text.contains("public domain"), "{path} says public domain");
        assert!(!text.contains("TODO"), "{path} has a TODO");
    }
}

#[test]
fn binding_pages_cover_functions_and_error_maps() {
    let c = read("docs/c-api.md");
    let header = read("capi/include/ricemath_spectral_core.h");
    for name in header.split("rm_spectralcore_").skip(1) {
        let Some((name, _)) = name.split_once('(') else {
            continue;
        };
        if name.contains(char::is_whitespace) || name.ends_with("_f32") {
            continue;
        }
        assert!(c.contains(name), "C page lacks {name}");
    }
    let python = read("python/pyrmathspectralcore/__init__.py");
    let exports = python
        .split_once("__all__ = [")
        .unwrap()
        .1
        .split_once(']')
        .unwrap()
        .0;
    let page = read("python/README.md");
    for line in exports.lines() {
        let name = line.trim().trim_end_matches(',').trim_matches('"');
        if !name.is_empty() {
            assert!(page.contains(name), "Python page lacks {name}");
        }
    }
    let js = read("wasm/js/index.js");
    let exports = js
        .split_once("Object.freeze({")
        .unwrap()
        .1
        .split_once("});")
        .unwrap()
        .0;
    let page = read("wasm/js/README.md");
    for line in exports.lines().filter(|l| l.contains(':')) {
        let name = line
            .split_once(':')
            .unwrap()
            .1
            .trim()
            .trim_end_matches(',')
            .trim_matches('\'');
        assert!(page.contains(name), "wasm page lacks {name}");
    }
}

#[test]
fn go_binding_pages_cover_functions_and_error_maps() {
    let source = read("go/README.md");
    let detail = read("docs/go.md");
    for name in [
        "DftDirect",
        "Fft",
        "Rfft",
        "Irfft",
        "Fftn",
        "Rfftn",
        "Irfftn",
        "Hartley",
        "InverseHartley",
        "Mdct",
        "Imdct",
        "WalshHadamard",
        "InverseWalshHadamard",
        "RealTransform",
        "InverseRealTransform",
        "FftBatch",
        "TransformAxes",
        "Fftfreq",
        "Rfftfreq",
        "Fftshift",
        "Ifftshift",
        "NewPolar",
        "NextFastLen",
        "FftScratchLen",
        "RealScratchLen",
        "FftnScratchLen",
        "RfftnScratchLen",
        "IrfftnScratchLen",
        "TransformAxesScratchLen",
        "FftBatchScratchLen",
    ] {
        assert!(source.contains(name), "Go README lacks {name}");
        assert!(detail.contains(name), "Go detail lacks {name}");
    }
    for path in [
        "python/README.md",
        "wasm/js/README.md",
        "go/README.md",
        "docs/go.md",
    ] {
        let page = read(path);
        for kind in ["length", "overflow"] {
            assert!(
                page.to_lowercase().contains(kind),
                "{path} lacks {kind} error"
            );
        }
    }
}

#[test]
fn local_derivations_cover_unread_methods() {
    let text = read("docs/methods/derivations.md");
    for name in [
        "Radix",
        "Chirp",
        "Cosine",
        "Tensor",
        "Polar",
        "nobody read the paper here",
    ] {
        assert!(text.contains(name), "derivation lacks {name}");
    }
}

#[test]
fn document_corpus_has_no_machine_paths_or_branches() {
    let out = Command::new("node")
        .args(["tools/sverif/audit.mjs", "documents"])
        .current_dir(root())
        .output()
        .expect("node starts");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn verification_audits_reject_counterexamples() {
    let out = Command::new("node")
        .args(["--test", "tests/sverif/audits.mjs"])
        .current_dir(root())
        .output()
        .expect("node starts");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stdout)
    );
}
