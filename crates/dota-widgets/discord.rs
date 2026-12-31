// Discord local RPC integration for private DotaDesk use.
// Protocol: https://docs.discord.com/developers/topics/rpc
// Reference implementation inspected: OpenPixel / OpenPixel Deck by justnightt
// https://github.com/JustNightt/OpenPixel - no third-party credentials reused.
// Only rpc and rpc.voice.read. No message, mic audio, account token, or PC access.
use serde_json::{Value,json};
use std::{fs::{File,OpenOptions},io::{Read,Write},os::windows::io::AsRawHandle,
 sync::{Mutex,OnceLock,atomic::{AtomicBool,AtomicU64,Ordering}},thread,time::{Duration,Instant},ffi::c_void,ptr::{null,null_mut}};
fn app_id()->&'static str{static ID:OnceLock<String>=OnceLock::new();ID.get_or_init(||{let p=std::env::current_exe().ok().and_then(|p|p.parent().map(|x|x.join("discord-app-id.txt")));p.and_then(|p|std::fs::read_to_string(p).ok()).map(|s|s.trim().to_string()).filter(|s|(15..=22).contains(&s.len())&&s.bytes().all(|b|b.is_ascii_digit())).unwrap_or_default()}).as_str()}
type Handle=*mut c_void;
#[derive(Clone,Default,PartialEq,Eq)] pub(super) struct Member{pub name:String,id:String,pub speaking:bool,pub art:std::sync::Arc<Vec<u8>>, hash:String, avatar_started:bool}
#[derive(Clone,PartialEq,Eq)] pub(super) struct Snapshot{pub status:String,pub control_note:String,pub connected:bool,pub muted:Option<bool>,pub deafened:Option<bool>,pub channel:String,pub members:Vec<Member>}
impl Default for Snapshot{fn default()->Self{Self{status:"Connect Discord (read only)".into(),control_note:String::new(),connected:false,muted:None,deafened:None,channel:String::new(),members:vec![]}}}
static VIEW:OnceLock<Mutex<Snapshot>>=OnceLock::new();
struct ControlCheck{deafen:bool,before:Option<bool>,due:Instant}
static CONTROL:Mutex<Option<ControlCheck>>=Mutex::new(None);
fn check_note(deafen:bool,before:Option<bool>,after:Option<bool>)->&'static str{match (deafen,before,after){(_,_,None)=>"Discord did not confirm the state",(_,Some(b),Some(a)) if a==b=>"No change confirmed - check Discord keybind",(false,_,Some(true))=>"Mute confirmed",(false,_,Some(false))=>"Unmute confirmed",(true,_,Some(true))=>"Deafen confirmed",(true,_,Some(false))=>"Undeafen confirmed"}}
fn control_check(f:&mut File){let request=CONTROL.lock().ok().and_then(|mut q|if q.as_ref().is_some_and(|p|Instant::now()>=p.due){q.take()}else{None});if let Some(p)=request{let after=rpc(f,"GET_VOICE_SETTINGS",Value::Null,None,3).ok().and_then(|v|{let val=v[if p.deafen{"deaf"}else{"mute"}].as_bool();voice_state(&v);val});update(|s|s.control_note=check_note(p.deafen,p.before,after).into());}}
static ACTIVE:AtomicBool=AtomicBool::new(false);
static STOP:AtomicBool=AtomicBool::new(false);
static REV:AtomicU64=AtomicU64::new(0);static UI_HWND:std::sync::atomic::AtomicIsize=std::sync::atomic::AtomicIsize::new(0);
static NONCE:AtomicU64=AtomicU64::new(1);static STARTED:OnceLock<Mutex<Option<Instant>>>=OnceLock::new();
fn view()->&'static Mutex<Snapshot>{VIEW.get_or_init(||Mutex::new(Snapshot::default()))}
pub(super) fn info()->Snapshot{view().lock().map(|x|x.clone()).unwrap_or_default()}
pub(super) fn revision()->u64{REV.load(Ordering::Relaxed)}
fn update(f:impl FnOnce(&mut Snapshot)){if let Ok(mut s)=view().lock(){let previous=s.clone();f(&mut s);if *s==previous{return}REV.fetch_add(1,Ordering::Relaxed);let hwnd=UI_HWND.load(Ordering::Relaxed);if hwnd!=0{unsafe{PostMessageW(hwnd,0x8003,0,0);}}}}
fn status(s:&str){update(|v|v.status=s.into())}
fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain([0]).collect()}
#[repr(C)] struct CredUi{size:u32,parent:isize,message:*const u16,caption:*const u16,banner:isize}
#[link(name="credui")] extern "system"{fn CredUIPromptForCredentialsW(ui:*const CredUi,target:*const u16,reserved:Handle,error:u32,user:*mut u16,user_len:u32,pwd:*mut u16,pwd_len:u32,save:*mut i32,flags:u32)->u32;}
#[link(name="kernel32")] extern "system"{fn PeekNamedPipe(h:Handle,buffer:Handle,size:u32,read:*mut u32,available:*mut u32,left:*mut u32)->i32;}
#[link(name="winhttp")] extern "system"{
 fn WinHttpOpen(agent:*const u16,access:u32,proxy:*const u16,bypass:*const u16,flags:u32)->Handle;
 fn WinHttpConnect(session:Handle,host:*const u16,port:u16,reserved:u32)->Handle;
 fn WinHttpOpenRequest(connection:Handle,verb:*const u16,path:*const u16,version:*const u16,referer:*const u16,accept:*const *const u16,flags:u32)->Handle;
 fn WinHttpSetTimeouts(h:Handle,resolve:i32,connect:i32,send:i32,receive:i32)->i32;
 fn WinHttpSetOption(h:Handle,option:u32,buffer:Handle,length:u32)->i32;
 fn WinHttpSendRequest(h:Handle,headers:*const u16,header_len:u32,body:Handle,body_len:u32,total:u32,context:usize)->i32;
 fn WinHttpReceiveResponse(h:Handle,reserved:Handle)->i32;
 fn WinHttpQueryHeaders(h:Handle,level:u32,name:*const u16,buffer:Handle,length:*mut u32,index:*mut u32)->i32;
 fn WinHttpReadData(h:Handle,buf:Handle,n:u32,read:*mut u32)->i32;
 fn WinHttpCloseHandle(h:Handle)->i32;
}
fn zero(b:&mut [u8]){for v in b{unsafe{std::ptr::write_volatile(v,0)}}}
struct Secret(String);
impl Drop for Secret{fn drop(&mut self){unsafe{zero(self.0.as_bytes_mut())}}}
fn prompt()->Result<Secret,String>{
 let cap=wide("Dota Desk - Discord application secret"); let message=wide("Enter only the Client Secret of YOUR new Dota Desk Developer Portal application. Never enter your Discord password or account token. The authorized link is saved in your Windows Credential Manager only. You can unlink it anytime.");
 let target=wide("DotaDesk-Discord-OAuth");let mut id=[0u16;256];let w=wide(app_id());id[..w.len()].copy_from_slice(&w);
 let mut pw=[0u16;512];let ui=CredUi{size:std::mem::size_of::<CredUi>() as u32,parent:0,message:message.as_ptr(),caption:cap.as_ptr(),banner:0};
 // GENERIC_CREDENTIALS | ALWAYS_SHOW_UI | DO_NOT_PERSIST | KEEP_USERNAME
 let rc=unsafe{CredUIPromptForCredentialsW(&ui,target.as_ptr(),null_mut(),0,id.as_mut_ptr(),256,pw.as_mut_ptr(),512,null_mut(),0x40000|0x80|0x2|0x100000)};
 let n=pw.iter().position(|&x|x==0).unwrap_or(pw.len());let s=Secret(String::from_utf16_lossy(&pw[..n]));
 for v in &mut pw{unsafe{std::ptr::write_volatile(v,0)}}
 if rc!=0{return Err("Credential entry canceled".into())} if s.0.len()<16{return Err("Invalid application secret".into())} Ok(s)
}
struct Http(Handle);
impl Drop for Http{fn drop(&mut self){if !self.0.is_null(){unsafe{WinHttpCloseHandle(self.0);}}}}
fn enc(s:&str)->String{let mut o=String::new();for b in s.bytes(){if b.is_ascii_alphanumeric()||b"-._~".contains(&b){o.push(b as char)}else{o.push_str(&format!("%{:02X}",b));}}o}
fn exchange(secret:&Secret,grant:&str,code:&str)->Result<TokenPair,String>{unsafe{
 let a=wide("DotaDesk/1.0");let h=Http(WinHttpOpen(a.as_ptr(),4,null(),null(),0));if h.0.is_null(){return Err("HTTPS initialization failed".into())}
 WinHttpSetTimeouts(h.0,8000,10000,10000,15000);
 let host=wide("discord.com");let c=Http(WinHttpConnect(h.0,host.as_ptr(),443,0));if c.0.is_null(){return Err("Discord HTTPS unavailable".into())}
 let method=wide("POST");let path=wide("/api/oauth2/token");let req=Http(WinHttpOpenRequest(c.0,method.as_ptr(),path.as_ptr(),null(),null(),null(),0x00800000));if req.0.is_null(){return Err("Discord HTTPS unavailable".into())}
 // No redirects: application secrets may only be sent to discord.com.
 let mut never_redirect:u32=0; if WinHttpSetOption(req.0,88,&mut never_redirect as *mut u32 as Handle,4)==0{return Err("HTTPS redirect protection failed".into())}
 let hdr=wide("Content-Type: application/x-www-form-urlencoded\r\n");
 let payload=if grant=="refresh_token"{format!("grant_type=refresh_token&refresh_token={}",enc(code))}else{format!("grant_type=authorization_code&code={}&redirect_uri=http%3A%2F%2Flocalhost",enc(code))};let mut body=Secret(format!("client_id={}&client_secret={}&{}",app_id(),enc(&secret.0),payload));
 let len=body.0.len() as u32;
 if WinHttpSendRequest(req.0,hdr.as_ptr(),u32::MAX,body.0.as_mut_ptr() as Handle,len,len,0)==0||WinHttpReceiveResponse(req.0,null_mut())==0{return Err("Discord OAuth transfer failed".into())}
 let mut sc=0u32;let mut n=4; if WinHttpQueryHeaders(req.0,19|0x20000000,null(),&mut sc as *mut u32 as Handle,&mut n,null_mut())==0||sc!=200{return Err(format!("Discord OAuth rejected ({sc})"))}
 let mut out=Vec::new(); loop{let mut buf=[0u8;8192];let mut n=0;if WinHttpReadData(req.0,buf.as_mut_ptr() as Handle,8192,&mut n)==0{return Err("OAuth read failed".into())}if n==0{break}if out.len()+n as usize>65536{return Err("OAuth response too large".into())}out.extend_from_slice(&buf[..n as usize]);zero(&mut buf);}
 let mut value:Value=serde_json::from_slice(&out).map_err(|_|"Invalid OAuth response")?;zero(&mut out);let tok=value["access_token"].take();let refresh=value["refresh_token"].take();match tok{Value::String(s)=>Ok(TokenPair{access:Secret(s),refresh:Secret(refresh.as_str().unwrap_or("").to_owned())}),_=>Err("No OAuth access token".into())}
}}
fn connect_pipe()->Result<File,String>{for i in 0..10{if let Ok(f)=OpenOptions::new().read(true).write(true).open(format!(r"\\.\pipe\discord-ipc-{i}")){return Ok(f)}}Err("Open Discord desktop first".into())}
fn available(f:&File)->Result<u32,String>{let mut n=0;if unsafe{PeekNamedPipe(f.as_raw_handle() as Handle,null_mut(),0,null_mut(),&mut n,null_mut())}==0{Err("Discord pipe closed".into())}else{Ok(n)}}
fn exact(f:&mut File,b:&mut [u8],until:Instant)->Result<(),String>{let mut offset=0;while offset<b.len(){if STOP.load(Ordering::Relaxed){return Err("Disconnected".into())}if Instant::now()>=until{return Err("Discord response timed out".into())}let n=available(f)? as usize;if n==0{thread::sleep(Duration::from_millis(30));continue}let take=n.min(b.len()-offset);let got=f.read(&mut b[offset..offset+take]).map_err(|_|"Discord pipe read failed")?;if got==0{return Err("Discord pipe closed".into())}offset+=got;}Ok(())}
fn send(f:&mut File,op:u32,v:Value)->Result<(),String>{let mut b=serde_json::to_vec(&v).map_err(|_|"RPC encode failed")?;f.write_all(&op.to_le_bytes()).and_then(|_|f.write_all(&(b.len() as u32).to_le_bytes())).and_then(|_|f.write_all(&b)).map_err(|_|"RPC write failed")?;zero(&mut b);Ok(())}
fn receive(f:&mut File,until:Instant)->Result<Value,String>{let mut h=[0u8;8];exact(f,&mut h,until)?;let op=u32::from_le_bytes(h[..4].try_into().unwrap());let size=u32::from_le_bytes(h[4..].try_into().unwrap()) as usize;if size>2*1024*1024{return Err("RPC frame too large".into())}let mut b=vec![0u8;size];exact(f,&mut b,until)?;if op==2{return Err("Discord closed the RPC connection".into())}let result=serde_json::from_slice(&b).map_err(|_|"Invalid RPC reply".into());zero(&mut b);result}
fn voice_state(v:&Value){let mute=v["mute"].as_bool();let deaf=v["deaf"].as_bool();if mute.is_some()||deaf.is_some(){update(|s|{if mute.is_some(){s.muted=mute;}if deaf.is_some(){s.deafened=deaf;}});}}
fn event(v:&Value){let e=v["evt"].as_str().unwrap_or("");if e=="VOICE_SETTINGS_UPDATE"{voice_state(&v["data"]);}if e=="SPEAKING_START"||e=="SPEAKING_STOP"{if let Some(id)=v["data"]["user_id"].as_str(){update(|s|{if let Some(m)=s.members.iter_mut().find(|m|m.id==id){m.speaking=e=="SPEAKING_START";}})}}}
fn rpc(f:&mut File,cmd:&str,args:Value,evt:Option<&str>,secs:u64)->Result<Value,String>{let nonce=NONCE.fetch_add(1,Ordering::Relaxed).to_string();let mut v=json!({"cmd":cmd,"nonce":nonce});if !args.is_null(){v["args"]=args}if let Some(e)=evt{v["evt"]=json!(e)}send(f,1,v)?;let until=Instant::now()+Duration::from_secs(secs);loop{let mut r=receive(f,until)?;if r["nonce"].as_str()==Some(&nonce){if r["evt"]=="ERROR"{return Err(format!("Discord rejected {cmd} ({})",r["data"]["code"].as_i64().unwrap_or(0)))}return Ok(r["data"].take())}event(&r);}}
fn refresh(f:&mut File,last:&mut String)->Result<(),String>{let d=rpc(f,"GET_SELECTED_VOICE_CHANNEL",Value::Null,None,12)?;let ch=d["id"].as_str().unwrap_or("").to_owned();
 let old=info();let mut members=Vec::new();if let Some(a)=d["voice_states"].as_array(){for v in a.iter().take(64){let u=&v["user"];let id=u["id"].as_str().unwrap_or("").to_owned();if id.is_empty(){continue}let name=v["nick"].as_str().or_else(||u["global_name"].as_str()).or_else(||u["username"].as_str()).unwrap_or("Member").chars().filter(|c|!c.is_control()).take(40).collect();let speaking=old.members.iter().find(|m|m.id==id).map(|m|m.speaking).unwrap_or(false);let hash=u["avatar"].as_str().unwrap_or("").to_owned();let previous=old.members.iter().find(|m|m.id==id&&m.hash==hash);let art=previous.map(|m|m.art.clone()).unwrap_or_default();let avatar_started=previous.map(|m|m.avatar_started).unwrap_or(false);members.push(Member{name,id,speaking,art,hash,avatar_started});}}
 let requested=members.iter_mut().take(5).filter(|m|m.art.is_empty()&&!m.hash.is_empty()&&!m.avatar_started).map(|m|{m.avatar_started=true;(m.id.clone(),m.hash.clone())}).collect::<Vec<_>>();update(|s|{s.connected=true;s.channel=d["name"].as_str().unwrap_or("").chars().filter(|c|!c.is_control()).take(40).collect();s.members=members;s.status=if ch.is_empty(){"No active voice channel".into()}else{"Live voice channel".into()};});
 if ch!=*last{if let Ok(mut t)=STARTED.get_or_init(||Mutex::new(None)).lock(){*t=if ch.is_empty(){None}else{Some(Instant::now())};}if !last.is_empty(){for e in ["SPEAKING_START","SPEAKING_STOP"]{let _=rpc(f,"UNSUBSCRIBE",json!({"channel_id":last}),Some(e),2);}}if !ch.is_empty(){for e in ["SPEAKING_START","SPEAKING_STOP"]{let _=rpc(f,"SUBSCRIBE",json!({"channel_id":ch}),Some(e),2);}}*last=ch;}if !requested.is_empty(){thread::spawn(move||{for(id,hash)in requested{if STOP.load(Ordering::Relaxed){break}if let Some(bytes)=avatar(&id,&hash){update(|s|if let Some(m)=s.members.iter_mut().find(|m|m.id==id&&m.hash==hash){m.art=std::sync::Arc::new(bytes);});}}});}Ok(())}
