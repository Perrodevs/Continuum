"""Guest-side validated development profiles. Output travels as bounded hex records."""
import ctypes
import json
import os
from pathlib import Path
import resource
import selectors
import socket
import subprocess
import sys


def check_isolation():
    assert os.getuid() == 65534 and os.getgid() == 65534
    assert "CapEff:\t0000000000000000" in Path("/proc/self/status").read_text()
    assert set(os.environ) == {"HOME", "PATH", "PYTHONDONTWRITEBYTECODE"}
    assert os.listdir("/sys/class/net") == ["lo"]
    assert not any(Path(path).exists() for path in ("/Users", "/run/host", "/var/run/docker.sock", "/tmp/continuum-sandbox-host-sentinel"))
    assert "virtiofs" not in Path("/proc/mounts").read_text()
    assert os.statvfs("/workspace").f_flag & os.ST_RDONLY
    scratch = os.statvfs("/tmp")
    assert scratch.f_blocks * scratch.f_frsize <= 8 * 1024 * 1024
    with socket.socket() as connection:
        connection.settimeout(0.5)
        try:
            connection.connect(("192.0.2.1", 443))
        except OSError:
            return
    raise RuntimeError("Unexpected external network connection")


def emit(kind, text=""):
    print(f"CONTINUUM_RUNTIME {kind} {text}", flush=True)


def main():
    unprivileged = dict(user=65534, group=65534, extra_groups=[], start_new_session=True)
    if subprocess.run([sys.executable, "-I", __file__, "check"], stdin=subprocess.DEVNULL,
                      stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, **unprivileged).returncode:
        emit("isolation_failed")
        return
    emit("isolated")
    command = json.loads(Path("/continuum-command.json").read_text())
    prefix = {"python3": ["/usr/bin/python3"], "node": ["/usr/bin/node"],
              "tsc": ["/usr/bin/node", "/continuum-typescript/tsc.js"]}[command["executable"]]
    args = command["args"]
    if command["working_directory"] != "." or not all(isinstance(arg, str) for arg in args):
        raise ValueError("Invalid guest command")
    with subprocess.Popen([sys.executable, "-I", __file__, "workload", *prefix, *args], cwd="/workspace",
                          stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.PIPE, **unprivileged) as child:
        emit("running")
        with selectors.DefaultSelector() as selector:
            selector.register(child.stdout, selectors.EVENT_READ, "stdout")
            selector.register(child.stderr, selectors.EVENT_READ, "stderr")
            while selector.get_map():
                for key, _ in selector.select():
                    data = os.read(key.fd, 512)
                    if data:
                        emit(key.data, data.hex())
                    else:
                        selector.unregister(key.fd)
        emit("exit", str(child.wait()))


if __name__ == "__main__":
    if sys.argv[1:] == ["check"]:
        check_isolation()
    elif sys.argv[1:2] == ["workload"]:
        resource.setrlimit(resource.RLIMIT_NPROC, (64, 64))
        resource.setrlimit(resource.RLIMIT_NOFILE, (128, 128))
        resource.setrlimit(resource.RLIMIT_FSIZE, (8 * 1024**2, 8 * 1024**2))
        resource.setrlimit(resource.RLIMIT_CORE, (0, 0))
        # Prevent acquisition of privileges via setuid files or executable capabilities.
        if ctypes.CDLL(None, use_errno=True).prctl(38, 1, 0, 0, 0) != 0:
            raise OSError(ctypes.get_errno(), "Cannot enable no_new_privs")
        os.execv(sys.argv[2], sys.argv[2:])
    else:
        main()
