mod csv_schemas;
mod registry;

use std::path::PathBuf;
use std::str::FromStr;

use anyhow::{Context, Result, bail};
use csv::Trim;

use crate::csv_schemas::{InputRow, OutputRow};
use crate::registry::{Registry, Transaction};

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();

    let Some(path) = args.get(1) else {
        bail!("Requires filepath as the first and only argument to the CSV with transaction log.");
    };

    if path.is_empty() {
        bail!("Requires filepath as the first and only argument to the CSV with transaction log.");
    }

    let path = PathBuf::from_str(path).context("Argument is not valid path to a file")?;

    let reader = csv::ReaderBuilder::new()
        .flexible(true)
        .has_headers(true)
        .trim(Trim::All)
        .from_path(&path)?;

    let mut registry = Registry::default();

    for row in reader.into_deserialize::<InputRow>() {
        let row = row?;

        let tx: Transaction = row.try_into()?;

        registry.apply_transaction(tx);
    }

    let mut writer = csv::WriterBuilder::new()
        .has_headers(true)
        .from_writer(std::io::stdout());

    for row in registry.into_iter_clients() {
        writer.serialize(OutputRow::new(row.0, row.1))?;
    }

    writer.flush()?;

    Ok(())
}
