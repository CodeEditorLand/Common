//! # IPC::DTO::MessageType: IPC message-type data transfer objects
//!
//! ## Contract
//!
//! - Declares `MessagePriority`, the ordered priority ladder carried by IPC
//!   messages and commands.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `MessagePriority` owns the enum
//!   and its default.

/// Priority carried by an IPC message or command.
///
/// ## Contract
///
/// - `Enum`: closed priority ladder `Low`, `Normal` (default), `High`,
///   `Critical`; declaration order is the `<` / `>` comparison order.
/// - `Default` yields `Normal`; `ALL`, `As_Str` and `From_Str` are derived by
///   `Carrier::Define_Closed_Module!`.
/// - `MUST` serialize the variant names verbatim (`Low`, `Normal`, `High`,
///   `Critical`), matching the Mountain
///   `IPC::Common::MessageType::MessagePriority::Enum` wire.
///
/// ## Limits
///
/// - Serde encodes the variant names, not the discriminants; no queue or
///   scheduler applies the priority here.
Carrier::Define_Closed_Module!(MessagePriority, Default = Normal, Low, Normal, High, Critical);
