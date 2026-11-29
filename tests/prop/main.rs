// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Wakunguma Kalimukwa

//! Property based fuzz testing

use clap::Parser;
use fastrand::Rng;
use i_slint_backend_testing::{
    AccessibleRole, ElementHandle, ElementRoot, send_key_combo, send_keyboard_string_sequence,
};
use mukwa::ui::{self, CategoryState, GroupKind, MainWindow, TransactionState};
use mukwa::ui::{AccountState, Settings};
use mukwa::{SettingsStore, controllers, testing::*};
use mukwa_core::create_test_db;
use mukwa_core::fmt::CurrencyFormatter;
use mukwa_core::service::Service;
use mukwa_core::{Currency, Money};
use slint::{
    ComponentHandle, Model, SharedString, ToSharedString,
    platform::{Key, PointerEventButton},
};
use std::fmt::Debug;
use std::panic;
use std::str::FromStr;
use std::{fs, path::PathBuf};
use tracing::{debug, trace, trace_span};
use tracing_subscriber::EnvFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;
use uuid::Uuid;

#[derive(Debug, Clone)]
enum Action {
    CreateTransaction(CreateTransaction),
    CreateAccount(CreateAccount),
    EditOutflow(EditOutflow),
    EditNote(EditNote),
    CreateCategoryGroup(CreateCategoryGroup),
    CreateCategory(CreateCategory),
}

#[derive(Debug, Clone)]
struct CreateCategory;

impl CreateCategory {
    fn execute(&self, app: &MainWindow, rng: &mut Rng) {
        let _span = trace_span!("CreateCategory").entered();
        let root_element = app.root_element();
        root_element.find_by_accessible_label("Spending").click();

        let state: CategoryState = app.global();
        let groups_len = state.get_category_groups().iter().len();
        if groups_len < 2 {
            trace!("Returning as there are no available category groups");
            return;
        }

        let categories_len = state.get_categories().iter().len();
        let group_items = root_element.find_all_by_type_name("CategoryGroupItem");
        // TODO: test that the category is created in the group as well
        let item = &group_items[rng.usize(1..group_items.len())];
        item.find_by_accessible_label("Create category").click();

        let name = gen_string(rng);
        send_keyboard_string_sequence(app, &name);

        let cancel = rng.f32() <= 0.3;
        if cancel {
            root_element.find_by_accessible_label("Cancel").click();
            let categories: Vec<_> = state.get_categories().iter().collect();
            trace!("Cancelled create category form");
            assert_eq!(categories.len(), categories_len);
            return;
        }

        root_element.find_by_accessible_label("Confirm").click();
        let categories: Vec<_> = state.get_categories().iter().collect();
        assert_eq!(categories.len(), categories_len + 1);
        let category_items = root_element.find_all_by_type_name("CategoryItem");
        // TODO: test that the budget is 0
        let category_id = &categories.last().unwrap().id;
        assert_eq!(category_items.len(), categories_len + 1);
        let category_item = root_element.find_by_accessible_id(category_id);

        assert_eq!(
            category_item
                .find_by_id("CategoryItem::title")
                .find_by_type_name("Text")
                .accessible_label()
                .unwrap(),
            name
        );
        trace!(name = name, "Created new category");
    }
}

#[derive(Debug, Clone)]
struct CreateCategoryGroup;

impl CreateCategoryGroup {
    fn execute(&self, app: &MainWindow, rng: &mut Rng) {
        let _span = trace_span!("CreateCategoryGroup").entered();
        let root_element = app.root_element();
        root_element.find_by_accessible_label("Spending").click();
        root_element
            .find_by_accessible_label("New category group")
            .click();

        let name = gen_string(rng);
        send_keyboard_string_sequence(app, &name);

        let category_state: CategoryState = app.global();
        let groups_len = category_state.get_category_groups().iter().len();
        let cancel = rng.f32() <= 0.1;
        if cancel {
            root_element.find_by_accessible_label("Cancel").click();
            let groups: Vec<_> = category_state.get_category_groups().iter().collect();
            trace!("Cancelled create category group form");
            assert_eq!(groups.len(), groups_len);
            return;
        }

        root_element.find_by_accessible_label("Confirm").click();
        let groups: Vec<_> = category_state.get_category_groups().iter().collect();
        assert_eq!(groups.len(), groups_len + 1);
        let group = &groups[groups.len() - 1];
        assert_eq!(group.title, name);
        assert_eq!(group.kind, GroupKind::Standard);

        let group_items = root_element.find_all_by_type_name("CategoryGroupItem");
        let new_item = group_items.last().unwrap();
        assert_eq!(
            new_item
                .find_by_id("CategoryGroupItem::group-text-field")
                .find_by_type_name("Text")
                .accessible_label()
                .unwrap(),
            name,
        );

        trace!(name = name, "Created category group");
    }
}

