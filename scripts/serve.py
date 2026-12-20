#!/usr/bin/env python3
"""Serve only the generated PWA. Supply a trusted key pair for phone previews."""
import argparse
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import ssl

dist = Path(__file__).resolve().parents[1] / "dist"
parser = argparse.ArgumentParser()
parser.add_argument("--host", default="127.0.0.1")
parser.add_argument("--port", type=int, default=4173)
parser.add_argument("--cert")
parser.add_argument("--key")
args = parser.parse_args()
if not (dist / "sw.js").exists():
    parser.error("Build first with ./scripts/build-web.py")
if bool(args.cert) != bool(args.key):
    parser.error("Supply both --cert and --key")
if args.host not in ("127.0.0.1", "localhost") and not args.cert:
    parser.error("Use HTTPS with --cert and --key for LAN previews")


class Preview(SimpleHTTPRequestHandler):
    extensions_map = {**SimpleHTTPRequestHandler.extensions_map, ".wasm": "application/wasm",
                      ".webmanifest": "application/manifest+json", ".js": "text/javascript"}

    def end_headers(self):
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()


server = ThreadingHTTPServer((args.host, args.port), partial(Preview, directory=str(dist)))
scheme = "http"
if args.cert:
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.load_cert_chain(args.cert, args.key)
    server.socket = ctx.wrap_socket(server.socket, server_side=True)
    scheme = "https"
print(f"Perimeter at {scheme}://{args.host}:{server.server_port}/", flush=True)
try:
    server.serve_forever()
except KeyboardInterrupt:
    server.server_close()
