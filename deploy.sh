#!/bin/sh
# 組み立てて、ssh で CardputerZERO に入れる(パスワードなしの sudo)。
# 使い方: ./deploy.sh user@host
set -eu
HOST="${1:?使い方: ./deploy.sh user@host}"
cd "$(dirname "$0")"
./build-arm64.sh
scp -q target-arm64/release/butt-bump packaging/butt-bump.desktop packaging/butt-bump.png "$HOST:/tmp/"
# 端末で動かないものは入れない
ssh "$HOST" 'chmod +x /tmp/butt-bump && /tmp/butt-bump --bench'
ssh "$HOST" 'sudo install -m 0755 /tmp/butt-bump /usr/bin/butt-bump &&
  sudo install -m 0644 /tmp/butt-bump.desktop /usr/share/APPLaunch/applications/butt-bump.desktop &&
  sudo install -m 0644 /tmp/butt-bump.png /usr/share/APPLaunch/share/images/butt-bump.png &&
  rm -f /tmp/butt-bump /tmp/butt-bump.desktop /tmp/butt-bump.png'
echo 入れました
