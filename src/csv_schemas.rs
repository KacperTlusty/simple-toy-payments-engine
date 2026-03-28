use anyhow::{Context, Error, anyhow as error};
use serde::{Deserialize, Serialize};

use crate::registry::{ClientAccount, Transaction};

#[derive(Debug, Deserialize)]
pub struct InputRow {
    #[serde(rename = "type")]
    tx_type: String,
    client: u16,
    tx: u32,
    amount: Option<f64>,
}

impl TryFrom<InputRow> for Transaction {
    type Error = Error;

    fn try_from(value: InputRow) -> Result<Self, Self::Error> {
        match value.tx_type.as_str() {
            "deposit" => Ok(Transaction::Deposit {
                client: value.client,
                tx: value.tx,
                amount: value
                    .amount
                    .ok_or(Error::msg("Missing amount column for transaction"))?,
            }),
            "withdrawal" => Ok(Transaction::Withdrawal {
                client: value.client,
                tx: value.tx,
                amount: value
                    .amount
                    .ok_or(Error::msg("Missing amount column for transaction"))?,
            }),
            "dispute" => Ok(Transaction::Dispute {
                client: value.client,
                tx: value.tx,
            }),
            "resolve" => Ok(Transaction::Resolve {
                client: value.client,
                tx: value.tx,
            }),
            "chargeback" => Ok(Transaction::Chargeback {
                client: value.client,
                tx: value.tx,
            }),
            invalid_type => Err(error!("Invalid transaction type: {invalid_type}")),
        }
        .with_context(|| "Parsing row: {value:?} failed.")
    }
}

#[derive(Debug, Serialize)]
pub struct OutputRow {
    pub client: u16,
    pub available: f64,
    pub held: f64,
    pub total: f64,
    pub locked: bool,
}

impl OutputRow {
    pub fn new(client: u16, account: ClientAccount) -> Self {
        Self {
            client,
            available: account.available,
            held: account.held,
            total: account.total,
            locked: account.locked,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::csv_schemas::InputRow;
    use crate::registry::Transaction;

    fn build_row(tx_type: &str, client: u16, tx: u32, amount: Option<f64>) -> InputRow {
        InputRow {
            tx_type: tx_type.to_string(),
            client,
            tx,
            amount,
        }
    }

    #[test]
    fn parse_from_raw_row() {
        let invalid_rows = vec![
            build_row("deposit", 1, 1, None),
            build_row("withdraw", 1, 1, None),
            build_row("random_name", 1, 1, None),
            build_row("", 1, 1, None),
        ];

        for invalid_row in invalid_rows {
            assert!(Transaction::try_from(invalid_row).is_err());
        }
    }
}
