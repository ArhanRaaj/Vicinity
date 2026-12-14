# Vicinity

Vicinity is the native desktop community client for Victus Cloud. It is a clean-room implementation and does not include Discord's proprietary client source.

The desktop app is built with Rust, GPUI Kit (GPUI), Cargo, and Fluent localization. PostgreSQL is used only by the server; the installed desktop EXE talks to the API over HTTPS.

## Run the desktop app

For development, install the stable Rust toolchain and the Windows C++ build tools required by GPUI, then run:

```text
cargo run --features desktop --bin vicinity
```

## Run the realtime server

```text
cargo run --no-default-features --bin server
```

Set `DATABASE_URL`, `VICINITY_JWT_SECRET`, and `SERVER_PORT` first. Copy `.env.example` to `.env`, replace the placeholders, then run the server. The API binds to `0.0.0.0:${SERVER_PORT}` so it can run behind a public HTTPS reverse proxy or a Pterodactyl allocation. It provides health, PostgreSQL-backed signup/login, JWT sessions, text-channel listing, message history, message creation, and a WebSocket event stream.

The desktop login form calls `/api/auth/signup` and `/api/auth/login` through the compiled-in HTTPS endpoint `https://api.victuscloud.com`. PostgreSQL credentials are never shipped in the EXE. Before releasing, point `api.victuscloud.com` to the deployed API server and terminate TLS at the reverse proxy. A different endpoint can be baked into a build with `VICINITY_API_URL=https://your-api-domain`.

## GitHub builds

The workflow in `.github/workflows/build.yml` builds the Windows desktop EXE only while mobile development is paused. It uses the Windows GUI subsystem and statically links the MSVC runtime, so launching `Vicinity.exe` does not open a command prompt or require Rust, Cargo, PostgreSQL, or a local server on the user's PC. After pushing to `main`, download `Vicinity-Windows.zip` from the workflow run's **Artifacts** section.

## Theme

The interface follows the supplied Victus Cloud guidance: white and pale lavender surfaces, near-black text, brand purple actions, sparse warm-yellow emphasis, subtle borders, rounded controls, light theme only, and restrained motion.

## Current production boundary

The login and signup screens are real GPUI controls with client-side validation, password masking, Fluent-backed English copy, and asynchronous HTTPS requests to the API. The API hashes passwords with Argon2, stores accounts in PostgreSQL, and returns JWT sessions.

The supplied Vicinity auth artwork is embedded into the desktop EXE for the login and signup background, together with the updated circular Vicinity mark.

Next desktop milestones are authenticated channel loading, persistent messages, permissions, uploads, notifications, voice, moderation, token persistence, and a signed installer.
