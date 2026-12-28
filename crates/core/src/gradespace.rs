//! Gradespace Suite: the one place for our names, addresses and the switches that keep v0.1 off
//! the network.
//!
//! This program is a fork of ArtCraft Launcher (storytold/craft-launcher v0.21.0). Upstream's own
//! values (its GitHub account, website, Discord and services) are replaced here rather than where
//! they are used, so later upstream changes merge with few conflicts. Features that would reach a
//! server are not deleted: each has a switch below, off for v0.1, and the interface says plainly
//! that the feature is off instead of showing an error.

/// The product's name, as people see it.
pub const PRODUCT: &str = "Gradespace Suite";
/// The company that publishes it.
pub const COMPANY: &str = "Gradespace Ltd";
/// The GitHub account that holds the Suite and every app in it.
pub const GITHUB_OWNER: &str = "thegradespace";
/// The Suite's own repository.
pub const LAUNCHER_REPO: &str = "thegradespace/suite";
/// Gradespace's website.
pub const WEBSITE_URL: &str = "https://thegradespace.com";
/// Where people write for help.
pub const SUPPORT_EMAIL: &str = "support@thegradespace.com";
/// The Apple Developer team that signs the Suite and our apps.
pub const MAC_TEAM_ID: &str = "N8867HXWJ8";
/// The reverse-DNS prefix of our bundle ids, Flatpak ids and desktop-file ids.
pub const BUNDLE_PREFIX: &str = "com.gradespace.";
/// The Suite's own bundle id.
pub const BUNDLE_ID: &str = "com.gradespace.suite";
/// The folder, under the system's per-user data and cache folders, that holds the Suite's own
/// files: "Gradespace Suite" on macOS and Windows, "gradespace-suite" elsewhere. Upstream's
/// ("ArtCraft Launcher") is left alone, so the two can sit side by side.
pub const DATA_DIR: &str = if cfg!(any(target_os = "macos", target_os = "windows")) { "Gradespace Suite" } else { "gradespace-suite" };
/// The folder our Windows installers put every app under, in Program Files or the account's own
/// Programs folder (`Gradespace\\Gradespace Write`).
pub const WINDOWS_SUITE_DIR: &str = "Gradespace";
/// The Windows program (without `.exe`) of our app `id`. Our installers keep upstream's program
/// names, which differ from the ids our releases and the app list use.
pub fn windows_program(id: &str) -> Option<&'static str> {
    match id {
        "write" => Some("wordcraft"),
        "sheets" => Some("gridcraft"),
        "slides" => Some("deckcraft"),
        "pdf" => Some("pdfcraft"),
        "video" => Some("filmcraft"),
        _ => None,
    }
}
/// The folder beside a portable copy that holds its files.
pub const PORTABLE_DATA_DIR: &str = "GradespaceSuiteData";
/// The product token of the Suite's HTTP User-Agent (`Gradespace-Suite/<version>`).
pub const USER_AGENT_PRODUCT: &str = "Gradespace-Suite";
/// Where a hosted copy of the catalog's icons would live. Nothing is fetched from it in v0.1
/// ([`HOSTED_CATALOG`] is off): the catalog names it only so its format stays upstream's.
pub const CATALOG_ICON_BASE: &str = "https://thegradespace.com/suite/app-icons";
/// Where a hosted copy of the catalog would live, for the same reason.
pub const CATALOG_URL: &str = "https://thegradespace.com/suite/launcher-catalog.toml";
/// The catalog's detached signature at that address.
pub const CATALOG_SIGNATURE_URL: &str = "https://thegradespace.com/suite/launcher-catalog.toml.sig";

/// The network switch for everything but release checks. While it is `false` the Suite reads its
/// app list from the copy built in and asks no website of ours for anything.
/// Each feature below follows it, except release checks, which have their own switch.
pub const NETWORK: bool = false;

/// Refreshing the app list from a hosted, signed copy at startup.
pub const HOSTED_CATALOG: bool = NETWORK;
/// The announcements and alerts file.
pub const ANNOUNCEMENTS: bool = NETWORK;
/// Download totals for each app, from GitHub.
pub const DOWNLOAD_COUNTS: bool = NETWORK;
/// Pictures in an app's details.
pub const SCREENSHOTS: bool = NETWORK;
/// The font store: its catalogue, downloads and preview server.
pub const FONT_STORE: bool = NETWORK;
/// The Suite replacing itself with a newer release, when the person presses Update and reopen (or
/// has turned on automatic updates). It downloads from the same place as our apps' releases.
pub const SELF_UPDATE: bool = true;
/// Looking up our apps' releases on GitHub, which installing and updating need. On since the
/// first public release: the Suite asks GitHub for the newest release of each of our apps and of
/// itself, and installs or updates them. With [`SELF_UPDATE`] it is all that reaches the network
/// while [`NETWORK`] is off.
pub const RELEASE_CHECKS: bool = true;

/// What the interface says where a release check would have answered.
pub const RELEASE_CHECKS_OFF: &str = "Checking for new versions is off in this version of Gradespace Suite.";

/// The interface's optional pages and Settings sections. Off for v0.1: each is hidden.
pub mod surfaces {
    /// The Fonts page and Settings > Fonts.
    pub const FONTS: bool = super::FONT_STORE;
    /// The Extensions page, its Settings section and its search results.
    pub const EXTENSIONS: bool = false;
    /// Settings > MCP connections (agents).
    pub const AGENTS: bool = false;
    /// Settings > API & Local Models (AI connections).
    pub const AI_CONNECTIONS: bool = false;
    /// The Developer Build (Nightly) channel and its switch in Settings.
    pub const NIGHTLY: bool = false;
    /// Links to a community chat or social accounts. Gradespace has none yet.
    pub const COMMUNITY_LINKS: bool = false;
}

/// The two sides of the Suite: the office apps, and the apps for video, sound and pictures.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Side {
    #[default]
    Productivity,
    Creativity,
}

/// Which side the app `id` is on. Decided here, not in the catalog, so the catalog's format stays
/// upstream's. `filmcraft` is the video app's id in upstream's list, which the interface tests use.
pub fn side(id: &str) -> Side {
    match id {
        "video" | "filmcraft" | "audio" => Side::Creativity,
        _ => Side::Productivity,
    }
}

/// The bundle id of an app whose catalog entry does not name one: `com.gradespace.<id>`.
pub fn default_bundle_id(id: &str) -> String {
    format!("{BUNDLE_PREFIX}{id}")
}

/// The User-Agent every request the Suite makes would send.
pub fn user_agent(version: &str) -> String {
    format!("{USER_AGENT_PRODUCT}/{version}")
}
