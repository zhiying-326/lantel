//! Embedded web assets for the Lantel panel.
//!
//! The panel is deliberately dependency-free (plain HTML/CSS/JS), so this
//! crate only exposes the compiled-in assets. `lantel-core` serves them and
//! keeps the whole deployment to a single binary.

use rust_embed::RustEmbed;

#[derive(RustEmbed)]
#[folder = "web/"]
pub struct PanelAssets;
