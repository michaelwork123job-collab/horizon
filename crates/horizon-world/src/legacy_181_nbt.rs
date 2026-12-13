//! Bridge between classic Anvil section arrays and Horizon's NBT implementation.
//! No conversion to the modern chunk schema; preserves unrelated tags.
use crate::legacy_181::{AnvilArrays,Section};
use horizon_core::nbt::{Tag,JavaString};

fn bytes(tag:&Tag,name:&str)->Result<Vec<u8>,String>{
    match tag.get(name){Some(Tag::ByteArray(v))=>Ok(v.clone()),_=>Err(format!("Invalid or missing {name}"))}
}
fn optional_bytes(tag:&Tag,name:&str)->Result<Option<Vec<u8>>,String>{
    if tag.get(name).is_none(){Ok(None)}else{bytes(tag,name).map(Some)}
}
pub fn read_section(tag:&Tag)->Result<Section,String>{
    let y=match tag.get("Y"){Some(Tag::Byte(y)) if *y>=0=>*y as u8,_=>return Err("Invalid Y".into())};
    Section::decode(&AnvilArrays{y,blocks:bytes(tag,"Blocks")?,data:bytes(tag,"Data")?,add:optional_bytes(tag,"Add")?,block_light:bytes(tag,"BlockLight")?,sky_light:optional_bytes(tag,"SkyLight")?}).map_err(|e|e.to_string())
}
pub fn write_section(section:&Section, original:Option<&Tag>)->Result<Tag,String>{
    let mut tag=match original{Some(Tag::Compound(c))=>c.clone(),None=>Default::default(),_=>return Err("Expected compound".into())};
    let a=section.encode();
    tag.insert(JavaString::from("Y"),Tag::Byte(a.y as i8));
    for (name,data) in [("Blocks",Some(a.blocks)),("Data",Some(a.data)),("Add",a.add),("BlockLight",Some(a.block_light)),("SkyLight",a.sky_light)]{
        let key=JavaString::from(name);
        if let Some(bytes)=data{tag.insert(key,Tag::ByteArray(bytes));}else{tag.remove(&key);}
    }
    Ok(Tag::Compound(tag))
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn roundtrip(){
        let s=crate::legacy_181::superflat_section(0).unwrap();
        let original=Tag::compound([("Custom",Tag::Int(42))]);
        let t=write_section(&s,Some(&original)).unwrap();
        assert_eq!(read_section(&t).unwrap(),s);
        assert_eq!(t.get("Custom"),Some(&Tag::Int(42)));
        assert!(t.get("Add").is_none());
    }
}