/// Creates a transaction and verifies its creating using the following steps:
/// - Click the "New" button and open the transaction form.
/// - Randomly pick the account.
/// - Enter a random amount in the outflow textfield.
/// - Click the "Save" button and submit the form.
#[derive(Debug, Clone)]
struct CreateTransaction;

impl CreateTransaction {
    fn execute(&self, app: &MainWindow, rng: &mut Rng) {
        // TODO: test that the new transaction is visible
        let _span = trace_span!("CreateTransaction").entered();
        let root_element = app.root_element();
        root_element
            .find_by_accessible_label("All accounts")
            .click();

        let transaction_state: TransactionState = app.global();
        let amount = Money::new(rng.i64(0..));
        let transaction_page = ElementHandle::find_by_element_type_name(app, "TransactionPage")
            .next()
            .unwrap();
        transaction_page
            .query_descendants()
            .match_accessible_role(AccessibleRole::Button)
            .match_accessible_label("New")
            .find_first()
            .unwrap()
            .mock_single_click(PointerEventButton::Left);

        assert!(
            transaction_page
                .query_descendants()
                .match_type_name("NewTransactionRow")
                .find_first()
                .is_some()
        );

        let new_transaction_row = transaction_page
            .query_descendants()
            .match_type_name("NewTransactionRow")
            .find_first()
            .unwrap();

        let account_state: AccountState = app.global();
        let accounts: Vec<_> = account_state.get_accounts().iter().collect();

        if accounts.is_empty() {
            let transactions_len = transaction_state.get_transactions().iter().len();
            let all_transactions_len = transaction_state.get_all_transactions().iter().len();
            new_transaction_row
                .query_descendants()
                .match_accessible_role(AccessibleRole::Button)
                .match_accessible_label("Save")
                .find_first()
                .unwrap()
                .mock_single_click(PointerEventButton::Left);

            assert_eq!(
                transaction_state.get_transactions().iter().len(),
                transactions_len
            );
            assert_eq!(
                transaction_state.get_all_transactions().iter().len(),
                all_transactions_len
            );
            return;
        }

        let account_id = if accounts.len() > 1 {
            let account_cell = new_transaction_row
                .query_descendants()
                .match_type_name("AccountCell")
                .find_first()
                .unwrap();
            account_cell.mock_single_click(PointerEventButton::Left);

            let combobox = find_by_type_name(&account_cell, "ComboBox");
            assert!(
                combobox.accessible_expanded().unwrap(),
                "AccountCell ComboBox did not open"
            );

            let account_options = account_cell
                .query_descendants()
                .match_accessible_role(AccessibleRole::ListItem)
                .find_all();

            let account_option = rng.choice(account_options).unwrap();
            let account_id = account_option.accessible_id().unwrap();
            account_option.invoke_accessible_default_action();
            assert!(
                account_cell
                    .query_descendants()
                    .match_type_name("ComboBox")
                    .find_first()
                    .is_none(),
                "AccountCell ComboBox did not close"
            );
            account_id
        } else {
            accounts[0].id.to_shared_string()
        };

        let outflow_cell = new_transaction_row
            .query_descendants()
            .match_id("NewTransactionRow::outflow-cell")
            .find_first()
            .unwrap();

        outflow_cell.mock_single_click(PointerEventButton::Left);
        // Clear the text field first
        i_slint_backend_testing::send_key_combo(
            app,
            [
                Key::RightArrow,
                Key::RightArrow,
                Key::RightArrow,
                Key::RightArrow,
                Key::Backspace,
                Key::Backspace,
                Key::Backspace,
            ],
        );

        // TODO: Implement better random number inputs
        i_slint_backend_testing::send_keyboard_string_sequence(app, &amount.to_string());
        i_slint_backend_testing::send_key_combo(app, [Key::Return]);

        new_transaction_row
            .query_descendants()
            .match_accessible_role(AccessibleRole::Button)
            .match_accessible_label("Save")
            .find_first()
            .unwrap()
            .mock_single_click(PointerEventButton::Left);

        assert!(
            transaction_page
                .query_descendants()
                .match_type_name("NewTransactionRow")
                .find_first()
                .is_none()
        );

        trace!(amount=?amount,account_id=?account_id,"Created new transaction");

        let mut transactions: Vec<_> = transaction_state.get_transactions().iter().collect();
        let mut all_transactions: Vec<_> =
            transaction_state.get_all_transactions().iter().collect();

        transactions.sort_by(|a, b| {
            a.id.parse::<Uuid>()
                .unwrap()
                .cmp(&b.id.parse().unwrap())
                .reverse()
        });
        all_transactions.sort_by(|a, b| {
            a.id.parse::<Uuid>()
                .unwrap()
                .cmp(&b.id.parse().unwrap())
                .reverse()
        });

        let assert_transaction = |transaction: &ui::Transaction| {
            assert_eq!(transaction.account_id, account_id);
            assert_eq!(transaction.outflow, amount.to_shared_string());
        };
        assert_transaction(&all_transactions[0]);
        assert_transaction(&transactions[0]);
    }
}

