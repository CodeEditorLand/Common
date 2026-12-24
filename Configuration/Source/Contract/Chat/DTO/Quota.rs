//! # Chat::DTO::Quota: chat quota, remote-agent-host and mapped-edit DTOs

/// One category's quota snapshot.
pub mod ChatQuotaSnapshot;

/// One category's rate-limit snapshot.
pub mod ChatRateLimitSnapshot;

/// The quota snapshot data covering all categories.
pub mod ChatQuotaSnapshots;

/// One remote agent host.
pub mod RemoteAgentHost;

/// One mapped-edits request.
pub mod ChatMappedEditsRequest;

/// The result of one mapped-edits request.
pub mod ChatMappedEditsResult;
