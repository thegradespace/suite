#!/usr/bin/env bash
# Sign Gradespace Suite's built-in app catalog with our Ed25519 key.
#
# The build (crates/core/build.rs) refuses a catalog whose signature does not match
# crates/core/assets/launcher-catalog-public-key.pem, so run this after every edit to
# crates/core/assets/catalog/launcher-catalog.toml or its icons.
#
# The private key never goes in the repository. By default it is read from
# ~/.config/gradespace/suite-catalog-ed25519.pem; set GS_CATALOG_KEY to use another path.
# Needs OpenSSL 3 or later (Ed25519 signing with -rawin).
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
key="${GS_CATALOG_KEY:-$HOME/.config/gradespace/suite-catalog-ed25519.pem}"
catalog="$root/crates/core/assets/catalog/launcher-catalog.toml"
pub="$root/crates/core/assets/launcher-catalog-public-key.pem"
tmp_key=""
cleanup() { [ -n "$tmp_key" ] && rm -f "$tmp_key"; }
trap cleanup EXIT

# --test-fixture re-signs upstream's test app list (tests only) with the key made from the public
# test seed in crates/core/src/hosted_catalog.rs (UPSTREAM_TEST_CATALOG_SEED).
if [ "${1:-}" = "--test-fixture" ]; then
  catalog="$root/crates/core/tests/fixtures/upstream-catalog/launcher-catalog.toml"
  pub="$root/crates/core/tests/fixtures/upstream-catalog/test-catalog-public-key.pem"
  tmp_key="$(mktemp)"
  { printf '302e020100300506032b657004220420' | xxd -r -p; printf 'gradespace-suite-upstream-tests!'; } > "$tmp_key.der"
  key="$tmp_key"
fi
sig="$catalog.sig"

openssl_bin="${OPENSSL:-openssl}"
if ! "$openssl_bin" version | grep -q '^OpenSSL [3-9]'; then
  for candidate in /opt/homebrew/bin/openssl /usr/local/bin/openssl; do
    if [ -x "$candidate" ] && "$candidate" version | grep -q '^OpenSSL [3-9]'; then
      openssl_bin="$candidate"
      break
    fi
  done
fi
"$openssl_bin" version | grep -q '^OpenSSL [3-9]' || { echo "Needs OpenSSL 3 or later; set OPENSSL=/path/to/openssl" >&2; exit 1; }

if [ -n "$tmp_key" ]; then
  "$openssl_bin" pkey -inform DER -in "$tmp_key.der" -out "$tmp_key"
  rm -f "$tmp_key.der"
fi
[ -f "$key" ] || { echo "No signing key at $key" >&2; exit 1; }

# Every icon the catalog names must match its digest before we sign.
while read -r id; do
  want="$(awk -v id="$id" '$1=="id"{gsub(/"/,"",$3); cur=$3} $1=="icon_sha256" && cur==id {gsub(/"/,"",$3); print $3}' "$catalog")"
  have="$(shasum -a 256 "$(dirname "$catalog")/app-icons/$id.png" | cut -d' ' -f1)"
  if [ "$want" != "$have" ]; then
    echo "Icon digest for $id is $have, catalog says $want" >&2
    exit 1
  fi
done < <(awk '$1=="id"{gsub(/"/,"",$3); print $3}' "$catalog")

# The key must be the one the build trusts.
if ! diff -q <("$openssl_bin" pkey -in "$key" -pubout) "$pub" >/dev/null; then
  echo "The key at $key does not match $pub" >&2
  exit 1
fi

"$openssl_bin" pkeyutl -sign -inkey "$key" -rawin -in "$catalog" | base64 | tr -d '\n' > "$sig"
printf '\n' >> "$sig"
echo "Signed $catalog"
