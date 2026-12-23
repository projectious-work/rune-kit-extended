use crate::machine::{Machine, parse};

const SYSCTL: &str = "Mac14,15\nApple M2\n17179869184\n{ sec = 1766400000, usec = 123456 } Mon Dec 22 10:00:00 2025\n";
const SW_VERS: &str = "26.1\n";
const NOW: u64 = 1_766_400_000 + 7 * 60 + 30;
/// What `system_profiler` says, with serial numbers and names that must not be kept.
const DISPLAYS: &str = r#"{"SPDisplaysDataType":[{"_name":"Apple M2","sppci_model":"Apple M2","spdisplays_ndrvs":[
  {"_name":"Color LCD","_spdisplays_display-serial-number":"C02SERIAL123","_spdisplays_display-serial-number2":"fd626d62",
   "_spdisplays_resolution":"1710 x 1107 @ 60.00Hz","spdisplays_connection_type":"spdisplays_internal","spdisplays_main":"spdisplays_yes"}]}]}"#;

#[test]
fn the_reference_desktop() {
    let m = parse(SYSCTL, SW_VERS, DISPLAYS, NOW);
    assert_eq!(m.model.as_deref(), Some("Mac14,15"));
    assert_eq!(m.chip.as_deref(), Some("Apple M2"));
    assert_eq!(m.memory_gb, Some(16));
    assert_eq!(m.macos.as_deref(), Some("26.1"));
    assert_eq!(m.display, Some("built-in"));
    assert_eq!(m.resolution.as_deref(), Some("1710 x 1107 points at 60 Hz"));
    assert_eq!(m.uptime_min, Some(7));
    assert!(m.complete());
}

#[test]
fn an_external_main_display() {
    let two = r#"{"SPDisplaysDataType":[{"spdisplays_ndrvs":[
      {"spdisplays_connection_type":"spdisplays_internal","_spdisplays_resolution":"1710 x 1107 @ 60.00Hz"},
      {"_name":"DELL","_spdisplays_display-serial-number":"XYZ999","spdisplays_main":"spdisplays_yes","_spdisplays_resolution":"2560 x 1440 @ 143.86Hz"}]}]}"#;
    let m = parse(SYSCTL, SW_VERS, two, NOW);
    assert_eq!(m.display, Some("external"));
    assert_eq!(
        m.resolution.as_deref(),
        Some("2560 x 1440 points at 143.86 Hz")
    );
}

#[test]
fn what_cannot_be_read_is_unknown() {
    let nothing = parse("", "", "", NOW);
    assert_eq!(nothing, Machine::default());
    assert!(!nothing.complete());
    let part = parse(
        "Apple M2\n17179869184\n",
        "sw_vers: error\n",
        r#"{"SPDisplaysDataType":[{}]}"#,
        NOW,
    );
    assert_eq!(
        (part.model, part.chip.as_deref(), part.memory_gb),
        (None, Some("Apple M2"), Some(16))
    );
    assert_eq!(
        (part.macos, part.display, part.resolution, part.uptime_min),
        (None, None, None, None)
    );
}

#[test]
fn serial_numbers_and_names_never_reach_the_values() {
    let sysctl =
        "C02SERIAL123\nSerial Number: C02SERIAL123\nsomebodys-mac.local\n/Users/somebody\n";
    let displays = DISPLAYS.replace("1710 x 1107 @ 60.00Hz", "C02SERIAL123");
    let values = format!("{:?}", parse(sysctl, "C02SERIAL123", &displays, NOW));
    let good = format!("{:?}", parse(SYSCTL, SW_VERS, DISPLAYS, NOW));
    for secret in ["SERIAL", "fd626d62", "somebody", "Color LCD"] {
        assert!(
            !values.contains(secret) && !good.contains(secret),
            "{secret}: {values}"
        );
    }
}
