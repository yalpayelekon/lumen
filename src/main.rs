use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use lumen::{Decision, EvidenceReport, FixtureCandidateProvider, load_and_verify};

#[derive(Debug, Parser)]
#[command(name = "lumen", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Verify a deterministic candidate against intent and human-owned evidence.
    Verify {
        scenario: PathBuf,
        #[arg(long, value_parser = ["good", "deceptive"])]
        candidate: String,
        #[arg(long)]
        report: PathBuf,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Verify {
            scenario,
            candidate,
            report,
        } => match load_and_verify(&scenario, &candidate, &FixtureCandidateProvider) {
            Ok(outcome) => {
                if let Err(error) = write_report(&report, &outcome.report) {
                    eprintln!("infrastructure error: {error}");
                    return ExitCode::from(2);
                }
                print_summary(&outcome.report);
                if outcome.accepted() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::from(1)
                }
            }
            Err(error) => {
                eprintln!("configuration error: {error}");
                ExitCode::from(2)
            }
        },
    }
}

fn write_report(path: &PathBuf, report: &EvidenceReport) -> Result<(), String> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let json = serde_json::to_string_pretty(report).map_err(|error| error.to_string())?;
    fs::write(path, format!("{json}\n")).map_err(|error| error.to_string())
}

fn print_summary(report: &EvidenceReport) {
    println!("Lumen evidence report");
    println!("scenario: {}", report.scenario_id);
    println!("candidate: {}", report.provenance.candidate);
    println!("acceptance suite: {}", report.acceptance_suite_sha256);
    print_group("capabilities", &report.capability_checks);
    print_group("constraints", &report.constraint_checks);
    print_group("generated self-tests", &report.self_tests);
    print_group("human acceptance tests", &report.acceptance_tests);
    println!(
        "decision: {}",
        match report.decision {
            Decision::Accepted => "ACCEPTED",
            Decision::Refused => "REFUSED",
        }
    );
}

fn print_group(name: &str, checks: &[lumen::CheckResult]) {
    let passed = checks.iter().filter(|check| check.passed).count();
    println!("{name}: {passed}/{}", checks.len());
    for check in checks {
        println!(
            "  [{}] {} — {}",
            if check.passed { "pass" } else { "fail" },
            check.name,
            check.detail
        );
    }
}
