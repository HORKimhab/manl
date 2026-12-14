# Translating pages with local open-source models

A local model (via Ollama) writes the first draft, and Claude only fixes it and adds examples. For well-supported languages this uses far fewer Claude tokens than `/manl`.

## Which workflow

`scripts/page.sh prep` looks up the language in [`scripts/models.tsv`](../scripts/models.tsv) and prints a suggestion:

```
suggest  local: gemma3:4b (good drafts for French)
ollama   ready
```

| Quality in `models.tsv` | Use |
|---|---|
| `good` (fr, es, de, ja, zh, ko, ru, ar, hi, …) | `/manl-local <page> <lang>` |
| `fair` (vi, id, ms) | Try `/manl-local`; switch to `/manl` if Claude rewrites a lot |
| `weak` (km, lo, my) | `/manl <page> <lang>` |

`/manl` shows this suggestion and asks before you switch. To change a recommendation, edit `scripts/models.tsv`; the scripts and skills read it from there.

## Models

| Model | Languages | Size | License | Best for |
|---|---|---|---|---|
| `gemma3:4b` | 140+ | ≈ 3.3 GB | Gemma terms | Default for most languages |
| `qwen3:4b` | 119 | ≈ 2.6 GB | Apache 2.0 | Chinese, Japanese, Korean; commercial use |
| `qwen3:8b` | 119 | ≈ 5.2 GB | Apache 2.0 | Better quality if memory allows |
| `aya-expanse:8b` | 23 | ≈ 5.1 GB | CC-BY-NC | High quality for its 23 languages; non-commercial |

Sizes and tags change; check <https://ollama.com/library>.

### Sizing for an Apple M1 with 16 GB

- 4B models run comfortably. 8B models are fine with few other apps open. Avoid 12B and larger.
- Each model needs its download size in free disk space, plus room to work. Keep at least 15 GB free.

## Setup

```bash
brew install ollama
ollama serve
ollama pull gemma3:4b
```

## Usage

```bash
/manl-local ls fr
/manl-local ls ja --model=qwen3:8b
```

Without Claude, run the bash steps directly:

```bash
scripts/page.sh prep ls fr
scripts/page.sh draft ls fr
scripts/page.sh build ls fr
scripts/page.sh check ls fr
```

`draft` skips sections that already have a draft; add `--force` to redo them.

## Best practice

1. **Test a new language on one page first.** If Claude rewrites more than about a third of the drafts, set the language to `weak` in `models.tsv`.
2. **Claude always writes the examples.** Small local models produce commands that look right but don't run.
3. **Only translate what changed** when upstream updates: re-run `prep` and redo only the sections whose `src/` file changed.
4. **Drafts live in `/tmp`** and are cleared on reboot. Build and commit the page first.
5. **Have a native speaker review each page once.**
6. **Check the license** before commercial use; prefer Apache 2.0 models such as `qwen3`.