#[derive(Debug, Clone)]
struct EditNote;

impl EditNote {
    fn execute(&self, app: &MainWindow, rng: &mut Rng) {
        let _span = trace_span!("EditNote").entered();
        let root_element = app.root_element();
        root_element
            .find_by_accessible_label("All accounts")
            .click();

        let transactions = find_all_by_type_name(&root_element, "TransactionRow");
        if transactions.is_empty() {
            return;
        }

        let transaction = rng.choice(&transactions).unwrap();
        let transaction_id = transaction.accessible_id().unwrap();
        let note_cell = transaction.find_by_type_name("NoteCell");
        let note = gen_string(rng);
        // Active text field
        note_cell.click();

        // Clear the text field
        note_cell.click();
        note_cell.click();
        note_cell.click();
        send_key_combo(app, [Key::Backspace]);

        send_keyboard_string_sequence(app, &note);
        send_key_combo(app, [Key::Return]);

        let transaction_state: TransactionState = app.global();
        let transaction = transaction_state
            .get_all_transactions()
            .iter()
            .find(|t| t.id == transaction_id)
            .unwrap();
        assert_eq!(&transaction.note, &note);
        trace!(note = note, "Edited transaction note");
    }
}

#[derive(Debug, Clone)]
struct EditOutflow;

impl EditOutflow {
    fn execute(&self, app: &MainWindow, rng: &mut Rng) {
        let _span = trace_span!("EditOutflow").entered();
        // TODO: check negative values
        // TODO: test that the balance in the transaction changes
        // TODO: negative outflow converts to expense
        let root_element = app.root_element();
        root_element
            .find_by_accessible_label("All accounts")
            .click();

        let state: TransactionState = app.global();
        let transactions: Vec<_> = state.get_all_transactions().iter().collect();
        if transactions.is_empty() {
            return;
        }

        let transactions = find_all_by_type_name(&root_element, "TransactionRow");
        let transaction = rng.choice(&transactions).unwrap();
        let transaction_id = transaction.accessible_id().unwrap();

        let amount = gen_money_string(rng);
        let outflow_cell = find_by_id(transaction, "TransactionRow::outflow-cell");
        outflow_cell.mock_single_click(PointerEventButton::Left);
        // Clear the text field
        outflow_cell.mock_single_click(PointerEventButton::Left);
        outflow_cell.mock_single_click(PointerEventButton::Left);
        send_key_combo(app, [Key::Backspace]);
        send_keyboard_string_sequence(app, &amount);
        let text_input = outflow_cell
            .query_descendants()
            .match_accessible_role(AccessibleRole::TextInput)
            .find_first()
            .unwrap();
        assert_eq!(text_input.accessible_value().unwrap(), &amount);
        send_key_combo(app, [Key::Return]);

        trace!(amount=?amount,transaction_id=?transaction_id,"Edited outflow");
    }
}

