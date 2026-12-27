#!/usr/bin/env bash
# Reads the changed files, one per line, and prints the accessibility suites to run as a JSON list.
# A file without a rule runs all the suites.
set -euo pipefail

design_system=false
app=false

while IFS= read -r file || [ -n "$file" ]; do
  case "$file" in
    "") ;;
    # The app suite does not open the previews
    src/routes/design-system/*) design_system=true ;;
    # No browser test uses them
    *.md | *.test.ts | openspec/* | src-tauri/* | tests/design-system/* | .editorconfig | .gitignore | .github/CODEOWNERS | rust-toolchain.toml) ;;
    tests/a11y/app/* | tests/a11y/screens.a11y.ts) app=true ;;
    tests/a11y/*.a11y.ts) design_system=true ;;
    # The layout of all the pages, that of the design system included
    src/routes/+layout* | src/lib/shell/themeState.svelte.ts) design_system=true app=true ;;
    src/lib/domains/* | src/lib/shell/* | src/routes/*) app=true ;;
    *) design_system=true app=true ;;
  esac
done

suites=()
if $design_system; then suites+=('"design-system"'); fi
if $app; then suites+=('"app"'); fi
(IFS=,; echo "[${suites[*]-}]")
