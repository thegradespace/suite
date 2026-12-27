#!/usr/bin/env bash
# Checks that this fork presents itself as Gradespace Suite, not as upstream's ArtCraft Launcher.
#
# Upstream's brand terms (docs/brand/LICENSE-brand.txt) require forks to remove the ArtCraft name
# and marks from what people see. This script checks the parts a grep can see; the tests it runs
# (unless GS_BRAND_SKIP_TESTS=1) check the text the running interface shows in every language, and
# that no ArtCraft server is reachable from shipped code.
#
# Not checked, on purpose: crate, binary, file and environment-variable names (artcraft-launcher-*,
# ARTCRAFT_*), comments, upstream's developer docs in docs/, and translation keys (the English
# text upstream wrote, renamed as it is shown by crates/ui-egui/src/names.rs). They are code
# identifiers or not shown, and renaming them would make every upstream merge a conflict.
#
#   scripts/gs-brand-check.sh        exit 0 = clean, 1 = something still carries upstream's brand
set -uo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."
fail=0
bad() { echo "FAIL  $*"; fail=1; }
ok() { echo "ok    $*"; }

# 1. Upstream's logo and icon files are gone, and nothing builds them in.
if compgen -G "docs/brand/artcraft-*" >/dev/null || [ -d assets/nightly-icons ] || [ -d packaging/macos/dmg ]; then
  bad "upstream logo or icon files remain (docs/brand/artcraft-*, assets/nightly-icons/, packaging/macos/dmg/)"
else ok "no upstream logo or icon files"; fi
if git grep -qE 'docs/brand/artcraft|assets/nightly-icons|ai\.storyteller\.artcraft-launcher\.png' -- '*.rs' '*.html' '*.sh' '*.ps1' '*.toml' ':!scripts/gs-brand-check.sh'; then
  bad "something still builds in upstream's logo or icon files"; git grep -nE 'docs/brand/artcraft|assets/nightly-icons|ai\.storyteller\.artcraft-launcher\.png' -- '*.rs' '*.html' '*.sh' '*.ps1' '*.toml' ':!scripts/gs-brand-check.sh' | head -5 | sed 's/^/        /'
else ok "nothing builds in upstream's logo or icon files"; fi
for social in discord x youtube tiktok instagram linkedin; do
  [ -e "assets/social/$social.svg" ] && bad "assets/social/$social.svg is still shipped"
done

# 2. The app icon, header logo and tray icon are Gradespace's.
if grep -q "Gradespace Suite" assets/app-icon/artcraft-launcher.svg && cmp -s assets/app-icon/artcraft-launcher.svg assets/app-icon/hicolor/scalable/apps/com.gradespace.suite.svg \
  && [ -f assets/app-icon/hicolor/256x256/apps/com.gradespace.suite.png ] && ! compgen -G "assets/app-icon/hicolor/*/apps/ai.storyteller.*" >/dev/null; then
  ok "app icon is the Gradespace Suite icon"; else bad "the app icon is not Gradespace Suite's (run scripts/gs-logo.py and scripts/gs-icons.py)"; fi
if grep -q 'aria-label="Gradespace Suite"' assets/logo-parts/wordmark-letters.svg && grep -q 'aria-label="Gradespace"' assets/logo-parts/a.svg; then
  ok "header logo is the Gradespace Suite wordmark"; else bad "assets/logo-parts/ still holds upstream's logo"; fi
if grep -q 'assets/brand/gradespace-mark' apps/artcraft-launcher/src/tray.rs; then ok "tray icon is the Gradespace mark"; else bad "the tray icon is not the Gradespace mark"; fi

# 3. What the interface shows is renamed: every i18n lookup passes through names.rs, and no other
#    string names upstream's product.
if grep -q 'crate::names::shown(lang.catalog().plain(s).unwrap_or(s))' crates/ui-egui/src/i18n/translate.rs \
  && grep -q 'crate::names::renamed(&lang.catalog().message(s)' crates/ui-egui/src/i18n/translate.rs; then
  ok "translated text is renamed as it is shown"; else bad "crates/ui-egui/src/i18n/translate.rs no longer renames upstream's names"; fi
if left=$(python3 scripts/gs-brand-strings.py); then ok "no other string names upstream's product"; else bad "strings still name upstream's product:"; echo "$left" | head -20 | sed 's/^/        /'; fi

# 4. Nothing points people at upstream's website, chat or GitHub account.
if left=$(python3 scripts/gs-brand-strings.py --links); then ok "no link to upstream's website, chat, GitHub or services"; else bad "links to upstream remain:"; echo "$left" | head -20 | cut -c1-200 | sed 's/^/        /'; fi
if grep -q 'pub const COMMUNITY_LINKS: bool = false;' crates/core/src/gradespace.rs && grep -q 'surfaces::COMMUNITY_LINKS' apps/artcraft-launcher/src/tray.rs; then
  ok "no community chat or social links (tray included)"; else bad "upstream's Discord or social links are still offered"; fi
if grep -q 'pub const SOCIAL: \[(&str, &str); 0\] = \[\];' crates/core/src/catalog.rs; then ok "no social accounts listed"; else bad "crates/core/src/catalog.rs still lists social accounts"; fi

