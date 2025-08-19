# Traces Test Suite

This directory contains the test suite for the OpenTelemetry traces functionality of the tracing-better-stack crate.

## Test Files

### `config_tests.rs`
Tests for trace configuration and setup:
- Basic trace configuration creation
- Custom service name configuration
- Combined logs and traces configuration
- Various host format support
- Empty host/secret handling
- Multiple independent trace layers
- Guard shutdown behavior

**Status:** ✅ All 12 tests passing

### `span_tests.rs`
Tests for span creation and event handling:
- Span hierarchy and nesting
- Span attributes of various types
- Events at different log levels within spans
- Concurrent span creation
- Dynamic field addition
- Span follows relationships
- Error handling within spans
- Async context preservation
- Span record updates

**Status:** ✅ All 9 tests passing

### `base_tests.rs`
Integration tests for OTLP trace export (requires network mock):
- Basic trace export to OTLP endpoint
- Nested span relationships
- Concurrent trace export
- Trace attributes handling
- Error span handling
- Export failure handling
- Graceful shutdown with flush
- Custom service names
- Different span levels
- Span events
- Async span context

**Status:** ⚠️ Tests fail due to HTTPS/HTTP mismatch with mock server
- The production code correctly uses HTTPS for Better Stack endpoints
- Mock server only supports HTTP, causing connection failures
- These tests would work with a proper HTTPS mock or real endpoint

## Running the Tests

To run all trace tests:
```bash
cargo test --features traces traces::
```

To run only the passing tests:
```bash
cargo test --features traces traces::config_tests
cargo test --features traces traces::span_tests
```

## Test Coverage

The test suite covers:
1. **Configuration**: Various configuration scenarios and edge cases
2. **Span Management**: Creation, nesting, attributes, and relationships
3. **Event Handling**: Different log levels and dynamic fields
4. **Concurrency**: Multiple concurrent spans and async contexts
5. **Error Handling**: Error spans and recovery scenarios
6. **Lifecycle**: Initialization and graceful shutdown

## Notes

- The `base_tests.rs` file contains comprehensive integration tests that would validate actual OTLP export functionality
- The current limitation is that wiremock doesn't easily support HTTPS, which Better Stack requires
- In a production environment, these tests could be run against a test Better Stack account or with an HTTPS-capable mock server
- The configuration and span tests provide good coverage of the local functionality without requiring network calls