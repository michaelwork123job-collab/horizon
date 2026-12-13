//! Adapter for classic full-cube geometry to the existing GPU vertex layout.
//! The atlas and model registry are supplied by the caller; no invented textures.
use crate::mesher::TerrainVertex;
use horizon_world::legacy_181::{CubeFace,LegacyState};

/// Append four vertices and six indices per accepted face, retaining the
/// section-relative coordinates used by Horizon's terrain renderer.
/// A missing atlas entry is an error, not an invisible block.
pub fn append_faces(
    faces:&[CubeFace],
    mut material:impl FnMut(LegacyState,u8)->Option<(u16,u32)>,
    vertices:&mut Vec<TerrainVertex>,
    indices:&mut Vec<u32>,
)->Result<(),String>{
    let start_v=vertices.len();
    let start_i=indices.len();
    let result=(||{
        let uv=[[0.,1.],[1.,1.],[1.,0.],[0.,0.]];
        for face in faces{
            let (layer,color)=material(face.state,face.direction).ok_or_else(||format!("Missing atlas material for {}:{}",face.state.id(),face.state.metadata()))?;
            let base=u32::try_from(vertices.len()).map_err(|_|"Vertex index overflow")?;
            if base>u32::MAX-3{return Err("Vertex index overflow".into())}
            let light=u16::from(face.sky)*16|(u16::from(face.block)*16)<<8;
            for (p,uv) in face.corners.into_iter().zip(uv){
                vertices.push(TerrainVertex::new(p,uv,layer,color,light));
            }
            indices.extend_from_slice(&[base,base+1,base+2,base,base+2,base+3]);
        }
        Ok(())
    })();
    if result.is_err(){vertices.truncate(start_v);indices.truncate(start_i);}
    result
}
#[cfg(test)]
mod tests {
    use super::*;
    use horizon_world::legacy_181::{Section,mesh_cubes};
    #[test]fn cube_to_terrain_vertices(){
        let mut section=Section::empty(0,true).unwrap();
        section.set(1,1,1,LegacyState::new(1,0).unwrap()).unwrap();
        let mut faces=vec![];mesh_cubes(&section,|s|s.id()==1,|s|s.id()==1,|_,_,_|LegacyState::default(),&mut faces);
        let(mut v,mut i)=(vec![],vec![]);
        append_faces(&faces,|_,_|Some((7,0xffffffff)),&mut v,&mut i).unwrap();
        assert_eq!((v.len(),i.len()),(24,36));
        assert_eq!(v[0].layer,7);assert_eq!(v[0].light,240);
        assert!(append_faces(&faces,|_,_|None,&mut v,&mut i).is_err());
        assert_eq!((v.len(),i.len()),(24,36));
    }
}
