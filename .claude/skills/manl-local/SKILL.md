---
name: manl-local
description: Translate a system man page with a local Ollama model, then have Claude fix the draft and add examples. Uses fewer Claude tokens for well-supported languages. Run as /manl-local <page> <lang> [section] [--model=<name>].
argument-hint: <page> <lang> [section] [--model=<name>]
disable-model-invocation: true
---

Arguments: $ARGUMENTS

Follow CLAUDE.md for content and style. Work without narrating between steps.

1. **Prep**
   `MANL_VERSION="..." MANL_REFERENCE="..." scripts/page.sh prep <page> <lang> [section]` (leave out `--model`)
   - `MANL_VERSION`: output of the tool's version flag, only if you know a safe, read-only one. Otherwise omit it.
   - `MANL_REFERENCE`: official upstream man page URL if one exists. Otherwise omit it.
   - If it prints `suggest  claude:`, tell the user local drafts are weak for this language and `/manl` is likely cheaper; ask before continuing.
   - If the `ollama` line is not `ready` and no `--model` was given, show the user the command it prints and stop.

2. **Local draft**: `scripts/page.sh draft $ARGUMENTS`
   If it fails, show the error and stop.

3. **Review** each draft listed by step 2, in order:
   - Read the source file in `src/` and its draft.
   - Fix mistranslations, missing sentences and broken code with Edit. Leave correct text alone; never rewrite a whole draft.
   - Change the first line to `## <HEADING> — <translated heading>`.
   - Add option headings and examples as CLAUDE.md describes.
   - If more than about a third of a draft needs rewriting, stop and tell the user to use `/manl` for this language and to set its quality to `weak` in `scripts/models.tsv`.

4. **Build**: `scripts/page.sh build <page> <lang> [section]`
   If it says the page exists and was not built by this script, ask the user before rerunning with `--force`.

5. **Check**: `scripts/page.sh check <page> <lang> [section]`
   For each line it prints, `grep -n` the drafts to find the spot, Read only those lines, Edit the draft. Then build and check again until it prints `OK`.

6. `scripts/page.sh readme`

7. `cargo run -q -- <page> <lang> | head -3`

8. Report in 3 lines or fewer: page path, check result, model used and how much of the draft needed fixing.
