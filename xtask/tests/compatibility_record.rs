//! `compatibility-record` (`compatibility-record@v2`) on copies of the repository, one change each
//! (journey J2).

#![expect(
    clippy::expect_used,
    reason = "test helpers stop the test with a message when its setup fails"
)]

mod support;

use std::path::{Path, PathBuf};
use support::*;

const ID: &str = "compatibility-record";
const RECORD: &str = "compatibility.toml";
const SPEC: &str = "docs/specs/compatibility-record/v3";
const REV: &str = "6e57ad774e94b3409cd24ba138678b43e7e9ff5a";

/// A copy that passes. The function exists once its specification is frozen (`WSC-020`), so the
/// copy says that it is.
fn copy(name: &str) -> PathBuf {
    let copy = fresh_copy(&format!("compatibility-{name}"));
    for rel in [RECORD, "README.md", "CHANGELOG.md"] {
        copy_path(&repo_root().join(rel), &copy.join(rel));
    }
    let spec = copy.join(SPEC).join("SPEC.toml");
    write(&spec, &read(&spec).replace("\"draft\"", "\"frozen\""));
    copy
}

/// Replaces the first `from` of a file, and expects that there is one.
fn change(copy: &Path, rel: &str, from: &str, to: &str) {
    let text = read(&copy.join(rel));
    assert!(text.contains(from), "{from:?} in {rel}");
    write(&copy.join(rel), &text.replacen(from, to, 1));
}

fn run(copy: &Path) -> Run {
    fitness_in(copy, &[ID])
}

/// One change to the record gives a violation that begins with `message`.
fn record_fails(name: &str, from: &str, to: &str, message: &str) {
    let copy = copy(name);
    change(&copy, RECORD, from, to);
    assert_fails_with(&run(&copy), ID, &format!("{RECORD}: {message}"));
}

/// The entry of `target` in the record, up to the next one.
fn entry(copy: &Path, target: &str) -> String {
    let text = read(&copy.join(RECORD));
    let start = text.find(&format!("[[platform]]\ntarget = \"{target}\""));
    let rest = &text[start.expect("an entry of the target")..];
    let end = rest[1..].find("[[platform]]").map_or(rest.len(), |i| i + 1);
    rest[..end].to_string()
}

/// Replaces `from` in the entry of `target`.
fn change_entry(copy: &Path, target: &str, from: &str, to: &str) {
    let old = entry(copy, target);
    assert!(old.contains(from), "{from:?} in the entry of {target}");
    change(copy, RECORD, &old, &old.replacen(from, to, 1));
}

/// The line of `key` in the entry of `target`, whatever the last platform run recorded there.
fn entry_line(copy: &Path, target: &str, key: &str) -> String {
    let start = format!("{key} = ");
    entry(copy, target)
        .lines()
        .find(|line| line.starts_with(&start))
        .expect("the entry has the key")
        .to_string()
}

/// The version of the record.
fn version(copy: &Path) -> String {
    read(&copy.join(RECORD))
        .lines()
        .find_map(|line| line.strip_prefix("version = \"")?.strip_suffix('"'))
        .expect("the record has a version")
        .to_string()
}

/// Replaces the line of `key` in the entry of `target` by `line`.
fn entry_fails(name: &str, target: &str, key: &str, line: &str, message: &str) {
    let copy = copy(name);
    let old = entry_line(&copy, target, key);
    assert_ne!(old, line, "the change to {target} changes nothing");
    change_entry(&copy, target, &old, line);
    let run = run(&copy);
    assert_fails(&run, ID);
    assert!(
        run.violations(ID)
            .iter()
            .any(|l| l.contains(&format!("platform {target}")) && l.contains(message)),
        "expected {message:?}; output:\n{}",
        run.text
    );
}

/// The table `[name]` of a record with its header, up to the next table; empty without one.
fn table<'a>(record: &'a str, name: &str) -> &'a str {
    let Some(start) = record.find(&format!("\n[{name}]\n")) else {
        return "";
    };
    let rest = &record[start + 1..];
    &rest[..rest.find("\n[").map_or(rest.len(), |end| end + 1)]
}

const MAC: &str = "aarch64-apple-darwin";
const WINDOWS: &str = "x86_64-pc-windows-msvc";
const LINUX: [&str; 2] = ["x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu"];

#[test]
fn the_record_and_the_fixture_pass() {
    let copy = copy("passes");
    assert_passes(&run(&copy), ID);
    let fixture = read(&copy.join(SPEC).join("fixtures/compatibility.toml"));
    // The fixture keeps the revision and version of its specification; the copy has the present
    // ones.
    let present = format!("version = \"{}\"", version(&copy));
    let old = fixture
        .lines()
        .find_map(|line| line.strip_prefix("rev = \"")?.strip_suffix('"'))
        .expect("the fixture names a revision");
    let mut fixture = fixture
        .replace(old, REV)
        .replace("version = \"0.0.0\"", &present);
    // What follows Cargo.toml also comes from the present record: a new feature or the theme
    // changes no specification.
    let record = read(&copy.join(RECORD));
    fixture = fixture.replace(table(&fixture, "features"), table(&record, "features"));
    if table(&fixture, "theme").is_empty() {
        fixture.push_str(table(&record, "theme"));
    }
    write(&copy.join(RECORD), &fixture);
    assert_passes(&run(&copy), ID);
}

