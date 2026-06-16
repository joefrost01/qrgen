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
fn accepts_uppercase_ecc_level() {
    // The README documents `-e H`; ValueEnum lowercases variants, so this
    // must be accepted case-insensitively.
    Command::cargo_bin("qrgen")
        .unwrap()
        .args(["hello", "-e", "H"])
        .assert()
        .success()
        .stdout(predicate::str::contains("<svg"));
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

#[test]
fn style_dots_emits_circles() {
    Command::cargo_bin("qrgen")
        .unwrap()
        .args(["hello", "--style", "dots"])
        .assert()
        .success()
        .stdout(predicate::str::contains("<circle"));
}

#[test]
fn style_connected_emits_paths() {
    Command::cargo_bin("qrgen")
        .unwrap()
        .args(["hello", "--style", "connected"])
        .assert()
        .success()
        .stdout(predicate::str::contains("<path"));
}

#[test]
fn default_style_has_no_circles() {
    Command::cargo_bin("qrgen")
        .unwrap()
        .arg("hello")
        .assert()
        .success()
        .stdout(predicate::str::contains("<rect"))
        .stdout(predicate::str::contains("<circle").not());
}
