// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-usb — SigmaOS usb component SigmaOS-native component
//!
//! Ordered execution plan: validated steps executed fail-fast, first error aborts.
//! Principles: single responsibility, fail-fast, defensive programming,
//! component isolation, stable API, deterministic tests.

#![forbid(unsafe_code)]

/// Live USB image writer: device selection, validation, progress.
pub mod sigmausbwriter;

/// Backwards-compatible component handle (kept for existing callers/tests).
#[derive(Debug, Default)]
pub struct Component;

impl Component {
    /// Create the component handle.
    pub fn new() -> Self {
        Self
    }
}
