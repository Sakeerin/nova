#!/usr/bin/env bash
# The dependency inventory (spec
# docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md §3.4,
# §3.5): every crates.io package of Cargo.lock with its licence and where
# it goes, and the packages the VS Code extension's .vsix ships, written as
# docs/security/dependencies.md's tables between their markers; and
# THIRD-PARTY-NOTICES, the licence texts of the crates linked into the
# release `nova`. It reads `cargo tree` and `cargo metadata`, which need
# every package downloaded (`cargo fetch --locked`), and runs from the
# repository's root: by whoever changes Cargo.lock, and in CI's
# Dependencies job with --check. crates/nova-cli/tests/security.rs holds
# what it writes to the lock, deny.toml and package-lock.json, offline.
#
# Usage: inventory.sh [--check]
#   --check  write both to a temporary directory and fail on any difference
#            from the committed files, line ends aside
set -euo pipefail
export LC_ALL=C

check=0
case "$#:${1:-}" in
  0:) ;;
  1:--check) check=1 ;;
  *)
    echo "usage: inventory.sh [--check]" >&2
    exit 2
    ;;
esac
page=docs/security/dependencies.md
notices=THIRD-PARTY-NOTICES
crates_io="registry+https://github.com/rust-lang/crates.io-index"
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fail() {
  echo "inventory: $*" >&2
  exit 1
}

# The release's targets, from release.yml's build matrix, so that there is
# one list.
targets=()
while IFS= read -r target; do
  targets+=("$target")
done < <(tr -d '\r' < .github/workflows/release.yml | sed -n 's/^ *target: \([A-Za-z0-9_.-]*\)$/\1/p')
[ "${#targets[@]}" -eq 4 ] || fail "expected release.yml's 4 targets, found ${#targets[@]}"

