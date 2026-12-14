# manl

Rust CLI (`src/main.rs`) that shows translated man pages from `pages/` and falls back to the system `man`.

- Test: `cargo test`
- Run: `cargo run -q -- ssh km`
- Generate a page: `/manl <page> <lang> [section]` (Claude translates) or `/manl-local <page> <lang>` (local Ollama draft, Claude fixes). Helper: `scripts/page.sh`; per-language model suggestions: `scripts/models.tsv`; guide: `docs/local-models.md`.

## Page rules

- Path: `pages/<lang>/man<section>/<page>.md`.
- Source of truth is the local `man` output. Content comes only from it; examples are the only additions.
- Frontmatter is written by `scripts/page.sh prep`:
  ```yaml
  ---
  source: man ssh
  upstream_version: OpenSSH_10.5p1
  updated: 2026-12-14
  reference: https://man.openbsd.org/ssh
  ---
  ```
- Clone the man page: same sections, same order, every paragraph translated. No summaries, nothing skipped, nothing invented.
- Section heading: `## <MAN HEADING> — <translation>`, e.g. `## DESCRIPTION — ការពិពណ៌នា`.
- Option heading: `### ` followed by the option and its argument in backticks, e.g. ``### `-p port` ``. Closely related trivial flags may share one heading: ``### `-4` / `-6` ``.
- Every option and every usage form gets an example under `#### <"Example" in the target language>` (`#### ឧទាហរណ៍` for km): a runnable command in a `bash` block, then one sentence on what it does.
- Keep in English: option names, keywords, file paths, environment variables, commands, code.
- Placeholders only: `user`, `server.example.com`, `203.0.113.10`.
- No table of contents.

## Writing style

Plain, natural target language, the way a senior engineer explains something to a colleague. No introductions, closing summaries, filler, praise words ("powerful", "seamless"), or emoji. Say each point once. Examples are commands someone would actually run.

Target format for one option:

````markdown
### `-p port`

កំណត់ port សម្រាប់តភ្ជាប់ទៅម៉ាស៊ីនពីចម្ងាយ។ អាចកំណត់ក្នុងឯកសារកំណត់រចនាសម្ព័ន្ធតាមម៉ាស៊ីននីមួយៗបាន។

#### ឧទាហរណ៍

```bash
ssh -p 2222 user@server.example.com
```

តភ្ជាប់តាម port 2222 ជំនួសឱ្យ port 22។
````

## Commits

Conventional Commits: `<type>(<scope>): <subject>`. Imperative, lowercase, no trailing period, ≤ 72 characters.

| Scope | Covers |
|---|---|
| `cli` | `src/` |
| `pages` | `pages/` |
| `scripts` | `scripts/` |
| `skills` | `.claude/skills/` |
| `docs` | `README.md`, `docs/`, `CLAUDE.md` |
| `deps` | `Cargo.toml`, `Cargo.lock` |

Page commits name the language and page as `<lang> <page>(<section>)`:

| Change | Message |
|---|---|
| New page | `feat(pages): add km ssh(1)` |
| Translation or example fix | `fix(pages): correct km ssh(1) -L examples` |
| Upstream update | `chore(pages): sync km ssh(1) with OpenSSH_10.6p1` |
| New language | `feat(pages): add fr language with ls(1)` |

Rules:
- One page per commit. Don't mix page content with code, script or skill changes.
- Regenerating the README table goes in the same commit as the page that caused it.
- Run `cargo test` before committing `cli` changes and `scripts/page.sh check <page> <lang>` before committing `pages` changes.
- Breaking CLI changes (flags, env vars, page layout) use `!` and a `BREAKING CHANGE:` footer.
- Branches: `<type>/<short-description>`, e.g. `feat/fr-ls-page`, `fix/km-ssh-examples`.
