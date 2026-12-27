# Task Completion

- Run `cargo make check` (fmt --check, clippy with `-D warnings`, Rust tests).
- Run `cargo make test-frontend` when the frontend or generated artifact contract changes (Astro build + `assert-build.mjs`).
- Verify `cargo make build` for dev and `cargo make build-blog-published` for release artifacts.
- Confirm `generated/` and `frontend/dist/` remain gitignored and no build artifacts are added to git.
