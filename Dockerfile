# Multi-stage Dockerfile for development and testing
FROM rust:1.75-alpine AS builder

# Install system dependencies
RUN apk add --no-cache \
    musl-dev \
    zsh \
    shellcheck \
    git

WORKDIR /workspace

# Copy dependency manifests
COPY Cargo.toml Cargo.lock ./

# Create dummy source to cache dependencies
RUN mkdir src && echo "fn main() {}" > src/main.rs
RUN cargo build --release
RUN rm src/main.rs

# Copy actual source
COPY src/ ./src/
COPY tests/ ./tests/
COPY plugin/ ./plugin/

# Build the project
RUN cargo build --release

# Runtime stage for testing
FROM alpine:latest AS runtime

RUN apk add --no-cache zsh bash

WORKDIR /workspace

# Copy built binary
COPY --from=builder /workspace/target/release/zsh-tab-completer /usr/local/bin/

# Copy plugin files
COPY --from=builder /workspace/plugin/ ./plugin/

# Set up test environment
ENV ZSH_CUSTOM=/workspace
ENV PATH="/usr/local/bin:$PATH"

# Default command for testing
CMD ["zsh", "-c", "source plugin/zsh-tab-completer.plugin.zsh && echo 'Plugin loaded successfully'"]