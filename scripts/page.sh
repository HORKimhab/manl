#!/usr/bin/env bash
set -euo pipefail

root=$(cd "$(dirname "$0")/.." && pwd)
pages_dir=${MANL_PAGES_DIR:-$root/pages}
models=$root/scripts/models.tsv
ollama_url=${MANL_OLLAMA_URL:-http://localhost:11434}

die() {
  echo "page.sh: $*" >&2
  exit 1
}

usage() {
  cat >&2 <<'EOF'
usage: scripts/page.sh prep   <page> <lang> [section]
       scripts/page.sh draft  <page> <lang> [section] [--model=<name>] [--force]
       scripts/page.sh build  <page> <lang> [section] [--force]
       scripts/page.sh check  <page> <lang> [section]
       scripts/page.sh readme
env:   MANL_VERSION, MANL_REFERENCE (prep), MANL_OLLAMA_URL (draft)
EOF
  exit 2
}

setup() {
  page="" lang="" section="" force=0 section_given=0 model_opt=""
  for a in "$@"; do
    case $a in
      --force) force=1 ;;
      --model=*) model_opt=${a#--model=} ;;
      *)
        if [ -z "$page" ]; then page=$a
        elif [ -z "$lang" ]; then lang=$a
        elif [ -z "$section" ]; then section=$a section_given=1
        else usage
        fi
        ;;
    esac
  done
  [ -n "$page" ] && [ -n "$lang" ] || usage
  if [ -z "$section" ]; then
    local src
    src=$(man -w "$page" 2>/dev/null | head -1 || true)
    [ -n "$src" ] || die "no man page for '$page'"
    section=$(basename "$src" | sed -E 's/\.gz$//; s/.*\.([0-9n]).*$/\1/')
  fi
  work=/tmp/manl/$page.$section
  src_dir=$work/src
  drafts=$work/$lang
  out=$pages_dir/$lang/man$section/$page.md
  rel=${out#"$root"/}
}

has_draft() {
  local nn
  nn=$(basename "$1")
  nn=${nn%%-*}
  ls "$drafts/$nn"*.md >/dev/null 2>&1
}

