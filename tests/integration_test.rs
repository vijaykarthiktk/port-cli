//! Integration tests for the `port` binary.
//!
//! These tests spawn the compiled binary via `assert_cmd` and verify its
//! observable behaviour: exit codes, JSON output structure, and stdout content.
//!
//! Run with:
//!   cargo test --test integration_test

use assert_cmd::Command;
use predicates::prelude::*;

// ── Helpers ───────────────────────────────────────────────────────────────

fn port() -> Command {
    Command::cargo_bin("port").unwrap()
}

// ── port services ─────────────────────────────────────────────────────────

#[test]
fn services_exits_zero() {
    port().arg("services").assert().success();
}

#[test]
fn services_json_is_valid() {
    let output = port()
        .args(["services", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let text = String::from_utf8_lossy(&output);
    let parsed: serde_json::Value =
        serde_json::from_str(&text).expect("services --json must produce valid JSON");
    assert!(parsed.is_array(), "services JSON should be an array");
}

#[test]
fn services_filter_redis() {
    port()
        .args(["services", "redis"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Redis").or(predicate::str::contains("6379")));
}

#[test]
fn services_filter_nonexistent() {
    // A nonsense filter should return no results gracefully (not error)
    port()
        .args(["services", "xxxxxx_does_not_exist"])
        .assert()
        .success();
}

// ── port next ─────────────────────────────────────────────────────────────

#[test]
fn next_returns_a_port_number() {
    let output = port()
        .arg("next")
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let text = String::from_utf8_lossy(&output);
    let port_num: u16 = text
        .split_whitespace()
        .last()
        .and_then(|s| s.parse().ok())
        .expect("next should print a valid port number");

    assert!(port_num >= 1, "returned port must be >= 1");
}

#[test]
fn next_with_start_respects_minimum() {
    let output = port()
        .args(["next", "9000"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let text = String::from_utf8_lossy(&output);
    let port_num: u16 = text
        .split_whitespace()
        .last()
        .and_then(|s| s.parse().ok())
        .expect("next <start> should print a valid port number");

    assert!(port_num >= 9000, "next 9000 should return a port >= 9000");
}

#[test]
fn next_json() {
    let output = port()
        .args(["next", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let text = String::from_utf8_lossy(&output);
    let val: serde_json::Value =
        serde_json::from_str(&text).expect("next --json must produce valid JSON");
    assert!(val["port"].is_number(), "next --json.port must be a number");
}

// ── port scan ─────────────────────────────────────────────────────────────

#[test]
fn scan_small_range_exits_zero() {
    port().args(["scan", "40000-40005"]).assert().success();
}

#[test]
fn scan_json_is_array() {
    let output = port()
        .args(["scan", "40010-40012", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let text = String::from_utf8_lossy(&output);
    let val: serde_json::Value =
        serde_json::from_str(&text).expect("scan --json must produce valid JSON");
    assert!(val.is_array());
    // Each item should have "port" and "available" fields
    for item in val.as_array().unwrap() {
        assert!(item["port"].is_number());
        assert!(item["available"].is_boolean());
    }
}

#[test]
fn scan_invalid_range_exits_nonzero() {
    port().args(["scan", "not-a-range"]).assert().failure();
}

// ── port check ────────────────────────────────────────────────────────────

#[test]
fn check_high_port_is_usually_free() {
    // Port 59999 is very unlikely to be in use in a CI environment
    port().args(["check", "59999"]).assert().success(); // exit 0 = available
}

#[test]
fn check_json_has_available_field() {
    let output = port()
        .args(["check", "59998", "--json"])
        .assert()
        // Exit code may be 0 or 1 depending on the port; don't assert code
        .get_output()
        .stdout
        .clone();

    let text = String::from_utf8_lossy(&output);
    let val: serde_json::Value =
        serde_json::from_str(&text).expect("check --json must produce valid JSON");
    assert!(val["port"].is_number());
    assert!(val["available"].is_boolean());
}

// ── port list ─────────────────────────────────────────────────────────────

#[test]
fn list_exits_zero() {
    port().arg("list").assert().success();
}

#[test]
fn list_json_is_array() {
    let output = port()
        .args(["list", "--json"])
        .assert()
        .success()
        .get_output()
        .stdout
        .clone();

    let text = String::from_utf8_lossy(&output);
    let val: serde_json::Value =
        serde_json::from_str(&text).expect("list --json must produce valid JSON");
    assert!(val.is_array());
}

// ── port doctor ───────────────────────────────────────────────────────────

#[test]
fn doctor_exits_zero_or_one() {
    let status = port().arg("doctor").output().unwrap().status;
    // exit 0 = no errors, exit 1 = errors found — both are acceptable
    assert!(
        status.code() == Some(0) || status.code() == Some(1),
        "doctor should exit 0 or 1"
    );
}

#[test]
fn doctor_json_is_array() {
    let output = port().args(["doctor", "--json"]).output().unwrap().stdout;
    let text = String::from_utf8_lossy(&output);
    let val: serde_json::Value =
        serde_json::from_str(&text).expect("doctor --json must produce valid JSON");
    assert!(val.is_array());
}

// ── port search ───────────────────────────────────────────────────────────

#[test]
fn search_exits_zero_for_any_query() {
    port().args(["search", "zzz_no_match"]).assert().success();
}

// ── Global flags ──────────────────────────────────────────────────────────

#[test]
fn help_exits_zero() {
    port().arg("--help").assert().success();
}

#[test]
fn version_exits_zero() {
    port().arg("--version").assert().success();
}

#[test]
fn no_color_flag_accepted() {
    port().args(["--no-color", "services"]).assert().success();
}
