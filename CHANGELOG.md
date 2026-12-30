## (unreleased)

- Added the net worth bar chart.
- Ready to budget now only includes transactions upto the current month. 
- Added date format setting.
- Added horizontal scrollbars to scrollable content.
- Added quick assign popup.
- Fixed a bug where transactions of deleted accounts were still visible.
- Added a breakdown section in the sidebar on the spending page. The breakdown should make the budgeted money
  more clear.

## 0.4.2 - 2026-12-02

- Category combo boxes display the amount of money left to spend.
- Transactions invert when entering a negative inflow or outflow, e.g. entering a negative amount flips an
  expense into an income.
- Fixed ready to budget not updating after creating an account.
- Fixed correction transactions being included in the ready to budget amount.

## 0.4.1 - 2026-11-24

- Added new keyboard shortcuts.
    - `delete` or `backspace`: Delete selected transactions.
- Added scrollbars to the comboboxes, transaction table and spending page.
- Fixed the app crashing when trying to rename a category group.
- Fixed a bug where money moved from a category to a credit payment category was more than the assigned amount.

## 0.4.0 - 2026-11-17

- Added dark mode.
- Money assigned to a budget now carries over into future months.
- Budgets now show a negative balance when overspent instead of showing 0.
- Added a button to close the budget target sidebar.
- Added a button to audit an account. Auditing an account lets you confirm whether the bank account balance
  matches the account balance in Mukwa. If it does then the account is audited, if not then a correction
  transaction can be made which will make the two account balances match. Audited transactions are hidden
  so that you don't have to worry about them.
- Fixed a bug where the pie chart was not drawing when there were no transactions in the current month.

## 0.3.2 - 2026-10-30

- Windows: Added download progress bar.
- Added transaction search box.
- Fixed left to budget amount not updating when clicking the assign button.

## 0.3.1 - 2026-10-22

- Fixed transactions without categories not being shown in analytics.
- Fixed the app crashing when trying to import transactions from a csv file.

## 0.3.0 - 2026-10-20

- Added budget targets. Budget targets help you plan the amount of money you want to spend each month.
- Mukwa now automatically updates itself on Windows.

### Bug fixes

- Fixed the account balance not updating when creating or editing transactions.
- Fixed an issue where the account combobox was not working when creating transactions.
- Fixed the broken combobox in the create account dialog.
- Fixed the sidebar account balances not updating when creating or editing transactions.
- Fixed the buggy text in the payee column when creating a new transaction.
- Fixed a bug on the analytics page where the total spent was not updating when filtering categories.

## 0.2.4 - 2026-10-10

- Fixed an issue where combobox items were not being selected when clicked.

## 0.2.3 - 2026-10-10

- Fixed an issue where budgets were not being created when changing months on the spending page.
- Added checkboxes for selecting transactions.
    - Added button to delete selected transactions.

## 0.2.2 - 2026-10-07

- Fixed incorrect left to budget calculation. Transfers to credit accounts are no longer subtracted from the left to
  budget amount.

## 0.2.1 - 2026-10-04

- Added support for filtering categories on the analytics page.
- Fixed the left to budget amount not updating when editing budgets.

### Windows

- Fixed the title bar not maximising when double-clicked.
- Fixed minimise window button closing the window.

## 0.2.0 - 2026-09-21

- Added support for importing transactions from CSV files.
- Added a custom title bar on Windows.
- Added a "Credit payments" auto category group. Every credit account will get its own category in the "Credit payments"
  group for tracking payments.
- The spending page now displays how much money is available to assign.

## 0.1.2 - 2026-09-04

- Fixed category text field not working
- Added support for deleting accounts

## 0.1.1 - 2026-08-30

- Fixed transfers not showing on the receiving account.
- Fixed category alignment on spending page.
- Overspent budgets now show a red progress bar.
- Fixed incorrect total spent amount on analytics page.
- Improved budget helper text
    - Overspent categories will show "Overspent ... of ...".
    - Fully spent categories will show "Fully spent".
