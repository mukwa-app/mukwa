[windows]
set shell := ["powershell", "-c"]

# Create a new migration
[working-directory("crates/core")]
add-migration name:
    cargo run -p utils migrate new {{ name }}

migrate:
    cargo run -p utils migrate up

serve-docs:
    sphinx-autobuild docs docs/_build/html --open-browser

# Run the app
run:
    cargo run --bin mukwa

# Run the property tester
simulacrum:
    cargo run --bin simulacrum

lint:
    cargo clippy --all-targets

bundle-windows:
    scripts/bundle-windows.ps1