fn run(interactive:bool)->Result<(),String>{
 status("Connecting to Discord");let mut f=loop{match connect_pipe(){Ok(f)=>break f,Err(e)=>{if interactive{return Err(e)}status("Waiting for Discord to open");for _ in 0..50{if STOP.load(Ordering::Relaxed){return Ok(())}thread::sleep(Duration::from_millis(100));}}}};
 send(&mut f,0,json!({"v":1,"client_id":app_id()}))?;if receive(&mut f,Instant::now()+Duration::from_secs(8))?["evt"]!="READY"{return Err("Discord did not accept Dota Desk".into())}
 let mut valid=false;
 if let Some(mut saved)=load_link(){status("Restoring saved Discord connection");
  if rpc(&mut f,"AUTHENTICATE",json!({"access_token":saved.access.0}),None,12).is_ok(){valid=true}
  else if !saved.refresh.0.is_empty(){if let Ok(pair)=exchange(&saved.secret,"refresh_token",&saved.refresh.0){if rpc(&mut f,"AUTHENTICATE",json!({"access_token":pair.access.0}),None,12).is_ok(){saved.access=pair.access;if !pair.refresh.0.is_empty(){saved.refresh=pair.refresh;}if !save_link(&saved){status("Could not update Windows credential vault");}valid=true;}}}
 }
 if !valid{if !interactive{return Err("Saved connection expired. Click Connect Discord.".into())}
 status("Enter application secret in secure prompt");let secret=prompt()?;if STOP.load(Ordering::Relaxed){return Err("Disconnected".into())}
 status("Approve read-only Discord consent");let mut auth=rpc(&mut f,"AUTHORIZE",json!({"client_id":app_id(),"scopes":["rpc","rpc.voice.read"]}),None,180)?;let code=match auth["code"].take(){Value::String(s)=>Secret(s),_=>return Err("No authorization code".into())};
 status("OAuth verification");let pair=exchange(&secret,"authorization_code",&code.0)?;drop(code);rpc(&mut f,"AUTHENTICATE",json!({"access_token":pair.access.0}),None,12)?;
 let saved=SavedLink{secret,access:pair.access,refresh:pair.refresh};if STOP.load(Ordering::Relaxed){return Ok(())}if !save_link(&saved){status("Connected but Windows credential vault save failed");}drop(saved);}
 let mut last=String::new();refresh(&mut f,&mut last)?;if let Ok(v)=rpc(&mut f,"GET_VOICE_SETTINGS",Value::Null,None,3){voice_state(&v);}let _=rpc(&mut f,"SUBSCRIBE",Value::Null,Some("VOICE_SETTINGS_UPDATE"),3);let _=rpc(&mut f,"SUBSCRIBE",Value::Null,Some("VOICE_CHANNEL_SELECT"),3);
 let mut next=Instant::now()+Duration::from_secs(3);while !STOP.load(Ordering::Relaxed){control_check(&mut f);if Instant::now()>=next{refresh(&mut f,&mut last)?;next=Instant::now()+Duration::from_secs(3);}if available(&f)?>=8{let v=receive(&mut f,Instant::now()+Duration::from_secs(5))?;if v["evt"]=="VOICE_CHANNEL_SELECT"{next=Instant::now()}event(&v);}else{thread::sleep(Duration::from_millis(12));}}
 Ok(())}