#[derive(Debug, Clone)]
struct CreateAccount;

impl CreateAccount {
    fn execute(&self, app: &MainWindow, rng: &mut Rng) {
        let _span = trace_span!("CreateAccount").entered();
        let state: AccountState = app.global();
        let accounts_len = state.get_accounts().iter().len();
        let balance = gen_money_string(rng);
        let name = gen_string(rng);

        let root_element = app.root_element();
        find_by_accessible_label(&root_element, "Create account")
            .mock_single_click(PointerEventButton::Left);
        find_by_id(&root_element, "CreateAccountDialog::name")
            .mock_single_click(PointerEventButton::Left);

        i_slint_backend_testing::send_keyboard_string_sequence(app, &name);
        i_slint_backend_testing::send_keyboard_string_sequence(app, &SharedString::from(Key::Tab));
        i_slint_backend_testing::send_keyboard_string_sequence(app, &balance);

        find_by_id(&root_element, "CreateAccountDialog::create-account")
            .mock_single_click(PointerEventButton::Left);

        // TODO: assert that the elements are not visible

        assert!(
            ElementHandle::find_by_element_id(app, "CreateAccountDialog::create-account")
                .next()
                .is_none(),
            "CreateAccountDialog::create-account should not be visible"
        );

        let accounts: Vec<_> = state.get_accounts().iter().collect();
        assert_eq!(
            accounts.len(),
            accounts_len + 1,
            "Test should have created a new account"
        );

        let account = &accounts[accounts.len() - 1];
        assert_eq!(account.name, name);
        if let Ok(balance) = Money::from_str(&balance) {
            assert_eq!(account.balance, balance.to_string());
        } else {
            assert_eq!(account.balance, Money::ZERO.to_string());
        }
        trace!(name=name,balance=?balance,"Created account");
    }
}

pub struct TestRunner {
    rng: Rng,
    app: MainWindow,
    service: Service,
    succeeded: bool,
    current_run: u32,
    seed: u64,
    max_runs: u32,
    actions: Vec<Action>,
}

impl TestRunner {
    fn new(seed: u64, max_runs: u32, actions: Vec<Action>) -> TestRunner {
        let service = Service::new(create_test_db());
        let app = MainWindow::new().unwrap();
        let settings = SettingsStore::open_in_memory();
        controllers::bind_all(&app, &service, &settings).unwrap();

        TestRunner {
            rng: Rng::with_seed(seed),
            app,
            service,
            max_runs,
            succeeded: false,
            current_run: 0,
            seed,
            actions,
        }
    }

    fn step(&mut self) {
        let rng = &mut self.rng;
        for _ in 0..rng.u8(1..=10) {
            match &self.actions[rng.usize(0..self.actions.len())] {
                Action::CreateTransaction(act) => act.execute(&self.app, rng),
                Action::EditOutflow(act) => act.execute(&self.app, rng),
                Action::CreateAccount(act) => act.execute(&self.app, rng),
                Action::EditNote(act) => act.execute(&self.app, rng),
                Action::CreateCategoryGroup(act) => act.execute(&self.app, rng),
                Action::CreateCategory(act) => act.execute(&self.app, rng),
            }
        }
    }

    fn assert_invariants(&self) -> mukwa::Result<()> {
        // Assert that the left to budget in the UI matches the one from the service
        let settings: Settings = self.app.global();
        let currency = Currency::from_str(&settings.get_currency_code())?;
        let formatter = CurrencyFormatter::with_currency(currency);
        let left_to_assign = self.service.left_to_assign()?;
        let root_element = self.app.root_element();
        root_element.find_by_accessible_label("Spending").click();
        assert_eq!(
            root_element
                .find_by_id("SpendingPageBody::left-to-budget-amount")
                .accessible_label()
                .unwrap(),
            formatter.format_money(left_to_assign)?
        );
        Ok(())
    }

