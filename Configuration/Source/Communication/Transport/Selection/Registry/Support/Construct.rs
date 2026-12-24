//! # Transport::Registry::Support::Construct: registry construction methods
//!
//! ## Contract
//!
//! - Declares `ImplDefault`, `New`, `SetSelector` and `WithSelector`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub(in crate::Communication::Transport::Selection::Registry) mod ImplDefault;

pub(in crate::Communication::Transport::Selection::Registry) mod New;

pub(in crate::Communication::Transport::Selection::Registry) mod SetSelector;

pub(in crate::Communication::Transport::Selection::Registry) mod WithSelector;
