#!/bin/sh
# 動物と、岩や草木のモデルを作り直して、ゲームの部品にする
cd "$(dirname "$0")/.." || exit 1
for f in make scenery; do
  "${BLENDER:-/Applications/Blender.app/Contents/MacOS/Blender}" -b --factory-startup --python-exit-code 1 --python "art/$f.py" 2>&1 | grep -E "部品|Error|error|line"
done
