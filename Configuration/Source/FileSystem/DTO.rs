//! # FileSystem DTO Module
//!
//! ## What this is
//!
//! The module interface for Data Transfer Objects of the FileSystem service;
//! it declares the `DTO` namespace and its `Stat` and `Type` children.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `DTO::Stat` and
//!   `DTO::Type` own their shapes and refusals.
//! Schema index: `DTO` declares the `DTO` namespace and its children.

// This file is currently empty because DTOs are defined directly in their
// respective modules. This file serves as a placeholder for future DTOs.
// It is kept for structural consistency.

// Re-export DTOs from their modules
pub mod Stat;

pub mod Type;
