//! # Chat::DTO::Session: chat session, request and response DTOs

/// The status of a chat session.
#[path = "Session/ChatSessionStatus.rs"]
pub mod ChatSessionStatus;

/// What a chat copy action copies.
#[path = "Session/ChatCopyKind.rs"]
pub mod ChatCopyKind;

/// One chat participant.
#[path = "Session/ChatParticipant.rs"]
pub mod ChatParticipant;

/// One chat session item in the session list.
#[path = "Session/ChatSessionItem.rs"]
pub mod ChatSessionItem;

/// One chat session.
#[path = "Session/ChatSession.rs"]
pub mod ChatSession;

/// One chat request.
#[path = "Session/ChatRequest.rs"]
pub mod ChatRequest;

/// One chat response.
#[path = "Session/ChatResponse.rs"]
pub mod ChatResponse;

/// One chat debug event.
#[path = "Session/ChatDebugEvent.rs"]
pub mod ChatDebugEvent;
