//! # LanguageModel::DTO::Chat: language-model chat message, tool and result DTOs

/// Who authored a language-model chat message.
pub mod LanguageModelChatMessageRole;

/// One language-model chat message.
pub mod LanguageModelChatMessage;

/// One tool the model may call.
pub mod LanguageModelChatTool;

/// One tool call requested by a model.
pub mod LanguageModelToolCall;

/// The result of one tool call.
pub mod LanguageModelToolResult;
