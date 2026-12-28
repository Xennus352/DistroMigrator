#!/bin/sh
# Package managers run this after installing or removing the launcher and icons.
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache --quiet --force --ignore-theme-index /usr/share/icons/hicolor || true
fi
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database --quiet /usr/share/applications || true
fi
exit 0
