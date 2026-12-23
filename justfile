[windows]
set shell := ["powershell", "-c"]

# Create a new migration
[working-directory("crates/core")]
add-migration name:
    cargo run -p utils migrate new {{ name }}

migrate:
    cargo run -p utils migrate up

[working-directory("docs")]
serve-docs:
    uv run sphinx-autobuild manual dist/html

# Build the user manual as a PDF
[working-directory("docs")]
build-pdf:
    uv run sphinx-build -M simplepdf manual dist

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
