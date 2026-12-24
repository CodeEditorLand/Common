//! # IPC::Channel::Test::Contract: channel table and priority lane tests

/// Every wire string parses back to its own variant.
#[path = "Contract/RoundTrip.rs"]
mod RoundTrip;

/// Every variant maps to a priority lane.
#[path = "Contract/PriorityIsTotal.rs"]
mod PriorityIsTotal;

/// Direct user actions map to High.
#[path = "Contract/UserActionIsHigh.rs"]
mod UserActionIsHigh;

/// Background work maps to Low.
#[path = "Contract/BackgroundIsLow.rs"]
mod BackgroundIsLow;

/// An unknown or empty wire string is refused.
#[path = "Contract/RejectsUnknown.rs"]
mod RejectsUnknown;

/// No two variants share a wire string.
#[path = "Contract/UniqueWireStrings.rs"]
mod UniqueWireStrings;
