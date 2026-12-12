//! Consume only the reviewed recorder. The application owns units and validity.
use std::path::Path;
use sunder::contract::{Contract, Verified};
use wasmtime::{Result, ensure, error::Context};

fn main() -> Result<()> {
    let raw: u16 = std::env::args()
        .nth(1)
        .context("expected ADC reading")?
        .parse()?;
    ensure!(raw <= 4095, "expected a 12-bit ADC reading");
    let dir = Path::new("examples/moisture");
    let approved = Contract::read(&dir.join("update.lock"))?;
    let verified = Verified::verify(&dir.join("update.toml"), &approved, None)?;
    let outcome = verified.report_with_sample(raw).into_result()?;
    let percent = outcome.receipt.context("reading rejected")?;
    ensure!(
        percent <= 100 && outcome.observations.values.get(&1) == Some(&percent),
        "invalid recorder output"
    );
    println!("Soil moisture: {percent}%");
    Ok(())
}