# 5. Looking up and installing our own releases are the only network features that are on.
if grep -q 'pub const NETWORK: bool = false;' crates/core/src/gradespace.rs && [ "$(grep 'bool = true;' crates/core/src/gradespace.rs | sort | tr -d '\n')" = 'pub const RELEASE_CHECKS: bool = true;pub const SELF_UPDATE: bool = true;' ]; then
  ok "network switches are off, except our own releases"; else bad "crates/core/src/gradespace.rs turns another network feature on"; fi
if grep -q 'ureq' crates/core/Cargo.toml; then bad "crates/core's build script can reach the network again"; else ok "the build fetches nothing"; fi

# 6. The Mac bundle is ours, and the packaging script builds the bundle the plist describes.
plist=packaging/macos/Info.plist.in
if grep -q '<string>Gradespace Suite</string>' "$plist" && grep -q '<string>com.gradespace.suite</string>' "$plist" && ! grep -q 'ai.storyteller' "$plist" \
  && ! grep -q '<string>ArtCraft' "$plist"; then
  ok "Mac bundle is named Gradespace Suite (com.gradespace.suite)"; else bad "$plist still carries upstream's name or id"; fi
if grep -q '^APP_NAME="Gradespace Suite"' packaging/macos/package.sh packaging/macos/verify.sh && ! grep -q 'dmg/background' packaging/macos/package.sh; then
  ok "Mac packaging uses the bundle's name and not upstream's DMG background"; else bad "packaging/macos/package.sh does not match Info.plist.in"; fi
if grep -q 'BUNDLE_ID' apps/artcraft-launcher/src/main.rs && grep -q 'BUNDLE_ID' crates/native/src/login.rs; then ok "the app registers as com.gradespace.suite"; else bad "the app still registers under upstream's id"; fi
if grep -q '"CompanyName", "Gradespace Ltd"' apps/artcraft-launcher/build.rs && ! grep -q 'Learning Machines' apps/artcraft-launcher/build.rs apps/artcraft-launcher-helper/build.rs; then
  ok "Windows program names Gradespace Ltd"; else bad "Windows version resource still names upstream's company"; fi

# 7. Its files live in its own folders.
if grep -q 'DATA_DIR: &str = if cfg!' crates/core/src/gradespace.rs && grep -q 'gradespace::DATA_DIR' crates/native/src/paths.rs crates/native/src/single_instance.rs; then
  ok "data folders are Gradespace Suite's own"; else bad "data folders are still upstream's"; fi

# 8. The colours are Gradespace's.
if grep -q 'accent: appearance_color(dark, 0x4f8cff, 0x241ad0)' crates/ui-egui/src/theme.rs && grep -q 'bg: appearance_color(dark, 0x0f1120, 0xf6f7fb)' crates/ui-egui/src/theme.rs; then
  ok "the interface uses the Gradespace palette"; else bad "the Gradespace palette is not applied"; fi

# 9. The origin is stated and upstream's copyright is kept.
if grep -q 'Forked from \[storytold/craft-launcher\]' README.md && grep -q 'ArtCraft Team and the ArtCraft Launcher contributors' NOTICE LICENSE-MIT \
  && grep -q '^# Gradespace Suite' README.md && ! grep -qE 'artcraft-logo|discord\.gg' README.md; then
  ok "README presents Gradespace Suite and states its origin; upstream's copyright kept"; else bad "README.md or NOTICE still presents upstream, or the origin or copyright is missing"; fi
if grep -q '<title>Gradespace Suite</title>' apps/artcraft-launcher-web/index.html && ! grep -q 'ArtCraft' apps/artcraft-launcher-web/index.html; then
  ok "browser page is titled Gradespace Suite"; else bad "apps/artcraft-launcher-web/index.html is still titled for upstream"; fi

# 10. No sparkle or magic-wand icons (Gradespace's rule).
if git grep -nE '"(sparkles|sparkle|wand_sparkles|wand-sparkles|wand-2|wand)"|✨|✦|✧' -- '*.rs' '*.svg' '*.html' | grep -q .; then
  bad "a sparkle or magic-wand icon is used"; else ok "no sparkle or magic-wand icons"; fi

# 11. What the running interface shows, and what shipped code can reach.
if [ "${GS_BRAND_SKIP_TESTS:-0}" != 1 ]; then
  log="${TMPDIR:-/tmp}/gs-brand-test.log"
  if cargo test -q -p artcraft-launcher-ui-egui --lib names:: >"$log" 2>&1 && grep -qE 'test result: ok\. [1-9]' "$log" \
    && cargo test -q -p artcraft-launcher-ui-egui --test ui the_interface_names_no_upstream >>"$log" 2>&1 \
    && cargo test -q -p artcraft-launcher-core --test no_artcraft_hosts >>"$log" 2>&1; then
    ok "interface text and host tests pass"; else bad "interface text or host tests fail or did not run (see $log)"; fi
fi

[ "$fail" = 0 ] && echo "brand check: clean" || echo "brand check: NOT clean"
exit "$fail"
