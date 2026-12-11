use std::{env, process::ExitCode};
use sunder::{
    composition::{Composition, Scenario},
    runtime::{Outcome, execute},
};

const HELP: &str = "SUNDER — component authority experiment

Usage: sunder <demo|inspect> [--revoke-grant|--remove-binding]
       sunder --help
       sunder --version";

fn run(args: &[String]) -> wasmtime::Result<()> {
    match args {
        [flag] if flag == "--help" || flag == "-h" => println!("{HELP}"),
        [flag] if flag == "--version" || flag == "-V" => {
            println!("sunder {}", env!("CARGO_PKG_VERSION"))
        }
        [cmd, options @ ..] if cmd == "inspect" || cmd == "demo" => {
            let scenario = match options {
                [] => Scenario::Approved,
                [flag] if flag == "--revoke-grant" => Scenario::Revoked,
                [flag] if flag == "--remove-binding" => Scenario::Unbound,
                _ => wasmtime::bail!("invalid scenario\n{HELP}"),
            };
            let composition = Composition::demo(scenario);
            if cmd == "inspect" {
                println!("{composition}");
            } else {
                match execute(composition, 42)? {
                    Outcome::MissingBinding => println!(
                        "Initialized storage. Plugin linking denied: storage binding unavailable."
                    ),
                    Outcome::Completed { receipt, values } => {
                        println!("Initialized storage and plugin in separate stores.");
                        println!("Direct plugin write denied. Protected map unchanged.");
                        match receipt {
                            Some(receipt) => {
                                println!(
                                    "plugin -> storage.record-sample(42) -> protected-kv: authorized"
                                );
                                println!("Storage receipt: {receipt}. Protected map: {values:?}");
                            }
                            None => println!(
                                "plugin -> storage.record-sample(42) -> protected-kv: denied\nProtected map: {values:?}"
                            ),
                        }
                    }
                }
            }
        }
        _ => wasmtime::bail!("{HELP}"),
    }
    Ok(())
}

fn main() -> ExitCode {
    match run(&env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("sunder: {error:#}");
            ExitCode::FAILURE
        }
    }
}
