//! The release workflows install each program they call and define each `LIB_` name they use.

use std::fs;

fn read_workflows() -> Vec<(String, String)> {
    let dir = format!("{}/.github/workflows", env!("CARGO_MANIFEST_DIR"));
    let mut out = Vec::new();
    if !std::path::Path::new(&dir).is_dir() {
        eprintln!("no .github/workflows folder here (unpacked crate); skipped");
        return out;
    }
    for entry in fs::read_dir(&dir).expect("workflow folder is readable") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let text = fs::read_to_string(&path).expect("workflow is readable");
            out.push((path.display().to_string(), text));
        }
    }
    out
}

/// Names that look like `LIB_NAME` in the text.
fn lib_names(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut names = Vec::new();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        let boundary = i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_');
        if boundary && &bytes[i..i + 4] == b"LIB_" {
            let mut j = i + 4;
            while j < bytes.len()
                && (bytes[j].is_ascii_uppercase() || bytes[j].is_ascii_digit() || bytes[j] == b'_')
            {
                j += 1;
            }
            names.push(text[i..j].to_string());
            i = j;
        } else {
            i += 1;
        }
    }
    names
}

/// Splits the text of the `jobs:` section into (job name, job text).
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
            continue;
        }
        if !in_jobs {
            continue;
        }
        if line.starts_with("  ") && !line.starts_with("   ") && line.trim_end().ends_with(':') {
            out.push((line.trim().trim_end_matches(':').to_string(), String::new()));
        } else if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

fn calls(job: &str, word: &str) -> bool {
    job.lines().any(|l| {
        let t = l.trim_start();
        !t.starts_with('#')
            && !t.starts_with("uses:")
            && !t.starts_with("- uses:")
            && !t.starts_with("name:")
            && t.split(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.'))
                .any(|w| w == word)
    })
}

/// Returns the problems of one workflow.
fn problems(file: &str, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for name in lib_names(text) {
        let defined = text
            .lines()
            .any(|l| l.trim_start().starts_with(&format!("{name}:")));
        if !defined {
            found.push(format!("{file}: {name} is used and not defined"));
        }
    }
    for (job, body) in jobs(text) {
        if calls(&body, "cpanm") {
            let first = body.find("cpanm ").unwrap_or(0);
            let install = body.find("install -y cpanminus");
            let env = body
                .find("PERL5LIB=")
                .filter(|_| body.contains("GITHUB_ENV"));
            if install.is_none_or(|p| p >= first) || env.is_none_or(|p| p >= first) {
                found.push(format!(
                    "{file}: job {job} calls cpanm without an earlier install and PERL5LIB"
                ));
            }
        }
        if calls(&body, "pytest") {
            let first = body.find("pytest").unwrap_or(0);
            let install = body.find("pip install pytest");
            if install.is_none_or(|p| p >= first) {
                found.push(format!(
                    "{file}: job {job} calls pytest without an earlier install"
                ));
            }
        }
        let java = ["javac", "java", "mvn", "jar"]
            .iter()
            .any(|w| calls(&body, w));
        if java && !body.contains("actions/setup-java@") {
            found.push(format!(
                "{file}: job {job} uses Java without the setup-java step"
            ));
        }
    }
    found
}

#[test]
fn every_workflow_installs_what_it_calls_and_defines_what_it_uses() {
    let mut all = Vec::new();
    for (file, text) in read_workflows() {
        all.extend(problems(&file, &text));
    }
    assert!(all.is_empty(), "{all:#?}");
}

#[test]
fn the_check_names_an_undefined_lib_name() {
    let text = "env:\n  LIB_A: x\njobs:\n  t:\n    steps:\n      - run: echo \"$LIB_A $LIB_B\"\n";
    let found = problems("w.yml", text);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].contains("LIB_B"));
}

#[test]
fn the_check_rejects_a_job_that_calls_cpanm_or_java_without_setup() {
    let text = "jobs:\n  t:\n    steps:\n      - run: cpanm Foo\n      - run: javac A.java\n";
    let found = problems("w.yml", text);
    assert_eq!(found.len(), 2, "{found:?}");
}

#[test]
fn cpan_and_maven_have_the_setup_steps() {
    let all = read_workflows();
    if all.is_empty() {
        return;
    }
    let cpan = &all
        .iter()
        .find(|(f, _)| f.ends_with("cpan.yml"))
        .expect("cpan")
        .1;
    assert!(cpan.contains("name: Install cpanm"));
    let maven = &all
        .iter()
        .find(|(f, _)| f.ends_with("maven.yml"))
        .expect("maven")
        .1;
    assert_eq!(
        maven
            .matches("actions/setup-java@b6effb05e454b25005698d916606bdc6ffcbf961 # v5")
            .count(),
        3
    );
    assert!(!maven.contains("JAVA_HOME_"));
}
