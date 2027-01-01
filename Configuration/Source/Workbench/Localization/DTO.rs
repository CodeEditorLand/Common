//! # Localization::DTO: localization bundle data transfer objects
//!
//! ## Contract
//!
//! - `Bundle::DTOBundle`: a serializable bundle carrier holding the bundle's
//!   message contents and its source URI, fields serialised `camelCase`.
//! - `Locale::DTOLocale`: one selectable UI locale (`ID`, `Label`).
//! - `MUST` keep `Contents` as a JSON object keyed by message key (mechanism:
//!   `Value` field).
//! - `MUST` keep `URI` optional because a built-in bundle has no file URI
//!   (mechanism: `Option<String>` field).
//!
//! ## Limits
//!
//! - Does not validate message placeholders or plural forms: the host owns
//!   message formatting.

/// One localization bundle.
pub mod Bundle;

/// One selectable UI locale.
pub mod Locale;
