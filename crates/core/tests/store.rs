// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

use mukwa_core::store::LocalStore;

#[test]
fn amount_assigned() -> mukwa_core::Result<()> {
    let store = LocalStore::open_in_memory()?;
    Ok(())
}
