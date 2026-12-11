// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use jiff::{ZonedDateTime, civil::Date};
use mukwa_core::{ledger::Ledger, store::LocalStore};
use uuid::Uuid;

#[test]
fn account_balance_excludes_other_accounts() -> anyhow::Result<()> {
    todo!()
}

#[test]
fn account_balance_returns_err_on_account_not_found() -> anyhow::Result<()> {
    let store = LocalStore::open_in_memory()?;
    let ledger = Ledger::new(store);
    assert!(
        ledger
            .account_balance(Uuid::now_v7(), ZonedDateTime::now().date())
            .is_err()
    );
    anyhow::Ok(())
}
