//! # Common::Generated::NLS: typed NLS projections owned by Maintain Tools NLS
//!
//! ## Contract
//!
//! - `PackageBundles`: typed extension manifest NLS message rows projected from
//!   the pinned upstream `extensions/*/package.nls*.json` bundles by the
//!   `tools.nls` derivation domain (`Maintain Tools NLS`).
//! - `Locales`: the upstream `build/lib/i18n.ts` locale rows folded with the
//!   authored `Common::Localization::LocaleLabels` display-label registry.
//!
//! ## Limits
//!
//! - Both children are generated files with a provenance banner, typed digest
//!   and regeneration command; do not edit them by hand.
//! - Consumers use the typed rows and lookup functions; the core VS Code
//!   message bundle remains Rest's runtime `nls.messages.js` artifact validated
//!   by `Tools::NLS`.

/// Generated extension manifest NLS bundle projection.
pub mod PackageBundles;

/// Generated locale registry projection.
pub mod Locales;
