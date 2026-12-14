# vicinity

Native Rust desktop prototype for Victus Community. The project is a clean-room implementation and does not include Discord's proprietary client source.

## Run the desktop app

Install a stable Rust toolchain, then run:

```text
cargo run
```

## Run the realtime server

```text
cargo run --bin server
```

Set `DATABASE_URL` and `VICINITY_JWT_SECRET` first. Copy `.env.example` to `.env`, replace the placeholders, then run the server. The server starts on `http://127.0.0.1:8787` and provides health, PostgreSQL-backed signup/login, JWT sessions, text-channel listing, message history, message creation, and a WebSocket event stream.

The desktop login form calls the same `/api/auth/signup` and `/api/auth/login` endpoints. For a deployed desktop build, replace `API_URL` in `src/main.rs` with the HTTPS Vicinity API domain.

## GitHub builds

The workflow in `.github/workflows/build.yml` builds a Windows desktop package and an Android APK. After pushing to `main`, download them from the workflow run's **Artifacts** section. Configure the production HTTPS API URL before releasing.

## Theme

The interface follows the supplied Victus Cloud guidance: white and pale lavender surfaces, near-black text, brand purple actions, sparse warm-yellow emphasis, subtle borders, rounded controls, light theme only, and restrained motion.

## Next production steps

Add authenticated accounts, a real-time backend, permissions, uploads, notifications, voice, moderation, and persistent message storage.
