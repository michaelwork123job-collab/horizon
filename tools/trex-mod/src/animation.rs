//! Original HTML rig with locomotion tied to world movement; planar two-link foot IK.
use crate::mesh::{VERTICES,FACES,SPRITES};
use mod_api::*;
const B:[[f32;3];19]=[[0.,0.,0.],[0.,0.66,-0.08],[0.,0.72,0.27],[0.,0.86,0.47],[0.,0.77,0.46],[0.,0.62,-0.30],[0.,0.608,-0.45],[0.,0.596,-0.60],[0.,0.584,-0.75],[-0.2,0.57,0.29],[0.2,0.57,0.29],[-0.25,0.66,-0.08],[-0.30,0.40,0.02],[-0.33,0.27,-0.15],[-0.36,0.09,-0.06],[0.25,0.66,-0.08],[0.30,0.40,0.02],[0.33,0.27,-0.15],[0.36,0.09,-0.06]];
const P:[usize;19]=[0,0,1,2,3,1,5,6,7,1,1,0,11,12,13,0,15,16,17];
const SCALE:f32=4.3;
type V=[f32;3];type M=[[f32;3];3];
const ID:M=[[1.,0.,0.],[0.,1.,0.],[0.,0.,1.]];
fn plus(a:V,b:V)->V{[a[0]+b[0],a[1]+b[1],a[2]+b[2]]}fn sub(a:V,b:V)->V{[a[0]-b[0],a[1]-b[1],a[2]-b[2]]}
fn mul(a:M,b:V)->V{[a[0][0]*b[0]+a[0][1]*b[1]+a[0][2]*b[2],a[1][0]*b[0]+a[1][1]*b[1]+a[1][2]*b[2],a[2][0]*b[0]+a[2][1]*b[1]+a[2][2]*b[2]]}
fn mm(a:M,b:M)->M{let mut o=[[0.;3];3];for i in 0..3{for j in 0..3{for k in 0..3{o[i][j]+=a[i][k]*b[k][j];}}}o}
fn rot(x:f32,y:f32)->M{let(s,c)=x.sin_cos();let(t,d)=y.sin_cos();[[d,0.,t],[s*t,c,-s*d],[-c*t,s,c*d]]}
fn smooth(x:f32)->f32{let x=x.clamp(0.,1.);x*x*(3.-2.*x)}
fn leg(phase:f32,amplitude:f32,hip_y:f32,run:bool)->(f32,f32,f32,f32){
 let phase=phase.rem_euclid(1.);let stance=if run{0.54}else{0.66};let stride=if run{0.16}else{0.10}*amplitude;let(z,lift)=if phase<stance{(stride*(1.-2.*phase/stance),0.)}else{let p=(phase-stance)/(1.-stance);(-stride+2.*stride*smooth(p),(std::f32::consts::PI*p).sin()*if run{0.13}else{0.08}*amplitude)};
 let l1=0.26f32.hypot(0.10);let l2=0.13f32.hypot(0.17);let dy=0.27+lift-hip_y;let dz=-0.15+z+0.08;let d=dy.hypot(dz).clamp(0.08,l1+l2-0.004);let dir=dz.atan2(-dy);let a=dir+((l1*l1+d*d-l2*l2)/(2.*l1*d)).clamp(-1.,1.).acos();let by=-l1*a.cos();let bz=l1*a.sin();let b=(dz-bz).atan2(-(dy-by));let h=0.10f32.atan2(0.26)-a;let k=(-0.17f32).atan2(0.13)-b-h;(h,k,-h-k,0.)
}
pub struct RexRenderer;
impl EntityRenderer for RexRenderer {
 fn submit(&self,e:&EntityRenderState,draw:&mut dyn BlockEntityDrawContext)->Result<(),String>{
 let Some(l)=e.living else{return Ok(())};let (mut mode,elapsed,ground)=crate::client_animation(e.id,e.age);let t=e.age/20.;let st=elapsed/20.;let a=l.walk_animation_speed.clamp(0.,1.);if mode==0&&a>0.06{mode=1;}let run=mode==2||mode==11;let phase=l.walk_animation_pos*0.6662/std::f32::consts::TAU;let gait=if a<0.03{0.}else{phase*std::f32::consts::TAU};let breath=(t*2.6).sin();let mut pitch=0.;let mut neck=0.;let mut head=0.;let mut turn=(t*0.8).sin()*0.13;let mut jaw=0.18+0.04*(t*2.).sin();let mut arm=0.;let mut tail=0.07;let mut sleep=0.;let mut lunge=0.;let mut down=0.;
 match mode{1=>{pitch=-0.03;},2|11=>{pitch=-0.18;neck=-0.1;jaw=0.35;},3=>{let rise=smooth((st-0.35)/0.45)*(1.-smooth((st-2.9)/0.6));neck=-0.35*(1.-smooth(st/0.45))+0.30*rise;head=0.20*rise;pitch=0.12*rise;jaw=0.8*rise;turn=(st*22.).sin()*0.05*rise;arm=(st*14.).sin()*0.3*rise;},4=>{let wind=smooth(st/0.6);let strike=smooth((st-0.60)/0.15);let recover=smooth((st-0.83)/0.32);jaw=(0.18+0.62*wind)*(1.-strike)+0.18*recover;neck=0.15*wind-0.40*strike*(1.-recover);pitch=-0.15*strike*(1.-recover);lunge=0.09*strike*(1.-recover);turn=0.;},5=>{pitch=-0.22;neck=-0.8;head=0.15+(t*13.).sin()*0.04;turn=(st*1.4).sin()*0.5;jaw=0.05;},6=>{pitch=-0.3;down=0.07;neck=-0.95;head=(st*3.).sin()*0.2;jaw=0.25+(st*11.).sin().max(0.)*0.4;},7=>{turn=-0.4;tail=if st<0.7{-0.2}else if st<1.4{0.35}else{0.05};neck=0.1;},8=>{sleep=smooth(st/1.2);down=0.25*sleep;neck=-0.45*sleep;jaw=0.04;tail=0.01;},9=>{pitch=0.12;neck=0.08;},10=>{pitch=-0.10*(1.-smooth(st/0.4));down=0.06*(1.-smooth(st/0.4));},_=>{}}
 let bob=if a>0.03&&ground {gait.sin().abs()*0.023*a}else{0.};let mut angles=[[0.,0.];19];let mut offsets=[[0.;3];19];offsets[1]=[0.,bob+breath*0.005-down,lunge];angles[1]=[-pitch,0.];angles[2]=[-neck-(gait*2.).sin()*0.04*a,turn*0.45];angles[3]=[-head+pitch*0.4,turn*0.45];angles[4]=[(jaw-0.35).min(0.35),0.];
 for i in 0..4{angles[5+i]=[if i==0{pitch*0.6}else{0.}-(t*2.6-i as f32*0.6).sin()*0.015+sleep*if i==0{0.08}else{-0.04},if mode==7{tail}else{(t*2.+gait*0.5-i as f32*0.8).sin()*tail*1.3}];}
 for i in 0..2{angles[9+i]=[-arm-(gait+i as f32*3.).sin()*0.25*a-breath*0.05-sleep*0.5,0.];let h=11+i*4;offsets[h]=[0.,bob*0.5-down,0.];let (x,k,n,f)=if sleep>0.01{(-0.6*sleep,1.2*sleep,-0.9*sleep,0.3*sleep)}else if !ground{(-0.20,0.45,-0.25,0.)}else if a>0.035{leg(phase+i as f32*0.5,a.max(0.35),0.66+bob*0.5-down,run)}else{(0.,0.,0.,0.)};angles[h]=[x,0.];angles[h+1]=[k,0.];angles[h+2]=[n,0.];angles[h+3]=[f,0.];}
 let mut rm=[ID;19];let mut tr=[[0.;3];19];for i in 1..19{let parent=P[i];rm[i]=mm(rm[parent],rot(angles[i][0],angles[i][1]));tr[i]=plus(tr[parent],mul(rm[parent],plus(sub(B[i],B[parent]),offsets[i])));}
 let mut posed=Vec::with_capacity(VERTICES.len());let mut min_y=f32::INFINITY;for &(p,b,c,w) in VERTICES{let p=[p[0] as f32/16000.,p[1] as f32/16000.,p[2] as f32/16000.];let b=b as usize;let c=c as usize;let f=w as f32/255.;let x=plus(tr[b],mul(rm[b],sub(p,B[b])));let y=plus(tr[c],mul(rm[c],sub(p,B[c])));let v=[x[0]*(1.-f)+y[0]*f,x[1]*(1.-f)+y[1]*f,x[2]*(1.-f)+y[2]*f];if p[1]<0.17{min_y=min_y.min(v[1]);}posed.push(v);}
 let ground_y=if ground&&min_y.is_finite(){-min_y}else{0.};draw.push();draw.rotate_about([0.,1.,0.],-l.body_rot,[0.;3]);draw.scale([SCALE*l.scale*l.age_scale;3]);if l.death_time>0.{draw.rotate_about([0.,0.,1.],(l.death_time/20.).min(1.)*90.,[0.;3]);}let tint=if l.has_red_overlay{0xff9090}else{0xffffff};
 for (i,&[a,b,c]) in FACES.iter().enumerate(){let j=i%4096;let u=(j%64*16+2) as f32/64.;let v=(j/64*16+2) as f32/64.;let map=|i:u16|{let mut p=posed[i as usize];p[1]+=ground_y;p};let aa=map(a);let bb=map(b);let cc=map(c);let _=draw.quad(SPRITES[i/4096],[aa,bb,cc,cc],[u,v,u+11./64.,v+11./64.],tint);}
 draw.pop();Ok(())
 }
}
