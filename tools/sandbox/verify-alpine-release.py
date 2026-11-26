"""Verify Alpine's pinned release-key RSA OpenPGP signature and published SHA-256."""
import argparse
import base64
import hashlib
from pathlib import Path

FINGERPRINT = "0482d84022f52df1c4e7cd43293acd0907d9495a"
DIGEST_INFO = {
    8: ("sha256", bytes.fromhex("3031300d060960864801650304020105000420")),
    9: ("sha384", bytes.fromhex("3041300d060960864801650304020205000430")),
    10: ("sha512", bytes.fromhex("3051300d060960864801650304020305000440")),
}


def require(condition, error):
    if not condition:
        raise ValueError(error)


def armored(path, label):
    lines = path.read_text(encoding="ascii").splitlines()
    begin, end = f"-----BEGIN PGP {label}-----", f"-----END PGP {label}-----"
    require(lines[0] == begin and end in lines, "unrecognized OpenPGP armor")
    body = lines[lines.index("") + 1 : lines.index(end)]
    return base64.b64decode("".join(line for line in body if not line.startswith("=")), validate=True)


def packets(data):
    while data:
        header, data = data[0], data[1:]
        require(header & 128, "invalid packet header")
        if header & 64:
            tag, length = header & 63, data[0]
            data = data[1:]
            if 192 <= length <= 223:
                length, data = ((length - 192) << 8) + data[0] + 192, data[1:]
            elif length == 255:
                length, data = int.from_bytes(data[:4], "big"), data[4:]
            else:
                require(length < 224, "partial packets unsupported")
        else:
            tag, mode = (header >> 2) & 15, header & 3
            require(mode < 3, "indeterminate packet length unsupported")
            width = 1 << mode
            length, data = int.from_bytes(data[:width], "big"), data[width:]
        require(len(data) >= length, "truncated packet")
        yield tag, data[:length]
        data = data[length:]


def mpi(data):
    bits = int.from_bytes(data[:2], "big")
    end = 2 + (bits + 7) // 8
    require(bits > 0 and len(data) >= end, "invalid MPI")
    value = int.from_bytes(data[2:end], "big")
    require(value.bit_length() == bits, "invalid MPI length")
    return value, data[end:]


def verify(key_file, signature_file, artifact, checksum_file):
    key_tag, key = next(packets(armored(key_file, "PUBLIC KEY BLOCK")))
    require(key_tag == 6 and key[0] == 4 and key[5] == 1, "unsupported release key")
    fingerprint = hashlib.sha1(b"\x99" + len(key).to_bytes(2, "big") + key).hexdigest()
    require(fingerprint == FINGERPRINT, "unexpected Alpine key fingerprint")
    modulus, rest = mpi(key[6:])
    exponent, rest = mpi(rest)
    require(not rest and modulus.bit_length() >= 2048 and exponent == 65537, "invalid RSA key")

    ((tag, signature),) = list(packets(armored(signature_file, "SIGNATURE")))
    require(tag == 2 and signature[:3] == bytes([4, 0, 1]), "unsupported release signature")
    digest_name, digest_header = DIGEST_INFO[signature[3]]
    hashed_end = 6 + int.from_bytes(signature[4:6], "big")
    unhashed_end = hashed_end + 2 + int.from_bytes(signature[hashed_end:hashed_end + 2], "big")
    value, rest = mpi(signature[unhashed_end + 2:])
    require(not rest and value < modulus, "invalid signature MPI")
    digest = hashlib.new(digest_name)
    sha256 = hashlib.sha256()
    with artifact.open("rb") as source:
        for block in iter(lambda: source.read(1024 * 1024), b""):
            digest.update(block)
            sha256.update(block)
    digest.update(signature[:hashed_end] + b"\x04\xff" + hashed_end.to_bytes(4, "big"))
    width = (modulus.bit_length() + 7) // 8
    expected = digest_header + digest.digest()
    padding = width - len(expected) - 3
    require(padding >= 8 and digest.digest()[:2] == signature[unhashed_end:unhashed_end + 2], "bad release digest")
    require(pow(value, exponent, modulus).to_bytes(width, "big") == b"\x00\x01" + b"\xff" * padding + b"\x00" + expected,
            "invalid Alpine release signature")
    recorded, name = checksum_file.read_text(encoding="ascii").strip().split(maxsplit=1)
    require(name.lstrip("*") == artifact.name and recorded == sha256.hexdigest(), "published checksum mismatch")
    return sha256.hexdigest()


if __name__ == "__main__":
    cli = argparse.ArgumentParser(description=__doc__)
    for name in ("key", "signature", "artifact", "checksum"):
        cli.add_argument(name, type=Path)
    args = cli.parse_args()
    try:
        print(verify(args.key, args.signature, args.artifact, args.checksum), args.artifact.name)
    except (ValueError, OSError, IndexError, StopIteration, KeyError) as error:
        cli.exit(1, f"Alpine verification failed: {error}\n")
