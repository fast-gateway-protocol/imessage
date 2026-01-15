//! fgp-imessage - Fast iMessage gateway for macOS
//!
//! Exposes modules for use by daemon and CLI binaries.
//!
//! CHANGELOG:
//! - 01/14/2026 - Renamed to fgp-imessage for FGP hub (Claude)
//! - 01/10/2026 - Added db::helpers for shared query functions (Phase 5) (Claude)
//! - 01/10/2026 - Initial library structure (Phase 4C, Claude)

// Core modules
pub mod applescript;
pub mod commands;
pub mod contacts;
pub mod daemon;
pub mod db;
pub mod output;