prep() {
  rm -rf "$src_dir"
  mkdir -p "$src_dir" "$drafts"
  MANWIDTH=100 man "$section" "$page" 2>/dev/null | col -bx > "$work/man.txt" || true
  [ -s "$work/man.txt" ] || die "man $section $page produced no output"

  awk -v dir="$src_dir" -v list="$work/sections.txt" '
    { line[NR] = $0 }
    END {
      last = NR
      while (last > 0 && line[last] ~ /^[ \t]*$/) last--
      printf "" > list
      for (i = 1; i < last; i++) {
        l = line[i]
        if (l ~ /^[A-Z][A-Z0-9 ,\/()_-]*[A-Z0-9)]$/) {
          if (f) close(f)
          n++
          slug = l
          gsub(/[^A-Za-z0-9]+/, "_", slug)
          f = sprintf("%s/%02d-%s.txt", dir, n, slug)
          print l > list
          printf "" > f
          continue
        }
        if (n) print l > f
      }
    }' "$work/man.txt"

  grep -hoE '^ {3,12}-{1,2}[A-Za-z0-9?@#][A-Za-z0-9_-]*' "$src_dir"/*.txt \
    | tr -d ' ' | sort -u > "$work/options.txt" || true

  local version=${MANL_VERSION:-} reference=${MANL_REFERENCE:-none} src_cmd="man $page"
  [ -n "$version" ] || version=$(awk 'NF { l = $0 } END { print l }' "$work/man.txt" | tr -s ' ' | sed 's/^ //; s/ $//')
  [ "$section_given" = 1 ] && src_cmd="man $section $page"

  cat > "$drafts/00-head.md" <<EOF
---
source: $src_cmd
upstream_version: $version
updated: $(date +%F)
reference: $reference
---

# $page($section)
EOF

  echo "page     $rel$([ -e "$out" ] && echo ' (exists)' || true)"
  echo "version  $version"
  echo "options  $(wc -l < "$work/options.txt" | tr -d ' ')"
  echo "drafts   $drafts"
  local done_count=0
  echo "todo:"
  for f in "$src_dir"/*.txt; do
    if has_draft "$f"; then
      done_count=$((done_count + 1))
    else
      printf '  %s  (%s lines)\n' "$f" "$(wc -l < "$f" | tr -d ' ')"
    fi
  done
  echo "done     $done_count"
  suggest
}

lang_row() {
  awk -F'\t' -v l="$lang" 'NR > 1 && $1 == l { print; exit }' "$models" 2>/dev/null || true
}

ollama_status() {
  command -v ollama >/dev/null 2>&1 || { echo "not installed: brew install ollama"; return; }
  local list
  list=$(ollama list 2>/dev/null) || { echo "not running: ollama serve"; return; }
  if printf '%s\n' "$list" | awk 'NR > 1 { print $1 }' | grep -qx "$1"; then
    echo "ready"
  else
    echo "model missing: ollama pull $1"
  fi
}

suggest() {
  local row name model quality
  row=$(lang_row)
  if [ -z "$row" ]; then
    echo "suggest  unknown: $lang is not in scripts/models.tsv"
    return
  fi
  IFS=$'\t' read -r _ name model quality <<< "$row"
  if [ "$model" = "-" ]; then
    echo "suggest  claude: local models are $quality for $name"
    return
  fi
  echo "suggest  local: $model ($quality drafts for $name)"
  echo "ollama   $(ollama_status "$model")"
}

draft() {
  [ -f "$work/sections.txt" ] || die "run prep first"
  local row name model quality status f b n heading prompt body
  row=$(lang_row)
  [ -n "$row" ] && IFS=$'\t' read -r _ name model quality <<< "$row"
  name=${name:-$lang}
  model=${model_opt:-${model:-}}
  [ -n "$model" ] && [ "$model" != "-" ] || die "no local model for $lang; pass --model=<name> or use /manl"
  status=$(ollama_status "$model")
  [ "$status" = ready ] || die "ollama $status"
  mkdir -p "$drafts"
  for f in "$src_dir"/*.txt; do
    b=$(basename "$f" .txt)
    if has_draft "$f"; then
      if [ "$force" = 0 ]; then
        echo "skip   $b"
        continue
      fi
      rm -f "$drafts/${b%%-*}"*.md
    fi
    n=$((10#${b%%-*}))
    heading=$(sed -n "${n}p" "$work/sections.txt")
    prompt="Translate this section of the $page($section) man page from English to $name.
Rules:
- Translate every sentence. Do not summarize, skip, or add anything.
- Keep option names, commands, file paths, environment variables and code unchanged, in English, inside backticks.
- Put indented command lines in fenced code blocks.
- Do not add a heading, introduction or notes. Output Markdown only.

Section:
$(cat "$f")"
    body=$(jq -n --arg m "$model" --arg p "$prompt" \
      '{model: $m, prompt: $p, stream: false, options: {temperature: 0.2, num_ctx: 16384}}' \
      | curl -sf "$ollama_url/api/generate" -d @- | jq -r '.response') || die "ollama request failed for $b"
    {
      echo "## $heading"
      echo
      printf '%s\n' "$body" | awk '
        /<think>/ { skip = 1 }
        skip { if (/<\/think>/) skip = 0; next }
        { line[++n] = $0 }
        END {
          s = 1; e = n
          while (s <= e && line[s] ~ /^[ \t]*$/) s++
          while (e >= s && line[e] ~ /^[ \t]*$/) e--
          if (line[s] ~ /^```(markdown|md)?[ \t]*$/ && line[e] ~ /^```[ \t]*$/) { s++; e-- }
          for (i = s; i <= e; i++) print line[i]
        }'
    } > "$drafts/$b.md"
    echo "draft  $b ($(wc -l < "$drafts/$b.md" | tr -d ' ') lines)"
  done
}

build() {
  [ -f "$drafts/00-head.md" ] || die "run prep first"
  local missing=0 f
  for f in "$src_dir"/*.txt; do
    if ! has_draft "$f"; then
      echo "missing draft: $drafts/$(basename "$f" .txt).md"
      missing=1
    fi
  done
  [ "$missing" = 0 ] || exit 1

  local tmp=$work/$lang.build.md stamp=$work/$lang.last
  for f in "$drafts"/*.md; do
    cat "$f"
    echo
  done | cat -s > "$tmp"

  if [ -e "$out" ] && [ "$force" = 0 ]; then
    if [ ! -f "$stamp" ] || ! cmp -s "$out" "$stamp"; then
      die "$rel exists and was not built by this script; rerun with --force to overwrite"
    fi
  fi
  mkdir -p "$(dirname "$out")"
  cp "$tmp" "$out"
  cp "$tmp" "$stamp"
  echo "built $rel ($(wc -l < "$out" | tr -d ' ') lines)"
}

check() {
  [ -f "$out" ] || die "$rel not found"
  [ -f "$work/sections.txt" ] || die "run prep first"
  local report=$work/$lang.check
  awk -v sections="$work/sections.txt" -v options="$work/options.txt" '
    function close_opt(   i, o) {
      if (!inopt) return
      for (i = 1; i <= no; i++) {
        o = opt[i]
        if (index(cur, "`" o " ") || index(cur, "`" o "`") || index(cur, "`" o "=") || index(cur, "`" o "[")) {
          found[o] = 1
          if (hasex) ex[o] = 1
        }
      }
      inopt = 0
    }
    function close_sec() {
      if (insec && !body) print "empty section: " secname
      insec = 0
    }
    BEGIN {
      while ((getline l < sections) > 0) sec[++ns] = l
      while ((getline l < options) > 0) opt[++no] = l
    }
    NR == 1 && $0 == "---" { fm = 1; next }
    fm {
      if ($0 == "---") { fm = 0; next }
      key = $0
      sub(/:.*/, "", key)
      val = $0
      sub(/^[^:]*:[ ]*/, "", val)
      have[key] = 1
      if (val == "" || val == "TODO") print "frontmatter: empty " key
      next
    }
    /^```/ { fence = !fence; if (insec) body = 1; next }
    fence { next }
    /^## / { close_opt(); close_sec(); insec = 1; body = 0; secname = $0; head[++nh] = $0; next }
    /^### / { close_opt(); if (insec) body = 1; cur = $0; inopt = 1; hasex = 0; next }
    /^#### / { if (inopt) hasex = 1; if (insec) body = 1; next }
    /^# / { close_opt(); close_sec(); next }
    NF { if (insec) body = 1 }
    END {
      close_opt()
      close_sec()
      split("source upstream_version updated reference", req, " ")
      for (i = 1; i <= 4; i++) if (!(req[i] in have)) print "frontmatter: missing " req[i]
      for (i = 1; i <= ns; i++) {
        ok = 0
        for (j = 1; j <= nh; j++) if (head[j] == "## " sec[i] || index(head[j], "## " sec[i] " ") == 1) ok = 1
        if (!ok) print "missing section: " sec[i]
      }
      for (i = 1; i <= no; i++) {
        o = opt[i]
        if (!(o in found)) print "missing option: " o
        else if (!(o in ex)) print "no example: " o
      }
    }' "$out" > "$report"

  if [ -s "$report" ]; then
    cat "$report"
    exit 1
  fi
  echo "OK $rel: $(wc -l < "$work/sections.txt" | tr -d ' ') sections, $(wc -l < "$work/options.txt" | tr -d ' ') options"
}

readme() {
  local readme=$root/README.md tmp d lang name list
  grep -q '^## Available pages$' "$readme" || die "README.md has no '## Available pages' section"
  tmp=$(mktemp)
  awk '{ print } /^## Available pages$/ { exit }' "$readme" > "$tmp"
  {
    echo
    echo "| Language | Pages |"
    echo "|---|---|"
    for d in "$pages_dir"/*/; do
      lang=$(basename "$d")
      name=$(grep -E "^\| $lang \(" "$readme" | head -1 | sed -E 's/^\| [^ ]+ (\([^)]*\)).*/\1/' || true)
      list=$(find "$d" -name '*.md' \
        | awk -F/ '{ f = $NF; sub(/\.md$/, "", f); s = $(NF - 1); if (s ~ /^man/) { sub(/^man/, "", s); print "`" f "(" s ")`" } else print "`" f "`" }' \
        | sort | paste -sd, - | sed 's/,/, /g')
      if [ -n "$list" ]; then
        echo "| $lang${name:+ $name} | $list |"
      fi
    done
  } >> "$tmp"
  cat "$tmp" > "$readme"
  rm -f "$tmp"
  echo "updated README.md"
}

cmd=${1:-}
[ $# -gt 0 ] && shift
case $cmd in
  prep | draft | build | check)
    setup "$@"
    "$cmd"
    ;;
  readme) readme ;;
  *) usage ;;
esac
