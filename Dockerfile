# Rust Windows Cross-Compilation Builder
FROM rust:latest

# Install cross-compilation dependencies
RUN apt-get update && apt-get install -y \
    gcc-mingw-w64-x86-64 \
    g++-mingw-w64-x86-64 \
    && rm -rf /var/lib/apt/lists/*

# Add Windows target
RUN rustup target add x86_64-pc-windows-gnu

# Configure cargo for cross-compilation
RUN mkdir -p /root/.cargo && \
    echo '[target.x86_64-pc-windows-gnu]' >> /root/.cargo/config.toml && \
    echo 'linker = "x86_64-w64-mingw32-gcc"' >> /root/.cargo/config.toml

WORKDIR /app

# Copy project files
COPY Cargo.toml Cargo.lock* ./
COPY src ./src

# Build for Windows
CMD ["cargo", "build", "--release", "--target", "x86_64-pc-windows-gnu"]
