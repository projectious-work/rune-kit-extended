//! Which steps a machine runs: the steps and skip rules of the specification (`PBT-006`,
//! `PBT-010`).

/// A step of `steps`.
pub struct Step {
    /// Name in the result lines.
    pub name: &'static str,
    /// The Cargo command, before the arguments of `cargo_run`.
    pub command: &'static [&'static str],
}

/// The steps in their order.
pub const STEPS: [Step; 3] = [
    Step {
        name: "check",
        command: &["check", "--lib"],
    },
    Step {
        name: "build",
        command: &["build", "--lib"],
    },
    Step {
        name: "headless",
        command: &["test", "--lib", "--tests"],
    },
];

const WEB: &str = "wasm32-unknown-unknown";

/// The machine the trial runs on, by its target triple.
pub struct Host(pub String);

/// The operating system of a triple, as far as the rules tell them apart.
fn os(triple: &str) -> &'static str {
    if triple.contains("-linux-") && !triple.ends_with("-android") {
        "linux"
    } else if triple.ends_with("-apple-darwin") {
        "macos"
    } else {
        "other"
    }
}

/// Why `step` of `target` is not run, from the first rule that applies.
pub fn skip_reason(
    host: &Host,
    target: &str,
    step: &str,
    std_installed: bool,
    failed: Option<&str>,
) -> Option<String> {
    let host = host.0.as_str();
    if !std_installed {
        return Some(format!("no standard library for {target}"));
    }
    if let Some(earlier) = failed {
        return Some(format!("after failed {earlier}"));
    }
    if step == "headless" && target == WEB {
        return Some("no web test runner".into());
    }
    // An executable for another system needs its linker and libraries.
    let foreign = os(host) != os(target) || (os(host) == "other" && host != target);
    if step == "build" && target != WEB && foreign {
        return Some(format!("this host cannot link {target}"));
    }
    let rosetta = host == "aarch64-apple-darwin" && target == "x86_64-apple-darwin";
    if step == "headless" && target != host && !rosetta {
        return Some(format!("this host cannot run {target}"));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The steps that run on `host` for `target` when nothing fails.
    fn runs(host: &str, target: &str) -> Vec<&'static str> {
        let host = Host(host.into());
        STEPS
            .iter()
            .filter(|s| skip_reason(&host, target, s.name, true, None).is_none())
            .map(|s| s.name)
            .collect()
    }

    #[test]
    fn each_machine_does_its_part() {
        let mac = "aarch64-apple-darwin";
        let all = ["check", "build", "headless"];
        assert_eq!(runs(mac, "x86_64-apple-darwin"), all);
        assert_eq!(runs(mac, mac), all);
        assert_eq!(runs(mac, "x86_64-unknown-linux-gnu"), ["check"]);
        assert_eq!(runs("x86_64-apple-darwin", mac), ["check", "build"]);
        assert_eq!(runs(mac, WEB), ["check", "build"]);
        assert_eq!(
            runs("x86_64-unknown-linux-gnu", "aarch64-linux-android"),
            ["check"]
        );
        let windows = "x86_64-pc-windows-msvc";
        assert_eq!(runs(windows, windows), all);
        assert_eq!(runs("aarch64-pc-windows-msvc", windows), ["check"]);
    }

    #[test]
    fn the_first_rule_gives_the_reason() {
        let host = Host("aarch64-unknown-linux-gnu".into());
        let reason = |target, step, std, failed| skip_reason(&host, target, step, std, failed);
        assert_eq!(
            reason(WEB, "headless", false, Some("check")),
            Some(format!("no standard library for {WEB}"))
        );
        assert_eq!(
            reason(WEB, "headless", true, Some("check")),
            Some("after failed check".into())
        );
        assert_eq!(
            reason(WEB, "headless", true, None),
            Some("no web test runner".into())
        );
    }
}
