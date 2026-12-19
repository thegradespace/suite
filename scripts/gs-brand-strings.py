#!/usr/bin/env python3
"""List Rust string literals that would show one of upstream's names without being renamed.

  python3 scripts/gs-brand-strings.py           exit 1 if any are left, listing them
  python3 scripts/gs-brand-strings.py --links   the same for links to upstream's website, chat,
                                                GitHub account or services, in all shipped code

Gradespace Suite renames upstream's names as text is shown (crates/ui-egui/src/names.rs): every
lookup in i18n passes through it, so a literal that is a translation key, or a message that is
shown through i18n::message / msg, is fine as upstream wrote it. What this finds is the rest: a
literal naming "ArtCraft" or "Craft App Suite" that reaches the screen, a window or a file another
program shows (a desktop entry, a version resource) without passing through i18n.

Skipped: comments, test code (#[cfg(test)] items, tests/ folders, *_tests.rs), byte strings, the
Extensions, Fonts and Developer Build code that Gradespace hides (gradespace::surfaces), and a
line marked `brand-ok:` with its reason. Code identifiers (crate, binary, environment-variable and
enum names such as Origin::ArtCraftApi) are not literals and are never reported.
"""
import pathlib, re, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
UPSTREAM = re.compile(r"\bArtCraft\b|Craft App Suite")
LINKS = re.compile(r"getartcraft\.com|discord\.gg|discord\.com/invite|github\.com/storytold|craft\.ing|artcraft\.build")
TOKEN = re.compile(r"""//[^\n]*|/\*.*?\*/|'(?:[^'\\\n]|\\.)'|r(#*)"(?:.*?)"\1|"(?:[^"\\]|\\.)*["]""", re.S)
# What may come just before a literal that is looked up in i18n, and so is renamed when shown.
I18N = re.compile(
    r"(?:tl!|\bt|\btr|\btr_ctx|\btr_id|\bt_id|\btrn|\btn|\bmessage|\bmsg|\bhas)\s*\(\s*(?:[A-Za-z0-9_:.()]+\s*,\s*){0,3}$"
)
# The code Gradespace hides as a whole (gradespace::surfaces); it is checked again when shown.
HIDDEN = (
    "crates/ui-egui/src/extensions",
    "crates/ui-egui/src/settings_extensions.rs",
    "crates/ui-egui/src/fonts.rs",
    "crates/ui-egui/src/font_",
    "crates/ui-egui/src/settings_fonts.rs",
    "crates/ui-egui/src/settings_agents",
    "crates/ui-egui/src/settings_ai_connections.rs",
    "crates/ui-egui/src/nightly",
    "crates/ui-egui/src/names.rs",
)
SCOPE = ("crates/ui-egui/src", "apps/artcraft-launcher/src", "apps/artcraft-launcher-web/src", "crates/native/src/login.rs", "crates/core/src/gradespace.rs")


def test_spans(text):
    """Character ranges of `#[cfg(test)]` items. Braces inside strings and comments don't count."""
    text = TOKEN.sub(lambda m: re.sub(r"[^\n]", " ", m.group(0)), text)
    spans = []
    for m in re.finditer(r"#\[cfg\(test\)\]", text):
        i = m.end()
        brace = text.find("{", i)
        semi = text.find(";", i)
        if semi != -1 and (brace == -1 or semi < brace):
            spans.append((m.start(), semi))
            continue
        depth = 0
        for j in range(brace, len(text)):
            if text[j] == "{":
                depth += 1
            elif text[j] == "}":
                depth -= 1
                if depth == 0:
                    spans.append((m.start(), j))
                    break
    return spans


def block_ok(text, at):
    """A `// brand-ok:` line directly above the statement that holds `at` (a list over many lines)."""
    start = max(text.rfind(";\n", 0, at), text.rfind("{\n", 0, at), text.rfind("}\n", 0, at))
    return any(k in text[start:at] for k in ("brand-ok:", "gs-allow:")) if start != -1 else False


def scan(path, rel, pattern=UPSTREAM, i18n_ok=True):
    text = path.read_text(encoding="utf-8")
    if not pattern.search(text):
        return []
    if any(l.lstrip().startswith(("// gs-allow-file:", "// brand-ok-file:")) for l in text.splitlines()[:40]):
        return []
    spans = test_spans(text)
    found = []
    for m in TOKEN.finditer(text):
        lit = m.group(0)
        if lit.startswith(("//", "/*", "'")) or not pattern.search(lit):
            continue
        if any(a <= m.start() <= b for a, b in spans):
            continue
        if m.start() > 0 and text[m.start() - 1] in "bB":
            continue
        line_start = text.rfind("\n", 0, m.start()) + 1
        line_end = text.find("\n", m.end())
        line = text[line_start : line_end if line_end >= 0 else len(text)]
        prev_start = text.rfind("\n", 0, max(0, line_start - 1)) + 1
        if any(k in line or k in text[prev_start:line_start] for k in ("brand-ok:", "gs-allow:")) or block_ok(text, m.start()):
            continue
        if i18n_ok and I18N.search(text[max(0, m.start() - 200) : m.start()]):
            continue
        found.append((text.count("\n", 0, m.start()) + 1, " ".join(lit.split())[:140]))
    return found


def main():
    links = "--links" in sys.argv
    total = 0
    scope = ("crates", "apps") if links else SCOPE
    for top in scope:
        base = ROOT / top
        paths = [base] if base.is_file() else sorted(base.rglob("*.rs"))
        for path in paths:
            rel = path.relative_to(ROOT).as_posix()
            if "/tests/" in rel or "/target/" in rel or rel.endswith(("_tests.rs", "/tests.rs")):
                continue
            if not links and rel.startswith(HIDDEN):
                continue
            found = scan(path, rel, LINKS, False) if links else scan(path, rel)
            for number, lit in found:
                total += 1
                print(f"{rel}:{number}: {lit}")
    what = "links to upstream outside test code" if links else "strings naming upstream outside i18n"
    print(f"{what}: {total}")
    return 1 if total else 0


sys.exit(main())
