//! # Authentication::DTO::Account: authentication account and provider-option DTOs

/// One authenticated account.
#[path = "Account/AuthenticationAccount.rs"]
pub mod AuthenticationAccount;

/// Options a provider declares at registration time.
#[path = "Account/AuthenticationProviderOptions.rs"]
pub mod AuthenticationProviderOptions;
