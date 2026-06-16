use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn emits_svg_for_basic_input() {
    Command::cargo_bin("qrgen")
        .unwrap()
        .arg("https://example.com")
        .assert()
        .success()
        .stdout(predicate::str::contains("<svg"))
        .stdout(predicate::str::contains("</svg>"));
}

#[test]
fn honors_color_flags() {
    Command::cargo_bin("qrgen")
        .unwrap()
        .args(["hello", "--fg", "#111111", "--bg", "#eeeeee"])
        .assert()
        .success()
        .stdout(predicate::str::contains("#111111"))
        .stdout(predicate::str::contains("#eeeeee"));
}

#[test]
fn rejects_bad_hex() {
    Command::cargo_bin("qrgen")
        .unwrap()
        .args(["hello", "--fg", "nope"])
        .assert()
        .failure();
}

#[test]
fn fails_on_over_capacity_input() {
    // Far beyond any QR version's byte capacity at ECC level M.
    let huge = "a".repeat(8000);
    Command::cargo_bin("qrgen")
        .unwrap()
        .arg(huge)
        .assert()
        .failure()
        .stderr(predicate::str::contains("cannot encode"));
}
