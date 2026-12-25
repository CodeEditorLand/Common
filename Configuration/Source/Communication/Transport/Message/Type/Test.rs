//! # Transport::Type::Test: enum round-trip and detector
//!
//! ## Contract
//!
//! - Proves `AsString` returns the four canonical spellings, `FromStr` accepts
//!   them case-insensitively and refuses `"invalid"`, and the default detector
//!   lists `gRPC`.
//! - `MUST NOT` accept an invalid transport spelling: the parse test pins
//!   `Err`.
//!
//! ## Limits
//!
//! - Test-only; it asserts no transport behaviour.
//! - Test identities: `TestTransportTypeAsString`,
//!   `TestTransportTypeFromString`, `TestDefaultDetector`.

mod TestTransportTypeAsString;

mod TestTransportTypeFromString;

mod TestDefaultDetector;