fn begin(interactive:bool){if ACTIVE.swap(true,Ordering::SeqCst){return}STOP.store(false,Ordering::SeqCst);thread::spawn(move||{let mut first=interactive;loop{let result=run(first);first=false;let message=result.err().unwrap_or_else(||"Disconnected".into());update(|s|{s.connected=false;s.members.clear();s.channel.clear();s.status=message.clone();});if STOP.load(Ordering::Relaxed)||!has_saved_link()||message.contains("expired"){break}
 for _ in 0..50{if STOP.load(Ordering::Relaxed){break}thread::sleep(Duration::from_millis(100));}if STOP.load(Ordering::Relaxed){break}}ACTIVE.store(false,Ordering::SeqCst);});}
pub(super) fn toggle(){if app_id().is_empty(){status("Set your own Discord application ID, then restart Dota Desk.");let hwnd=UI_HWND.load(Ordering::Relaxed);unsafe{let title=wide("Dota Desk - first-time Discord setup");let msg=wide("To connect your own Discord safely:\n1. Open Discord Developer Portal and create an application.\n2. Add http://localhost in OAuth2 redirects.\n3. Copy the Application ID (not password or Client Secret).\n4. Paste only the ID in discord-app-id.txt and save. Restart Dota Desk, then Connect Discord.\n\nOpen the portal and the ID file now?");if super::MessageBoxW(hwnd,msg.as_ptr(),title.as_ptr(),0x24)==6{if let Some(dir)=std::env::current_exe().ok().and_then(|p|p.parent().map(|x|x.to_path_buf())){let file=dir.join("discord-app-id.txt");if !file.exists(){let _=std::fs::write(&file,"");}super::open_fixed(hwnd,"https://discord.com/developers/applications");super::open_fixed(hwnd,&file.to_string_lossy());}}}return}if ACTIVE.load(Ordering::SeqCst){STOP.store(true,Ordering::SeqCst);forget_link();status("Disconnecting and forgetting local link");return}begin(true);}
pub(super) fn shortcut(deafen:bool){let prior=info();let before=if deafen{prior.deafened}else{prior.muted};if CONTROL.lock().map(|q|q.is_some()).unwrap_or(true){return;}unsafe{let ok=super::tasktrack::discord_shortcut(if deafen{b'D'}else{b'M'});if !ok{update(|s|s.control_note="Open Discord desktop and try again".into());let hwnd=UI_HWND.load(Ordering::Relaxed);super::MessageBoxW(hwnd,wide("Open the Discord desktop window, then try again. No keys were sent to other apps.").as_ptr(),wide("Dota Desk - Discord").as_ptr(),0x30);}else if prior.connected{update(|s|s.control_note="Checking Discord state...".into());if let Ok(mut check)=CONTROL.lock(){*check=Some(ControlCheck{deafen,before,due:Instant::now()+Duration::from_millis(500)});}}else{update(|s|s.control_note="Shortcut sent; Discord state unavailable".into());}}}
pub(super) fn start_auto(){if has_saved_link(){begin(false);}}
pub(super) fn busy()->bool{ACTIVE.load(Ordering::Relaxed)}