    fn run(&mut self) -> mukwa::Result<()> {
        let state: AccountState = self.app.global();
        state.invoke_create_account(
            "My account".to_shared_string(),
            ui::AccountType::Cash,
            "".to_shared_string(),
        );
        state.invoke_load_accounts();

        for run in 1..=self.max_runs {
            self.current_run = run;
            self.step();
            self.assert_invariants()?;
        }

        self.succeeded = true;
        Ok(())
    }
}

impl Drop for TestRunner {
    fn drop(&mut self) {
        if self.succeeded {
            return;
        }

        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("test-output")
            .join(format!("test-{}", self.seed));
        let _ = fs::create_dir_all(&dir);

        let mut content = format!("Seed: {}\n", self.seed);
        content += &format!("Failed on run: {}", self.current_run);

        let path = dir.join("state.txt");
        fs::write(&path, content).unwrap();

        let _ = self.service.vacuum(dir.join("data.sqlite"));
        eprintln!("Saved test state to {}", dir.display());
    }
}

#[derive(Parser)]
struct Cli {
    #[arg(long)]
    seed: Option<u64>,
    #[arg(long, default_value = "3")]
    max_runs: u32,
    #[arg(short, long, default_value = "false")]
    verbose: bool,
}

fn gen_string(rng: &mut Rng) -> String {
    let mut alphabet = b"abcdefg ".to_vec();
    rng.shuffle(&mut alphabet);

    let count = rng.usize(1..=alphabet.len());
    alphabet.truncate(count);

    let mut result = vec![];
    let count = rng.usize(0..8);
    for _ in 0..count {
        result.push(alphabet[rng.usize(0..alphabet.len())]);
    }
    String::from_utf8(result).unwrap()
}

fn gen_money_string(rng: &mut Rng) -> String {
    let mut alphabet = b"0123456789".to_vec();
    rng.shuffle(&mut alphabet);

    let count = rng.usize(1..=alphabet.len());
    alphabet.truncate(count);

    let mut result = vec![];
    let count = rng.usize(0..8);
    for _ in 0..count {
        result.push(alphabet[rng.usize(0..alphabet.len())]);
    }
    if rng.bool() && !result.is_empty() {
        result.insert(rng.usize(0..result.len()), b"."[0]);
    }
    String::from_utf8(result).unwrap()
}

fn run(seed: u64, max_runs: u32) {
    let mut rng = Rng::with_seed(seed);
    let actions = [
        Action::CreateAccount(CreateAccount),
        Action::EditOutflow(EditOutflow),
        Action::CreateTransaction(CreateTransaction),
        Action::EditNote(EditNote),
        Action::CreateCategoryGroup(CreateCategoryGroup),
        Action::CreateCategory(CreateCategory),
    ];

    // Pick a random subset of actions
    let len = rng.usize(1..=actions.len());
    let mut actions = rng.choose_multiple(actions, len);

    debug!("Action set: {:?}", actions);
    let result = panic::catch_unwind(|| {
        let mut runner = TestRunner::new(seed, max_runs, actions.clone());
        runner.run().unwrap();
    });

    if result.is_ok() {
        println!("No errors found");
        return;
    }

    println!("Shrinking action set...");
    // TODO: run in reverse as well to isolate more
    while actions.len() > 1 {
        let mut new_actions = actions.clone();
        new_actions.pop();
        let result = panic::catch_unwind(|| {
            let mut runner = TestRunner::new(seed, max_runs, new_actions.clone());
            runner.run().unwrap();
        });

        if result.is_ok() {
            break;
        }
        actions = new_actions;
    }

    println!("The failing set of actions is {:?}", actions);
    std::process::exit(1);
}

fn main() -> mukwa_core::Result<()> {
    let cli = Cli::parse();
    let seed = cli.seed.unwrap_or(fastrand::u64(..));
    if cli.verbose {
        let std_io_layer = tracing_subscriber::fmt::layer()
            .without_time()
            .with_writer(std::io::stdout);

        let level = "warn,simulacrum=trace";
        tracing_subscriber::registry()
            .with(EnvFilter::new(level))
            .with(std_io_layer)
            .init();
    }

    println!("Running test runner with seed {seed}");
    println!("To re-run this test use the command:");
    println!("cargo run --bin simulacrum -- --seed {seed}");

    i_slint_backend_testing::init_no_event_loop();
    run(seed, cli.max_runs);
    Ok(())
}
