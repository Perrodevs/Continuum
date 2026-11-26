#!/bin/sh
# Fixed diagnostic workload only. This guest init accepts no command input from the host.
set -eu
export PATH=/usr/bin:/bin:/usr/sbin:/sbin
mount -t proc proc /proc
mount -t sysfs sysfs /sys
mount -t devtmpfs devtmpfs /dev
[ ! -c /dev/hvc0 ] || exec >/dev/hvc0 2>&1
mount -t tmpfs -o size=8m,nosuid,nodev tmpfs /tmp
mount -o remount,ro / 2>/dev/null || true
mkdir -m 0755 /tmp/work
cd /tmp/work
case " $(cat /proc/cmdline) " in
    *" continuum.fixture=timeout "*)
        busybox su -s /bin/sh nobody -c 'printf "CONTINUUM_WORKLOAD_RUNNING\n"; exec /bin/sleep 60'
        poweroff -f ;;
    *" continuum.fixture=output "*)
        busybox su -s /bin/sh nobody -c 'head -c 180000 /dev/zero | tr "\000" X'
        poweroff -f ;;
    *" continuum.fixture=nonzero "*)
        set +e
        busybox su -s /bin/sh nobody -c 'printf "fixed stdout\n"; printf "fixed stderr\n" >&2; exit 7' > /tmp/stdout 2> /tmp/stderr
        status=$?
        set -e
        printf 'CONTINUUM_STDOUT '
        busybox base64 -w 0 /tmp/stdout
        printf '\nCONTINUUM_STDERR '
        busybox base64 -w 0 /tmp/stderr
        printf '\nCONTINUUM_EXIT %s\n' "$status"
        poweroff -f ;;

esac

# Keep command checks and test execution unprivileged, with explicitly set environment.
cat > verify.py <<'PY'
import errno
import os
from pathlib import Path
import socket
import sys
import unittest

print("Sandbox diagnostic: guest Python " + sys.version.split()[0], flush=True)

class Isolation(unittest.TestCase):
    def test_non_root(self):
        self.assertEqual(os.getuid(), 65534)
        self.assertEqual(os.getgid(), 65534)
        capabilities = Path("/proc/self/status").read_text()
        self.assertIn("CapEff:\t0000000000000000", capabilities)

    def test_credentials_and_host_paths(self):
        self.assertEqual(set(os.environ) - {"LC_CTYPE"}, {"HOME", "PATH", "PYTHONDONTWRITEBYTECODE"})
        for path in ("/Users", "/run/host", "/var/run/docker.sock", "/tmp/continuum-sandbox-host-sentinel"):
            self.assertFalse(os.path.exists(path))

    def test_network(self):
        self.assertEqual(os.listdir("/sys/class/net"), ["lo"])
        with socket.socket() as sock:
            sock.settimeout(1)
            with self.assertRaises(OSError):
                sock.connect(("192.0.2.1", 443))

    def test_mount_and_cpu_bounds(self):
        self.assertEqual(os.cpu_count(), 1)
        memory = int(Path("/proc/meminfo").read_text().splitlines()[0].split()[1])
        self.assertGreater(memory, 700000)
        self.assertLessEqual(memory, 1048576)
        temporary = os.statvfs("/tmp")
        self.assertLessEqual(temporary.f_blocks * temporary.f_frsize, 8 * 1024 * 1024)
        self.assertNotIn("virtiofs", Path("/proc/mounts").read_text())
        with self.assertRaises(OSError) as failure:
            Path("/continuum-unprivileged-write").write_text("synthetic")
        self.assertIn(failure.exception.errno, {errno.EACCES, errno.EROFS})
        scratch = Path("/tmp/guest-only")
        scratch.write_text("synthetic")
        scratch.unlink()

class Arithmetic(unittest.TestCase):
    def test_addition(self):
        self.assertEqual(2 + 3, 5)

    def test_negative(self):
        self.assertEqual(-2 + 1, -1)

if __name__ == "__main__":
    unittest.main(verbosity=2)
PY
chmod 0644 verify.py
set +e
busybox su -s /bin/sh nobody -c 'exec /usr/bin/env -i HOME=/tmp PATH=/usr/bin:/bin PYTHONDONTWRITEBYTECODE=1 /usr/bin/python3 -m unittest -v verify' > /tmp/stdout 2> /tmp/stderr
status=$?
if [ "$status" -eq 0 ] && [ -f /fixture/calculator.py ] && [ -f /fixture/test_calculator.py ]; then
    cd /fixture
    printf 'Calculator guest tests\n' >> /tmp/stdout
    busybox su -s /bin/sh nobody -c 'exec /usr/bin/env -i HOME=/tmp PATH=/usr/bin:/bin PYTHONDONTWRITEBYTECODE=1 /usr/bin/python3 -m unittest' >> /tmp/stdout 2>> /tmp/stderr
    status=$?
fi
set -e
printf 'CONTINUUM_STDOUT '
busybox base64 -w 0 /tmp/stdout
printf '\nCONTINUUM_STDERR '
busybox base64 -w 0 /tmp/stderr
printf '\nCONTINUUM_EXIT %s\n' "$status"
sync
poweroff -f