# JSON, one token a line, each string whole; then, for every element of
# the root's array or object `top`, its key (an object's) and the scalar
# fields named, tab-separated, `null` as empty.
json_fields() { # FILE TOP FIELD...
  local file=$1 top=$2
  shift 2
  grep -oE '"([^"\\]|\\.)*"|[][{}:,]|-?[0-9][0-9.eE+-]*|true|false|null' "$file" |
    awk -v top="$top" -v fields="$*" '
      function unq(s) {
        if (s == "null") return ""
        if (s !~ /^"/) return s
        s = substr(s, 2, length(s) - 2)
        gsub(/\\"/, "\"", s); gsub(/\\\//, "/", s); gsub(/\\\\/, "\\", s)
        return s
      }
      BEGIN { nf = split(fields, want, " ") }
      $0 == ":" { next }
      $0 == "," { if (kind[d] == "{") wantkey[d] = 1; next }
      $0 == "{" || $0 == "[" {
        d++; kind[d] = $0; wantkey[d] = ($0 == "{"); key[d] = ""
        if (d == 3 && key[1] == top) { inside = 1; split("", val) }
        next
      }
      $0 == "}" || $0 == "]" {
        if (d == 3 && inside) {
          line = key[2]
          for (i = 1; i <= nf; i++) line = line "\t" val[want[i]]
          print line
          inside = 0
        }
        d--; next
      }
      kind[d] == "{" && wantkey[d] { key[d] = unq($0); wantkey[d] = 0; next }
      d == 3 && inside { val[key[3]] = unq($0) }'
}

# Every package: name, version, source, licence, licence file, manifest,
# repository.
cargo metadata --locked --format-version 1 > "$work/metadata.json"
json_fields "$work/metadata.json" packages \
  name version source license license_file manifest_path repository |
  cut -f 2- > "$work/packages.tsv"

# The packages a `cargo tree` reaches, as `name version`.
reach() { # SET ARGS...
  local set=$1
  shift
  cargo tree --locked --prefix none -f '{p}' "$@" |
    awk -v set="$set" 'NF >= 2 { print set, $1, substr($2, 2) }'
}
{
  for target in "${targets[@]}"; do
    reach nova -p nova-cli -e normal,no-proc-macro --target "$target"
    reach runtime -p nova-runtime -e normal,no-proc-macro --target "$target"
    reach build -p nova-cli -e normal,build --target "$target"
  done
  reach playground -p nova-playground -e normal,no-proc-macro --target wasm32-unknown-unknown
  reach other --workspace -e normal,build --target all
  reach dev --workspace -e normal,build,dev --target all
} > "$work/reached.txt"

# One row for each crates.io package: crate, version, licence, where (the
# first of nova, build, other, dev that reaches it, else none), runtime,
# playground, directory, repository, licence file, "-" for none; sorted by
# crate, then version.
awk -F '\t' -v crates_io="$crates_io" '
  function or_none(s) { return s == "" ? "-" : s }
  FNR == NR { split($0, w, " "); in_set[w[1], w[2] " " w[3]] = 1; next }
  $3 != crates_io {
    if ($3 != "") { print "inventory: " $1 " " $2 " is from " $3 ", not crates.io" > "/dev/stderr"; bad = 1 }
    next
  }
  {
    k = $1 " " $2
    where = "none"
    if ((("nova", k) in in_set)) where = "nova"
    else if ((("build", k) in in_set)) where = "build"
    else if ((("other", k) in in_set)) where = "other"
    else if ((("dev", k) in in_set)) where = "dev"
    dir = $6; sub(/[\/\\]Cargo\.toml$/, "", dir)
    print $1 "\t" $2 "\t" or_none($4) "\t" where "\t" ((("runtime", k) in in_set) ? "yes" : "no") "\t" \
      ((("playground", k) in in_set) ? "yes" : "no") "\t" dir "\t" or_none($7) "\t" or_none($5)
  }
  END { if (bad) exit 1 }' "$work/reached.txt" "$work/packages.tsv" |
  sort -t "$(printf '\t')" -k1,1 -k2,2 > "$work/rows.tsv"
[ -s "$work/rows.tsv" ] || fail "no crates.io package found"
if grep -q '|' "$work/rows.tsv"; then
  fail "a package's field holds '|', which a table cannot"
fi

# The page's generated parts, each between its marker and `<!-- end -->`.
{
  awk -F '\t' '
    { n[$4]++; all++; if ($5 == "yes") rt++; if ($6 == "yes") pg++ }
    END {
      print "<!-- inventory: where -->"
      print "| where | crates | what it is |"
      print "|---|---|---|"
      print "| `nova` | " (n["nova"] + 0) " | linked into the release `nova` on one of its four targets |"
      print "| `runtime` | " (rt + 0) " | of those, also in the runtime archive, so in every native program `nova` builds |"
      print "| `playground` | " (pg + 0) " | in the wasm of the playground |"
      print "| `build` | " (n["build"] + 0) " | at the build time of `nova` alone: proc macros, their dependencies, and the dependencies of build scripts |"
      print "| `other` | " (n["other"] + 0) " | normal or build dependencies of the other members, or of other targets |"
      print "| `dev` | " (n["dev"] + 0) " | tests, benches and examples alone |"
      print "| `none` | " (n["none"] + 0) " | in the lock, reached by no build here |"
      print "| all | " all " | every crates.io package of `Cargo.lock` |"
      print "<!-- end -->"
    }' "$work/rows.tsv"
  echo "<!-- inventory: licences -->"
  echo "| licence | crates | in \`nova\` |"
  echo "|---|---|---|"
  awk -F '\t' '{ n[$3]++; if ($4 == "nova") v[$3]++; all++; nova += ($4 == "nova") }
    END {
      for (l in n) printf "%d\t%s\t%d\n", n[l], l, v[l]
      printf "-1\tall\t%d\t%d\n", all, nova
    }' "$work/rows.tsv" |
    sort -t "$(printf '\t')" -k1,1nr -k2,2 |
    awk -F '\t' '$1 == -1 { print "| all | " $3 " | " $4 " |"; next } { print "| " $2 " | " $1 " | " $3 " |" }'
  echo "<!-- end -->"
  echo "<!-- inventory: crates -->"
  echo "| crate | version | licence | where | runtime | playground |"
  echo "|---|---|---|---|---|---|"
  awk -F '\t' '{ print "| " $1 " | " $2 " | " $3 " | " $4 " | " $5 " | " $6 " |" }' "$work/rows.tsv"
  echo "<!-- end -->"
  echo "<!-- inventory: npm -->"
  echo "| package | version | licence |"
  echo "|---|---|---|"
  json_fields tools/vscode-nova/package-lock.json packages version license dev |
    awk -F '\t' '$1 != "" && $4 != "true" { name = $1; sub(/.*node_modules\//, "", name); print name "\t" $2 "\t" $3 }' |
    sort -t "$(printf '\t')" -k1,1 -k2,2 |
    awk -F '\t' '{ print "| " $1 " | " $2 " | " $3 " |" }'
  echo "<!-- end -->"
} > "$work/sections.md"
[ -f "$page" ] || fail "no $page"
mkdir "$work/out"
tr -d '\r' < "$page" | awk '
  FNR == NR {
    if ($0 ~ /^<!-- inventory: .* -->$/) { cur = $0; have[cur] = 1; body[cur] = ""; next }
    if ($0 != "<!-- end -->") body[cur] = body[cur] $0 "\n"
    next
  }
  skip && $0 == "<!-- end -->" { skip = 0; print; next }
  skip { next }
  $0 in have { print; printf "%s", body[$0]; done[$0] = 1; skip = 1; next }
  { print }
  END {
    if (skip) { print "inventory: no <!-- end --> after a marker" > "/dev/stderr"; exit 1 }
    for (m in have) if (!(m in done)) { print "inventory: the page has no " m > "/dev/stderr"; exit 1 }
  }' "$work/sections.md" - > "$work/out/dependencies.md"

# The licence files of each crate in `nova`: name, version, file, and the
# digest of its text, line ends normalised; each text kept once.
digest() {
  if command -v sha256sum > /dev/null 2>&1; then
    sha256sum | cut -d ' ' -f 1
  else
    shasum -a 256 | cut -d ' ' -f 1
  fi
}
mkdir "$work/texts"
text_of() { # FILE: print its digest, keeping its text
  local h
  tr -d '\r' < "$1" > "$work/text"
  # A text that does not end its last line gets a line end.
  if [ -s "$work/text" ] && [ -n "$(tail -c 1 "$work/text")" ]; then
    echo >> "$work/text"
  fi
  h=$(digest < "$work/text")
  [ -f "$work/texts/$h" ] || cp "$work/text" "$work/texts/$h"
  echo "$h"
}
own=$(text_of LICENSE-CDLA-PERMISSIVE-2.0)
while IFS="$(printf '\t')" read -r name version licence where runtime playground dir repository license_file; do
  [ "$where" = nova ] || continue
  if [ "$license_file" != - ]; then
    printf '%s %s\t%s\t%s\n' "$name" "$version" "${license_file##*/}" "$(text_of "$dir/$license_file")"
    continue
  fi
  for file in "$dir"/*; do
    [ -f "$file" ] || continue
    base=${file##*/}
    case "$(printf '%s' "$base" | tr 'a-z' 'A-Z')" in
      LICENSE* | LICENCE* | COPYING* | NOTICE* | UNLICENSE*) ;;
      *) continue ;;
    esac
    printf '%s %s\t%s\t%s\n' "$name" "$version" "$base" "$(text_of "$file")"
  done
