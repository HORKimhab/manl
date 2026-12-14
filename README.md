# manl

Localized `man` pages. Read manual pages in your language and fall back to
the system `man` when no translation exists.

```bash
manl ssh km
```

## Install

```bash
cargo install --path .
```

## Usage

| Command | Result |
|---|---|
| `manl ssh km` | `ssh` page in Khmer |
| `manl -L km:fr ssh` | Khmer, then French, then English |
| `manl ssh` | Uses `MANL_LANG`, else the language from `LANG` |
| `manl ssh en` / `manl -E ssh` | System English `man ssh` |
| `manl 5 ssh_config km` | Section 5 page |
| `manl -a ssh km` | Every matching page |
| `manl -w ssh km` | Print the page path |
| `manl -l [lang]` | List translated pages |
| `manl -k tunnel [lang]` | Search translated pages |
| `manl -e ssh km` | Edit or create a translation |
| `manl --langs` | List installed languages |

## Configuration

| Variable | Purpose | Example |
|---|---|---|
| `MANL_LANG` | Preferred languages, in order | `km:fr:en` |
| `MANL_PATH` | Colon-separated page roots | `~/manl-pages:/usr/local/share/manl/pages` |
| `MANL_PAGER` | Pager command (default `$PAGER` or `less -R`) | `glow -p` |

Set a global default in `~/.zshrc`:

```zsh
export MANL_LANG="km:en"
```

Default page roots when `MANL_PATH` is unset:

1. `$XDG_DATA_HOME/manl/pages` (or `~/.local/share/manl/pages`)
2. `<install prefix>/share/manl/pages`
3. `pages/` in this repository

## Page layout

Pages follow the man-db locale layout, written in Markdown:

```
pages/
└── <lang>/
    └── man<section>/
        └── <page>.md
```

Example: `pages/km/man1/ssh.md`. Language codes follow ISO 639-1
(`km`, `vi`, `zh`, `ja`, `fr`, ...).

## Contributing a translation

```bash
manl -e scp km
```

This creates `pages/km/man1/scp.md` and opens it in `$VISUAL` / `$EDITOR`.

## Generating pages with Claude Code

| Command | Translator | Best for |
|---|---|---|
| `/manl <page> <lang>` | Claude | Languages local models handle poorly (km, lo, my) |
| `/manl-local <page> <lang>` | Local Ollama model, then Claude fixes it and adds examples | Well-supported languages (fr, es, de, ja, zh, …); uses fewer Claude tokens |

`/manl` tells you when `/manl-local` would be cheaper. Recommendations per language live in
`scripts/models.tsv`. See [docs/local-models.md](docs/local-models.md) for setup and models.

## License

Everything except `pages/` is licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT License ([LICENSE-MIT](LICENSE-MIT))

at your option.

Pages in `pages/` are translations of upstream man pages and stay under the
license of the page they translate. [pages/LICENSE](pages/LICENSE) keeps the
upstream notice for each page.

## Available pages

| Language | Pages |
|---|---|
| km (ខ្មែរ) | `ssh(1)` |
