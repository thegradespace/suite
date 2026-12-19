//! Which optional parts of the interface are shown.
//!
//! Gradespace Suite v0.1 hides upstream's Fonts and Extensions pages, the agents (MCP) and AI
//! connection settings, the Developer Build (Nightly) channel, and the community chat and social
//! links ([`artcraft_launcher_core::gradespace::surfaces`]), and the choice of header logo styles. They are hidden here, in one place,
//! rather than deleted, so upstream's changes keep merging. [`Surfaces::ALL`] is upstream's whole
//! interface: tests of those hidden parts turn it on to keep checking upstream's code.

use artcraft_launcher_core::gradespace::surfaces as gs;

/// The optional parts of the interface, each shown or hidden.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Surfaces {
    /// The Fonts page, Settings > Fonts and font search results.
    pub fonts: bool,
    /// The Extensions page, Settings > Extensions and extension search results.
    pub extensions: bool,
    /// Settings > MCP connections.
    pub agents: bool,
    /// Settings > API & Local Models.
    pub ai_connections: bool,
    /// The Developer Build (Nightly) channel and its controls.
    pub nightly: bool,
    /// The community chat and social account links.
    pub community_links: bool,
    /// The choice of header logo styles in Settings > Appearance. Gradespace Suite has one logo.
    pub logo_styles: bool,
}

impl Surfaces {
    /// What Gradespace Suite shows.
    pub const GRADESPACE: Self = Self {
        fonts: gs::FONTS,
        extensions: gs::EXTENSIONS,
        agents: gs::AGENTS,
        ai_connections: gs::AI_CONNECTIONS,
        nightly: gs::NIGHTLY,
        community_links: gs::COMMUNITY_LINKS,
        logo_styles: false,
    };

    /// Upstream's whole interface, for tests of the parts Gradespace hides.
    pub const ALL: Self =
        Self { fonts: true, extensions: true, agents: true, ai_connections: true, nightly: true, community_links: true, logo_styles: true };
}

impl Default for Surfaces {
    fn default() -> Self {
        Self::GRADESPACE
    }
}
