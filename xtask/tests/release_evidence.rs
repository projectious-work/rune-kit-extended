//! `scripts/release-evidence.py` (`release-evidence@v1`): what it accepts and what it refuses. The
//! bill of materials itself needs cargo-cyclonedx, so its test runs only with `--ignored`.

#![expect(clippy::unwrap_used, reason = "a test stops when its setup fails")]

mod support;

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use support::{copy_path, repo_root};

const SCRIPT: &str = "scripts/release-evidence.py";

/// Runs the script of `root`; whether it passed, and all it said.
fn evidence(root: &Path, args: &[&str]) -> (bool, String) {
    let Output {
        status,
        stdout,
        stderr,
    } = Command::new("python3")
        .arg(root.join(SCRIPT))
        .args(args)
        .output()
        .unwrap();
    let said = [stdout, stderr].concat();
    (status.success(), String::from_utf8(said).unwrap())
}

/// A repository with one contract of two requirements.
fn small(name: &str, journeys: &str, test: &str) -> (bool, String) {
    let root = repo_root().join("target/acceptance-tmp").join(name);
    let _ = fs::remove_dir_all(&root);
    let contract = root.join("docs/specs/thing/v1");
    fs::create_dir_all(&contract).unwrap();
    fs::create_dir_all(root.join("scripts")).unwrap();
    fs::create_dir_all(root.join("tests")).unwrap();
    copy_path(&repo_root().join(SCRIPT), &root.join(SCRIPT));
    let item = "      - id: F-01\n        title: Thing\n        specs: [thing@v1]\n";
    fs::write(root.join("roadmap.yaml"), item).unwrap();
    let needed = "- **THI-001** One.\n- **THI-002** Two.\n";
    fs::write(contract.join("requirements.md"), needed).unwrap();
    fs::write(contract.join("journeys.md"), journeys).unwrap();
    fs::write(root.join("tests/thing.rs"), test).unwrap();
    evidence(&root, &["trace"])
}

#[test]
fn rle001_every_requirement_of_the_roadmap_has_a_proof() {
    let (passed, said) = evidence(&repo_root(), &["trace"]);
    assert!(passed, "{said}");
}

#[test]
fn rle002_a_requirement_without_a_proof_is_named() {
    let (passed, said) = small("evidence-missing", "| `THI-001` | test | J1 |", "");
    assert!(
        !passed && said.contains("thing@v1: THI-002 has no proof"),
        "{said}"
    );
    assert!(!said.contains("THI-001 has no proof"), "{said}");
}

#[test]
fn rle002_a_proof_that_is_gone_is_named() {
    let proof = "| `THI-001` to `THI-002` | test | `tests/gone.rs` |";
    let (passed, said) = small("evidence-gone", proof, "");
    assert!(
        !passed && said.contains("tests/gone.rs does not exist"),
        "{said}"
    );
}

#[test]
fn rle001_a_test_or_the_contract_can_name_a_requirement() {
    let (passed, said) = small(
        "evidence-both",
        "| `THI-001` | test | J1 |",
        "fn thi_002_two() {}",
    );
    assert!(passed, "{said}");
    assert!(
        said.contains("| F-01 Thing | `thing@v1` | 2 | 1 | 1 |"),
        "{said}"
    );
}

#[test]
fn rle013_a_state_that_is_no_release_is_refused_with_its_reasons() {
    let (passed, said) = evidence(&repo_root(), &["bundle", "v99.0.0"]);
    assert!(!passed, "{said}");
    for reason in [
        "Cargo.toml has the version",
        "compatibility.toml has the version",
        "results of platforms are of",
    ] {
        assert!(said.contains(reason), "{reason}: {said}");
    }
    let (passed, said) = evidence(&repo_root(), &["bundle", "1.0"]);
    assert!(!passed && said.contains("is no version"), "{said}");
}

#[test]
#[ignore = "needs cargo-cyclonedx"]
fn rle010_to_rle014_two_runs_give_the_same_files() {
    let base = repo_root().join("target/acceptance-tmp/evidence-bundle");
    let _ = fs::remove_dir_all(&base);
    let mut sums = Vec::new();
    for run in ["one", "two"] {
        let out = base.join(run);
        let (passed, said) = evidence(
            &repo_root(),
            &[
                "bundle",
                "v99.0.0",
                "--trial",
                "--out",
                out.to_str().unwrap(),
            ],
        );
        assert!(passed, "{said}");
        sums.push(fs::read_to_string(out.join("SHA256SUMS")).unwrap());
        for file in fs::read_dir(&out).unwrap() {
            let text = fs::read_to_string(file.unwrap().path()).unwrap();
            assert!(!text.contains("file://"));
            assert!(!text.contains(repo_root().to_str().unwrap()));
        }
        let about = fs::read_to_string(out.join("release.json")).unwrap();
        assert!(about.contains("\"trial\": true"));
    }
    assert_eq!(sums[0], sums[1]);
    assert_eq!(sums[0].lines().count(), 6, "five packages and release.json");
}
