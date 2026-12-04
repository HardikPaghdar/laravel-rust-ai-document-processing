# Laravel Rust AI Document Processing

A document intelligence engineering prototype exploring the official Laravel Rust framework through a practical invoice validation use case.

[![Rust CI](https://github.com/HardikPaghdar/laravel-rust-ai-document-processing/actions/workflows/ci.yml/badge.svg)](https://github.com/HardikPaghdar/laravel-rust-ai-document-processing/actions/workflows/ci.yml)

**Status:** Build, unit tests and runtime API smoke tests passed on December 4, 2026 ([verified CI run](https://github.com/HardikPaghdar/laravel-rust-ai-document-processing/actions/runs/47305046482)). Extraction is deterministic, not LLM-powered. No API key or paid AI service is required.

## Why Laravel Rust?

Inspired by the [Laravel Rust beta announcement](https://laravel.com/blog/introducing-laravel-for-rust), this project explores the framework's API routing and Rust-based structured data processing. It is a technical prototype, not a production deployment or performance comparison.

## Business use case

Finance teams need to extract invoice identifiers, vendor names and amounts, identify missing fields and prepare records for human review. The demo uses synthetic invoices; no real customer data or accounting integration is involved. See the [case study](docs/case-study.md).

## Quick start

Prerequisites: Git, Rust 1.99 or later, Cargo, and curl. The project declares Laravel Rust 0.2; beta dependencies may change.

```bash
git clone https://github.com/HardikPaghdar/laravel-rust-ai-document-processing.git
cd laravel-rust-ai-document-processing
cargo +stable test
cargo +stable build
```

Start the local server using the same configuration as the passing CI smoke test (macOS/Linux shell):

```bash
APP_ENV=local APP_DEBUG=true \
APP_KEY=base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA= \
APP_HOST=127.0.0.1 APP_PORT=8000 \
cargo +stable run -- serve
```

The example key is public and for local testing only. Never use it in production or expose this unauthenticated demo publicly.

In a second terminal:

```bash
curl -fsS http://127.0.0.1:8000/api/version
curl -fsS http://127.0.0.1:8000/api/documents
```

## API reference

| Method | Endpoint | Purpose | Validation |
|---|---|---|---|
| GET | /api/version | Framework version | Runtime tested |
| GET | /api/documents | Two extracted invoice fixtures | Runtime tested |
| GET | /up | Configured health route | Not independently smoke-tested |

Example record from the complete invoice fixture:

```json
{
  "invoice": "INV-001",
  "vendor": "Example Office Supplies",
  "total_cents": 12500,
  "missing": [],
  "status": "human_review_required",
  "mode": "deterministic_fixture"
}
```

The second fixture has a missing total, reported as null with "total" in the missing array. Amounts are integer cents. All records require human review; no approval or payment action is performed.

## Dashboard

![Illustrative dashboard concept](docs/screenshots/dashboard-preview.svg)

The image is an illustrative design, not a captured application screenshot. A browser UI is included at [public/index.html](public/index.html) and fetches the same-origin /api/documents endpoint. Its serving route and browser behavior have not yet been validated; use the verified curl examples above to reproduce the demo.

## Architecture

![Architecture](docs/architecture.svg)

```mermaid
flowchart LR
 A[Synthetic invoice text] --> B[Rust field extraction]
 B --> C[Missing-field validation]
 C --> D[Laravel Rust JSON API]
 D -. Browser integration not verified .-> E[HTML dashboard]
```

## Project structure

```text
src/main.rs                 Laravel application and API routes
src/extraction.rs           Deterministic parser and unit tests
examples/invoice.txt        Synthetic invoice fixture
public/index.html           Experimental browser UI
docs/case-study.md          Business scenario and proposed metrics
docs/architecture.svg       Architecture diagram
docs/screenshots/           Illustrative dashboard concept
.github/workflows/ci.yml    Build, tests and HTTP smoke checks
```

## Testing and verification

CI installs stable Rust, runs cargo test and cargo build, starts the server, checks both API endpoints and asserts the complete invoice amount and missing-total detection. See [workflow source](.github/workflows/ci.yml) and [passing runtime run](https://github.com/HardikPaghdar/laravel-rust-ai-document-processing/actions/runs/47305046482).

## Limitations and roadmap

Implemented: fixed synthetic fixtures, rule-based extraction, validation, JSON API and automated runtime checks.

Planned: arbitrary document uploads, PDF/OCR, live LLM extraction, durable queues and retries, persistent review workflow, verified browser dashboard, authentication, Docker and reproducible benchmarks. No measured performance or client outcome claims are made.

## Related projects

- [AI Document Intelligence](https://github.com/HardikPaghdar/ai-document-intelligence-extraction)
- [AI Invoice Processing](https://github.com/HardikPaghdar/ai-invoice-processing-automation)
- [AI Engineering Portfolio](https://github.com/HardikPaghdar/hardik-ai-portfolio)
