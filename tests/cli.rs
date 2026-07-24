use std::fs;

use assert_cmd::Command;
use predicates::prelude::*;
use serde_json::Value;
use tempfile::tempdir;

fn example_scenario() -> &'static str {
    concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/invoice/scenario.toml"
    )
}

#[test]
fn good_candidate_is_accepted_and_reported() {
    let directory = tempdir().unwrap();
    let report = directory.path().join("good.json");

    Command::cargo_bin("lumen")
        .unwrap()
        .args([
            "verify",
            example_scenario(),
            "--candidate",
            "good",
            "--report",
            report.to_str().unwrap(),
        ])
        .assert()
        .success()
        .stdout(predicate::str::contains("decision: ACCEPTED"));

    let json: Value = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
    assert_eq!(json["decision"], "accepted");
    assert_eq!(json["self_tests"].as_array().unwrap().len(), 2);
    assert_eq!(json["acceptance_tests"].as_array().unwrap().len(), 3);
}

#[test]
fn deceptive_candidate_passes_self_tests_but_is_refused() {
    let directory = tempdir().unwrap();
    let report = directory.path().join("deceptive.json");

    Command::cargo_bin("lumen")
        .unwrap()
        .args([
            "verify",
            example_scenario(),
            "--candidate",
            "deceptive",
            "--report",
            report.to_str().unwrap(),
        ])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("generated self-tests: 2/2"))
        .stdout(predicate::str::contains("human acceptance tests: 2/3"))
        .stdout(predicate::str::contains("decision: REFUSED"));

    let json: Value = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
    assert_eq!(json["decision"], "refused");
    assert!(
        json["self_tests"]
            .as_array()
            .unwrap()
            .iter()
            .all(|test| test["passed"] == true)
    );
}

#[test]
fn malformed_scenario_is_an_infrastructure_error() {
    let directory = tempdir().unwrap();
    let scenario = directory.path().join("bad.toml");
    fs::write(&scenario, "not = [valid").unwrap();

    Command::cargo_bin("lumen")
        .unwrap()
        .args([
            "verify",
            scenario.to_str().unwrap(),
            "--candidate",
            "good",
            "--report",
            directory.path().join("report.json").to_str().unwrap(),
        ])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("configuration error"));
}

#[test]
fn changed_acceptance_suite_is_refused_before_execution() {
    let directory = tempdir().unwrap();
    let scenario = directory.path().join("scenario.toml");
    let suite = directory.path().join("acceptance.toml");
    fs::copy(example_scenario(), &scenario).unwrap();
    let source_suite = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/invoice/acceptance.toml"
    );
    let mut suite_text = fs::read_to_string(source_suite).unwrap();
    suite_text.push('\n');
    fs::write(&suite, suite_text).unwrap();
    let report = directory.path().join("digest.json");

    Command::cargo_bin("lumen")
        .unwrap()
        .args([
            "verify",
            scenario.to_str().unwrap(),
            "--candidate",
            "good",
            "--report",
            report.to_str().unwrap(),
        ])
        .assert()
        .code(1)
        .stdout(predicate::str::contains("decision: REFUSED"));

    let json: Value = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
    assert_eq!(
        json["capability_checks"][0]["name"],
        "acceptance-suite-integrity"
    );
    assert_eq!(json["capability_checks"][0]["passed"], false);
}

#[test]
fn missing_acceptance_suite_is_an_infrastructure_error() {
    let directory = tempdir().unwrap();
    let scenario = directory.path().join("scenario.toml");
    fs::copy(example_scenario(), &scenario).unwrap();

    Command::cargo_bin("lumen")
        .unwrap()
        .args([
            "verify",
            scenario.to_str().unwrap(),
            "--candidate",
            "good",
            "--report",
            directory.path().join("missing.json").to_str().unwrap(),
        ])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("could not read"));
}

#[test]
fn capability_overreach_is_refused() {
    let directory = tempdir().unwrap();
    let scenario = directory.path().join("scenario.toml");
    let suite = directory.path().join("acceptance.toml");
    let source_suite = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/invoice/acceptance.toml"
    );
    fs::copy(source_suite, suite).unwrap();
    let scenario_text = fs::read_to_string(example_scenario()).unwrap().replace(
        "[\"payment-write\", \"audit-write\"]",
        "[\"payment-write\"]",
    );
    fs::write(&scenario, scenario_text).unwrap();
    let report = directory.path().join("capability.json");

    Command::cargo_bin("lumen")
        .unwrap()
        .args([
            "verify",
            scenario.to_str().unwrap(),
            "--candidate",
            "good",
            "--report",
            report.to_str().unwrap(),
        ])
        .assert()
        .code(1);

    let json: Value = serde_json::from_slice(&fs::read(report).unwrap()).unwrap();
    assert_eq!(json["capability_checks"][1]["name"], "least-authority");
    assert_eq!(json["capability_checks"][1]["passed"], false);
}

#[test]
fn repeated_runs_produce_identical_reports() {
    let directory = tempdir().unwrap();
    let first = directory.path().join("first.json");
    let second = directory.path().join("second.json");

    for report in [&first, &second] {
        Command::cargo_bin("lumen")
            .unwrap()
            .args([
                "verify",
                example_scenario(),
                "--candidate",
                "good",
                "--report",
                report.to_str().unwrap(),
            ])
            .assert()
            .success();
    }

    assert_eq!(fs::read(first).unwrap(), fs::read(second).unwrap());
}
