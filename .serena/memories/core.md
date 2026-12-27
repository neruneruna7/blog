# Core

- Rust workspace plus an Astro frontend. Crate `crates/blog-compiler` is the CLI and pipeline; `crates/typst-html-export` wraps Typst to produce HTML and OGP PNG bytes.
- Input contract lives in `typst-src/` (articles, shared components, `site.toml`). Generated artifacts go to `generated/` (gitignored) and are consumed by `frontend/` at build time.
- Pipeline: `source_input` → `source_parse` (validated types) → `blog_cache_input` / `build_cache_plan` → `article_transform` → `article_output` / `metadata_output` / `ogp_output`, with `build_cache_output` recording fingerprints.
- Read `mem:tech_stack` for toolchain and dependencies. Read `mem:conventions` for Rust/frontend conventions. Read `mem:suggested_commands` for user-facing commands. Read `mem:task_completion` before finishing a change.
