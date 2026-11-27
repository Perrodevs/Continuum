#!/bin/sh
set -eu

bundle=$1
identifier=dev.posho.continuum.voicevalidation
base="$HOME/Library/Application Support"
data="$base/$identifier"
marker="$data/.continuum-voice-validation"

actual=$(/usr/libexec/PlistBuddy -c 'Print CFBundleIdentifier' "$bundle/Contents/Info.plist")
test "$actual" = "$identifier"
/usr/bin/codesign --verify --deep --strict "$bundle"
test -d "$base"
test ! -L "$data"
/bin/mkdir -p -m 700 "$data"
if test ! -e "$marker"; then
    # An existing database must already belong to a prepared validation profile.
    test ! -e "$data/continuum.sqlite3"
    test ! -L "$marker"
    (set -C; umask 077; printf 'continuum-voice-validation-v1\n' >"$marker")
fi
test ! -L "$marker"
test "$(cat "$marker")" = 'continuum-voice-validation-v1'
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
