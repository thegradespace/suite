//! Which optional parts of the interface are shown.
//!
//! Gradespace Suite v0.1 hides upstream's Fonts and Extensions pages, the agents (MCP) and AI
//! connection settings, the Developer Build (Nightly) channel, and the community chat and social
//! links ([`artcraft_launcher_core::gradespace::surfaces`]), and the choice of header logo styles. They are hidden here, in one place,
//! rather than deleted, so upstream's changes keep merging. [`Surfaces::ALL`] is upstream's whole
//! interface: tests of those hidden parts turn it on to keep checking upstream's code. It leaves
//! out what Gradespace adds (the Home page), so upstream's tests see upstream's first page.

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
    /// Gradespace's Home page (new documents, recent files, drop to convert), shown first. Not
    /// part of upstream's interface.
    pub home: bool,
    /// Installing, updating and downloading apps, which need release checks: without them an app
    /// that isn't installed says so, and nothing offers to fetch it.
    pub installs: bool,
    /// The Community tab of the app list's origin filter. Gradespace Suite lists only its own apps.
    pub community_apps: bool,
    /// Settings that only matter with a network connection (the proxy).
    pub network: bool,
    /// Gradespace's two sides: Work and Create rows on the Home page, and Productivity and
    /// Creativity tabs on the Apps page. Not part of upstream's interface.
    pub sides: bool,
    /// Settings > Help and privacy. Not part of upstream's interface.
    pub help: bool,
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
        home: true,
        installs: artcraft_launcher_core::gradespace::RELEASE_CHECKS,
        community_apps: false,
        network: artcraft_launcher_core::gradespace::NETWORK,
        sides: true,
        help: true,
    };

    /// Gradespace Suite with upstream's app list as it was before the Home page and the offline
    /// app list: the Apps page first, install and update controls, the Community tab and the
    /// proxy. Upstream's tests of the Apps page run with it.
    pub const UPSTREAM_APPS: Self =
        Self { home: false, installs: true, community_apps: true, network: true, sides: false, help: false, ..Self::GRADESPACE };

    /// Upstream's whole interface, for tests of the parts Gradespace hides.
    pub const ALL: Self = Self {
        fonts: true,
        extensions: true,
        agents: true,
        ai_connections: true,
        nightly: true,
        community_links: true,
        logo_styles: true,
        home: false,
        installs: true,
        community_apps: true,
        network: true,
        sides: false,
        help: false,
    };
}

/// What a card says under "Not installed" while [`Surfaces::installs`] is off. (English only for
/// now: a missing translation shows in English.)
pub(crate) fn installer_hint() -> &'static str {
    tl!("Ask Gradespace for the installer")
}

/// The footer's status while [`Surfaces::installs`] is off: nothing is checked or fetched.
pub(crate) fn offline_status() -> &'static str {
    tl!("Works offline")
}

impl Default for Surfaces {
    fn default() -> Self {
        Self::GRADESPACE
    }
}
