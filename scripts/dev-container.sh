#!/bin/bash
# macOS container development workflow script

set -euo pipefail

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

log() {
    echo -e "${GREEN}[$(date +'%Y-%m-%d %H:%M:%S')]${NC} $1"
}

error() {
    echo -e "${RED}[ERROR]${NC} $1" >&2
}

warn() {
    echo -e "${YELLOW}[WARN]${NC} $1"
}

# Check if container command is available
if ! command -v container &> /dev/null; then
    error "macOS container command not found. Please install it first."
    exit 1
fi

# Function to build development container
build_dev_container() {
    log "Building development container..."
    container build --tag zsh-completer:dev .
}

# Function to run development environment
run_dev() {
    log "Starting development container..."
    container run -it \
        --volume "$(pwd):/workspace" \
        --workdir /workspace \
        --env RUST_BACKTRACE=1 \
        zsh-completer:dev \
        bash
}

# Function to run tests in container
run_tests() {
    log "Running tests in container..."
    container run --rm \
        --volume "$(pwd):/workspace" \
        --workdir /workspace \
        zsh-completer:dev \
        sh -c "cargo test --all-features"
}

# Function to run linting
run_lint() {
    log "Running linting in container..."
    container run --rm \
        --volume "$(pwd):/workspace" \
        --workdir /workspace \
        rust:1.75-alpine \
        sh -c "cargo fmt --check && cargo clippy -- -D warnings"
}

# Function to run performance benchmarks
run_benchmarks() {
    log "Running performance benchmarks..."
    container run --rm \
        --volume "$(pwd):/workspace" \
        --workdir /workspace \
        zsh-completer:dev \
        sh -c "cargo build --release && time target/release/zsh-tab-completer complete --line 'cd /usr/bin/py' --cursor 11"
}

# Main script logic
case "${1:-help}" in
    "build")
        build_dev_container
        ;;
    "dev")
        run_dev
        ;;
    "test")
        run_tests
        ;;
    "lint")
        run_lint
        ;;
    "bench")
        run_benchmarks
        ;;
    "help"|*)
        echo "Usage: $0 {build|dev|test|lint|bench}"
        echo "  build  - Build development container"
        echo "  dev    - Start interactive development environment"
        echo "  test   - Run tests in container"
        echo "  lint   - Run linting in container"
        echo "  bench  - Run performance benchmarks"
        ;;
esac