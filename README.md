# E-Holid4y — Holiday Card Studio

A responsive, self-hostable greeting-card maker built with Rust, Axum and SQLite. Create occasion cards, customise colours and typography, generate message suggestions, export a PNG, and save shareable card links.

[![CI](https://github.com/j4s3ph4/E-Holid4y/actions/workflows/ci.yml/badge.svg)](https://github.com/j4s3ph4/E-Holid4y/actions/workflows/ci.yml)
[![Deploy on Render](https://render.com/images/deploy-to-render-button.svg)](https://render.com/deploy?repo=https://github.com/j4s3ph4/E-Holid4y)

## Features

- Mobile-first card editor with occasion themes and custom colours
- Message suggestions with tone and Nigerian Pidgin options
- Browser-side PNG export
- Persistent share links backed by SQLite
- Rust/Axum API with input validation, request-size limits, tracing and graceful shutdown
- Podman-first container deployment with a non-root runtime, read-only root filesystem, dropped Linux capabilities and persistent database volume
- No third-party CDN dependencies

## Live demo

Use **Deploy on Render** above, or open:

<https://render.com/deploy?repo=https://github.com/j4s3ph4/E-Holid4y>

Render reads the included `render.yaml` blueprint and builds the OCI image from `Containerfile`. Select **Apply** in Render to create the service. The first deployment can take several minutes; after it finishes, Render provides the public HTTPS URL.

**Demo data warning:** the free Render instance uses temporary storage for SQLite. Saved cards and share links can be lost when the service restarts, redeploys, or is suspended. This is a demonstration environment, not production storage. For durable cards, deploy with Podman on a host with a persistent volume or choose a hosting plan that provides a persistent disk and mount it at `/app/data`.

## Install on Linux

### Void Linux (XFCE)

Install the build tools and SQLite development headers:

```sh
sudo xbps-install -Syu
sudo xbps-install -y git rust cargo pkg-config sqlite-devel
git clone https://github.com/j4s3ph4/E-Holid4y.git
cd E-Holid4y
cargo build --release
mkdir -p data
./target/release/holiday-card-studio
```

Open <http://127.0.0.1:3000>. Keep the terminal running while using the app. To update later:

```sh
cd E-Holid4y
git pull --ff-only
cargo build --release
```

### Debian / Ubuntu

```sh
sudo apt update
sudo apt install -y git build-essential pkg-config libsqlite3-dev
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
. "$HOME/.cargo/env"
git clone https://github.com/j4s3ph4/E-Holid4y.git
cd E-Holid4y
cargo build --release
mkdir -p data
./target/release/holiday-card-studio
```

### Android / Termux

Termux can run the native Rust application, but container hosting is not supported reliably on standard Android. Install the toolchain and clone into Termux's private home directory (not shared Downloads storage):

```sh
pkg update -y && pkg install -y git rust clang make pkg-config sqlite
mkdir -p ~/projects && cd ~/projects
git clone https://github.com/j4s3ph4/E-Holid4y.git
cd E-Holid4y
cargo build --release -j2
mkdir -p data
./target/release/holiday-card-studio
```

Open <http://127.0.0.1:3000> in the Android browser. If you already downloaded the source to shared storage, copy it into `~/projects` before compiling; Android shared storage is commonly mounted with `noexec` and can prevent Cargo build scripts from running.

## Run locally (any Rust host)

Install the stable Rust toolchain and SQLite development libraries, then:

```sh
git clone https://github.com/j4s3ph4/E-Holid4y.git
cd E-Holid4y
cargo run --release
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

Build and run directly:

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

Before exposing a self-hosted instance to unrestricted public traffic, add per-IP rate limiting, authentication or abuse controls as appropriate, monitoring, database backup/retention, privacy and takedown workflows, and automated browser tests. Share links are public bearer links: anyone who has a link can view that card. Use HTTPS behind a reverse proxy for public deployments.

## CI

GitHub Actions runs Rust formatting, Clippy with warnings denied, tests, a release build, and an OCI image build on pushes and pull requests to `main`.
