//! Behaviour of `tools/lint.sh` in a temporary git repository with a false linter on its own small PATH.
//! The whole file runs shell scripts and uses Unix file modes, so it is built on Unix only.

#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const UTILITIES: [&str; 11] = [
    "sh", "git", "sort", "grep", "cut", "mktemp", "cat", "touch", "rm", "dirname", "tee",
];

#[cfg(test)]
fn find_on_path(name: &str) -> Option<PathBuf> {
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(name))
        .find(|p| p.is_file())
}

#[cfg(test)]
fn run(dir: &Path, program: &str, args: &[&str]) {
    let status = Command::new(program)
        .args(args)
        .current_dir(dir)
        .status()
        .expect("program starts");
    assert!(status.success(), "{program} {args:?} failed");
}

#[cfg(test)]
fn git(dir: &Path, args: &[&str]) {
    let mut all = vec!["-c", "user.name=t", "-c", "user.email=t@example.invalid"];
    all.extend_from_slice(args);
    run(dir, "git", &all);
}

#[cfg(test)]
fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().expect("parent")).expect("folder");
    fs::write(path, text).expect("file");
}

#[cfg(test)]
struct Setup {
    root: PathBuf,
    repo: PathBuf,
    bin: PathBuf,
}

#[cfg(test)]
impl Setup {
    fn new(tag: &str, with_fortran_tool: bool) -> Option<Self> {
        let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("tools/lint.sh");
        if !source.parent().is_some_and(Path::is_dir) {
            println!("skipped: the folder tools/ is not here (unpacked crate file)");
            return None;
        }
        let script = fs::read_to_string(&source).expect("tools/lint.sh is readable");
        let root = std::env::temp_dir().join(format!("lint_script_{tag}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let bin = root.join("bin");
        fs::create_dir_all(&bin).expect("bin");
        for name in UTILITIES {
            let found = find_on_path(name).unwrap_or_else(|| panic!("{name} is needed"));
            symlink(found, bin.join(name)).expect("link");
        }
        if with_fortran_tool {
            let tool = bin.join("gfortran");
            fs::write(
                &tool,
                "#!/bin/sh\n[ ! -e \"$LINT_FAKE_FAIL\" ] || { echo 'finding' >&2; exit 1; }\n",
            )
            .expect("tool");
            fs::set_permissions(&tool, fs::Permissions::from_mode(0o755)).expect("mode");
        }
        let repo = root.join("repo");
        write(&repo.join("tools/lint.sh"), &script);
        write(
            &repo.join("fortran/src/a.f90"),
            "program a\nend program a\n",
        );
        write(&repo.join("go/a.go"), "package a\n");
        let bare = root.join("origin.git");
        run(&root, "git", &["init", "-q", "--bare", "origin.git"]);
        run(&repo, "git", &["init", "-q", "-b", "main"]);
        git(&repo, &["add", "-A"]);
        git(&repo, &["commit", "-q", "-m", "start"]);
        git(
            &repo,
            &["remote", "add", "origin", bare.to_str().expect("utf8")],
        );
        git(&repo, &["push", "-q", "origin", "main"]);
        git(&repo, &["fetch", "-q", "origin"]);
        Some(Self { root, repo, bin })
    }

    fn lint(&self, args: &[&str], fail: bool) -> (bool, String) {
        let fail_flag = self.root.join("fail");
        if fail {
            fs::write(&fail_flag, "").expect("flag");
        }
        let out: Output = Command::new(self.bin.join("sh"))
            .arg("tools/lint.sh")
            .args(args)
            .current_dir(&self.repo)
            .env_clear()
            .env("PATH", &self.bin)
            .env("HOME", &self.root)
            .env("LINT_FAKE_FAIL", &fail_flag)
            .output()
            .expect("script starts");
        let text = format!(
            "{}{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        (out.status.success(), text)
    }
}

#[cfg(test)]
impl Drop for Setup {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
#[cfg(test)]
fn clean_branch_names_no_language() {
    let Some(setup) = Setup::new("clean", true) else {
        return;
    };
    let (ok, text) = setup.lint(&[], false);
    assert!(ok, "{text}");
    assert!(!text.contains("lint:"), "{text}");
}

#[test]
#[cfg(test)]
fn a_change_in_one_language_lints_only_that_language() {
    let Some(setup) = Setup::new("one", true) else {
        return;
    };
    write(
        &setup.repo.join("fortran/src/new.f90"),
        "program b\nend program b\n",
    );
    let (ok, text) = setup.lint(&[], false);
    assert!(ok, "{text}");
    assert!(text.contains("lint: fortran is done"), "{text}");
    assert!(!text.contains("lint: go"), "{text}");
}

#[test]
#[cfg(test)]
fn a_finding_exits_1_and_names_the_language() {
    let Some(setup) = Setup::new("finding", true) else {
        return;
    };
    let (ok, text) = setup.lint(&["fortran"], true);
    assert!(!ok, "{text}");
    assert!(text.contains("lint: fortran has findings"), "{text}");
}

#[test]
#[cfg(test)]
fn a_missing_tool_fails() {
    let Some(setup) = Setup::new("missing", false) else {
        return;
    };
    let (ok, text) = setup.lint(&["fortran"], false);
    assert!(!ok, "{text}");
    assert!(
        text.contains("the tool gfortran is not installed"),
        "{text}"
    );
    assert!(text.contains("lint: fortran has findings"), "{text}");
}
