#!/bin/bash
# RAZIEL Installation Script
# Usage: curl -sL https://raw.githubusercontent.com/your-repo/raziel/main/install.sh | bash
# Or: npm install -g raziel-cli

set -e

INSTALL_DIR="${HOME}/.local/bin"
BINARY_NAME="raziel"
REPO_URL="https://github.com/your-repo/raziel"

echo "Installing RAZIEL..."

# Detect OS
OS="$(uname -s)"
case "$OS" in
    Linux*)     PLATFORM="linux" ;;
    Darwin*)    PLATFORM="macos" ;;
    *)          PLATFORM="unknown" ;;
esac

# Detect architecture
ARCH="$(uname -m)"
case "$ARCH" in
    x86_64)     ARCH_NAME="x86_64" ;;
    arm64|aarch64) ARCH_NAME="aarch64" ;;
    *)          ARCH_NAME="unknown" ;;
esac

# For now, build from source if cargo is available
if command -v cargo &> /dev/null; then
    echo "Building from source with Cargo..."
    cd /tmp
    rm -rf raziel
    git clone "$REPO_URL" raziel || echo "Using local source..."
    cd raziel
    cargo build --release
    mkdir -p "$INSTALL_DIR"
    cp target/release/$BINARY_NAME "$INSTALL_DIR/"
    echo "Installed to $INSTALL_DIR/$BINARY_NAME"
else
    echo "Error: Cargo not found. Please install Rust first:"
    echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi

# Add to PATH if needed
if [[ ":$PATH:" != *":$INSTALL_DIR:"* ]]; then
    echo "Add this to your shell profile:"
    echo "  export PATH=\"\$PATH:$INSTALL_DIR\""
fi

echo "RAZIEL installed successfully!"
echo "Run: raziel --help"