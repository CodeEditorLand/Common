//! # Transport::Policy::Limit::Frame: the gRPC frame layout and length-prefixed header sizes
//!
//! ## Contract
//!
//! - `HeaderBytes`, `LengthOffset`, `LengthBytes` and the three `Flag*` leaves
//!   are the gRPC frame layout; `LengthPrefixHeaderBytes` is the shared
//!   length-prefixed header size.
//!
//! ## Limits
//!
//! - Constants only; no runtime behavior.

/// gRPC frame header size in bytes (flag plus length)
#[path = "Frame/HeaderBytes.rs"]
pub mod HeaderBytes;

/// gRPC frame length offset in bytes
#[path = "Frame/LengthOffset.rs"]
pub mod LengthOffset;

/// gRPC frame length width in bytes
#[path = "Frame/LengthBytes.rs"]
pub mod LengthBytes;

/// gRPC uncompressed message frame flag
#[path = "Frame/FlagMessage.rs"]
pub mod FlagMessage;

/// gRPC-Web trailer frame flag
#[path = "Frame/FlagTrailers.rs"]
pub mod FlagTrailers;

/// connect end-stream frame flag
#[path = "Frame/FlagEndStream.rs"]
pub mod FlagEndStream;

/// length-prefixed framing header size in bytes
#[path = "Frame/LengthPrefixHeaderBytes.rs"]
pub mod LengthPrefixHeaderBytes;
