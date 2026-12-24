//! # IPC::Channel::Test::Contract: channel table and priority lane tests

/// Every wire string parses back to its own variant.
mod RoundTrip;

/// Every variant maps to a priority lane.
mod PriorityIsTotal;

/// Direct user actions map to High.
mod UserActionIsHigh;

/// Background work maps to Low.
mod BackgroundIsLow;

/// An unknown or empty wire string is refused.
mod RejectsUnknown;

/// No two variants share a wire string.
mod UniqueWireStrings;
