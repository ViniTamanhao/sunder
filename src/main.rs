use serde::Serialize;
use std::{
    collections::BTreeMap,
    env,
    path::{Path, PathBuf},
    process::ExitCode,
};
use sunder::{
    artifact::Digest,
    authority::{Authority, Graph, Witness},
    composition::Composition,
    contract::{Contract, Verified},
    diff::Diff,
    manifest::{Binding, WRITE},
    runtime::{Outcome, invoke, run_unlocked},
};
use wasmtime::{Result, bail, ensure, error::Context};

const HELP: &str = "Usage: sunder validate MANIFEST
       sunder inspect [MANIFEST] [--component ID] [--format text|json]
       sunder explain MANIFEST COMPONENT CAPABILITY
       sunder lock MANIFEST [--output FILE] [--force]
       sunder verify MANIFEST [--lockfile FILE] [--expect-contract DIGEST]
       sunder run MANIFEST [--sample U16] [--locked [--lockfile FILE] [--expect-contract DIGEST]] [--format text|json]
       sunder inspect-lock FILE
       sunder diff PREVIOUS CANDIDATE [--format text|json] [--check]
       sunder demo [--revoke-grant|--remove-binding]
       sunder --help | --version

Start with sunder inspect MANIFEST. Use sunder run MANIFEST --locked with a reviewed lock.
Run without --locked accepts current bytes for development. Try sunder COMMAND --help.";

fn example(flag: Option<&str>) -> Result<PathBuf> {
    let name = match flag {
        None => "storage-demo",
        Some("--revoke-grant") => "revoked-grant",
        Some("--remove-binding") => "missing-binding",
        Some(other) => bail!("unknown option {other}"),
    };
    Ok(Path::new("examples").join(name).join("sunder.toml"))
}

#[derive(Serialize)]
struct Inspection<'a> {
    schema_version: u32,
    composition: &'a str,
    components: Vec<Authority<'a>>,
    bindings: Vec<&'a Binding>,
}

fn witness(w: &Witness<'_>) {
    for b in &w.bindings {
        println!(
            "  {} --[{} -> {}]--> {}",
            b.consumer, b.import, b.export, b.provider
        );
    }
    println!("  {} --[direct grant]--> {}", w.holder, w.capability);
}

fn inspect(args: &[&str]) -> Result<()> {
    let (manifest, opt_args) = match args {
        [path, rest @ ..] if !path.starts_with('-') => (Some(PathBuf::from(path)), rest),
        _ => (None, args),
    };
    let options = parse_options(
        opt_args,
        &["--revoke-grant", "--remove-binding"],
        &["--component", "--format"],
    )?;
    let revoke = options.contains_key("--revoke-grant");
    let remove = options.contains_key("--remove-binding");
    ensure!(
        !(revoke && remove),
        "cannot combine --revoke-grant and --remove-binding"
    );
    ensure!(
        manifest.is_none() || !(revoke || remove),
        "scenario flags cannot be combined with a manifest path"
    );
    let format = options.get("--format").copied().unwrap_or("text");
    ensure!(
        matches!(format, "text" | "json"),
        "unknown inspect format {format}"
    );
    let component = options.get("--component").copied();
    let path = match manifest {
        Some(path) => path,
        None if revoke => example(Some("--revoke-grant"))?,
        None if remove => example(Some("--remove-binding"))?,
        None => example(None)?,
    };
    let policy = Composition::load(path)?;
    let graph = Graph::from_composition(&policy);
    let components = match component {
        Some(id) => vec![graph.authority(id)?],
        None => graph
            .components()
            .map(|id| graph.authority(id))
            .collect::<Result<_>>()?,
    };
    let report = Inspection {
        schema_version: 1,
        composition: policy.name(),
        components,
        bindings: policy
            .bindings()
            .iter()
            .filter(|b| component.is_none_or(|id| id == b.consumer || id == b.provider))
            .collect(),
    };
    if format == "json" {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("Composition: {}", report.composition);
        for b in report.bindings {
            println!(
                "Binding: {} [{}] -> {} [{}]",
                b.consumer, b.import, b.provider, b.export
            );
        }
        for a in report.components {
            println!("Component: {}", a.component);
            println!(
                "Direct grants: {}",
                if a.direct_grants.is_empty() {
                    "none".into()
                } else {
                    a.direct_grants.join(", ")
                }
            );
            if a.potential_indirect.is_empty() {
                println!("Potential indirect authority: none");
            }
            for w in a.potential_indirect {
                println!("Potential indirect authority: {}", w.capability);
                witness(&w);
            }
        }
    }
    Ok(())
}

