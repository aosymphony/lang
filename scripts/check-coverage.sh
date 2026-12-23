#!/usr/bin/env bash
# GATE — THE CATALOGUES' COVERAGE: the GUI texts (the keys the GUI's
# i18nmatch extraction finds in ao-fgui/gui-svelte) and the fleet's message
# templates that each language's catalogue (specs/catalogs/<lang>.yaml)
# lacks. A string added since the last translation stays English in the GUI
# until a translator adds it; this gate says how many, per language, before
# a cut (fill them with `aoex translate --kind gui,messages`).
#
#   check-coverage.sh [--fleet DIR] [--lang LIST] [--max-missing N] [--json FILE]
#
# --fleet: the fleet root (default: the fleet ao-lang sits in — the directory
# above op/ when the checkouts are kept under op/ cl/ internal/);
# --max-missing: how many missing entries per kind × language pass (default
# 0). Counts come from the translation status (ao-docs/translate, under
# $AO_DOCS_PYTHON — PyYAML), which reads the catalogues and sends nothing.
# Exit 0 within the limit, 1 above it, 2 when the status cannot be read.
set -uo pipefail
here="$(cd "$(dirname "$0")/.." && pwd)"
fleet="$(cd "$here/.." && pwd)"
langs=""
max=0
json=""
while [ $# -gt 0 ]; do
    case "$1" in
        --fleet) fleet="$2"; shift 2 ;;
        --lang) langs="$2"; shift 2 ;;
        --max-missing) max="$2"; shift 2 ;;
        --json) json="$2"; shift 2 ;;
        -h|--help) sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'; exit 0 ;;
        *) echo "check-coverage.sh: unknown argument $1" >&2; exit 2 ;;
    esac
done
# a side directory (op/ cl/ internal/ of the layout) stands for the fleet above it
case "$(basename "$fleet")" in op|cl|internal|in) [ -d "$(dirname "$fleet")/op" ] && fleet="$(dirname "$fleet")" ;; esac
py="${AO_DOCS_PYTHON:-python3}"
# ao-docs's checkout: op/docs of the layout, or a flat fleet's docs
for tool in "$fleet"/op/docs "$fleet"/cl/docs "$fleet"/internal/docs "$fleet"/in/docs "$fleet"/docs; do
    tool="$tool/translate/aotranslate.py"; [ -f "$tool" ] && break
done
[ -f "$tool" ] || { echo "check-coverage.sh: no $tool — the translation status is ao-docs's" >&2; exit 2; }
"$py" -c 'import yaml' 2>/dev/null || { echo "check-coverage.sh: $py lacks PyYAML — set AO_DOCS_PYTHON" >&2; exit 2; }
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
args=(--status --kind gui,messages --fleet "$fleet" --json "$tmp/status.json")
[ -n "$langs" ] && args+=(--lang "$langs")
"$py" "$tool" "${args[@]}" > "$tmp/status.out" 2>&1 || { tail -n 20 "$tmp/status.out" >&2; exit 2; }
[ -n "$json" ] && cp "$tmp/status.json" "$json"
echo "==================== catalogue coverage :: gui texts + messages ===================="
"$py" - "$tmp/status.json" "$max" <<'PY'
import json, sys
rows = json.load(open(sys.argv[1]))["rows"]
limit = int(sys.argv[2])
over = 0
print(f"{'KIND':<9} {'LANG':<6} {'TOTAL':>6} {'MISSING':>8}  COVERED")
for r in rows:
    if r["kind"] not in ("gui", "messages"):
        continue
    total, missing = int(r["total"] or 0), int(r["missing"] or 0)
    pct = 100.0 * (total - missing) / total if total else 100.0
    flag = "  !!" if missing > limit else ""
    over += missing > limit
    print(f"{r['kind']:<9} {r['lang']:<6} {total:>6} {missing:>8}  {pct:5.1f} %{flag}")
if over:
    print(f"{over} kind × language row(s) miss more than {limit} entr(y/ies) — fill them: aoex translate --kind gui,messages --lang <lang>")
    sys.exit(1)
print("every catalogue covers the GUI texts and the messages")
PY
