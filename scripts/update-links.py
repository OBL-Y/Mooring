#!/usr/bin/env python3
"""Points a release's latest.json at normal download links.

tauri-action v1 writes GitHub API links, which allow only 60 requests an hour
per internet connection. An office updating at once could run out; normal
download links have no such limit.

Usage: scripts/update-links.py <tag>   e.g. v0.1.1 (needs the gh command line tool)
"""
import json
import pathlib
import subprocess
import sys
import tempfile

REPO = "OBL-Y/Mooring"
tag = sys.argv[1]


def gh(*args):
    return subprocess.run(["gh", *args], check=True, capture_output=True, text=True).stdout


release = json.loads(gh("release", "view", tag, "--repo", REPO, "--json", "assets"))
# API link -> normal link. Built from the tag, because a draft's own links are temporary.
links = {
    asset["apiUrl"]: f"https://github.com/{REPO}/releases/download/{tag}/{asset['name']}"
    for asset in release["assets"]
}

with tempfile.TemporaryDirectory() as tmp:
    path = pathlib.Path(tmp) / "latest.json"
    gh("release", "download", tag, "--repo", REPO, "--pattern", "latest.json", "--dir", tmp)
    latest = json.loads(path.read_text())
    for platform, entry in latest["platforms"].items():
        entry["url"] = links.get(entry["url"], entry["url"])
        if entry["url"] not in links.values():
            sys.exit(f"{platform} points at a file that isn't in {tag}: {entry['url']}")
    path.write_text(json.dumps(latest, indent=2) + "\n")
    gh("release", "upload", tag, str(path), "--repo", REPO, "--clobber")

print(f"{tag}: {len(latest['platforms'])} update links point at normal downloads")
