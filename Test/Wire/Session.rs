//! # Common::Test::Wire::Session: session and quick-pick wire shapes
//!
//! ## Contract
//!
//! - `InputBoxSession_Controller_Fields_Round_Trip`: `valueSelection` and
//!   `busy` serialize camelCase, are additive when `None`, round-trip, and
//!   refuse wrong shapes.
//! - `QuickPickSession_Controller_Fields_Round_Trip`: the same for the
//!   quick-pick session with `type` on quick-pick items.
//! - `QuickPickItem_Extended_Fields_Round_Trip`: extended quick-pick item
//!   fields serialize under `type`/`iconPath`/`buttons`/`tooltip`/
//!   `resourceUri`/`handle`, stay additive and decode the ext-host shape.

#[path = "Session/InputBoxSession_Controller_Fields_Round_Trip.rs"]
pub mod InputBoxSession_Controller_Fields_Round_Trip;

#[path = "Session/QuickPickSession_Controller_Fields_Round_Trip.rs"]
pub mod QuickPickSession_Controller_Fields_Round_Trip;

#[path = "Session/QuickPickItem_Extended_Fields_Round_Trip.rs"]
pub mod QuickPickItem_Extended_Fields_Round_Trip;
