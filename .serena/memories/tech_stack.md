# Tech Stack

- Rust edition 2024 workspace. Crates: `blog-compiler` (CLI + pipeline) and `typst-html-export` (Typst `World` wrapper).
- CLI: clap. Errors: thiserror. Logging: tracing + tracing-subscriber.
- Typst 0.15: HTML export (`Feature::Html`) and OGP PNG rendering via `typst-html`, `typst-render`, and `typst-kit` fonts.
- HTML postprocess: lol_html + regex. Article and site metadata: Typst. JSON: serde / serde_json. Hashing: sha2. IDs: uuid v7. HTTP (link card OGP): reqwest blocking + rustls.
- Frontend: Astro 7 static output, React 19 (mostly static), Tailwind CSS 4, shadcn/base-ui. Package manager: pnpm.
- Orchestration: cargo-make (`Makefile.toml`), mise for tools, varlock for env (`.env.schema`), GitHub Actions → Cloudflare Pages.
- Do not add a `justfile` or a root `Makefile`.