/// Full legacy column container. Keep the original root and section tags so
/// entities, tile entities, scheduled ticks and unknown metadata survive edits.
/// This codec is not a simulation: callers must update light, heightmaps and
/// population flags before writing changed gameplay state to disk.
pub struct LegacyColumn {
    root: Tag,
    pub x: i32,
    pub z: i32,
    pub biomes: [u8;256],
    pub heightmap: [i32;256],
    sections: [Option<Section>;16],
}
impl LegacyColumn {
    pub fn read(root:&Tag)->Result<Self,String>{
        if root.get("DataVersion").is_some(){return Err("Not an unversioned 1.8.1 chunk".into());}
        let level=root.get("Level").ok_or("Missing Level compound")?;
        let coord=|name:&str| match level.get(name){Some(Tag::Int(n))=>Ok(*n),_=>Err(format!("Invalid {name}"))};
        let x=coord("xPos")?;let z=coord("zPos")?;
        let biomes=bytes(level,"Biomes")?.try_into().map_err(|_|"Biomes must contain 256 bytes")?;
        let heightmap=match level.get("HeightMap"){Some(Tag::IntArray(v))=>v.as_slice().try_into().map_err(|_|"HeightMap must contain 256 ints")?,_=>return Err("Missing HeightMap".into())};
        let mut sections:[Option<Section>;16]=std::array::from_fn(|_|None);
        let list=match level.get("Sections"){Some(Tag::List(v))=>v,_=>return Err("Invalid Sections list".into())};
        for tag in list{
            let section=read_section(tag)?;
            let y=section.encode().y as usize;
            if sections[y].replace(section).is_some(){return Err(format!("Duplicate section {y}"));}
        }
        Ok(Self{root:root.clone(),x,z,biomes,heightmap,sections})
    }
    pub fn section(&self,y:usize)->Option<&Section>{self.sections.get(y).and_then(Option::as_ref)}
    pub fn section_mut(&mut self,y:usize)->Option<&mut Section>{self.sections.get_mut(y).and_then(Option::as_mut)}
    pub fn set_section(&mut self,section:Section){let y=section.encode().y as usize;self.sections[y]=Some(section);}
    pub fn state(&self,x:usize,y:usize,z:usize)->Result<crate::legacy_181::LegacyState,String>{
        if x>=16||z>=16||y>=256{return Err("Position outside legacy column".into());}
        match self.section(y>>4){Some(s)=>s.get(x,y&15,z).map_err(|e|e.to_string()),None=>Ok(Default::default())}
    }
    pub fn write(&self)->Result<Tag,String>{
        let mut root=self.root.clone();
        let level=root.get_mut("Level").ok_or("Missing Level compound")?;
        let Tag::Compound(level)=level else{return Err("Invalid Level compound".into())};
        let old=match level.get(&JavaString::from("Sections")){Some(Tag::List(v))=>v,_=>return Err("Invalid Sections".into())};
        let mut tags=Vec::new();
        for(y,section)in self.sections.iter().enumerate(){
            if let Some(section)=section{
                let original=old.iter().find(|t|t.get("Y")==Some(&Tag::Byte(y as i8)));
                tags.push(write_section(section,original)?);
            }
        }
        for(k,v)in [("xPos",Tag::Int(self.x)),("zPos",Tag::Int(self.z)),("Biomes",Tag::ByteArray(self.biomes.to_vec())),("HeightMap",Tag::IntArray(self.heightmap.to_vec())),("Sections",Tag::List(tags))]{level.insert(JavaString::from(k),v);}
        Ok(root)
    }
    /// Default flat terrain only. Structure population and lighting updates
    /// must complete in the real simulation before this becomes a saved world.
    pub fn superflat(x:i32,z:i32)->Result<Self,String>{
        let section=crate::legacy_181::superflat_section(0).map_err(|e|e.to_string())?;
        let root=Tag::compound([("Level",Tag::compound([
            ("xPos",Tag::Int(x)),("zPos",Tag::Int(z)),
            ("Biomes",Tag::ByteArray(vec![1;256])),("HeightMap",Tag::IntArray(vec![4;256])),
            ("Sections",Tag::List(vec![write_section(&section,None)?])),
            ("TerrainPopulated",Tag::Byte(0)),("LightPopulated",Tag::Byte(0)),
            ("Entities",Tag::List(vec![])),("TileEntities",Tag::List(vec![])),
            ("TileTicks",Tag::List(vec![])),("LastUpdate",Tag::Long(0)),("InhabitedTime",Tag::Long(0)),
        ]))]);
        Self::read(&root)
    }
}
#[cfg(test)]
mod column_tests{
    use super::*;
    use crate::legacy_181::LegacyState;
    #[test]fn flat_column_and_edit(){
        let mut c=LegacyColumn::superflat(-3,2).unwrap();
        assert_eq!((c.x,c.z),(-3,2));assert_eq!(c.state(15,3,15).unwrap().id(),2);
        assert_eq!(c.state(0,255,0).unwrap().id(),0);
        c.section_mut(0).unwrap().set(2,1,3,LegacyState::new(35,14).unwrap()).unwrap();
        let root=c.write().unwrap();assert!(root.get("DataVersion").is_none());
        let copy=LegacyColumn::read(&root).unwrap();assert_eq!(copy.state(2,1,3).unwrap().packed(),35*16+14);
    }
    #[test]fn reject_bad_chunk_and_preserve_unknown(){
        let c=LegacyColumn::superflat(0,0).unwrap();let mut root=c.write().unwrap();
        let Tag::Compound(level)=root.get_mut("Level").unwrap() else {panic!()};
        level.insert(JavaString::from("Foreign"),Tag::Long(1337));
        let c=LegacyColumn::read(&root).unwrap();assert_eq!(c.write().unwrap().get("Level").unwrap().get("Foreign"),Some(&Tag::Long(1337)));
        let Tag::Compound(level)=root.get_mut("Level").unwrap() else {panic!()};
        let Tag::List(list)=level.get_mut(&JavaString::from("Sections")).unwrap() else {panic!()};
        list.push(list[0].clone());assert!(LegacyColumn::read(&root).is_err());
    }
}


/// Read an existing classic .mca region through Horizon's bounded decompressor.
/// Read-only: the original world is never upgraded, rewritten or populated.
pub fn read_region_column(
    region:&mut crate::region::RegionFile,
    pos:horizon_core::position::ChunkPos,
)->Result<Option<LegacyColumn>,String>{
    use crate::compression::Compression;
    use horizon_core::nbt::Limits;
    if region.is_external(pos).map_err(|e|e.to_string())? {
        return Err("External .mcc chunks are not a 1.8.1 feature".into());
    }
    let Some(record)=region.read(pos).map_err(|e|e.to_string())? else{return Ok(None)};
    if !matches!(record.compression,Compression::Gzip|Compression::Zlib){
        return Err("Unsupported 1.8.1 region compression".into());
    }
    let named=record.nbt(Limits::saved()).map_err(|e|e.to_string())?;
    let column=LegacyColumn::read(&named.tag)?;
    if (column.x,column.z)!=(pos.x,pos.z){return Err("Chunk position does not match region slot".into());}
    Ok(Some(column))
}

#[cfg(test)]
mod region_tests{
    use super::*;
    use crate::{compression::Compression,region::{ChunkRecord,RegionFile,RegionWriter}};
    use horizon_core::{nbt::{NamedTag,Limits},position::ChunkPos};
    #[test]fn classic_region_roundtrip(){
        struct Temp(std::path::PathBuf);
        impl Drop for Temp {fn drop(&mut self){let _=std::fs::remove_dir_all(&self.0);}}
        let dir=Temp(std::env::temp_dir().join(format!("rustcraft-legacy-region-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos())));
        std::fs::create_dir(&dir.0).unwrap();
        let path=dir.0.join("r.-1.0.mca");
        let pos=ChunkPos::new(-1,2);
        let column=LegacyColumn::superflat(pos.x,pos.z).unwrap();
        let named=NamedTag{name:JavaString::default(),tag:column.write().unwrap()};
        let record=ChunkRecord::from_nbt(&named,Compression::Zlib,1,Limits::saved()).unwrap();
        let mut writer=RegionWriter::create(&path).unwrap();
        writer.write(pos,&record).unwrap();writer.finish().unwrap();
        let before=std::fs::read(&path).unwrap();
        let mut reader=RegionFile::open(&path).unwrap();
        let got=read_region_column(&mut reader,pos).unwrap().unwrap();
        assert_eq!(got.state(15,3,15).unwrap().id(),2);
        assert_eq!(std::fs::read(&path).unwrap(),before);
    }
}