fn show_outcome(result: Outcome) {
    for (caller, provider) in result.observations.calls {
        println!("Call: {caller} -> {provider}.record-sample");
    }
    for (caller, allowed) in result.observations.attempts {
        println!(
            "Protected write by {caller}: {}",
            if allowed { "authorized" } else { "denied" }
        );
    }
    println!(
        "Guest result: {}",
        result
            .receipt
            .map_or_else(|| "error".into(), |n| n.to_string())
    );
    println!("Protected map: {:?}", result.observations.values);
}

// Consume values at their original position so a later flag cannot hide a
// missing argument or redirect publication to an unintended destination.
fn parse_options<'a>(
    args: &[&'a str],
    flags: &[&str],
    valued: &[&str],
) -> Result<BTreeMap<&'a str, &'a str>> {
    let mut parsed = BTreeMap::new();
    let mut args = args.iter().copied();
    while let Some(key) = args.next() {
        let value = if flags.contains(&key) {
            ""
        } else {
            ensure!(valued.contains(&key), "unknown option {key}");
            args.next()
                .filter(|v| !v.starts_with("--"))
                .with_context(|| format!("missing value for {key}"))?
        };
        ensure!(
            parsed.insert(key, value).is_none(),
            "duplicate option {key}"
        );
    }
    Ok(parsed)
}
fn lock_path(path: &str, override_path: Option<&str>) -> PathBuf {
    override_path.map_or_else(
        || Path::new(path).with_file_name("sunder.lock"),
        PathBuf::from,
    )
}
fn display_run(
    execution: sunder::runtime::Execution,
    contract: Option<&Digest>,
    json: bool,
) -> Result<ExitCode> {
    if execution.phase == "preparation" {
        return execution.into_result().map(|_| ExitCode::SUCCESS);
    }
    let failed = execution.failure.is_some();
    if json {
        let report = serde_json::json!({
            "schema_version": 1,
            "mode": if contract.is_some() {"locked"} else {"unlocked"},
            "contract_id": contract,
            "status": if failed {"terminated"} else {"completed"},
            "execution": execution,
            "usage": execution.observations.usage
        });
        println!("{report}");
    } else {
        let usage = &execution.observations.usage;
        if usage.dropped > 0 {
            println!(
                "Observations truncated: {} recorded, {} dropped",
                usage.recorded, usage.dropped
            );
        }
        if let Some(reason) = execution.failure {
            eprintln!(
                "Terminated during {} in {} ({reason})",
                execution.phase, execution.component
            );
        }
        show_outcome(execution.into_result()?);
    }
    Ok(if failed {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    })
}

