# E-Holid4y — Holiday Card Studio

A responsive, self-hostable greeting-card maker built with Rust, Axum and SQLite. Create occasion cards, customise colours and typography, generate message suggestions, export a PNG, and save shareable card links.

## Features

- Mobile-first card editor with occasion themes and custom colours
- Message suggestions with tone and Nigerian Pidgin options
- Browser-side PNG export
- Persistent share links backed by SQLite
- Rust/Axum API with input validation, request-size limits, tracing and graceful shutdown
- Podman-first container deployment with a non-root runtime, read-only root filesystem, dropped Linux capabilities and persistent database volume
- No third-party CDN dependencies

## Run locally

Install Rust stable, then:

```sh
mkdir -p data
cargo run
```

Open <http://127.0.0.1:3000>. The default database is `data/holiday-cards.db`; override it with `DATABASE_URL`.

## Deploy with Podman

Install Podman and a Compose provider (`podman-compose` or `podman compose` support), then run:

```sh
podman compose -f compose.yml up -d --build
podman compose -f compose.yml logs -f
```

If your installation uses the standalone provider:

```sh
podman-compose -f compose.yml up -d --build
podman-compose -f compose.yml logs -f
```

Open <http://127.0.0.1:3000>. The service is bound to localhost and persists SQLite data in the `holiday_data` named volume. To stop it:

```sh
podman compose -f compose.yml down
```

`Containerfile` is OCI-compatible and can also be built directly:

```sh
podman build -t e-holid4y:latest -f Containerfile .
podman run -d --name holiday-card-studio -p 127.0.0.1:3000:3000 \
  -e HOST=0.0.0.0 -e PORT=3000 \
  -e DATABASE_URL=sqlite:///app/data/holiday-cards.db \
  -v holiday_data:/app/data:Z --read-only --tmpfs /tmp \
  --cap-drop=all --security-opt=no-new-privileges e-holid4y:latest
```

## Reverse proxy

Keep the application bound to localhost. Example Caddy configuration:

```caddy
cards.example.com {
    encode zstd gzip
    reverse_proxy 127.0.0.1:3000
}
```

Configure DNS for your domain; Caddy can provision HTTPS automatically.

## API

- `GET /api/health`
- `GET /api/holidays`
- `POST /api/generate`
- `POST /api/save`
- `GET /api/card/{id}`

The save API validates field lengths, colours and font selections. Request bodies are limited to 32 KiB.

## Important limitations and production notes

This is an initial application overhaul, not a complete multi-tenant SaaS. The message generator is template-based and does not call an external AI service. Browser preview photos are local and are not included in saved/shared cards. PNG export is a lightweight canvas rendering and may not reproduce every preview style exactly.

Before exposing the service to unrestricted public traffic, add per-IP rate limiting, authentication or abuse controls as appropriate, monitoring, database backup/retention, privacy and takedown workflows, and automated integration/browser tests. Share links are public bearer links: anyone who has a link can view that card. Use HTTPS behind a reverse proxy for public deployments.
