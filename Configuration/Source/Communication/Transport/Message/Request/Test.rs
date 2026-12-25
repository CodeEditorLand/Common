//! # Transport::Request::Test: construction, builder and validation
//!
//! ## Contract
//!
//! - Proves `New` fills a correlation id and timestamp and leaves payload,
//!   metadata and hint empty; builder setters round-trip; `Validate` accepts a
//!   valid request and refuses an empty method, empty correlation id,
//!   malformed/zero `timeout_ms`, malformed `priority`, an empty or non-token
//!   metadata key and a metadata value with a control character.
//! - `MUST NOT` accept a malformed or zero deadline: the refusal tests pin that
//!   `Validate` returns `Err`.
//!
//! ## Limits
//!
//! - Test-only; it asserts no wire encoding or transport behaviour.
//! - Test identities: `TestUnifiedRequestCreation`,
//!   `TestUnifiedRequestBuilder`, `TestUnifiedRequestValidation`,
//!   `MalformedDeadlineIsRefused`, `MalformedPriorityIsRefused`,
//!   `MalformedMetadataIsRefused`.

mod TestUnifiedRequestCreation;

mod TestUnifiedRequestBuilder;

mod TestUnifiedRequestValidation;

mod MalformedDeadlineIsRefused;

mod MalformedPriorityIsRefused;

mod MalformedMetadataIsRefused;