done < "$work/rows.tsv" > "$work/files.tsv"

# Which texts each crate takes (R7): under OR, the term whose licences the
# crate ships files for, the first of MIT, Apache-2.0, then deny.toml's
# allow-list's order; under AND, each; a file named for the licence where a
# crate ships several, else its files named for none; every NOTICE file
# always. A crate that ships no text for a licence takes the text the
# other crates here most often ship for it, named; a crate with neither
# stops the script. The notices are printed with `@text DIGEST` where each
# text goes.
awk -F '\t' -v own="$own" '
  function pref(id) {
    if (id == "MIT") return 1
    if (id == "Apache-2.0") return 2
    if (id == "Apache-2.0 WITH LLVM-exception") return 3
    if (id == "ISC") return 4
    if (id == "BSD-2-Clause") return 5
    if (id == "BSD-3-Clause") return 6
    if (id == "CDLA-Permissive-2.0") return 7
    if (id == "Unicode-3.0") return 8
    return 100
  }
  # An SPDX expression, `/` read as OR, as terms joined by "|", each its
  # licences joined by "&".
  function dnf(s,   e) {
    gsub(/\//, " OR ", s); gsub(/\(/, " ( ", s); gsub(/\)/, " ) ", s)
    ntok = split(s, tok, " "); pos = 1
    e = p_or()
    if (pos <= ntok || e == "") { print "inventory: cannot read the licence " s > "/dev/stderr"; exit 1 }
    return e
  }
  function p_or(   a) {
    a = p_and()
    while (pos <= ntok && tok[pos] == "OR") { pos++; a = a "|" p_and() }
    return a
  }
  function p_and(   a, b, i, j, na, nb, ta, tb, r) {
    a = p_one()
    while (pos <= ntok && tok[pos] == "AND") {
      pos++; b = p_one(); r = ""
      na = split(a, ta, "|"); nb = split(b, tb, "|")
      for (i = 1; i <= na; i++) for (j = 1; j <= nb; j++) r = r (r == "" ? "" : "|") ta[i] "&" tb[j]
      a = r
    }
    return a
  }
  function p_one(   a) {
    if (tok[pos] == "(") { pos++; a = p_or(); if (tok[pos] != ")") return ""; pos++; return a }
    if (pos > ntok || tok[pos] ~ /^(AND|OR|WITH|\))$/) return ""
    a = tok[pos++]
    if (pos < ntok && tok[pos] == "WITH") { a = a " WITH " tok[pos + 1]; pos += 2 }
    return a
  }
  # The word a licence file is named by: LICENSE-MIT by MIT.
  function key(id,   k) {
    if (id ~ /^Apache-2\.0/) return "APACHE"
    if (id ~ /^BSD-/) return "BSD"
    if (id ~ /^CDLA-/) return "CDLA"
    if (id ~ /^Unicode-/) return "UNICODE"
    k = toupper(id); sub(/-.*/, "", k)
    return k
  }
  # A file by its name: "notice", the key it is named by, or "" for none.
  function kind(base,   u, n, t, i) {
    u = toupper(base); gsub(/[^A-Z0-9]+/, " ", u); n = split(u, t, " ")
    for (i = 1; i <= n; i++) if (t[i] == "NOTICE") return "notice"
    for (i = 1; i <= n; i++) if (t[i] in known) return t[i]
    return ""
  }
  function ships(c, id,   i) {
    for (i = 1; i <= nfile[c]; i++) if (fkind[c, i] == key(id) || fkind[c, i] == "") return 1
    return 0
  }
  function choose(c,   terms, n, i, ids, m, j, worst, rank, best, bestrank) {
    n = split(dnf(lic[c]), terms, "|"); bestrank = 1e9
    for (i = 1; i <= n; i++) {
      m = split(terms[i], ids, "&"); worst = 0
      for (j = 1; j <= m; j++) {
        rank = pref(ids[j]) + (ships(c, ids[j]) ? 0 : 1000)
        if (rank > worst) worst = rank
      }
      if (worst < bestrank) { bestrank = worst; best = terms[i] }
    }
    return best
  }
  function take(c, h, why) {
    if ((c, h) in took) { if (index(", " tlabel[c, h] ", ", ", " why ", ") == 0) tlabel[c, h] = tlabel[c, h] ", " why; return }
    took[c, h] = 1; ntake[c]++; tdig[c, ntake[c]] = h; tlabel[c, h] = why
  }
  function wrap(s, width,   out, line, n, w, i) {
    n = split(s, w, " "); line = ""; out = ""
    for (i = 1; i <= n; i++) {
      if (line != "" && length(line) + 1 + length(w[i]) > width) { out = out line "\n"; line = "    " w[i] }
      else line = (line == "" ? w[i] : line " " w[i])
    }
    return out line
  }
  BEGIN {
    split("MIT APACHE ISC BSD 0BSD ZLIB UNLICENSE CDLA UNICODE BSL LGPL GPL MPL", k, " ")
    for (i in k) known[k[i]] = 1
    split("MIT APACHE ISC ZLIB UNLICENSE 0BSD", k, " ")
    split("MIT Apache-2.0 ISC Zlib Unlicense 0BSD", v, " ")
    for (i in k) canon[k[i]] = v[i]
  }
  FNR == NR {
    i = ++nfile[$1]; fname[$1, i] = $2; fhash[$1, i] = $3; fkind[$1, i] = kind($2)
    next
  }
  $4 == "nova" {
    c = $1 " " $2; order[++nc] = c; lic[c] = $3; rt[c] = $5; repo[c] = ($8 == "-" ? "no repository given" : $8)
  }
  END {
    # The texts each licence is shipped as, for a crate that ships none:
    # files named for it, and the files of crates under it alone.
    for (ci = 1; ci <= nc; ci++) {
      c = order[ci]
      for (i = 1; i <= nfile[c]; i++) {
        f = fkind[c, i]; l = ""
        if (f in canon) l = canon[f]
        else if (f == "" && dnf(lic[c]) == lic[c]) l = lic[c]
        if (l == "" || (l, fhash[c, i], c) in pooled) continue
        pooled[l, fhash[c, i], c] = 1; count[l, fhash[c, i]]++
        if (!((l, fhash[c, i]) in first)) { first[l, fhash[c, i]] = ci; firstc[l, fhash[c, i]] = c }
      }
    }
    for (ci = 1; ci <= nc; ci++) {
      c = order[ci]; m = split(choose(c), ids, "&")
      for (j = 1; j <= m; j++) {
        id = ids[j]; got = 0
        for (i = 1; i <= nfile[c]; i++) if (fkind[c, i] == key(id)) { take(c, fhash[c, i], id); got = 1 }
        if (!got) for (i = 1; i <= nfile[c]; i++) if (fkind[c, i] == "") { take(c, fhash[c, i], id); got = 1 }
        if (got) continue
        best = ""; bestn = 0; besti = 0
        # The most shipped text, then the first crate to ship one, then the lower digest: never the order of for-in.
        for (pk in count) {
          split(pk, p, SUBSEP)
          if (p[1] != id) continue
          if (count[pk] > bestn || (count[pk] == bestn && (first[pk] < besti || (first[pk] == besti && (p[2] "") < (best ""))))) { best = p[2]; bestn = count[pk]; besti = first[pk] }
        }
        if (best == "") {
          print "inventory: " c " ships no licence file, and no crate here ships a " id " text: it needs an entry by hand, which the user approves" > "/dev/stderr"
          exit 1
        }
        take(c, best, id)
        note[c] = (note[c] == "" ? "" : note[c] "; ") "no licence file in the package: the " id " text as " firstc[id, best] " ships it"
      }
      for (i = 1; i <= nfile[c]; i++) if (fkind[c, i] == "notice") take(c, fhash[c, i], "notice")
    }
    for (ci = 1; ci <= nc; ci++) {
      c = order[ci]; refs = ""
      for (j = 1; j <= ntake[c]; j++) {
        h = tdig[c, j]
        if (h == own) { refs = refs (refs == "" ? "" : ", ") "LICENSE-CDLA-PERMISSIVE-2.0"; continue }
        if (!(h in num)) { num[h] = ++nt; dig[nt] = h }
        nls = split(tlabel[c, h], ls, ", ")
        for (x = 1; x <= nls; x++) if (index(", " label[h] ", ", ", " ls[x] ", ") == 0) label[h] = (label[h] == "" ? "" : label[h] ", ") ls[x]
        covers[h] = (covers[h] == "" ? "" : covers[h] ", ") c
        refs = refs (refs == "" ? "" : ", ") "text " num[h]
      }
      line[ci] = "- " c (rt[c] == "yes" ? " (runtime)" : "") ": " lic[c] "; " repo[c] "; " refs (note[c] == "" ? "" : "; " note[c])
    }
    print "Crates (" nc ")"
    print ""
    for (ci = 1; ci <= nc; ci++) print line[ci]
    print ""
    print "Texts (" nt ")"
    for (t = 1; t <= nt; t++) {
      h = dig[t]
      print ""
      print "================================================================================"
      print "Text " t ": " label[h]
      print wrap("For " covers[h] ".", 80)
      print "================================================================================"
      print ""
      print "@text " h
    }
  }' "$work/files.tsv" "$work/rows.tsv" > "$work/notices.plan"

