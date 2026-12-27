# Conventions

- Library-first Rust; keep `main.rs` thin and put domain logic under `features/`, orchestration under `usecases/`.
- Public Rust items use concise Japanese doc comments; document entry points, usage, and errors.
- Prefer typed domain structs/value objects over raw maps. Parse and validate at the input boundary.
- Generated JSON keys are camelCase; TOML input fields stay snake_case.
- `updated_at = ""` maps to JSON `updatedAt: null`.
- Article slugs must match `^[a-z0-9]+(?:-[a-z0-9]+)*$`.
- Use the shared path/file constants in `commons/app_config.rs`; do not redeclare directory or file names inside features.
- Writers replace files through `commons/atomic_file`; record HTML/OGP cache fingerprints only after a successful write.
- HTML and OGP cache invalidation are independent.
- Parallelize CPU/network work through `commons/parallel::map_buckets` with bounded workers.
- `generated/` and `frontend/dist/` stay gitignored; the frontend reads generated artifacts only at build time.
