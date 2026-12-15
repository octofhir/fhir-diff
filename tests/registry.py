"""Compare two package releases from a loopback registry and repeat offline."""

import base64
import hashlib
import io
import json
import subprocess
import sys
import tarfile
import tempfile
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

fixtures = Path(__file__).parent / "fixtures"
binary = Path(sys.argv[1]).resolve()


def archive(side):
    package = fixtures / side / "package"
    buffer = io.BytesIO()
    with tarfile.open(fileobj=buffer, mode="w:gz") as tar:
        for path in sorted(package.glob("*.json")):
            data = path.read_bytes()
            if path.name == "package.json":
                # Only the two locally served versions belong in this registry.
                manifest = json.loads(data)
                manifest["dependencies"] = {}
                data = json.dumps(manifest).encode()
            entry = tarfile.TarInfo("package/" + path.name)
            entry.size = len(data)
            tar.addfile(entry, io.BytesIO(data))
    return manifest, buffer.getvalue()


class Registry(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path not in routes:
            self.send_error(404)
            return
        data = routes[self.path]
        self.send_response(200)
        self.send_header(
            "Content-Type",
            "application/json" if self.path == "/example.pkg" else "application/gzip",
        )
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)


def compare(directory, old, new):
    output = subprocess.check_output(
        [binary, old, new, "--format", "json"],
        cwd=directory,
        env={"HOME": directory},
        timeout=30,
    )
    return json.loads(output)


with tempfile.TemporaryDirectory() as tmp:
    with ThreadingHTTPServer(("127.0.0.1", 0), Registry) as server:
        url = f"http://127.0.0.1:{server.server_port}"
        routes = {}
        versions = {}
        for side in ["old", "new"]:
            manifest, data = archive(side)
            version = manifest["version"]
            path = f"/{version}.tgz"
            routes[path] = data
            versions[version] = {
                **manifest,
                "dist": {
                    "tarball": url + path,
                    "shasum": hashlib.sha1(data).hexdigest(),
                    "integrity": "sha512-"
                    + base64.b64encode(hashlib.sha512(data).digest()).decode(),
                },
            }
        routes["/example.pkg"] = json.dumps(
            {
                "name": "example.pkg",
                "versions": versions,
                "dist-tags": {"latest": "2.0.0"},
            }
        ).encode()
        Path(tmp, "fcm.toml").write_text(f"""packages = []
[registry]
url = "{url}"
fallbacks = []
[storage]
cache_dir = "cache"
packages_dir = "packages"
""")
        threading.Thread(target=server.serve_forever, daemon=True).start()
        expected = compare(
            tmp, (fixtures / "old").resolve(), (fixtures / "new").resolve()
        )
        specs = ("example.pkg@1.0.0", "example.pkg@2.0.0")
        installed = compare(tmp, *specs)
        server.shutdown()

    offline = compare(tmp, *specs)
    if installed != expected or offline != expected or not expected["profiles"]:
        raise RuntimeError(
            "Registry and cached reports must match the folder comparison"
        )