#[test]
fn r1_stands_alone() {
    let copy = copy("r1");
    std::fs::remove_file(copy.join(RECORD)).expect("can remove the record");
    let missing = run(&copy);
    assert_fails_with(&missing, ID, &format!("{RECORD}: the file is missing"));
    assert_eq!(missing.violations(ID).len(), 1, "{}", missing.text);
    write(&copy.join(RECORD), "version = \n");
    let invalid = run(&copy);
    assert_fails_with(&invalid, ID, &format!("{RECORD}: is not valid TOML"));
    assert_eq!(invalid.violations(ID).len(), 1, "{}", invalid.text);
}

#[test]
fn r2_keys_and_schema() {
    let git = "git = \"https";
    record_fails(
        "r2-key",
        git,
        &format!("branch = \"main\"\n{git}"),
        "unknown key rune.branch",
    );
    record_fails("r2-schema", "schema = 1", "schema = 2", "schema must be 1");
    record_fails(
        "r2-type",
        "schema = 1",
        "schema = \"1\"",
        "schema must be an integer",
    );
    record_fails(
        "r2-top",
        "schema = 1",
        "schema = 1\nextra = 1",
        "unknown key extra",
    );
    let msrv = "msrv = \"1.99.1\"\n";
    record_fails("r2-missing", msrv, "", "the key msrv is missing");
    record_fails(
        "r2-entry",
        "tier = ",
        "owner = \"a\"\ntier = ",
        "unknown key platform.owner",
    );
}

#[test]
fn r3_version() {
    // Only the record changes: a crate version that the lock file does not have stops Cargo.
    let copy = copy("r3");
    let old = format!("version = \"{}\"", version(&copy));
    change(&copy, RECORD, &old, "version = \"99.0.0\"");
    let message = format!("{RECORD}: version is 99.0.0");
    assert_fails_with(&run(&copy), ID, &message);
}

#[test]
fn r4_revision() {
    let short = &REV[..12];
    let message = format!("rune.rev {short} is not a full hash");
    record_fails("r4-short", REV, short, &message);
    // Any other full hash; the messages show its first eight characters.
    let other = format!("01234567{}", &REV[8..]);
    let copy = copy("r4-other");
    change(&copy, RECORD, REV, &other);
    let run = run(&copy);
    assert_fails_with(
        &run,
        ID,
        &format!("{RECORD}: rune.rev 01234567... differs from Cargo.toml"),
    );
    assert_fails_with(
        &run,
        ID,
        &format!("{RECORD}: rune.rev 01234567... differs from Cargo.lock"),
    );
    // Dependencies of one target are compared too.
    assert!(run.text.contains("[target.'"), "{}", run.text);
    record_fails(
        "r4-git",
        "anomalyco/rune\"",
        "someone/rune\"",
        "rune.git https://github.com/someone/rune differs",
    );
}

#[test]
fn r5_packages() {
    let list = "packages = [\"rune\", \"rune-font\", \"rune-kit\", \"rune-markdown\"]";
    record_fails(
        "r5-lacks",
        list,
        "packages = [\"rune\", \"rune-kit\"]",
        "rune.packages is",
    );
    record_fails(
        "r5-order",
        list,
        "packages = [\"rune-kit\", \"rune\", \"rune-font\", \"rune-markdown\"]",
        "rune.packages is",
    );
}

#[test]
fn r6_features() {
    let stories = "stories = { rune_kit = [] }\n";
    record_fails("r6-lacks", stories, "", "features lacks stories");
    record_fails(
        "r6-more",
        stories,
        &format!("{stories}extra = {{ rune_kit = [] }}\n"),
        "features.extra is not",
    );
    record_fails(
        "r6-closure",
        "\"markdown\", \"menu\", \"table\"",
        "\"markdown\", \"menu\"",
        "features.embeds.rune_kit is",
    );
    let copy = copy("r6-manifest");
    change(
        &copy,
        "Cargo.toml",
        "stories = []",
        "stories = []\nextra = []",
    );
    assert_fails_with(&run(&copy), ID, &format!("{RECORD}: features lacks extra"));
}

#[test]
fn r7_toolchain() {
    record_fails(
        "r7-msrv",
        "msrv = \"1.99.1\"",
        "msrv = \"1.98.0\"",
        "msrv 1.98.0 differs from toolchain",
    );
    record_fails(
        "r7-toolchain",
        "toolchain = \"1.99.1\"",
        "toolchain = \"1.98.0\"",
        "toolchain 1.98.0 differs",
    );
}

