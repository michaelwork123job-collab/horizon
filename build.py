import math, urllib.request, urllib.parse, json, xml.etree.ElementTree as ET, pathlib, zipfile, subprocess, io
from PIL import Image
LAT,LON,N=-27.2828,-50.5844,128
R=6378137; ZOOM=14; ID="rc_terra_real"
root=pathlib.Path("out"); root.mkdir(exist_ok=True)
def get(url):
    req=urllib.request.Request(url,headers={"User-Agent":"RustCraft Terra regional prototype (128m educational map)"})
    with urllib.request.urlopen(req,timeout=60) as f: return f.read()
def geo(x,z):
    return LAT-math.degrees(z/R), LON+math.degrees(x/(R*math.cos(math.radians(LAT))))
def local(lat,lon):
    return math.radians(lon-LON)*R*math.cos(math.radians(LAT)), math.radians(LAT-lat)*R
cache={}
def pixel(x,y):
    tx,ty=x//256,y//256
    if (tx,ty) not in cache:
        im=Image.open(io.BytesIO(get(f"https://s3.amazonaws.com/elevation-tiles-prod/terrarium/{ZOOM}/{tx}/{ty}.png"))).convert("RGB")
        assert im.size==(256,256)
        cache[tx,ty]=im
    r,g,b=cache[tx,ty].getpixel((x%256,y%256))
    return r*256+g+b/256-32768
def elev(lat,lon):
    n=256*2**ZOOM
    u=(lon+180)/360*n-.5; v=(1-math.asinh(math.tan(math.radians(lat)))/math.pi)/2*n-.5
    x,y=math.floor(u),math.floor(v); a,b=u-x,v-y
    return round((pixel(x,y)*(1-a)+pixel(x+1,y)*a)*(1-b)+(pixel(x,y+1)*(1-a)+pixel(x+1,y+1)*a)*b)
heights=[elev(*geo(x-N/2+.5,z-N/2+.5)) for z in range(N) for x in range(N)]
low,high=min(heights),max(heights); assert high-low<250
offset=8-low
sw=geo(-N/2-100,N/2+100); ne=geo(N/2+100,-N/2-100)
bbox=f"{sw[1]},{sw[0]},{ne[1]},{ne[0]}"
xml=ET.fromstring(get("https://api.openstreetmap.org/api/0.6/map?bbox="+bbox))
nodes={n.attrib["id"]:local(float(n.attrib["lat"]),float(n.attrib["lon"])) for n in xml.findall("node")}
ways=[]
for w in xml.findall("way"):
    t={a.attrib["k"]:a.attrib["v"] for a in w.findall("tag")}
    p=[nodes.get(a.attrib["ref"]) for a in w.findall("nd")]
    if len(p)<2 or any(a is None for a in p): continue
    closed=p[0]==p[-1] and len(p)>=4
    if closed and ("water" in t or t.get("natural")=="water" or t.get("waterway")=="riverbank"): k,width,h=1,0,0
    elif t.get("waterway") in ["river","stream","canal","ditch"]: k,width,h=2,8 if t["waterway"]=="river" else 2,0
    elif "highway" in t and t["highway"] not in ["proposed","construction"] and t.get("tunnel")!="yes":
        k=4 if t.get("surface") in ["gravel","dirt","unpaved","ground"] or t["highway"] in ["track","path","footway"] else 3
        width=12 if t["highway"] in ["motorway","trunk"] else 8 if t["highway"] in ["primary","secondary"] else 6 if t["highway"] in ["residential","tertiary","unclassified"] else 3
        h=0
    elif closed and t.get("building","no")!="no":
        k,width=5,0
        try: h=round(float(t.get("height",str(float(t.get("building:levels","2"))*3)).rstrip("m")))
        except ValueError: h=5
        h=max(3,min(50,h))
    else: continue
    ways.append((k,width,h,p))
assert ways,"OSM retornou nenhuma via ou edificio; nao fabricar dados"
with open("geo.txt","w") as f:
    f.write(str(N)+"\n"+" ".join(str(h+offset) for h in heights)+"\n")
    for k,w,h,p in ways:
        f.write(f"{k} {w} {h} {len(p)} "+" ".join(f"{x:.4f} {z:.4f}" for x,z in p)+"\n")
subprocess.run(["rustc","--edition=2021","-O","generator.rs","-o","generator"],check=True)
subprocess.run(["./generator"],check=True)
manifest='id = "rc_terra_real"\nname = "Terra Real 1:1 - Curitibanos"\nversion = "0.1.0"\ndescription = "Regiao real de 128m, dados Mapzen e OpenStreetMap. Use as funcoes prepare e build."\napi = "0.2"\nside = "both"\ncapabilities = ["registries"]\ncredits = "OpenStreetMap contributors; Mapzen/AWS Terrain Tiles"\n'
stem={"type":"minecraft:overworld","generator":{"type":"minecraft:flat","settings":{"biome":"minecraft:plains","features":False,"lakes":False,"layers":[{"block":"minecraft:air","height":64},{"block":"minecraft:bedrock","height":1}],"structure_overrides":[]}}}
with zipfile.ZipFile(root/"terra_real.hmod","w",zipfile.ZIP_DEFLATED) as z:
    z.writestr("horizon-mod.toml",manifest)
    z.writestr(f"data/{ID}/dimension/terra.json",json.dumps(stem))
    path=f"data/{ID}/function/"
    z.writestr(path+"prepare.mcfunction",f"execute in {ID}:terra run tp @s 0 315 0\nexecute in {ID}:terra run forceload add -64 -64 63 63\n")
    for f in sorted(pathlib.Path("functions").glob("*.mcfunction")): z.write(f,path+f.name)
    z.writestr(path+"finish.mcfunction",f"execute in {ID}:terra run forceload remove -64 -64 63 63\nexecute in {ID}:terra run tp @s 0 {heights[N//2*N+N//2]+offset+20} 0\n")
with zipfile.ZipFile(root/"terra_real.hmod") as z: assert z.testzip() is None
(root/"LEIA-ME.txt").write_text(f"""RustCraft 26.3 - Terra Real regional 0.1
Importe terra_real.hmod em Mods locais. Abra mundo NOVO de teste em criativo, comandos habilitados.
Execute /function rc_terra_real:prepare e aguarde carregar chunks.
Execute /function rc_terra_real:build_0, build_1, build_2, build_3 (um comando por vez, substituindo o nome).
Depois /function rc_terra_real:finish.
Para voltar: /execute in minecraft:overworld run tp @s 0 100 0
Regiao de 128x128 m em Curitibanos, SC; centro {LAT},{LON}. Y=altitude+{offset}. Elevacoes reais {low} a {high} m. {len(ways)} vias/contornos consultados. Casas simplificadas; fora da regiao nao ha geografia real. Sem geracao dinamica.
Dados de elevacao: Mapzen/AWS Terrain Tiles https://registry.opendata.aws/terrain-tiles/
Dados OpenStreetMap contributors ODbL https://www.openstreetmap.org/copyright
Gerador Rust compilado no CI; importacao e execucao no jogo nao testadas.
""",encoding="utf-8")
print("PACK OK",low,high,len(ways),(root/"terra_real.hmod").stat().st_size)
