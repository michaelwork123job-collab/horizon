//! Lossless Minecraft 1.8.x section storage. This is a legacy port component,
//! not a replacement for the modern world simulation. No modern palette or
//! DataVersion is written to a legacy save.
use std::fmt;

pub const VERSION: &str = "1.8.1";
pub const PROTOCOL: i32 = 47;
pub const RESOURCE_PACK_FORMAT: u32 = 1;
pub const WORLD_HEIGHT: usize = 256;
pub const SECTION_EDGE: usize = 16;
pub const BLOCKS_PER_SECTION: usize = 4096;
pub const NIBBLE_BYTES: usize = 2048;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Hash)]
pub struct LegacyState(u16);

impl LegacyState {
    pub fn new(id: u16, metadata: u8) -> Result<Self, Error> {
        if id > 4095 || metadata > 15 { return Err(Error::StateRange); }
        Ok(Self((id << 4) | u16::from(metadata)))
    }
    pub fn id(self) -> u16 { self.0 >> 4 }
    pub fn metadata(self) -> u8 { (self.0 & 15) as u8 }
    pub fn packed(self) -> u16 { self.0 }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error { StateRange, SectionY, Position, Length(&'static str, usize, usize), NoSkyLight }
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{self:?}") }
}
impl std::error::Error for Error {}

fn length(name: &'static str, data: &[u8], expected: usize) -> Result<(), Error> {
    if data.len() != expected { Err(Error::Length(name,data.len(),expected)) } else { Ok(()) }
}
fn nibble(data: &[u8], i: usize) -> u8 {
    (data[i >> 1] >> ((i & 1) * 4)) & 15
}
fn set_nibble(data: &mut [u8], i: usize, v: u8) {
    let shift = (i & 1) * 4;
    data[i >> 1] = (data[i >> 1] & !(15 << shift)) | ((v & 15) << shift);
}
pub fn index(x: usize, y: usize, z: usize) -> Result<usize, Error> {
    if x >= 16 || y >= 16 || z >= 16 { Err(Error::Position) }
    else { Ok((y << 8) | (z << 4) | x) }
}

/// Raw Anvil section arrays. Add is optional; SkyLight is optional for
/// dimensions without a sky. The NBT container and region IO remain separate.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AnvilArrays {
    pub y: u8,
    pub blocks: Vec<u8>,
    pub data: Vec<u8>,
    pub add: Option<Vec<u8>>,
    pub block_light: Vec<u8>,
    pub sky_light: Option<Vec<u8>>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Section {
    y: u8,
    states: Box<[LegacyState; BLOCKS_PER_SECTION]>,
    block_light: Box<[u8; NIBBLE_BYTES]>,
    sky_light: Option<Box<[u8; NIBBLE_BYTES]>>,
}
impl Section {
    pub fn empty(y: u8, sky: bool) -> Result<Self, Error> {
        if y >= 16 { return Err(Error::SectionY); }
        Ok(Self {
            y, states: Box::new([LegacyState::default(); BLOCKS_PER_SECTION]),
            block_light: Box::new([0; NIBBLE_BYTES]),
            sky_light: if sky { Some(Box::new([255; NIBBLE_BYTES])) } else { None },
        })
    }
    pub fn decode(raw: &AnvilArrays) -> Result<Self, Error> {
        length("Blocks",&raw.blocks,BLOCKS_PER_SECTION)?;
        length("Data",&raw.data,NIBBLE_BYTES)?;
        length("BlockLight",&raw.block_light,NIBBLE_BYTES)?;
        if let Some(a)=&raw.add { length("Add",a,NIBBLE_BYTES)?; }
        if let Some(s)=&raw.sky_light { length("SkyLight",s,NIBBLE_BYTES)?; }
        let mut section=Self::empty(raw.y,raw.sky_light.is_some())?;
        section.block_light.copy_from_slice(&raw.block_light);
        if let (Some(dst),Some(src))=(&mut section.sky_light,&raw.sky_light) {
            dst.copy_from_slice(src);
        }
        for i in 0..BLOCKS_PER_SECTION {
            let high=raw.add.as_ref().map_or(0, |a| nibble(a,i));
            let id=u16::from(raw.blocks[i]) | (u16::from(high)<<8);
            section.states[i]=LegacyState::new(id,nibble(&raw.data,i))?;
        }
        Ok(section)
    }
    pub fn encode(&self) -> AnvilArrays {
        let mut blocks=vec![0;BLOCKS_PER_SECTION];
        let mut data=vec![0;NIBBLE_BYTES];
        let mut add=None;
        for (i,state) in self.states.iter().copied().enumerate() {
            blocks[i]=state.id() as u8;
            set_nibble(&mut data,i,state.metadata());
            if state.id() > 255 {
                let high=add.get_or_insert_with(||vec![0;NIBBLE_BYTES]);
                set_nibble(high,i,(state.id()>>8) as u8);
            }
        }
        AnvilArrays {y:self.y,blocks,data,add,block_light:self.block_light.to_vec(),
            sky_light:self.sky_light.as_ref().map(|s|s.to_vec())}
    }
    pub fn get(&self,x:usize,y:usize,z:usize)->Result<LegacyState,Error>{
        Ok(self.states[index(x,y,z)?])
    }
    pub fn set(&mut self,x:usize,y:usize,z:usize,state:LegacyState)->Result<(),Error>{
        self.states[index(x,y,z)?]=state;Ok(())
    }
    pub fn block_light(&self,x:usize,y:usize,z:usize)->Result<u8,Error>{
        Ok(nibble(&self.block_light[..],index(x,y,z)?))
    }
    pub fn set_block_light(&mut self,x:usize,y:usize,z:usize,value:u8)->Result<(),Error>{
        if value>15{return Err(Error::StateRange)}
        set_nibble(&mut self.block_light[..],index(x,y,z)?,value);Ok(())
    }
    pub fn sky_light(&self,x:usize,y:usize,z:usize)->Result<Option<u8>,Error>{
        let i=index(x,y,z)?;Ok(self.sky_light.as_ref().map(|s|nibble(&s[..],i)))
    }
    pub fn set_sky_light(&mut self,x:usize,y:usize,z:usize,value:u8)->Result<(),Error>{
        if value>15{return Err(Error::StateRange)}
        let i=index(x,y,z)?;
        set_nibble(&mut self.sky_light.as_mut().ok_or(Error::NoSkyLight)?[..],i,value);Ok(())
    }
}
/// Negative world coordinates must use floor division, not truncation.
pub fn chunk_and_local(x:i32,z:i32)->((i32,i32),(usize,usize)){
    ((x.div_euclid(16),z.div_euclid(16)),(x.rem_euclid(16) as usize,z.rem_euclid(16) as usize))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn index_order(){assert_eq!(index(1,2,3),Ok(0x231));assert_eq!(index(15,15,15),Ok(4095));assert_eq!(index(16,0,0),Err(Error::Position));}
    #[test] fn nibbles_and_add(){
        let mut s=Section::empty(15,true).unwrap();
        s.set(0,0,0,LegacyState::new(0xabc,3).unwrap()).unwrap();
        s.set(1,0,0,LegacyState::new(0x123,12).unwrap()).unwrap();
        s.set_block_light(0,0,0,4).unwrap();s.set_block_light(1,0,0,13).unwrap();
        s.set_sky_light(0,0,0,7).unwrap();
        let a=s.encode();assert_eq!(a.blocks[..2],[0xbc,0x23]);assert_eq!(a.data[0],0xc3);
        assert_eq!(a.add.as_ref().unwrap()[0],0x1a);assert_eq!(a.block_light[0],0xd4);
        assert_eq!(a.sky_light.as_ref().unwrap()[0],0xf7);assert_eq!(Section::decode(&a).unwrap(),s);
    }
    #[test] fn full_roundtrip(){
        let mut s=Section::empty(0,false).unwrap();
        for y in 0..16{for z in 0..16{for x in 0..16{
            let i=index(x,y,z).unwrap();s.set(x,y,z,LegacyState::new(i as u16,(i%16)as u8).unwrap()).unwrap();
            s.set_block_light(x,y,z,(15-i%16)as u8).unwrap();
        }}}
        assert_eq!(Section::decode(&s.encode()).unwrap(),s);
        assert_eq!(s.sky_light(0,0,0),Ok(None));
    }
    #[test] fn rejects_bad_storage(){
        let mut a=Section::empty(0,true).unwrap().encode();a.data.pop();
        assert_eq!(Section::decode(&a),Err(Error::Length("Data",2047,2048)));
        assert_eq!(Section::empty(16,false),Err(Error::SectionY));
        assert_eq!(LegacyState::new(4096,0),Err(Error::StateRange));
        assert_eq!(LegacyState::new(1,16),Err(Error::StateRange));
    }
    #[test] fn vanilla_no_add(){let s=Section::empty(0,true).unwrap();assert!(s.encode().add.is_none());assert_eq!(s.sky_light(15,15,15),Ok(Some(15)));}
    #[test] fn negative_coords(){assert_eq!(chunk_and_local(-1,-17),((-1,-2),(15,15)));assert_eq!(chunk_and_local(16,0),((1,0),(0,0)));}
}

