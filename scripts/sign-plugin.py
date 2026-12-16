#!/usr/bin/env python3
"""Sign a protocol 1.0 declarative package with an operator-owned Ed25519 key."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("manifest", type=Path)
parser.add_argument("key", type=Path, help="Private Ed25519 PEM key; never included in output")
parser.add_argument("output", type=Path)
parser.add_argument("--version", help="Override manifest version for an update demonstration")
args = parser.parse_args()
manifest = json.loads(args.manifest.read_text(encoding="utf-8"))
if args.version:
    manifest["version"] = args.version
payload = json.dumps(manifest, ensure_ascii=False, separators=(",", ":"), sort_keys=True)
public = subprocess.check_output(["openssl", "pkey", "-in", str(args.key), "-pubout", "-outform", "DER"])
prefix = bytes.fromhex("302a300506032b6570032100")
if len(public) != 44 or not public.startswith(prefix):
    raise SystemExit("The signing key must be Ed25519")
public = public[len(prefix):]
with tempfile.TemporaryDirectory(prefix="pbs-plugin-sign-") as directory:
    source = Path(directory) / "payload"
    signature = Path(directory) / "signature"
    source.write_bytes(payload.encode("utf-8"))
    subprocess.run(["openssl", "pkeyutl", "-sign", "-rawin", "-inkey", str(args.key), "-in", str(source), "-out", str(signature)], check=True)
    envelope = {"payload": payload, "public_key": public.hex(), "signature": signature.read_bytes().hex()}
    encoded = json.dumps(envelope, ensure_ascii=False, indent=2) + "\n"
    if len(payload.encode("utf-8")) > 32768 or len(encoded.encode("utf-8")) > 65536:
        raise SystemExit("Package exceeds protocol size limits")
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(encoded, encoding="utf-8")
print(hashlib.sha256(public).hexdigest())
