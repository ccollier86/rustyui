<!-- Repository-wide engineering rules for RustyUI contributors. -->
# RustyUI engineering rules

- Keep one responsibility per file. Name that responsibility in a front-matter comment. A parser change, widget emission change, host behavior change and benchmark change each have a different owner. Small related functions in one owner are welcome.
- Every human-authored source, test, script, template, stylesheet, manifest and document begins with a purpose comment in its native syntax. A shebang may precede it. Rust modules use `//!`, Rust fragments for `include!` use `//`, and Markdown uses an HTML comment. Cargo owns the lockfile's generated header.
- Document every function and method immediately above its signature, including private helpers, trait implementations, build scripts, generated functions and tests. Describe inputs, outputs and meaningful side effects or failure behavior. Use Rust doc comments, Python docstrings, or a shell comment above each function declaration.
- Keep the build compiler and the native dependency graph separate. New backend features need a real component, a documented support decision, and parity evidence. Introduce an interface when two clients need different implementations.
- Preserve deterministic generation, exhaustive validation and stable public bindings. Reject unsupported syntax at its source. Follow the [verification protocol](docs/verification.md) for changes to output or performance.
- On a managed development volume, apply the parent maintenance rules and use the project’s configured external Cargo target and scratch directories. Run the storage preflight before heavy work and recheck after cleanup. Retain useful shared caches, current build output and source.
