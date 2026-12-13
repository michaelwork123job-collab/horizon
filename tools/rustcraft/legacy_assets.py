#!/usr/bin/env python3
"""Stage original local 1.8.1 assets without executing Java or altering Minecraft.

Output keeps the legacy names and formats. It is an input to the classic
renderer adapter, not a modern Horizon resource bundle or a playable engine.
"""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re
import shutil
import tempfile
import zipfile
from legacy_inventory import inventory

ALLOWED = (
    "assets/minecraft/blockstates/", "assets/minecraft/models/",
    "assets/minecraft/textures/", "assets/minecraft/lang/",
    "assets/minecraft/font/", "assets/minecraft/shaders/",
)
# The first four blocks needed by the default Superflat generator.
# Texture paths are legacy names, not guessed modern aliases.
CUBES = {
    "1:0": {"blockstate":"stone", "all":"stone"},
    "2:0": {"blockstate":"grass", "down":"dirt", "up":"grass_top", "side":"grass_side"},
    "3:0": {"blockstate":"dirt", "all":"dirt"},
    "7:0": {"blockstate":"bedrock", "all":"bedrock"},
}
def safe_path(name):
    p=PurePosixPath(name)
    return (not p.is_absolute() and "\\" not in name and ":" not in name
            and all(part not in ("", ".", "..") for part in name.split("/"))
            and all(not part.endswith((".", " ")) for part in p.parts)
            and all(not re.match(r"(?i)^(con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\.|$)", part) for part in p.parts))

def stage(mc, output):
    report=inventory(mc)
    jar=mc/"versions"/"1.8.1"/"1.8.1.jar"
    output=output.resolve()
    if output.exists():
        raise ValueError("Output already exists; choose a new staging directory")
    output.parent.mkdir(parents=True,exist_ok=True)
    tmp=Path(tempfile.mkdtemp(prefix=".legacy-",dir=output.parent))
    try:
        names=set()
        total=0
        with zipfile.ZipFile(jar) as z:
            for e in z.infolist():
                name=e.filename
                if e.is_dir() or not name.startswith(ALLOWED):
                    continue
                if not safe_path(name) or name.casefold() in names or ((e.external_attr>>16)&0o170000)==0o120000:
                    raise ValueError("Unsafe or duplicate asset: "+name)
                names.add(name.casefold())
                if e.file_size>32*1024*1024:
                    raise ValueError("Asset exceeds size limit: "+name)
                total+=e.file_size
                if total>256*1024*1024 or len(names)>30000:
                    raise ValueError("Legacy assets exceed staging limits")
                target=tmp.joinpath(*PurePosixPath(name).parts)
                target.parent.mkdir(parents=True,exist_ok=True)
                with z.open(e) as src,target.open("xb") as dst:
                    shutil.copyfileobj(src,dst)
        materials={}
        texture_root="assets/minecraft/textures/blocks/"
        for key,info in CUBES.items():
            state="assets/minecraft/blockstates/"+info["blockstate"]+".json"
            if not (tmp/state).is_file():
                raise ValueError("Missing original blockstate: "+state)
            faces={}
            for face in ("down","up","north","south","west","east"):
                texture=info.get("all",info.get(face,info.get("side")))
                source=texture_root+texture+".png"
                if not (tmp/source).is_file():
                    raise ValueError("Missing original texture: "+source)
                faces[face]=source
            materials[key]={"blockstate":state,"faces":faces,
                "grass_tint":key=="2:0","grass_overlay":"assets/minecraft/textures/blocks/grass_side_overlay.png" if key=="2:0" and (tmp/"assets/minecraft/textures/blocks/grass_side_overlay.png").is_file() else None}
        report["status"]="staged_assets_not_playable"
        report["staged_files"]=len(names)
        report["staged_bytes"]=total
        report["cube_materials"]=materials
        (tmp/"rustcraft-legacy-assets.json").write_text(json.dumps(report,indent=2)+"\n",encoding="utf-8")
        tmp.rename(output)
        return report
    finally:
        if tmp.exists():
            shutil.rmtree(tmp)

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("--minecraft-dir",type=Path,required=True)
    p.add_argument("--output",type=Path,required=True)
    args=p.parse_args()
    report=stage(args.minecraft_dir,args.output)
    print(json.dumps({"files":report["staged_files"],"bytes":report["staged_bytes"],"materials":len(report["cube_materials"])},indent=2))

if __name__=="__main__":
    main()
