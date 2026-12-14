---
name: manl
description: Translate a system man page into a manl page with an example for every option and usage form. Run as /manl <page> <lang> [section].
argument-hint: <page> <lang> [section]
disable-model-invocation: true
---

Arguments: $ARGUMENTS

Follow CLAUDE.md for content and style. Work without narrating between steps.

1. **Prep**
   `MANL_VERSION="..." MANL_REFERENCE="..." scripts/page.sh prep $ARGUMENTS`
   - `MANL_VERSION`: output of the tool's version flag, only if you know a safe, read-only one (e.g. `"$(ssh -V 2>&1)"`). Otherwise omit it.
   - `MANL_REFERENCE`: official upstream man page URL if one exists (e.g. `https://man.openbsd.org/ssh`). Otherwise omit it.
   - If prep prints `suggest  local:`, tell the user in one line that `/manl-local $ARGUMENTS` would use fewer Claude tokens, include the `ollama` line, and ask whether to switch. Stop if they switch.

2. **Translate** each file listed under `todo:`, in order:
   - Read only that source file.
   - Write the draft to the `drafts` directory with the same name and a `.md` extension (`src/03-DESCRIPTION.txt` → `<drafts>/03-DESCRIPTION.md`).
   - The draft starts with `## <HEADING> — <translated heading>`.
   - If a draft would pass ~300 lines, continue in `03b-DESCRIPTION.md`, `03c-DESCRIPTION.md`, and so on.
   - Never read `man.txt`, other source files, or the built page.

3. **Build**: `scripts/page.sh build $ARGUMENTS`
   If it says the page exists and was not built by this script, ask the user before rerunning with `--force`.

4. **Check**: `scripts/page.sh check $ARGUMENTS`
   For each line it prints, `grep -n` the drafts to find the spot, Read only those lines, Edit the draft. Then build and check again until it prints `OK`.

5. `scripts/page.sh readme`

6. `cargo run -q -- <page> <lang> | head -3`

7. Report in 3 lines or fewer: page path, check result, anything left untranslated.
