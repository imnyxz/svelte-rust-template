# Svelte + Rust Monorepo Template

This is a template for building a web application using SvelteKit for the frontend and a Rust web server (using Axum) for the backend.

It comes pre-configured with a `justfile` for easy project management.

## ✨ Features

- **SvelteKit Frontend**: Fast, modern, and flexible UI development.
- **Rust Backend**: Type-safe, high-performance API layer (ready for Axum).
- **`justfile` Integration**: Simple, single commands for development and builds.
- **Live Reload**: `cargo-watch` for the backend and Vite HMR for the frontend.
- **CORS Proxy**: Vite is configured to proxy API requests to the Rust backend during development.

##  Prerequisites

- [Bun](https://bun.sh/)
- [Rust](https://www.rust-lang.org/)
- [Just](https://github.com/casey/just)
- `cargo-watch` (`cargo install cargo-watch`)

## 🚀 Getting Started

1.  Click the "Use this template" button on GitHub to create your own repository.
2.  Clone your new repository.
3.  Run the development server:

    ```bash
    just dev
    ```

This single command will install all dependencies (if needed) and start both the frontend and backend servers with live reloading.

## Build for Production

To build both the frontend and backend for production, run:

```bash
just build
```
