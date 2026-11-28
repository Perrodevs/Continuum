#!/bin/sh
set -eu

bundle=$1
actual=$(/usr/libexec/PlistBuddy -c 'Print CFBundleIdentifier' "$bundle/Contents/Info.plist")
case "$actual" in
    dev.posho.continuum.voicevalidation) purpose=voice ;;
    dev.posho.continuum.memoryvalidation) purpose=memory ;;
    dev.posho.continuum.presencevalidation) purpose=presence ;;
    dev.posho.continuum.nativevalidation) purpose=native ;;
    dev.posho.continuum.setupvalidation) purpose=setup ;;
    dev.posho.continuum.finalvalidation) purpose=final ;;
    dev.posho.continuum.releasevalidation) purpose=release ;;
    *) printf '%s\n' 'Refusing to launch a non-validation identifier.' >&2; exit 1 ;;
esac
base="$HOME/Library/Application Support"
data="$base/$actual"
marker="$data/.continuum-$purpose-validation"
marker_value="continuum-$purpose-validation-v1"

/usr/bin/codesign --verify --deep --strict "$bundle"
test -d "$base"
test ! -L "$data"
/bin/mkdir -p -m 700 "$data"
if test ! -e "$marker"; then
    # An existing database must already belong to a prepared validation profile.
    test ! -e "$data/continuum.sqlite3"
    test ! -L "$marker"
    (set -C; umask 077; printf '%s\n' "$marker_value" >"$marker")
fi
test ! -L "$marker"
test "$(cat "$marker")" = "$marker_value"
for file in continuum.sqlite3 continuum.sqlite3-journal continuum.sqlite3-wal continuum.sqlite3-shm instance.lock; do
    target="$data/$file"
    test ! -L "$target"
    if test -e "$target"; then
        test -f "$target"
        test "$(/usr/bin/stat -f '%l' "$target")" = 1
    fi
done
printf 'Validation only. Database: %s/continuum.sqlite3\n' "$(cd "$data" && pwd -P)"
if test "${CONTINUUM_CHECK_ONLY:-0}" != 1; then
    /usr/bin/open -n "$bundle" --args --continuum-validation
fi
