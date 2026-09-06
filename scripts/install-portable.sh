#!/usr/bin/env bash
set -eu

REPO="${INKVAULT_REPOSITORY:-}"
DEST="${INKVAULT_INSTALL_DIR:-$(pwd)}"
TAG="${INKVAULT_RELEASE_TAG:-latest}"

while [ "$#" -gt 0 ]; do
  case "$1" in
    --repo) REPO="${2:-}"; shift 2 ;;
    --dir) DEST="${2:-}"; shift 2 ;;
    --tag) TAG="${2:-}"; shift 2 ;;
    *) echo "Unknown argument: $1" >&2; exit 2 ;;
  esac
done

if [ -z "$REPO" ]; then
  echo "ERROR: set INKVAULT_REPOSITORY=owner/repository or pass --repo owner/repository." >&2
  exit 2
fi

case "$(uname -s)" in
  Darwin) os="macos"; ext="zip" ;;
  Linux) os="linux"; ext="tar.gz" ;;
  MINGW*|MSYS*|CYGWIN*) os="windows"; ext="zip" ;;
  *) echo "ERROR: unsupported platform: $(uname -s)" >&2; exit 1 ;;
esac
case "$(uname -m)" in
  x86_64|amd64) arch="x86_64" ;;
  arm64|aarch64) arch="arm64" ;;
  *) echo "ERROR: unsupported architecture: $(uname -m)" >&2; exit 1 ;;
esac

asset="InkVault-${os}-${arch}.${ext}"
if [ "$TAG" = "latest" ]; then
  base="https://github.com/${REPO}/releases/latest/download"
else
  base="https://github.com/${REPO}/releases/download/${TAG}"
fi

tmp="$(mktemp -d 2>/dev/null || mktemp -d -t inkvault)"
trap 'rm -rf "$tmp"' EXIT INT TERM

curl -fL --retry 3 --proto '=https' --tlsv1.2 "${base}/${asset}" -o "${tmp}/${asset}"
curl -fL --retry 3 --proto '=https' --tlsv1.2 "${base}/${asset}.sha256" -o "${tmp}/${asset}.sha256"

expected="$(awk '{print $1}' "${tmp}/${asset}.sha256")"
if command -v sha256sum >/dev/null 2>&1; then
  actual="$(sha256sum "${tmp}/${asset}" | awk '{print $1}')"
elif command -v shasum >/dev/null 2>&1; then
  actual="$(shasum -a 256 "${tmp}/${asset}" | awk '{print $1}')"
else
  echo "ERROR: sha256sum or shasum is required to verify the release asset." >&2
  exit 1
fi
[ "$actual" = "$expected" ] || { echo "ERROR: SHA-256 mismatch for ${asset}" >&2; exit 1; }

mkdir -p "$DEST"
case "$asset" in
  *.tar.gz) tar -xzf "${tmp}/${asset}" -C "$DEST" ;;
  *.zip)
    if command -v unzip >/dev/null 2>&1; then
      unzip -q "${tmp}/${asset}" -d "$DEST"
    else
      echo "ERROR: unzip is required for ${asset}." >&2
      exit 1
    fi
    ;;
esac
printf 'Installed portable InkVault to %s/InkVault\n' "$DEST"
