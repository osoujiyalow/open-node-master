# ONM development instructions

## Before making changes

Read these short guides, then follow their links to the requirements for the affected workflow.

- [Product](docs/PRODUCT.md) identifies the user, task and expected outcome.
- [Design](docs/DESIGN.md) covers interaction, bilingual editing and architecture.
- [Security](docs/SECURITY.md) covers data, execution and device permissions.

The [adopted decisions](docs/requirements/decisions.md) and linked requirements govern scope. If a proposed change would alter them, ask the owner before changing the specification. Keep the guides aligned when decisions change. Record implementation status in the [progress log](docs/development-progress.md).

## Product direction
- Rust-first independent visual/dataflow development environment with original UI and assets.
- Follow the agreed requirements in README.ja.md and docs/. Do not silently change confirmed design decisions. Record substantial changes as a reviewed decision.
- Use Japanese for explanations to the project owner. Explain implemented code and important tradeoffs.
- Treat the project name as provisional. Use stable internal identifiers separate from human-facing terminology.

## Engineering
- Maintain dependency direction: interfaces/adapters -> shared core/IR -> engine; the engine never imports GUI, MCP, or platform-specific hardware code.
- Start small; do not implement future phases prematurely. Add focused tests with every functional change. Keep buildable working increments.
- Use safe Rust by default. Any necessary unsafe/FFI code stays behind a narrow, documented adapter with explicit safety invariants.
- Use cargo fmt, cargo clippy, cargo test; commit Cargo.lock for the application workspace. Do not claim a successful test without actual evidence.
- Preserve .onm UTF-8 JSON, stable IDs, versioned schema, and separate semantic and layout data. Use explicit migration tests when schemas change.
- Preserve meaning during conversion; unsupported code must be retained or reported with diagnostics. Never silently approximate execution semantics.
- Design for deterministic dependency scheduling where feasible; never claim OS software timing is hardware real-time.
- MCP is standard and vendor-neutral: separate read, edit, run, and device permissions; no implicit physical equipment execution.
- Do not execute imported or generated untrusted code merely to inspect it. Establish explicit execution permission/sandbox boundaries before running user nodes.
- Do not include credentials, private research data, user paths, or vendor proprietary materials in the public repository.
- Git: keep main working; use small commits on feature branches for ongoing work, review diffs, and do not force-push or overwrite unrelated work.
- Do not change the source or brand licenses, dependency license policy, or actual publication settings without owner approval.