pub(super) fn probe()->Result<(),String>{let mut f=connect_pipe()?;send(&mut f,0,json!({"v":1,"client_id":app_id()}))?;if receive(&mut f,Instant::now()+Duration::from_secs(8))?["evt"]=="READY"{Ok(())}else{Err("Discord rejected handshake".into())}}
#[cfg(test)] mod tests{use super::*; #[test] fn encode_form(){assert_eq!(enc("a b&?+"),"a%20b%26%3F%2B");} #[test] fn control_confirmation(){assert_eq!(check_note(false,Some(false),Some(true)),"Mute confirmed");assert_eq!(check_note(true,Some(true),Some(true)),"No change confirmed - check Discord keybind");assert_eq!(check_note(true,Some(false),None),"Discord did not confirm the state");} #[test] fn default_has_no_personal_data(){let s=Snapshot::default();assert!(!s.connected);assert!(s.members.is_empty());}}

fn avatar(id:&str,hash:&str)->Option<Vec<u8>>{unsafe{
 if !(15..=22).contains(&id.len())||!id.bytes().all(|b|b.is_ascii_digit())||hash.len()>40||!hash.bytes().all(|b|b.is_ascii_hexdigit()||b==b'_'||b==b'a'){return None}
 let a=wide("DotaDesk/1.0");let h=Http(WinHttpOpen(a.as_ptr(),4,null(),null(),0));if h.0.is_null(){return None}
 WinHttpSetTimeouts(h.0,2000,2000,2000,2500);
 let host=wide("cdn.discordapp.com");let c=Http(WinHttpConnect(h.0,host.as_ptr(),443,0));if c.0.is_null(){return None}
 let method=wide("GET");let path=wide(&format!("/avatars/{id}/{hash}.png?size=256"));let req=Http(WinHttpOpenRequest(c.0,method.as_ptr(),path.as_ptr(),null(),null(),null(),0x00800000));if req.0.is_null(){return None}
 let mut policy=0u32;if WinHttpSetOption(req.0,88,&mut policy as *mut u32 as Handle,4)==0{return None}
 if WinHttpSendRequest(req.0,null(),0,null_mut(),0,0,0)==0||WinHttpReceiveResponse(req.0,null_mut())==0{return None}
 let mut sc=0u32;let mut n=4;if WinHttpQueryHeaders(req.0,19|0x20000000,null(),&mut sc as *mut u32 as Handle,&mut n,null_mut())==0||sc!=200{return None}
 let mut bytes=Vec::new();let mut buf=[0u8;4096];loop{let mut n=0;if WinHttpReadData(req.0,buf.as_mut_ptr() as Handle,4096,&mut n)==0{return None}if n==0{break}if bytes.len()+n as usize>524288{return None}bytes.extend_from_slice(&buf[..n as usize]);}if bytes.starts_with(&[137,80,78,71,13,10,26,10]){Some(bytes)}else{None}
}}

