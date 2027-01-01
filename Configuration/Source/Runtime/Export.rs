//! # Common::Export: Common's custom export dialect
//!
//! ## Contract
//!
//! - `DIALECT::Const`: `common.contract@0.1|contract,dto`, the dialect Common
//!   owns for its service contracts and DTO vocabulary beyond the Assembly
//!   capabilities.
//! - `EXPORTS::Const`: the payload contracts for `contract` and `dto`, in the
//!   Exchange `operation|inputs|outputs|requires|provides` grammar.
//! - `MUST` keep the value parseable by
//!   `Composite::Vocabulary::Dialect::Dialect::DialectDialect::Parse`.
//!
//! ## Limits
//!
//! - Declaration only: Exchange scans these constants from source; they are not
//!   a runtime registry.

/// Common's custom export dialect.
pub mod DIALECT;

/// Common's custom export payloads.
pub mod EXPORTS;
