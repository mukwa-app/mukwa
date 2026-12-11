// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use jiff::civil::Date;
use uuid::Uuid;

use crate::{Money, store::Store};

pub struct Ledger {
    store: Box<dyn Store>,
}

impl Ledger {
    pub fn new(store: impl Store + 'static) -> Ledger {
        Ledger {
            store: Box::new(store),
        }
    }

    pub fn account_balance(&self, id: Uuid, date: Date) -> anyhow::Result<Money> {
        let accounts = self.store.fetch_accounts()?;
        let transactions = self.store.fetch_transactions()?;

        accounts
            .iter()
            .find(|a| a.id == id)
            .ok_or(anyhow::anyhow!("Account with id '{id}' not found"))?;

        let outflow: Money = transactions
            .iter()
            .filter(|t| t.sender_id == Some(id))
            .filter(|t| t.date <= date)
            .map(|t| t.amount)
            .sum();

        let inflow: Money = transactions
            .iter()
            .filter(|t| t.receiver_id == Some(id))
            .filter(|t| t.date <= date)
            .map(|t| t.amount)
            .sum();
        Ok(inflow - outflow)
    }
}
