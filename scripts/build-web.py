#!/usr/bin/env python3
"""Build a self-contained WebGPU release in dist/."""
import hashlib
import json
from pathlib import Path
import shutil
import subprocess
import tempfile


root = Path(__file__).resolve().parents[1]
target = root / "target/browser"
dist = root / "dist"
tool = root / ".tools/bin/wasm-bindgen"
if not tool.is_file():
    tool = "wasm-bindgen"
manifest = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--no-deps"], cwd=root))
deps = manifest["packages"][0]["dependencies"]
version = next(dep["req"].lstrip("=") for dep in deps if dep["name"] == "wasm-bindgen")
if not shutil.which(str(tool)) or subprocess.check_output([tool, "--version"],text=True).split()[-1] != version:
    raise SystemExit(f"Install with cargo install --locked --root .tools wasm-bindgen-cli --version {version} --bin wasm-bindgen")

subprocess.run(["cargo", "build", "--target", "wasm32-unknown-unknown", "--target-dir", target,
                "--profile", "web", "--locked"], cwd=root, check=True)
with tempfile.TemporaryDirectory(dir=target) as tmp:
    stage = Path(tmp)
    shutil.copytree(root / "web", stage, dirs_exist_ok=True)
    subprocess.run([tool, "--target", "web", "--no-typescript", "--remove-name-section",
                    "--remove-producers-section", "--out-dir", stage,
                    target / "wasm32-unknown-unknown/web/perimeter.wasm"], check=True)
    worker = stage / "sw.js"
    release = hashlib.sha256(worker.read_bytes())
    files = []
    for path in sorted(stage.rglob("*")):
        if path.is_file() and path != worker:
            name = path.relative_to(stage).as_posix()
            files.append(name)
            release.update(name.encode())
            release.update(path.read_bytes())
    revision = release.hexdigest()[:16]
    worker.write_text(f'const RELEASE = "{revision}";\nconst FILES = {json.dumps(files)};\n' + worker.read_text())
    shutil.copytree(stage, dist, dirs_exist_ok=True)
    print(f"Built {revision} with {len(files)} offline files in {dist}")
