//! # Common::Export: Common's custom export dialect
//!
//! ## Contract
//!
//! - `DIALECT`: `common.contract@0.1|contract,dto`, the dialect Common owns for
//!   its service contracts and DTO vocabulary beyond the Assembly capabilities.
//! - `EXPORTS`: the payload contracts for `contract` and `dto`, in the
//!   Exchange `operation|inputs|outputs|requires|provides` grammar.
//! - `MUST` keep the value parseable by `Composite::Dialect::Parse`.
//!
//! ## Limits
//!
//! - Declaration only: Exchange scans these constants from source; they are
//!   not a runtime registry.

/// Common's custom export dialect.
pub const DIALECT:&str = "common.contract@0.1|contract,dto";

/// Common's custom export payloads.
pub const EXPORTS:&str = "contract|common.contract|common.dto|clock|common-contract;dto|common.dto|common.dto|clock|common-dto";
