setup:
    @echo "--- Installing frontend dependencies ---"
    cd frontend && bun install
    @echo "--- Ensuring cargo-watch is installed ---"
    @cargo install --list | grep -q "cargo-watch" || cargo install cargo-watch

# Run the development servers.
dev: setup
  @echo "--- Starting frontend and backend servers ---"
  cd frontend && bun run concurrently --kill-others \
  "cd ../backend && RUSTFLAGS="-Awarnings" cargo watch -x run -q" \
  "cd ../frontend && VITE_PROXY_ENABLED=true bun run dev --open"
