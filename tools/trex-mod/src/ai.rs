// All times in authoritative server ticks (20 Hz).
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(i32)]
pub enum Mode { Idle=0, Walk=1, Run=2, Roar=3, Bite=4, Sniff=5, Eat=6, Tail=7, Sleep=8, Jump=9, Land=10, Flee=11 }
#[derive(Debug)]
pub struct Brain {
 pub home:[f64;3], pub mode:Mode, pub since:u64, pub hunger:f32, pub energy:f32,
 pub next_path:u64, pub next_bite:u64, pub target:Option<u32>, pub last_pos:[f64;3],
 pub stuck:u8, pub was_grounded:bool, pub on_ground:bool, pub fed_until:u64,
 pub warned_until:u64, pub last_roar:u64, pub patrol:[f64;3], pub seed:u64,
}
impl Brain {
 pub fn new(home:[f64;3],tick:u64,id:u32)->Self {Self{home,mode:Mode::Idle,since:tick,hunger:0.66,energy:1.,next_path:0,next_bite:0,target:None,last_pos:home,stuck:0,was_grounded:true,on_ground:true,fed_until:0,warned_until:0,last_roar:0,patrol:home,seed:((id as u64)<<32)^tick^0x6a09e667f3bcc909}}
 pub fn set(&mut self,mode:Mode,tick:u64){if self.mode!=mode {self.mode=mode;self.since=tick;}}
 pub fn rand(&mut self)->f64{self.seed^=self.seed<<13;self.seed^=self.seed>>7;self.seed^=self.seed<<17;(self.seed>>11) as f64 / ((1u64<<53) as f64)}
 pub fn metabolism(&mut self, dt:u64){let t=dt as f32;self.hunger=(self.hunger+t*0.000065).min(1.);self.energy=(self.energy+t*match self.mode{Mode::Run|Mode::Flee=>-0.0017,Mode::Bite|Mode::Tail=>-0.001,Mode::Sleep=>0.0026,Mode::Idle|Mode::Eat=>0.0013,_=>0.00035}).clamp(0.,1.);}
 pub fn fed(&mut self,tick:u64){self.hunger=(self.hunger-0.60).max(0.);self.fed_until=tick+110;self.target=None;self.set(Mode::Eat,tick);}
 pub fn patrol_point(&mut self)->[f64;3]{let a=self.rand()*std::f64::consts::TAU;let r=9.+self.rand()*27.;[self.home[0]+r*a.cos(),self.home[1],self.home[2]+r*a.sin()]}
}
pub fn dist(a:[f64;3],b:[f64;3])->f64{((a[0]-b[0]).powi(2)+(a[1]-b[1]).powi(2)+(a[2]-b[2]).powi(2)).sqrt()}
pub fn horizontal(a:[f64;3],b:[f64;3])->f64{(a[0]-b[0]).hypot(a[2]-b[2])}
pub fn flee(a:[f64;3],b:[f64;3],distance:f64)->[f64;3]{let n=horizontal(a,b).max(0.001);[a[0]+(a[0]-b[0])*distance/n,a[1],a[2]+(a[2]-b[2])*distance/n]}
#[cfg(test)] mod tests{use super::*;#[test]fn home(){let mut b=Brain::new([5.,64.,5.],0,7);for _ in 0..100{let p=b.patrol_point();assert!(horizontal(p,b.home)<=36.01);}}#[test]fn hunger(){let mut b=Brain::new([0.;3],0,7);b.set(Mode::Run,0);b.metabolism(100);assert!(b.energy<1.);b.fed(100);assert_eq!(b.mode,Mode::Eat);assert!(b.hunger<0.2);b.set(Mode::Sleep,200);b.metabolism(1000);assert_eq!(b.energy,1.);}}
