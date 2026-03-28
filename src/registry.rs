use std::collections::HashMap;
use std::collections::hash_map::IntoIter;

use serde::Serialize;

#[derive(Debug)]
pub enum Transaction {
    Deposit { client: u16, tx: u32, amount: f64 },
    Withdrawal { client: u16, tx: u32, amount: f64 },
    Dispute { client: u16, tx: u32 },
    Resolve { client: u16, tx: u32 },
    Chargeback { client: u16, tx: u32 },
}

#[derive(Debug)]
pub struct RegistredTransaction {
    client: u16,
    amount: f64,
    under_dispute: bool,
}

#[derive(Debug, Default)]
pub struct Registry {
    clients: HashMap<u16, ClientAccount>,
    transactions: HashMap<u32, RegistredTransaction>,
}

impl Registry {
    pub fn into_iter_clients(self) -> IntoIter<u16, ClientAccount> {
        self.clients.into_iter()
    }
}

impl Registry {
    pub fn apply_transaction(&mut self, tx: Transaction) {
        match tx {
            Transaction::Deposit { client, tx, amount } => {
                if self.transactions.contains_key(&tx) {
                    return;
                }

                let client_acc = self.clients.entry(client).or_default();

                client_acc.deposit(amount);
                self.transactions.insert(
                    tx,
                    RegistredTransaction {
                        client,
                        amount,
                        under_dispute: false,
                    },
                );
            }
            Transaction::Withdrawal { client, amount, tx } => {
                if self.transactions.contains_key(&tx) {
                    return;
                }

                let client_acc = self.clients.entry(client).or_default();

                if client_acc.available < amount {
                    return;
                }
                client_acc.withdraw(amount);
            }
            Transaction::Dispute { client, tx } => {
                if let Some(tx) = self.transactions.get_mut(&tx) {
                    if tx.client != client {
                        return;
                    }

                    let Some(client_acc) = self.clients.get_mut(&client) else {
                        return;
                    };

                    if tx.under_dispute {
                        return;
                    }

                    client_acc.held(tx.amount);
                    tx.under_dispute = true;
                }
            }
            Transaction::Resolve { client, tx } => {
                if let Some(tx) = self.transactions.get_mut(&tx) {
                    if !tx.under_dispute {
                        return;
                    }

                    let Some(client_acc) = self.clients.get_mut(&client) else {
                        return;
                    };

                    client_acc.release(tx.amount);
                    tx.under_dispute = false;
                }
            }
            Transaction::Chargeback { client, tx } => {
                if let Some(tx) = self.transactions.get_mut(&tx) {
                    if !tx.under_dispute {
                        return;
                    }

                    let Some(client_acc) = self.clients.get_mut(&client) else {
                        return;
                    };

                    client_acc.chargeback(tx.amount);
                    tx.under_dispute = false;
                }
            }
        }
    }
}

#[derive(Debug, Default, Serialize, PartialEq)]
pub struct ClientAccount {
    pub available: f64,
    pub held: f64,
    pub total: f64,
    pub locked: bool,
}

impl ClientAccount {
    fn deposit(&mut self, value: f64) {
        self.available += value;
        self.total += value;
    }

    fn withdraw(&mut self, amount: f64) {
        self.available -= amount;
        self.total -= amount;
    }

    fn held(&mut self, amount: f64) {
        self.available -= amount;
        self.held += amount;
    }

    fn release(&mut self, amount: f64) {
        self.available += amount;
        self.held -= amount;
    }

    fn chargeback(&mut self, amount: f64) {
        self.held -= amount;
        self.total -= amount;
        self.locked = true
    }
}

#[cfg(test)]
mod tests {
    use crate::registry::ClientAccount;

    #[test]
    fn basic_operations_on_account() {
        let mut account = ClientAccount::default();

        account.deposit(3.0);

        assert_eq!(
            account,
            ClientAccount {
                available: 3.0,
                held: 0.0,
                total: 3.0,
                locked: false
            }
        );

        account.withdraw(1.0);

        assert_eq!(
            account,
            ClientAccount {
                available: 2.0,
                held: 0.0,
                total: 2.0,
                locked: false
            }
        );

        account.held(1.0);

        assert_eq!(
            account,
            ClientAccount {
                available: 1.0,
                held: 1.0,
                total: 2.0,
                locked: false
            }
        );

        account.release(1.0);

        assert_eq!(
            account,
            ClientAccount {
                available: 2.0,
                held: 0.0,
                total: 2.0,
                locked: false
            }
        );

        account.held(1.0);

        assert_eq!(
            account,
            ClientAccount {
                available: 1.0,
                held: 1.0,
                total: 2.0,
                locked: false
            }
        );

        account.chargeback(1.0);

        assert_eq!(
            account,
            ClientAccount {
                available: 1.0,
                held: 0.0,
                total: 1.0,
                locked: true
            }
        );
    }
}
