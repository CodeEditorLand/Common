//! # Transport::Registry::Support::Access: registry query methods
//!
//! ## Contract
//!
//! - Declares `ActiveName`, `Get`, `GetActive`, `GetAllMetrics`,
//!   `GetHealthStatus`, `Has` and `List`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub(in crate::Communication::Transport::Selection::Registry) mod ActiveName;

pub(in crate::Communication::Transport::Selection::Registry) mod Get;

pub(in crate::Communication::Transport::Selection::Registry) mod GetActive;

pub(in crate::Communication::Transport::Selection::Registry) mod GetAllMetrics;

pub(in crate::Communication::Transport::Selection::Registry) mod GetHealthStatus;

pub(in crate::Communication::Transport::Selection::Registry) mod Has;

pub(in crate::Communication::Transport::Selection::Registry) mod List;
