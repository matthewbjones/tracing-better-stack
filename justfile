# Run cargo fmt and clippy for both features
lint: fmt clippy

# Format the code
fmt:
    cargo fmt --all

# Run clippy for all feature combinations
clippy:
    @echo "Running clippy with Logs (MessagePack) feature..."
    cargo clippy --all-targets --features logs-messagepack -- -D warnings
    @echo "Running clippy with Logs (JSON) feature..."
    cargo clippy --all-targets --features logs-json -- -D warnings
    @echo "Running clippy with Traces feature..."
    cargo clippy --all-targets --features traces -- -D warnings
    @echo "Running clippy with Logs (MessagePack) + Traces features..."
    cargo clippy --all-targets --features logs-messagepack,traces -- -D warnings

# Run tests for all feature combinations
test: test-logs-messagepack test-logs-json test-traces test-logs-traces

# Run tests for Logs (MessagePack) only
test-logs-messagepack:
    @echo "Testing with Logs (MessagePack) feature..."
    cargo test --features logs-messagepack

# Run tests for Logs (JSON) only
test-logs-json:
    @echo "Testing with Logs (JSON) feature..."
    cargo test --features logs-json

# Run tests for Traces only
test-traces:
    @echo "Testing with Traces feature..."
    cargo test --features traces

# Run tests for Logs + Traces
test-logs-traces:
    @echo "Testing with Logs (MessagePack) + Traces features..."
    cargo test --features logs-messagepack,traces

# Build the project with all feature combinations
build:
    @echo "Building with Logs (MessagePack) feature..."
    cargo build --features logs-messagepack
    @echo "Building with Logs (JSON) feature..."
    cargo build --features logs-json
    @echo "Building with Traces feature..."
    cargo build --features traces
    @echo "Building with Logs (MessagePack) + Traces features..."
    cargo build --features logs-messagepack,traces

# Build in release mode with all feature combinations
build-release:
    @echo "Building release with Logs (MessagePack) feature..."
    cargo build --release --features logs-messagepack
    @echo "Building release with Logs (JSON) feature..."
    cargo build --release --features logs-json
    @echo "Building release with Traces feature..."
    cargo build --release --features traces
    @echo "Building release with Logs (MessagePack) + Traces features..."
    cargo build --release --features logs-messagepack,traces

# Run all checks (format, lint, test, build)
check: fmt lint test build

# Clean build artifacts
clean:
    cargo clean

# Run examples (requires BETTER_STACK_TOKEN env var)
run-example example:
    cargo run --example {{example}}

# Build and test everything
ci: fmt-check lint test build-release

# Check if code is properly formatted (for CI)
fmt-check:
    cargo fmt --all -- --check

# Run tests with coverage for all features (requires cargo-tarpaulin)
coverage:
    @echo "Running coverage for Logs (MessagePack) feature..."
    cargo tarpaulin --features logs-messagepack --out Html --output-dir coverage-logs-messagepack
    @echo "Running coverage for Logs (JSON) feature..."
    cargo tarpaulin --features logs-json --out Html --output-dir coverage-logs-json
    @echo "Running coverage for Traces feature..."
    cargo tarpaulin --features traces --out Html --output-dir coverage-traces

# Publish to crates.io (dry run)
publish-dry:
    cargo publish --dry-run

# Publish to crates.io
publish:
    cargo publish
