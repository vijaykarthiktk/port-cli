#!/bin/sh
# Note: Using standard sh for maximum shell compatibility.
set -e

# Repository configuration
OWNER="vijaykarthiktk"
REPO="port-cli"

# Detect OS and architecture
OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
    Linux)
        OS_NAME="linux"
        ;;
    Darwin)
        OS_NAME="macos"
        ;;
    MINGW*|MSYS*|CYGWIN*)
        OS_NAME="windows"
        ;;
    *)
        echo "Error: Unsupported operating system: $OS" >&2
        exit 1
        ;;
esac

case "$ARCH" in
    x86_64|amd64)
        ARCH_NAME="x64"
        ;;
    arm64|aarch64)
        ARCH_NAME="arm64"
        ;;
    *)
        echo "Error: Unsupported architecture: $ARCH" >&2
        exit 1
        ;;
esac

# Construct artifact names
if [ "$OS_NAME" = "windows" ]; then
    FORMAT="zip"
    FILENAME="port-${OS_NAME}-${ARCH_NAME}.${FORMAT}"
else
    FORMAT="tar.gz"
    FILENAME="port-${OS_NAME}-${ARCH_NAME}.${FORMAT}"
fi

DOWNLOAD_URL="https://github.com/${OWNER}/${REPO}/releases/latest/download/${FILENAME}"

# Determine installation directory
if [ "$OS_NAME" = "windows" ]; then
    INSTALL_DIR="/usr/local/bin"
    # Create directory if it doesn't exist
    mkdir -p "$INSTALL_DIR"
else
    if [ "$(id -u)" -eq 0 ]; then
        INSTALL_DIR="/usr/local/bin"
    else
        INSTALL_DIR="$HOME/.local/bin"
        mkdir -p "$INSTALL_DIR"
    fi
fi

# Create a temporary directory for download
TMP_DIR="$(mktemp -d 2>/dev/null || mktemp -d -t 'port_cli')"
clean_up() {
    rm -rf "$TMP_DIR"
}
trap clean_up EXIT

echo "Downloading port CLI from $DOWNLOAD_URL..."
if command -v curl >/dev/null 2>&1; then
    curl -fsSL "$DOWNLOAD_URL" -o "$TMP_DIR/$FILENAME"
elif command -v wget >/dev/null 2>&1; then
    wget -qO "$TMP_DIR/$FILENAME" "$DOWNLOAD_URL"
else
    echo "Error: curl or wget is required to run this script." >&2
    exit 1
fi

echo "Extracting binary..."
if [ "$FORMAT" = "zip" ]; then
    if command -v unzip >/dev/null 2>&1; then
        unzip -q "$TMP_DIR/$FILENAME" -d "$TMP_DIR"
    else
        echo "Error: unzip is required to extract the Windows binary." >&2
        exit 1
    fi
    BINARY_NAME="port.exe"
else
    tar -xzf "$TMP_DIR/$FILENAME" -C "$TMP_DIR"
    BINARY_NAME="port"
fi

echo "Installing to $INSTALL_DIR/$BINARY_NAME..."
# If not root and installing to /usr/local/bin, we might need sudo
if [ "$INSTALL_DIR" = "/usr/local/bin" ] && [ "$(id -u)" -ne 0 ] && [ "$OS_NAME" != "windows" ]; then
    if command -v sudo >/dev/null 2>&1; then
        sudo cp "$TMP_DIR/$BINARY_NAME" "$INSTALL_DIR/$BINARY_NAME"
        sudo chmod +x "$INSTALL_DIR/$BINARY_NAME"
    else
        echo "Error: root privileges are required to install to /usr/local/bin. Run script with sudo." >&2
        exit 1
    fi
else
    cp "$TMP_DIR/$BINARY_NAME" "$INSTALL_DIR/$BINARY_NAME"
    chmod +x "$INSTALL_DIR/$BINARY_NAME"
fi

echo "Successfully installed port CLI!"
echo ""
echo "Verify the installation by running:"
echo "  port --version"
echo ""

# Path verification warning
if [ "$INSTALL_DIR" = "$HOME/.local/bin" ]; then
    case :$PATH: in
        *:"$INSTALL_DIR":*) ;;
        *)
            echo "Warning: $INSTALL_DIR is not in your PATH."
            echo "You can add it by appending this line to your ~/.bashrc, ~/.zshrc or shell profile:"
            echo "  export PATH=\"\$PATH:\$HOME/.local/bin\""
            echo ""
            ;;
    esac
fi
