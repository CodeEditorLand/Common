//! # Chat::DTO::Quota: chat quota, remote-agent-host and mapped-edit DTOs

/// One category's quota snapshot.
#[path = "Quota/ChatQuotaSnapshot.rs"]
pub mod ChatQuotaSnapshot;

/// One category's rate-limit snapshot.
#[path = "Quota/ChatRateLimitSnapshot.rs"]
pub mod ChatRateLimitSnapshot;

/// The quota snapshot data covering all categories.
#[path = "Quota/ChatQuotaSnapshots.rs"]
pub mod ChatQuotaSnapshots;

/// One remote agent host.
#[path = "Quota/RemoteAgentHost.rs"]
pub mod RemoteAgentHost;

/// One mapped-edits request.
#[path = "Quota/ChatMappedEditsRequest.rs"]
pub mod ChatMappedEditsRequest;

/// The result of one mapped-edits request.
#[path = "Quota/ChatMappedEditsResult.rs"]
pub mod ChatMappedEditsResult;
