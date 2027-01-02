//! # Telemetry::Schema::Mark: the closed browser performance mark table and its property helpers
//!
//! ## Contract
//!
//! - `Table::Const` is the closed table of `land:*` browser performance marks
//!   exported by Sky's OTel bridge.
//! - `ProbeProperties::Const` is the detail property table for the one browser
//!   mark that carries `detail.available`; `Properties::Fn` resolves the
//!   optional detail property table for a browser mark id.
//!
//! ## Limits
//!
//! - Authored mark data only; variant naming lives in `Name`, packing in
//!   `Render`.

/// closed table of land:* browser performance marks
#[path = "Mark/Table.rs"]
pub mod Table;

/// detail property table for the one browser mark carrying detail.available
#[path = "Mark/ProbeProperties.rs"]
pub mod ProbeProperties;

/// optional detail property table for a browser mark id
#[path = "Mark/Properties.rs"]
pub mod Properties;