fn run(args: &[&str]) -> Result<ExitCode> {
    match args {
        ["--help" | "-h"] => println!("{HELP}"),
        ["--version" | "-V"] => println!("sunder {}", env!("CARGO_PKG_VERSION")),
        [command, "--help" | "-h"] => {
            let description = match *command {
                "validate" => {
                    "Prepare local artifacts and check interfaces without initializing guests."
                }
                "inspect" => {
                    "List direct grants and potential indirect paths. Omit MANIFEST for the checkout demo."
                }
                "explain" => {
                    "Trace COMPONENT to protected-kv through approved bindings and direct grants."
                }
                "lock" => {
                    "Create a candidate beside MANIFEST as sunder.lock. Use --output to preserve an approval. --force replaces an existing file."
                }
                "verify" => {
                    "Check all declarations and bytes against sunder.lock or --lockfile. Pin a trusted sha256: digest with --expect-contract."
                }
                "inspect-lock" => {
                    "Read recorded declarations and authority offline, without checking artifacts."
                }
                "diff" => {
                    "Compare two records offline. With --check, exit 2 on changes, 0 on equality and 1 on error."
                }
                "run" => {
                    "Use --locked to verify sunder.lock or --lockfile before execution. Omitting --locked accepts current files. --sample takes 0..65535 (default 42)."
                }
                "demo" => {
                    "Run the unlocked storage example from the source checkout after building guests."
                }
                _ => bail!("unknown command {command}\n{HELP}"),
            };
            let usage = HELP
                .lines()
                .find_map(|line| {
                    line.split_once("sunder ")
                        .map(|(_, s)| s)
                        .filter(|s| s.split_whitespace().next() == Some(*command))
                })
                .context("missing command usage")?;
            println!("Usage: sunder {usage}\n\n{description}");
        }
        ["validate", path] => println!("Validated {}", Composition::load(path)?.name()),
        ["inspect", rest @ ..] => inspect(rest)?,
        ["lock", path, options @ ..] => {
            let options = parse_options(options, &["--force"], &["--output"])?;
            let output = lock_path(path, options.get("--output").copied());
            let force = options.contains_key("--force");
            let contract = Contract::from_composition(&Composition::load(path)?)?;
            contract.write(&output, force)?;
            println!("Generated {} in {}", contract.id(), output.display());
        }

        [cmd @ ("verify" | "run"), path, options @ ..] => {
            let flags: &[&str] = if *cmd == "run" { &["--locked"] } else { &[] };
            let keys: &[&str] = if *cmd == "run" {
                &["--lockfile", "--expect-contract", "--format", "--sample"]
            } else {
                &["--lockfile", "--expect-contract"]
            };
            let options = parse_options(options, flags, keys)?;
            let format = options.get("--format").copied().unwrap_or("text");
            ensure!(
                matches!(format, "text" | "json"),
                "unknown execution format"
            );
            let json = format == "json";
            let raw = options.get("--sample").copied().unwrap_or("42");
            let sample = raw
                .parse::<u16>()
                .ok()
                .filter(|_| raw.len() <= 5 && raw.bytes().all(|b| b.is_ascii_digit()))
                .context("--sample requires 1 to 5 decimal digits in 0..=65535")?;
            if *cmd == "run" && !options.contains_key("--locked") {
                ensure!(
                    !options.contains_key("--lockfile")
                        && !options.contains_key("--expect-contract"),
                    "contract options require --locked"
                );
                return display_run(invoke(Composition::load(path)?, sample), None, json);
            }
            let file = lock_path(path, options.get("--lockfile").copied());
            let pin = options
                .get("--expect-contract")
                .copied()
                .map(|s| Digest::try_from(s.to_owned()).map_err(wasmtime::Error::msg))
                .transpose()?;
            let expected = Contract::read(&file)?;
            let verified = Verified::verify(Path::new(path), &expected, pin.as_ref())?;
            if !json {
                println!("Verified {}", expected.id());
            }
            if *cmd == "run" {
                return display_run(
                    verified.report_with_sample(sample),
                    Some(expected.id()),
                    json,
                );
            }
        }
        ["inspect-lock", path] => {
            let lock = Contract::read(Path::new(path))?;
            println!(
                "Offline contract {}\n{}",
                lock.id(),
                serde_json::to_string_pretty(&lock)?
            );
            let graph = lock.graph();
            for id in graph.components() {
                for w in graph.authority(id)?.potential_indirect {
                    println!("Potential indirect authority for {id}: {}", w.capability);
                    witness(&w);
                }
            }
        }
        ["diff", previous, candidate, options @ ..] => {
            let options = parse_options(options, &["--check"], &["--format"])?;
            let check = options.contains_key("--check");
            let format = options.get("--format").copied().unwrap_or("text");
            ensure!(
                matches!(format, "text" | "json"),
                "unknown diff format {format}"
            );
            let previous = Contract::read(Path::new(previous))?;
            let candidate = Contract::read(Path::new(candidate))?;
            let diff = Diff::compare(&previous, &candidate);
            if format == "json" {
                println!("{}", serde_json::to_string_pretty(&diff)?);
            } else {
                print!("{diff}");
            }
            if check && !diff.changes.is_empty() {
                return Ok(ExitCode::from(2));
            }
        }
        ["demo", flags @ ..] if flags.len() <= 1 => {
            return display_run(
                run_unlocked(Composition::load(example(flags.first().copied())?)?),
                None,
                false,
            );
        }
        ["explain", path, id, cap] => {
            ensure!(*cap == WRITE, "unknown capability {cap}");
            let policy = Composition::load(path)?;
            let a = Graph::from_composition(&policy).authority(id)?;
            let direct = a.direct_grants.iter().any(|c| c == cap);
            let indirect = a.potential_indirect.iter().find(|w| w.capability == *cap);
            println!(
                "Component: {id}\nCapability: {cap}\nDirect grant: {direct}\nPotential indirect authority: {}",
                indirect.is_some()
            );
            if direct {
                println!("  {id} --[direct grant]--> {cap}");
            }
            if let Some(w) = indirect {
                witness(w);
            }
            if !direct && indirect.is_none() {
                println!("Unreachable");
            }
        }
        _ => bail!("{HELP}"),
    }
    Ok(ExitCode::SUCCESS)
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let args: Result<Vec<_>> = args
        .iter()
        .map(|s| s.to_str().context("arguments must be UTF-8"))
        .collect();
    match args.and_then(|a| run(&a)) {
        Ok(code) => code,
        Err(e) => {
            let message = sunder::diagnostic::bounded(format_args!("{e:#}"));
            eprintln!("sunder: {message}");
            ExitCode::FAILURE
        }
    }
}