pub(super) fn elapsed()->u64{STARTED.get_or_init(||Mutex::new(None)).lock().ok().and_then(|t|t.map(|v|v.elapsed().as_secs())).unwrap_or(0)}

pub(super) fn preview(){update(|s|{s.connected=true;s.status="DESIGN PREVIEW".into();s.channel="Sample - not Discord".into();s.members=["Alex","Noor","Sam","Jules"].iter().enumerate().map(|(i,n)|Member{name:(*n).into(),speaking:i==1,..Member::default()}).collect();});}


struct TokenPair{access:Secret,refresh:Secret}
struct SavedLink{secret:Secret,access:Secret,refresh:Secret}
#[repr(C)]struct Credential{flags:u32,kind:u32,target:*mut u16,comment:*mut u16,last_written:[u32;2],blob_size:u32,blob:*mut u8,persist:u32,attribute_count:u32,attributes:Handle,target_alias:*mut u16,username:*mut u16}
#[link(name="advapi32")]extern "system"{fn CredWriteW(c:*mut Credential,flags:u32)->i32;fn CredReadW(target:*const u16,kind:u32,flags:u32,c:*mut *mut Credential)->i32;fn CredDeleteW(target:*const u16,kind:u32,flags:u32)->i32;fn CredFree(p:Handle);}
fn vault_key()->String{format!("DotaDesk.Discord.ReadOnly.OAuth.{}",app_id())}
fn write_vault(target:&str,bytes:&mut [u8])->bool{unsafe{
 if bytes.is_empty()||bytes.len()>2560{return false}let mut target=wide(target);let mut username=wide(if app_id().is_empty(){"DotaDesk"}else{app_id()});let mut c=Credential{flags:0,kind:1,target:target.as_mut_ptr(),comment:null_mut(),last_written:[0;2],blob_size:bytes.len()as u32,blob:bytes.as_mut_ptr(),persist:2,attribute_count:0,attributes:null_mut(),target_alias:null_mut(),username:username.as_mut_ptr()};
 CredWriteW(&mut c,0)!=0
}}
fn read_vault(target:&str)->Option<Vec<u8>>{unsafe{let target=wide(target);let mut c:*mut Credential=null_mut();if CredReadW(target.as_ptr(),1,0,&mut c)==0||c.is_null(){return None}let size=(*c).blob_size as usize;let data=if size>0&&size<=2560&&!(*c).blob.is_null(){let p=std::slice::from_raw_parts_mut((*c).blob,size);let v=p.to_vec();zero(p);Some(v)}else{None};CredFree(c as Handle);data}}
fn delete_vault(target:&str){unsafe{CredDeleteW(wide(target).as_ptr(),1,0);}}
fn save_link(saved:&SavedLink)->bool{let mut bytes=match serde_json::to_vec(&json!({"secret":saved.secret.0,"access":saved.access.0,"refresh":saved.refresh.0})){Ok(b)=>b,Err(_)=>return false};let ok=write_vault(&vault_key(),&mut bytes);zero(&mut bytes);ok}
fn load_link()->Option<SavedLink>{let mut b=read_vault(&vault_key())?;let parsed=serde_json::from_slice::<Value>(&b);zero(&mut b);let mut v=parsed.ok()?;let take=|v:&mut Value,k:&str|match v[k].take(){Value::String(s)=>Secret(s),_=>Secret(String::new())};let secret=take(&mut v,"secret");let access=take(&mut v,"access");let refresh=take(&mut v,"refresh");if secret.0.is_empty()||access.0.is_empty(){None}else{Some(SavedLink{secret,access,refresh})}}
pub(super) fn has_saved_link()->bool{if app_id().is_empty(){return false}unsafe{let mut ptr:*mut Credential=null_mut();if CredReadW(wide(&vault_key()).as_ptr(),1,0,&mut ptr)==0||ptr.is_null(){false}else{if !(*ptr).blob.is_null(){let n=(*ptr).blob_size as usize;if n<=2560{zero(std::slice::from_raw_parts_mut((*ptr).blob,n));}}CredFree(ptr as Handle);true}}}
fn forget_link(){delete_vault(&vault_key())}
pub(super) fn vault_selftest()->bool{let key="DotaDesk.Synthetic.Test.20261231";let mut sample=b"test only - not a credential".to_vec();let ok=write_vault(key,&mut sample)&&read_vault(key).map(|mut b|{let valid=b==sample;zero(&mut b);valid}).unwrap_or(false);zero(&mut sample);delete_vault(key);ok}

#[link(name="user32")]extern "system"{fn PostMessageW(hwnd:isize,msg:u32,w:usize,l:isize)->i32;} pub(super) fn bind_window(hwnd:isize){UI_HWND.store(hwnd,Ordering::Relaxed);}

