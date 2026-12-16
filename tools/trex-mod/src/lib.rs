use mod_api::*;
use std::collections::{HashMap,HashSet};
use std::sync::{Arc,Mutex,OnceLock};
mod ai;mod mesh;mod animation;
use ai::{Brain,Mode,dist,horizontal,flee};
const KIND:&str="trex:tyrannosaurus";
const PREY:&[&str]=&["minecraft:pig","minecraft:cow","minecraft:sheep","minecraft:chicken","minecraft:rabbit","minecraft:horse","minecraft:donkey","minecraft:mule","minecraft:goat","minecraft:llama","minecraft:camel","minecraft:fox","minecraft:wolf","minecraft:cat","minecraft:mooshroom","minecraft:hoglin","minecraft:armadillo","minecraft:polar_bear","minecraft:panda","minecraft:sniffer","minecraft:deer"];
#[derive(PayloadCodec)]
struct AnimPacket{ id:VarInt, mode:VarInt, elapsed:VarInt, ground:VarInt }
static SEND:OnceLock<ToClient<AnimPacket>>=OnceLock::new();
#[derive(Clone,Copy)]struct ClientAnim{mode:i32,elapsed:f32,ground:bool,age:Option<f32>}
static CLIENT:OnceLock<Mutex<HashMap<u32,ClientAnim>>>=OnceLock::new();
fn client()->&'static Mutex<HashMap<u32,ClientAnim>>{CLIENT.get_or_init(Default::default)}
pub fn client_animation(id:u32,age:f32)->(i32,f32,bool){let mut map=client().lock().unwrap_or_else(|e|e.into_inner());let Some(s)=map.get_mut(&id)else{return(0,0.,true)};let base=*s.age.get_or_insert(age);(s.mode,s.elapsed+(age-base).max(0.).min(20.),s.ground)}
#[derive(Default)]pub struct Mod{tick:std::sync::atomic::AtomicU64,brains:Mutex<HashMap<EntityRef,Brain>>,flee_added:Mutex<HashSet<EntityRef>>}
fn kind(host:&dyn Host,e:EntityRef)->Option<String>{Some(e.kind(host)?.id(host).to_string())}
fn sound(host:&mut dyn ServerHost,e:EntityRef,s:&str,volume:f32){let _=e.play_sound(host,&format!("trex:{s}"),volume,1.0);}
fn stop(host:&mut dyn ServerHost,m:MobRef){let _=m.stop(host);}
fn path(host:&mut dyn ServerHost,m:MobRef,at:[f64;3],speed:f64,now:u64,b:&mut Brain){if now<b.next_path{return;}b.next_path=now+15;if !m.move_to(host,at,speed){b.stuck=b.stuck.saturating_add(1);}else{b.stuck=b.stuck.saturating_sub(1);}}
fn is_prey(host:&dyn Host,id:&str)->bool{id!=KIND&&id!="minecraft:player"&&(PREY.contains(&id)||host.entity_type_is_animal(id))}
#[mod_api::horizon_mod]
impl Hooks for Mod{
 fn register(&self,r:&mut dyn Registrar,_:&RegistrationContext){
  r.declare_spawn_placement("tyrannosaurus",SpawnPlacementRule{placement:SpawnPlacementType::OnGround,heightmap:Heightmap::MotionBlockingNoLeaves,spawnable_on:Some("trex:ground".into()),light:SpawnLight::Any,biome_tag:Some("trex:habitat".into())}).expect("trex spawn registration");
  let mut payloads=r.payload_handlers();let mut view=payloads.registrar("1");let token=view.play_to_client_typed::<AnimPacket>(PayloadId("trex:animation".into()),|p,_|{let mut m=client().lock().unwrap_or_else(|e|e.into_inner());if m.len()>512{m.clear();}m.insert(p.id.0 as u32,ClientAnim{mode:p.mode.0,elapsed:p.elapsed.0.max(0) as f32,ground:p.ground.0!=0,age:None});Ok(())});let _=SEND.set(token);
 }
 fn register_entity_renderers(&self,_:&RegistrationContext,event:&mut RegisterEntityRenderersEvent<'_>){event.renderers.register(KIND.into(),Arc::new(animation::RexRenderer));}
 fn server_tick(&self,host:&mut dyn ServerHost,event:&mut ServerTickEvent<'_>){
  if !matches!(event.phase,ServerTickPhase::ServerTickEnd{..}){return;}
  let now=self.tick.fetch_add(1,std::sync::atomic::Ordering::Relaxed)+1;if now%5!=0{return;}
  let Some(level)=host.level("minecraft:overworld") else{return};let Some(entities)=host.level_all_entities(level) else{return};
  let mut brainmap=self.brains.lock().unwrap_or_else(|e|e.into_inner());let mut seen=HashSet::new();let mut animals=Vec::new();let mut rexes=Vec::new();
  for e in entities{let Some(k)=kind(host,e)else{continue};if k!=KIND&&!is_prey(host,&k){continue;}let Some(p)=e.position(host)else{continue};let Some(l)=host.living(e)else{continue};if l.health(host).unwrap_or(0.)<=0.{continue;}if k==KIND{rexes.push((e,p));seen.insert(e);}else{animals.push((e,p));}}
  brainmap.retain(|e,_|seen.contains(e));
  for &(e,p) in &rexes{
   let Some(m)=host.mob(e)else{continue};let l=m.living();let hp=l.health(host).unwrap_or(0.);let mh=l.max_health(host).unwrap_or(1.);let ground=e.on_ground(host).unwrap_or(true);
   let b=brainmap.entry(e).or_insert_with(||{let _=m.set_no_ai(host,true);let _=m.set_navigation_ticks(host,true);let saved=m.restrict_center(host).map(|a|[a[0] as f64,a[1] as f64,a[2] as f64]);let home=if m.has_restriction(host).unwrap_or(false){saved.unwrap_or(p)}else{p};let _=m.restrict_to(host,[home[0].floor() as i32,home[1].floor() as i32,home[2].floor() as i32],64);let _=m.set_can_float(host,true);Brain::new(home,now,e.id())});
   b.metabolism(5);b.was_grounded=b.on_ground;b.on_ground=ground;
   let moved=horizontal(p,b.last_pos);if matches!(b.mode,Mode::Walk|Mode::Run|Mode::Flee)&&moved<0.025{b.stuck=b.stuck.saturating_add(1);}else if moved>0.08{b.stuck=b.stuck.saturating_sub(2);}b.last_pos=p;
   let rival=rexes.iter().filter(|(x,q)|*x!=e&&horizontal(*q,b.home)<60.&&dist(p,*q)<24.).min_by(|(_,a),(_,b)|dist(p,*a).total_cmp(&dist(p,*b))).copied();
   let threat=rival.or_else(||l.last_attacker(host).and_then(|x|x.position(host).map(|q|(x,q))).filter(|(_,q)|dist(p,*q)<22.));
   if let Some((_,q))=threat.filter(|_|hp<mh*0.23||b.energy<0.08){b.target=None;b.set(Mode::Flee,now);path(host,m,flee(p,q,13.),1.25,now,b);}
   else if !ground{if b.was_grounded{b.set(Mode::Jump,now);}}
   else if !b.was_grounded{b.set(Mode::Land,now);sound(host,e,"step",1.8);}
   else if b.mode==Mode::Land&&now-b.since<8{}
   else if b.mode==Mode::Eat&&now<b.fed_until&&rival.is_none(){stop(host,m);if (now-b.since)%15<5{sound(host,e,"chew",1.1);}}
   else if b.mode==Mode::Roar&&now-b.since<70{stop(host,m);}
   else if b.mode==Mode::Bite&&now-b.since<24{stop(host,m);if now>=b.next_bite&&now-b.since>=14{b.next_bite=now+60;if let Some(id)=b.target{if let Some(v)=host.entity(id){if let (Some(q),Some(vl))=(v.position(host),host.living(v)){let reach=if kind(host,v).as_deref()==Some(KIND){6.2}else{4.0};if dist(p,q)<=reach&&l.has_line_of_sight(host,v).unwrap_or(false){let before=vl.health(host).unwrap_or(0.);let _=m.attack(host,vl);sound(host,e,"bite",1.4);let after=vl.health(host).unwrap_or(0.);if before>0.&&after<=0.&&kind(host,v).as_deref()!=Some(KIND){b.fed(now);let _=l.heal(host,8.);}}}}}}}
   else if horizontal(p,b.home)>64.{b.target=None;b.set(Mode::Walk,now);path(host,m,b.home,0.83,now,b);}
   else if let Some((r,q))=rival{b.target=Some(r.id());if now>=b.warned_until{b.warned_until=now+420;b.set(Mode::Roar,now);stop(host,m);let _=m.look_at(host,q);sound(host,e,"roar",2.4);}else if dist(p,q)<6.2&&l.has_line_of_sight(host,r).unwrap_or(false)&&now>=b.next_bite{b.set(Mode::Bite,now);b.next_bite=now+14;stop(host,m);let _=m.look_at(host,q);}else{b.set(Mode::Run,now);path(host,m,q,1.20,now,b);}}
   else if b.mode==Mode::Sleep&&b.energy<0.91{stop(host,m);if (now-b.since)%70<5{sound(host,e,"snore",0.9);}}
   else if b.energy<0.22{b.target=None;b.set(Mode::Sleep,now);stop(host,m);}
   else if b.hunger>0.38{
     let mut prey=animals.iter().filter(|(v,q)|dist(p,*q)<34.&&horizontal(*q,b.home)<59.&&(dist(p,*q)<12.||l.has_line_of_sight(host,*v).unwrap_or(false))).min_by(|(_,a),(_,b)|dist(p,*a).total_cmp(&dist(p,*b))).copied();
     if b.stuck>=12{prey=None;b.target=None;b.stuck=0;b.patrol=b.patrol_point();b.set(Mode::Walk,now);b.next_path=0;path(host,m,b.patrol,0.75,now,b);}
     else if let Some((v,q))=prey{b.target=Some(v.id());if dist(p,q)<4.0&&l.has_line_of_sight(host,v).unwrap_or(false)&&now>=b.next_bite{b.set(Mode::Bite,now);b.next_bite=now+14;stop(host,m);let _=m.look_at(host,q);}else{b.set(if dist(p,q)>10.&&b.energy>0.28{Mode::Run}else{Mode::Walk},now);path(host,m,q,if b.mode==Mode::Run{1.30}else{0.78},now,b);}}
     else if b.mode==Mode::Sniff&&now-b.since<32{stop(host,m);}
     else if b.mode!=Mode::Walk&&now-b.since>25{b.set(Mode::Sniff,now);stop(host,m);sound(host,e,"sniff",0.9);}
     else{if horizontal(p,b.patrol)<3.||b.mode!=Mode::Walk||b.stuck>9{b.patrol=b.patrol_point();b.stuck=0;}b.set(Mode::Walk,now);path(host,m,b.patrol,0.66,now,b);}
   }else if b.mode==Mode::Walk&&now-b.since<160&&horizontal(p,b.patrol)>3.{path(host,m,b.patrol,0.64,now,b);}
   else if b.mode==Mode::Idle&&now-b.since<100{stop(host,m);}
   else if b.rand()<0.23{b.set(Mode::Idle,now);stop(host,m);}
   else{b.patrol=b.patrol_point();b.set(Mode::Walk,now);path(host,m,b.patrol,0.65,now,b);}
   // Navigation and collision remain authoritative; no position teleport or no-gravity.
   // The jump controller is a recovery for a ground path that stalled at a block edge.
   if ground&&b.stuck==5&&matches!(b.mode,Mode::Walk|Mode::Run|Mode::Flee){let _=m.jump(host);}
   if now%10==0{if let Some(send)=SEND.get(){let packet=AnimPacket{id:VarInt(e.id() as i32),mode:VarInt(b.mode as i32),elapsed:VarInt((now-b.since).min(600) as i32),ground:VarInt(ground as i32)};if let Some(players)=e.trackers(host){for player in players{let _=send.send(host,player,&packet);}}}}
  }
  // Prey keep their normal AI; add only a predator-avoidance goal.
  let mut added=self.flee_added.lock().unwrap_or_else(|e|e.into_inner());added.retain(|e|host.entity_is_valid(*e));for (e,p) in animals{if added.contains(&e)||!rexes.iter().any(|(_,q)|dist(p,*q)<30.){continue;}if let Some(m)=host.mob(e){if m.add_goal(host,1,&GoalSpec::AvoidEntity{what:MobFilter::Species(vec![KIND.into()]),max_dist:20.,walk:1.1,sprint:1.4}){added.insert(e);}}}
 }
}