{
  cat << 'EOF'
THIRD-PARTY-NOTICES

The `nova` in this archive is built from Nova's own code, under
LICENSE-MIT and LICENSE-APACHE beside this file, and from the third-party
crates below, each under its own licence. Those marked "(runtime)" are also
in the runtime that `nova` links into every native program it builds.

This file is made by .github/scripts/inventory.sh from Cargo.lock and each
crate's own licence files (spec
docs/superpowers/specs/2026-12-13-phase-6-6-hardening-design.md §3.5); do
not edit it by hand. Each crate is listed with its version, its licence
expression, its repository and the texts that apply: under OR, the text of
the first of MIT, Apache-2.0 and the others that it offers and ships a file
for; under AND, each; any NOTICE file it ships; and, for a crate that
ships no licence file, the text the other crates here most often ship for
its licence, named. Identical texts are written once, headed by the crates
they cover. The CDLA-Permissive-2.0 agreement of webpki-roots' root
certificates is LICENSE-CDLA-PERMISSIVE-2.0, beside this file, named here
and not repeated.

EOF
  while IFS= read -r plan; do
    case "$plan" in
      "@text "*) cat "$work/texts/${plan#@text }" ;;
      *) printf '%s\n' "$plan" ;;
    esac
  done < "$work/notices.plan"
} > "$work/out/$notices"

if [ "$check" -eq 1 ]; then
  status=0
  for file in "$page" "$notices"; do
    if ! tr -d '\r' < "$file" | cmp -s - "$work/out/${file##*/}"; then
      echo "inventory: $file differs from what the lock gives:" >&2
      tr -d '\r' < "$file" | diff -u - "$work/out/${file##*/}" | head -n 40 >&2 || true
      status=1
    fi
  done
  if [ "$status" -ne 0 ]; then
    fail "run .github/scripts/inventory.sh and commit what it writes"
  fi
  echo "inventory: $page and $notices match the lock"
else
  cp "$work/out/dependencies.md" "$page"
  cp "$work/out/$notices" "$notices"
  echo "inventory: wrote $page and $notices"
fi
