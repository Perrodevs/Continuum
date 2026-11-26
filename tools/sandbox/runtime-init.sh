#!/bin/sh
# Trusted PID 1. The only command profile is Python unittest inside the disposable copy.
set -eu
export PATH=/usr/bin:/bin:/usr/sbin:/sbin
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs devtmpfs /dev
chmod 0600 /dev/hvc0
exec >/dev/hvc0 2>&1
mount -t tmpfs -o size=8m,nosuid,nodev,noexec tmpfs /tmp
mount -o remount,ro /
env -i HOME=/tmp PATH=/usr/bin:/bin PYTHONDONTWRITEBYTECODE=1 /usr/bin/python3 -I /continuum-runtime.py
sync
poweroff -f
