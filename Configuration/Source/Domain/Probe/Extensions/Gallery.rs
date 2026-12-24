//! # Probe::Gallery: the extension gallery root Mountain's gallery client reads
//!
//! ## Contract
//!
//! - `Service:&str`: the gallery API root (`https://open-vsx.org/api`),
//!   mirroring `Sky/Public/product.json` `extensionsGallery.serviceUrl`.
//! - `MUST` be the one owner of the gallery root; `Mountain`'s
//!   `ExtensionManagement::Gallery` builds every endpoint from it.
//!
//! ## Limits
//!
//! - Holds only the root; the item/resource URL templates in `product.json` are
//!   not read here yet.
//!
//! Because: a hand-copied gallery URL in the consumer drifts from the product
//! manifest; the root is Land policy and lives with the other probe tables.

/// The registry root the workbench's gallery manifest names.
pub const Service:&str = "https://open-vsx.org/api";