#[test]
fn r8_values_of_an_entry() {
    entry_fails(
        "r8-os",
        MAC,
        "os",
        "os = \"Linux\"",
        "os is Linux, the target gives macOS",
    );
    entry_fails(
        "r8-graphics",
        MAC,
        "graphics",
        "graphics = \"OpenGL\"",
        "graphics is OpenGL",
    );
    entry_fails(
        "r8-feature",
        MAC,
        "rune_features",
        "rune_features = [\"no-such-feature\"]",
        "Rune has no feature no-such-feature",
    );
    entry_fails(
        "r8-date",
        MAC,
        "date",
        "date = \"yesterday\"",
        "date must be a date",
    );
    entry_fails("r8-host", MAC, "host", "", "host is missing");
    entry_fails(
        "r8-architecture",
        MAC,
        "architecture",
        "architecture = \"x86_64\"",
        "architecture is x86_64",
    );
    let copy = copy("r8-target");
    change_entry(&copy, MAC, MAC, "no-such-target");
    let run = run(&copy);
    assert_fails_with(
        &run,
        ID,
        &format!("{RECORD}: platform no-such-target (Metal): the toolchain does not know"),
    );
}

#[test]
fn r9_to_r11_entries_together() {
    entry_fails(
        "r9",
        WINDOWS,
        "level",
        "level = \"headless\"",
        "level headless needs linked = true",
    );
    let twice = copy("r10");
    let web = entry(&twice, "wasm32-unknown-unknown");
    append(&twice.join(RECORD), &format!("\n{web}"));
    let message =
        format!("{RECORD}: platform wasm32-unknown-unknown (WebGPU, web-browser) is listed twice");
    assert_fails_with(&run(&twice), ID, &message);
    let missing = copy("r11");
    change(&missing, RECORD, &entry(&missing, WINDOWS), "");
    assert_fails_with(
        &run(&missing),
        ID,
        &format!("{RECORD}: target {WINDOWS} has no platform entry"),
    );
    // The triples come from the architecture catalog (`CRC-022`).
    let renamed = copy("r11-catalog");
    change(
        &renamed,
        CATALOG,
        &format!("triple = \"{WINDOWS}\""),
        "triple = \"aarch64-pc-windows-msvc\"",
    );
    assert_fails_with(
        &run(&renamed),
        ID,
        &format!("{RECORD}: target aarch64-pc-windows-msvc has no"),
    );
}

#[test]
fn r12_to_r14_claims() {
    entry_fails(
        "r12-failed",
        WINDOWS,
        "result",
        "result = \"failed\"",
        "is supported, but its build failed",
    );
    let untested = copy("r12-linux");
    for target in LINUX {
        let level = entry_line(&untested, target, "level");
        change_entry(&untested, target, &level, "level = \"build\"");
    }
    let run_untested = run(&untested);
    assert_fails(&run_untested, ID);
    assert!(
        run_untested
            .text
            .contains("no Linux entry passed the headless tests"),
        "{}",
        run_untested.text
    );
    let phone = copy("r13");
    let ios = entry(&phone, MAC)
        .replace(MAC, "aarch64-apple-ios")
        .replace("\"macOS\"", "\"iOS\"");
    append(&phone.join(RECORD), &format!("\n{ios}"));
    assert_fails_with(
        &run(&phone),
        ID,
        &format!(
            "{RECORD}: platform aarch64-apple-ios (Metal) is supported, but did not run on a device"
        ),
    );
    entry_fails(
        "r14",
        MAC,
        "version",
        "version = \"99.0.0\"",
        &format!("was run with 99.0.0, the record is {}", version(&phone)),
    );
}

#[test]
fn r15_and_r16_documents() {
    let readme = copy("r15");
    let text = read(&readme.join("README.md")).replace(REV, "a revision");
    write(&readme.join("README.md"), &text);
    let message =
        format!("README.md: section ## Compatibility does not name the Rune revision {REV}");
    assert_fails_with(&run(&readme), ID, &message);
    let log = copy("r16");
    // A changelog of its own, because the real one may have a section of this version.
    let version = version(&log);
    write(
        &log.join("CHANGELOG.md"),
        &format!("# Changelog\n\n## [{version}] - 2026-12-23\n\nFirst."),
    );
    assert_fails_with(
        &run(&log),
        ID,
        &format!("CHANGELOG.md: section [{version}] does not name Rune 6e57ad774e94"),
    );
    append(&log.join("CHANGELOG.md"), "\nRune `6e57ad774e94`.");
    assert_passes(&run(&log), ID);
}

#[test]
fn a_draft_specification_leaves_the_function_pending() {
    let copy = copy("draft");
    for version in ["v1", "v2", "v3"] {
        let folder = copy.join("docs/specs/compatibility-record").join(version);
        let spec = folder.join("SPEC.toml");
        write(&spec, &read(&spec).replace("\"frozen\"", "\"draft\""));
    }
    // Not known yet, so it cannot be asked for by name.
    let run = run(&copy);
    assert_eq!(run.code, 2, "{}", run.text);
}
