# Developing Tropical

Use stable Rust, cargo fmt --all, cargo clippy --workspace --all-targets -- -D warnings and cargo test --workspace. On Linux build the CLI with cargo build and run python3 tests/integration.py. Use temporary fixtures for fault injection. Never force a real provider to exhaust quota.

Keep provider-specific protocols in tropical-providers. Verify changes against local help and public documentation. Preserve user authentication and configuration. Avoid logging raw provider data. Maintain the allowlist, review and cooldown gates on every execution path. Keep projection changes and their corresponding events in one transaction. Document actual verification coverage separately from simulations.
