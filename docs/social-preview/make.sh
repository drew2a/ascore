#!/bin/sh
# Renders preview.html to the 1280x640 PNG that is uploaded by hand under
# Settings > Social preview in the GitHub repository.
set -e
CHROME="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
here="$(cd "$(dirname "$0")" && pwd)"
"$CHROME" --headless --screenshot="$here/preview.png" --window-size=1280,640 \
  --hide-scrollbars --force-device-scale-factor=1 "file://$here/preview.html"