/// Classic default Superflat preset: bedrock, two dirt layers, grass.
/// This is deliberately not the normal 1.8.1 Overworld noise generator.
pub fn superflat_section(y: u8) -> Result<Section, Error> {
    let mut s=Section::empty(y,true)?;
    if y==0 {
        for z in 0..16 { for x in 0..16 {
            for (local_y,id) in [(0,7),(1,3),(2,3),(3,2)] {
                s.set(x,local_y,z,LegacyState::new(id,0)?)?;
                s.set_sky_light(x,local_y,z,0)?;
            }
        }}
    }
    Ok(s)
}

/// Classic armor uses 4% reduction per armor point, without toughness.
/// Damage bypassing armor must be routed separately by the caller.
pub fn armor_damage(damage:f32, points:u8)->f32 {
    damage.max(0.0)*f32::from(25-points.min(20))/25.0
}

/// The legacy sword-blocking formula, applied only to blockable damage.
pub fn sword_block_damage(damage:f32)->f32 {
    if damage>0.0 {(1.0+damage)*0.5} else {0.0}
}
/// 1.8 sword attack attribute, including the player's base attack damage.
/// The caller applies critical hits, enchantments and invulnerability ticks.
pub fn sword_damage(item:u16)->Option<f32>{
    match item {268|283=>Some(5.0),272=>Some(6.0),267=>Some(7.0),276=>Some(8.0),_=>None}
}

