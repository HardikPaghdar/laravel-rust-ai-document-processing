# Laravel Rust AI Document Processing

An early framework exploration inspired by the [December 1, 2026 Laravel Rust beta announcement](https://laravel.com/blog/introducing-laravel-for-rust).

> Initial prototype: deterministic invoice fixtures, not a completed AI platform. Compilation is subject to CI verification.

![CI](https://github.com/HardikPaghdar/laravel-rust-ai-document-processing/actions/workflows/ci.yml/badge.svg)

## Dashboard concept

![Illustrative preview](docs/screenshots/dashboard-preview.svg)

This is a design concept, not a running browser dashboard.

## Business case

Finance teams need to extract invoice fields and identify missing evidence before accounting review. See [case study](docs/case-study.md).

## Implemented scope

- Official Laravel Rust dependency and API routing.
- Synthetic labeled invoice extraction and missing-field checks.
- Integer amounts in cents.
- Human-review-required status (not an approval engine).
- Unit tests and CI build.

## Architecture

![Current architecture](docs/architecture.svg)

```mermaid
flowchart LR
 A[Invoice fixture] --> B[Rust extraction]
 B --> C[Field validation]
 C --> D[Laravel JSON API]
```

## Quick start

Requires Rust 1.99 or later and a compatible Laravel Rust 0.2 release, following the upstream skeleton's dependency declaration.

```bash
cargo test
cargo run -- serve
```

Try /api/version, /api/documents and /up on the configured server address. Consult the [official framework skeleton](https://github.com/laravel/rust) for environment configuration.

## Roadmap

PDF uploads, OCR, live LLM structured extraction, durable Laravel queues, retries, persistent review workflow, browser dashboard, Docker and reproducible benchmarks are planned, not implemented.

No production-readiness or speed claims are made. The beta dependency may change.

## Related work

- [AI Document Intelligence](https://github.com/HardikPaghdar/ai-document-intelligence-extraction)
- [AI Invoice Processing](https://github.com/HardikPaghdar/ai-invoice-processing-automation)
