//! # Transport::Registry::Support::Mutate: registry registration and selection methods
//!
//! ## Contract
//!
//! - Declares `AutoSelect`, `Register`, `Select`, `Unregister` and
//!   `WaitForReady`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub(in crate::Communication::Transport::Selection::Registry) mod AutoSelect;

pub(in crate::Communication::Transport::Selection::Registry) mod Register;

pub(in crate::Communication::Transport::Selection::Registry) mod Select;

pub(in crate::Communication::Transport::Selection::Registry) mod Unregister;

pub(in crate::Communication::Transport::Selection::Registry) mod WaitForReady;
