"""Run the signed local VZ diagnostic on verified artifacts and check real guest outcomes."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import signal
import subprocess
import time


def sha256(path):
    with path.open("rb") as artifact:
        return hashlib.file_digest(artifact, "sha256").hexdigest()


def run(helper, kernel, archive, mode, expected, cancel=False):
    arguments = [str(helper), mode, str(kernel), str(archive), sha256(kernel), sha256(archive)]
    with subprocess.Popen(arguments, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True) as child:
        try:
            if cancel:
                time.sleep(2)
                child.send_signal(signal.SIGINT)
            stdout, stderr = child.communicate(timeout=35)
        except subprocess.TimeoutExpired:
            child.kill()
            child.communicate()
            raise RuntimeError("Helper did not report shutdown before the host test deadline.")
    if child.returncode != expected:
        raise RuntimeError(f"Unexpected helper result {child.returncode} in {mode}: {stderr}")
    report = json.loads(stdout)
    if not (report["guest_started"] and report["guest_stopped"] and report["configuration_validated"]):
        raise RuntimeError("Guest lifecycle was not verified.")
    for device in ("network_devices", "directory_shares", "socket_devices", "storage_devices"):
        if report[device] != 0:
            raise RuntimeError(f"Unexpected VM device: {device}")
    return report


def require(condition, error):
    if not condition:
        raise RuntimeError(error)


def main():
    cli = argparse.ArgumentParser(description=__doc__)
    for field in ("helper", "kernel", "base", "calculator"):
        cli.add_argument(field, type=Path)
    arg = cli.parse_args()
    helper, kernel, base, calc = (v.resolve(strict=True) for v in (arg.helper, arg.kernel, arg.base, arg.calculator))
    sentinel = Path("/tmp/continuum-sandbox-host-sentinel")
    with sentinel.open("x") as token:
        token.write("synthetic-host-only-token\n")
    try:
        suite = run(helper, kernel, calc, "verify-guest", 0)
        result = suite["diagnostic"]
        counts = re.findall(r"^Ran (\d+) tests? in ", result["stderr"], re.MULTILINE)
        require(counts == ["6", "1"] and result["exit_code"] == 0 and "Calculator guest tests" in result["stdout"],
                "Expected six diagnostic tests and one actual calculator test.")
        require(sentinel.read_text() == "synthetic-host-only-token\n", "Host-only fixture changed.")
        timeout = run(helper, kernel, base, "verify-guest-timeout", 124)
        require(timeout["diagnostic_timed_out"] and timeout["workload_started"] and "diagnostic" not in timeout,
                "Deadline did not stop an active workload.")
        cancelled = run(helper, kernel, base, "verify-guest-timeout", 130, cancel=True)
        require(cancelled["diagnostic_cancelled"] and cancelled["workload_started"] and "diagnostic" not in cancelled,
                "Cancellation did not stop an active workload.")
        output = run(helper, kernel, base, "verify-guest-output-limit", 125)
        require(output["console_limit_exceeded"] and "diagnostic" not in output, "Output was not bounded.")
        nonzero = run(helper, kernel, base, "verify-guest-nonzero", 1)
        require(nonzero["diagnostic"] == {"stdout": "fixed stdout\n", "stderr": "fixed stderr\n", "exit_code": 7},
                "Guest stdout, stderr, or nonzero exit status was lost.")
        print(json.dumps({"suite": suite, "timeout": timeout, "cancelled": cancelled, "output_limit": output, "nonzero": nonzero}, indent=2))
    finally:
        sentinel.unlink()


if __name__ == "__main__":
    main()
