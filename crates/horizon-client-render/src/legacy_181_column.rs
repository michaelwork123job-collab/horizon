//! Read-only bridge from classic terrain storage to Horizon's resident chunk
//! format. A caller supplies registry mappings; missing states are errors,
//! not silently replaced with air. No modern chunk is ever written to a
//! classic save. This bridge is for renderer integration, not gameplay parity.
use crate::chunk::{Chunk,ColumnLayout,Light,Section,BIOME_STRATEGY};
use horizon_core::paletted::PalettedContainer;
use horizon_world::legacy_181::LegacyState;
use horizon_world::legacy_181_nbt::LegacyColumn;

pub fn render_column(
    source:&LegacyColumn,
    mut block:impl FnMut(LegacyState)->Option<u32>,
    mut biome:impl FnMut(u8)->Option<u16>,
    has_sky:bool,
)->Result<Chunk,String>{
    // A classic column has exactly 16 sections. The existing renderer may
    // reserve a wider range, but this adapter does not generate modern blocks.
    let layout=ColumnLayout::new(0,256)?;
    let air=block(LegacyState::default()).ok_or("Missing air mapping")?;
    if air!=0{return Err("Renderer requires air at state zero".into());}
    let mut mapped_biomes=[0u32;256];
    let mut biome_cache=[None;256];
    for (i,&id) in source.biomes.iter().enumerate(){
        let mapped=if let Some(v)=biome_cache[id as usize]{v}else{
            let v=biome(id).ok_or_else(||format!("Unmapped classic biome {id}"))?;
            biome_cache[id as usize]=Some(v);v
        };
        mapped_biomes[i]=u32::from(mapped);
    }
    let mut cache=std::collections::HashMap::new();
    cache.insert(0u16,air);
    let mut sections=Vec::with_capacity(16);
    // Missing sections inherit skylight from the column's stored height map,
    // not a constant full-bright value below terrain.
    for sy in 0..16 {
        let mut states=[air;4096];
        let mut light=[0u8;4096];
        let mut biomes=[0u32;64];
        for qy in 0..4{for qz in 0..4{for qx in 0..4{
            biomes[(qy<<4)|(qz<<2)|qx]=mapped_biomes[(qz*4+2)*16+qx*4+2];
        }}}
        for y in 0..16{for z in 0..16{for x in 0..16{
            let i=(y<<8)|(z<<4)|x;
            let sky_default=if has_sky && (sy*16+y) as i32>=source.heightmap[z*16+x]{15}else{0};
            if let Some(s)=source.section(sy){
                let old=s.get(x,y,z).map_err(|e|e.to_string())?;
                let id=if let Some(&v)=cache.get(&old.packed()){v}else{
                    let v=block(old).ok_or_else(||format!("Unmapped classic block {}:{}",old.id(),old.metadata()))?;
                    cache.insert(old.packed(),v);v
                };
                states[i]=id;
                let sky=if has_sky{s.sky_light(x,y,z).map_err(|e|e.to_string())?.unwrap_or(sky_default)}else{0};
                let bl=s.block_light(x,y,z).map_err(|e|e.to_string())?;
                light[i]=(sky<<4)|bl;
            }else{light[i]=sky_default<<4;}
        }}}
        sections.push(Section{
            blocks:Section::from_blocks(&states),
            biomes:PalettedContainer::from_values(BIOME_STRATEGY,&biomes),
            light:Light::from_slice(&light),
        });
    }
    // Remain marked unlit until runtime light admission. This is a snapshot
    // for meshing; do not imply all simulation state has been reconstructed.
    Ok(Chunk::from_sections(source.x,source.z,layout,&mut sections))
}

/// Initial exact-name mapping for blocks used by the classic flat generator.
/// No guessed mapping for metadata variants, and no claim of full registry parity.
pub fn flat_state_name(state:LegacyState)->Option<&'static str>{
    match (state.id(),state.metadata()){
        (0,0)=>Some("minecraft:air"),(1,0)=>Some("minecraft:stone"),
        (2,0)=>Some("minecraft:grass_block"),(3,0)=>Some("minecraft:dirt"),
        (7,0)=>Some("minecraft:bedrock"),_=>None
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn converts_classic_column_to_resident_chunk(){
        let source=LegacyColumn::superflat(-4,7).unwrap();
        let chunk=render_column(&source,|s|Some(u32::from(s.id())),|b|Some(u16::from(b)),true).unwrap();
        assert_eq!((chunk.x,chunk.z),(-4,7));
        assert_eq!(chunk.sections.len(),16);
        assert_eq!(chunk.get(0,0,0),7);assert_eq!(chunk.get(15,3,15),2);
        assert_eq!(chunk.get(0,255,0),0);
        assert_eq!(chunk.sections[0].light(0),0);
        assert_eq!(chunk.sections[0].light(4<<8),0xf0);
        assert_eq!(chunk.sections[0].biomes.get(0),1);
    }
    #[test]fn fails_for_unknown_block_or_biome(){
        let source=LegacyColumn::superflat(0,0).unwrap();
        assert!(render_column(&source,|s|(s.id()==0).then_some(0),|_|Some(1),true).is_err());
        assert!(render_column(&source,|s|Some(u32::from(s.id())),|_|None,true).is_err());
        assert!(flat_state_name(LegacyState::new(1,1).unwrap()).is_none());
    }
}
