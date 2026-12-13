#!/usr/bin/env python3
"""Inventory a player's local 1.8.1 resources; never execute or modify a JAR."""
import argparse
import hashlib
import json
from pathlib import Path
import zipfile
import re

def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream,"sha1").hexdigest()

def inventory(mc):
    directory=mc/"versions"/"1.8.1"
    manifest=directory/"1.8.1.json"
    meta=json.loads(manifest.read_text(encoding="utf-8-sig"))
    if meta.get("id")!="1.8.1":
        raise ValueError("Expected an original 1.8.1 version manifest")
    jar=directory/"1.8.1.jar"
    expected=meta.get("downloads",{}).get("client",{})
    if not re.fullmatch(r"[0-9a-f]{40}",expected.get("sha1","")):
        raise ValueError("Client SHA-1 missing from local version manifest")
    actual=digest(jar)
    if actual!=expected["sha1"] or (expected.get("size") is not None and jar.stat().st_size!=expected["size"]):
        raise ValueError("Client JAR does not match local version manifest")
    groups={"blockstates":"assets/minecraft/blockstates/","block_models":"assets/minecraft/models/block/",
            "item_models":"assets/minecraft/models/item/","block_textures":"assets/minecraft/textures/blocks/",
            "item_textures":"assets/minecraft/textures/items/","language":"assets/minecraft/lang/"}
    result={name:[] for name in groups}
    with zipfile.ZipFile(jar) as archive:
        entries=archive.infolist()
        names=set()
        for e in entries:
            name=e.filename
            if name in names:
                raise ValueError("Duplicate JAR entry: "+name)
            names.add(name)
            if e.is_dir():
                continue
            for group,prefix in groups.items():
                if name.startswith(prefix):
                    result[group].append(name[len(prefix):])
        if not result["block_textures"] or not result["block_models"] or not result["blockstates"]:
            raise ValueError("Missing legacy block resources")
    return {"version":"1.8.1","client_sha1":actual,"verification":"local manifest consistency, not signature verification",
            "asset_index":meta.get("assetIndex",{}).get("id",meta.get("assets")),
            "resources":{name:sorted(items) for name,items in result.items()},
            "counts":{name:len(items) for name,items in result.items()},
            "status":"inventory_only_not_playable"}

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--minecraft-dir",required=True,type=Path)
    p.add_argument("--output",required=True,type=Path)
    args=p.parse_args()
    report=inventory(args.minecraft_dir)
    args.output.parent.mkdir(parents=True,exist_ok=True)
    args.output.write_text(json.dumps(report,indent=2)+"\n",encoding="utf-8")
    print(json.dumps(report["counts"],indent=2))

if __name__=="__main__":
    main()
