#!/usr/bin/env bash
# R-083: a URL, host, port, credential or machine path as a string literal in Rust sources
# Fits: rust
# layout: workspace
# shellcheck source-path=SCRIPTDIR
#
# R-083 — No hardcoded environment-specific values in core/ and adapters/.
#
# URLs, hostnames, ports, credentials and environment-specific paths belong in
# configuration. A literal one compiled into `core/**` or `adapters/**` is a
# deployment decision frozen into the binary.
#
# Only string literals are inspected. A URL in a doc comment is a citation,
# and prose is not configuration.
#
# Scope: `components/*/src/**` and `apps/*/src/**`. Test fixtures under
# `tests/` are out: a recorded response is data, and the fixture files say
# where they came from.
#
# Vacuous: no source files → exit 0.
#
# per-file: *.rs
#
# Paths on argv replace the tree walk, which is how `qa.sh --file` runs this on
# one freshly written file. They arrive absolute; every exclusion above still
# applies to them.
#
# Usage: scripts/check-env-literals.sh [file ...]
set -euo pipefail

script_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
project_root="${QA_ROOT:-$(cd "${script_dir}/.." && pwd)}"
. "${script_dir}/lib/workspaces.sh"
if [ $# -eq 0 ]; then
  app_root="$(app_workspace_path "${project_root}")" || exit 1
fi

violations=0

declare -a FORBIDDEN=(
  'https?://[^"]+|scheme-qualified URL'
  '\bwss?://[^"]+|websocket endpoint'
  '\blocalhost\b|localhost'
  '\b127\.0\.0\.1\b|loopback address'
  '\b0\.0\.0\.0\b|wildcard bind address'
  '\b(1?[0-9]{1,2}|2[0-4][0-9]|25[0-5])(\.(1?[0-9]{1,2}|2[0-4][0-9]|25[0-5])){3}\b|IPv4 literal'
  '\b[a-z0-9-]+\.(com|org|net|io|xyz|dev|sh|app|cloud|finance)\b|hostname'
  '(^|:)(8[0-9]{3}|30[0-9]{2}|5432|6379|27017|9090)$|service port'
  '/Users/[A-Za-z0-9._-]+|developer home directory'
  '/home/[A-Za-z0-9._-]+|developer home directory'
  '^/(etc|var|opt|srv)/|absolute system path'
  '\$\{?[A-Z][A-Z0-9_]{2,}\}?|environment variable name'
)

readonly CREDENTIAL_KEYS='\b(api[_-]?key|secret|password|passwd|private[_-]?key|mnemonic|seed[_-]?phrase|bearer|access[_-]?token)\b[^"\n]{0,40}[:=][[:space:]]*r?#*\\?"'

string_literals() {
  perl -ne '
    next if m{^\s*//};
    s{(?<!:)//[^\n]*$}{};
    my $line = $.;
    while (m{r?\#*"((?:[^"\\]|\\.)*)"}g) {
      my $s = $1;
      next if $s eq q{};
      print "$line:$s\n";
    }
  ' "$1"
}

# WHY: the loop below starts several processes per file and pattern, so suspects reads the whole list "$1" in a
# few and leaves it only the files that may break the rule, by the loop's own patterns and literals.
suspects() {
  local list="$1" entry
  local -a patterns=()
  for entry in "${FORBIDDEN[@]}"; do
    patterns+=(-e "${entry%|*}")
  done

  LITERALS="${work}/literals" OWNERS="${work}/owners" perl -e '
    open my $list, "<", $ARGV[0] or die "$ARGV[0]: $!\n";
    open my $literals, ">>", $ENV{LITERALS} or die "$ENV{LITERALS}: $!\n";
    open my $owners, ">>", $ENV{OWNERS} or die "$ENV{OWNERS}: $!\n";
    for my $file (split /\0/, do { local $/; <$list> }) {
      open my $source, "<", $file or die "$file: $!\n";
      while (<$source>) {
        next if m{^\s*//};
        s{(?<!:)//[^\n]*$}{};
        while (m{r?\#*"((?:[^"\\]|\\.)*)"}g) {
          my $s = $1;
          next if $s eq q{};
          print $literals "$s\n";
          print $owners "$file\0";
        }
      }
    }
  ' "${list}"

  grep -nE "${patterns[@]}" "${work}/literals" | cut -d: -f1 >"${work}/lines" || true
  xargs -0 grep -lEi --null "${CREDENTIAL_KEYS}" <"${list}" >"${work}/credentials" 2>/dev/null || true

  perl -e '
    local $/;
    my ($list, $owners, $lines, $credentials) = map { open my $f, "<", $_ or die "$_: $!\n"; scalar(<$f>) // q{} } @ARGV;
    my @owners = split /\0/, $owners;
    my %suspect = map { $_ => 1 } split(/\0/, $credentials), map { $owners[$_ - 1] } split /\n/, $lines;
    print map { "$_\0" } grep { $suspect{$_} } split /\0/, $list;
  ' "${list}" "${work}/owners" "${work}/lines" "${work}/credentials"
}

work="$(mktemp -d)"
trap 'rm -rf "${work}"' EXIT

if [ $# -gt 0 ]; then
  printf '%s\0' "$@" >"${work}/files"
else
  find "${app_root}/components" "${app_root}/apps" \
    -path '*/target' -prune -o \
    -path '*/tests/*' -prune -o \
    -path '*/src/*' -type f -name '*.rs' -print0 >"${work}/files" 2>/dev/null || true
fi
scanned="$(tr -dc '\0' <"${work}/files" | wc -c | tr -d ' ')"
if [[ "${scanned}" -gt 0 ]]; then
  suspects "${work}/files" >"${work}/suspects"
else
  : >"${work}/suspects"
fi

while IFS= read -r -d '' file; do
  rel="${file#"${project_root}/"}"

  literals="$(string_literals "${file}")"
  [[ -n "${literals}" ]] || continue

  for entry in "${FORBIDDEN[@]}"; do
    pattern="${entry%|*}"
    what="${entry##*|}"
    hits="$(printf '%s\n' "${literals}" | sed 's/^[0-9]*://' | grep -nE "${pattern}" || true)"
    [[ -n "${hits}" ]] || continue
    echo "[R-083] ${rel}: ${what} in a string literal"
    printf '%s\n' "${literals}" | grep -E "${pattern}" | sed -n '1,5s/^/    /p'
    violations=$((violations + 1))
  done

  creds="$(grep -nEi "${CREDENTIAL_KEYS}" "${file}" 2>/dev/null | grep -vE '^[0-9]+:[[:space:]]*//' || true)"
  if [[ -n "${creds}" ]]; then
    echo "[R-083] ${rel}: credential-shaped assignment"
    printf '%s\n' "${creds}" | sed -n '1,5s/^/    /p'
    violations=$((violations + 1))
  fi
done <"${work}/suspects"

if [[ "${scanned}" -eq 0 ]]; then
  echo "[ OK ] R-083: no source under components/*/src or apps/*/src (vacuous)"
  exit 0
fi

if [[ "${violations}" -gt 0 ]]; then
  echo "[FAIL] R-083: ${violations} environment-specific literal(s)"
  exit 1
fi

echo "[ OK ] R-083: no environment-specific literals (${scanned} file(s))"
exit 0