#[derive(Clone,Copy,Debug,PartialEq)]
pub struct CubeFace {
    pub corners:[[f32;3];4],
    pub state:LegacyState,
    pub direction:u8,
    pub sky:u8,
    pub block:u8,
}
/// Face directions: down, up, north, south, west, east.
/// The caller supplies actual registry facts and neighboring sections.
/// Only full cubes belong here; liquids, plants, stairs and other models
/// must be handled by the model mesher, never rendered as substitute cubes.
pub fn mesh_cubes(
    section:&Section,
    is_cube:impl Fn(LegacyState)->bool,
    occludes:impl Fn(LegacyState)->bool,
    outside:impl Fn(i32,i32,i32)->LegacyState,
    out:&mut Vec<CubeFace>,
){
    const DELTA:[[i32;3];6]=[[0,-1,0],[0,1,0],[0,0,-1],[0,0,1],[-1,0,0],[1,0,0]];
    const CORNERS:[[[f32;3];4];6]=[
        [[0.,0.,0.],[1.,0.,0.],[1.,0.,1.],[0.,0.,1.]],
        [[0.,1.,0.],[0.,1.,1.],[1.,1.,1.],[1.,1.,0.]],
        [[0.,0.,0.],[0.,1.,0.],[1.,1.,0.],[1.,0.,0.]],
        [[0.,0.,1.],[1.,0.,1.],[1.,1.,1.],[0.,1.,1.]],
        [[0.,0.,0.],[0.,0.,1.],[0.,1.,1.],[0.,1.,0.]],
        [[1.,0.,0.],[1.,1.,0.],[1.,1.,1.],[1.,0.,1.]],
    ];
    out.clear();
    for y in 0..16usize { for z in 0..16usize { for x in 0..16usize {
        let state=section.get(x,y,z).unwrap();
        if !is_cube(state){continue}
        for (d,[dx,dy,dz]) in DELTA.into_iter().enumerate(){
            let (nx,ny,nz)=(x as i32+dx,y as i32+dy,z as i32+dz);
            let inside=(0..16).contains(&nx)&&(0..16).contains(&ny)&&(0..16).contains(&nz);
            let neighbor=if inside {section.get(nx as usize,ny as usize,nz as usize).unwrap()} else {outside(nx,ny,nz)};
            if occludes(neighbor){continue}
            // Read the light of the exposed adjacent cell where available.
            let (sky,block)=if inside {
                (section.sky_light(nx as usize,ny as usize,nz as usize).unwrap().unwrap_or(0),
                 section.block_light(nx as usize,ny as usize,nz as usize).unwrap())
            } else {(section.sky_light(x,y,z).unwrap().unwrap_or(0),section.block_light(x,y,z).unwrap())};
            let mut corners=CORNERS[d];
            for p in &mut corners {p[0]+=x as f32;p[1]+=y as f32;p[2]+=z as f32;}
            out.push(CubeFace{corners,state,direction:d as u8,sky,block});
        }
    }}}
}
#[cfg(test)]
mod gameplay_tests{
    use super::*;
    #[test]fn default_flat_layers(){
        let s=superflat_section(0).unwrap();
        assert_eq!((0..6).map(|y|s.get(15,y,0).unwrap().id()).collect::<Vec<_>>(),[7,3,3,2,0,0]);
        assert_eq!(s.sky_light(0,4,0),Ok(Some(15)));
        assert_eq!(superflat_section(1).unwrap().get(0,0,0).unwrap().id(),0);
    }
    #[test]fn combat(){
        assert_eq!(sword_damage(276),Some(8.));assert_eq!(sword_damage(267),Some(7.));
        assert!((armor_damage(10.,20)-2.).abs()<1e-6);
        assert_eq!(sword_block_damage(7.),4.);assert_eq!(armor_damage(10.,0),10.);
    }
    #[test]fn culls_internal_and_neighbor_faces(){
        let mut s=Section::empty(0,true).unwrap();let stone=LegacyState::new(1,0).unwrap();
        let mut f=Vec::new();let solid=|b:LegacyState|b.id()==1;
        s.set(0,1,1,stone).unwrap();s.set(1,1,1,stone).unwrap();
        mesh_cubes(&s,solid,solid,|_,_,_|LegacyState::default(),&mut f);assert_eq!(f.len(),10);
        mesh_cubes(&s,solid,solid,|x,_,_|if x<0{stone}else{LegacyState::default()},&mut f);assert_eq!(f.len(),9);
    }
    #[test]fn face_winding_is_outward(){
        let mut s=Section::empty(0,true).unwrap();s.set(5,5,5,LegacyState::new(1,0).unwrap()).unwrap();
        let mut f=vec![];mesh_cubes(&s,|b|b.id()==1,|b|b.id()==1,|_,_,_|LegacyState::default(),&mut f);
        let normals=[[0.,-1.,0.],[0.,1.,0.],[0.,0.,-1.],[0.,0.,1.],[-1.,0.,0.],[1.,0.,0.]];
        for face in f {let [a,b,c,_]=face.corners;let u=[b[0]-a[0],b[1]-a[1],b[2]-a[2]];let v=[c[0]-a[0],c[1]-a[1],c[2]-a[2]];
            assert_eq!([u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]],normals[face.direction as usize]);}
    }
}
