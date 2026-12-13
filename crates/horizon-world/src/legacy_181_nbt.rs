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
