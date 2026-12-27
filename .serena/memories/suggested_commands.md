# Suggested Commands

- Dev preview (Typst watch + Astro): `cargo make dev-blog`
- Build all artifacts: `cargo make build`
- Build only generated blog artifacts: `cargo make build-blog`; published only: `cargo make build-blog-published`
- Create an article from a template: `cargo make new-article`
- Full Rust check (fmt --check, clippy, tests): `cargo make check`
- Frontend test/build: `cargo make test-frontend`
- Remove generated artifacts: `cargo make clean`
- Direct CLI: `cargo run -p blog-compiler -- build` / `cargo run -p blog-compiler -- new`
