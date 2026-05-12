npm := "~/.nvm/versions/node/v24.13.1/bin/npm"
cargo := "~/.cargo/bin/cargo"

# Build frontend + backend
build:
    cd frontend && {{npm}} run build
    {{cargo}} build --release

# Run the dev backend (assumes frontend already built)
dev-backend:
    {{cargo}} run -- --sessions-dir ~/.openclaw/agents/main/sessions

# Run the Vite dev server (proxies API to localhost:3000)
dev-frontend:
    cd frontend && {{npm}} run dev

# Run with default sessions directory
run:
    {{cargo}} run -- --sessions-dir ~/.openclaw/agents/main/sessions

# Run on a custom sessions directory
run-dir dir:
    {{cargo}} run -- --sessions-dir {{dir}}

# Build frontend only
build-frontend:
    cd frontend && {{npm}} run build

# Install frontend deps
install:
    cd frontend && {{npm}} install

# List all available commands
help:
    @just --list
