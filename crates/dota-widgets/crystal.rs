use super::*;
#[repr(C)]struct Header{size:U,width:i32,height:i32,planes:u16,bits:u16,compression:U,size_image:U,x:i32,y:i32,used:U,important:U}
#[repr(C)]struct Info{header:Header,color:U}
#[repr(C)]struct Blend{op:u8,flags:u8,alpha:u8,format:u8}
#[repr(C)]struct LayerInfo{size:U,dest_dc:H,dest:*const Point,dimensions:*const Size,source_dc:H,source:*const Point,key:U,blend:*const Blend,flags:U,dirty:*const Rect}
#[link(name="gdi32")]extern "system"{fn CreateDIBSection(dc:H,info:*const Info,usage:U,bits:*mut *mut c_void,section:H,off:U)->H;}
#[link(name="user32")]extern "system"{fn GetDC(h:H)->H;fn ReleaseDC(h:H,dc:H)->i32;fn UpdateLayeredWindowIndirect(h:H,info:*const LayerInfo)->i32;fn UpdateLayeredWindow(h:H,ddc:H,dst:*const Point,size:*const Size,sdc:H,src:*const Point,key:U,blend:*const Blend,flags:U)->i32;}
fn distance(x:f32,y:f32,r:Rect,radius:f32)->f32{let cx=(r.left+r.right)as f32/2.;let cy=(r.top+r.bottom)as f32/2.;let qx=(x-cx).abs()-((r.right-r.left)as f32/2.-radius);let qy=(y-cy).abs()-((r.bottom-r.top)as f32/2.-radius);(qx.max(0.).powi(2)+qy.max(0.).powi(2)).sqrt()+qx.max(qy).min(0.)-radius}
fn reflect_core(p:u32,coverage:f32,glaze:f32)->u32{
 let c=|shift:u32|{let v=(p>>shift&255)as f32;((v*(1.-glaze)+255.*glaze).round()as u32).min(255)};
 let hi=(p&255).max((p>>8)&255).max((p>>16)&255);
 let alpha=((if hi>190{250.}else{239.})*coverage)as u32;
 let pre=|shift:u32|((c(shift)*alpha+127)/255)&255;
 (alpha<<24)|(pre(16)<<16)|(pre(8)<<8)|pre(0)
}
fn reflect(p:u32,coverage:f32,depth:f32,r:Rect,x:i32,y:i32)->u32{
 let yf=((y-r.top)as f32/(r.bottom-r.top).max(1)as f32).clamp(0.,1.);let xf=((x-r.left)as f32/(r.right-r.left).max(1)as f32).clamp(0.,1.);
 let edge=(1.-(depth/12.).clamp(0.,1.)).powi(2);let glaze=(edge*(0.035+0.10*(1.-yf)*(1.-0.5*xf))+0.035*(1.-yf)).clamp(0.,0.18);reflect_core(p,coverage,glaze)
}
struct Frame{w:i32,h:i32,dc:H,bitmap:H,previous:H,bits:*mut u32,key:u64,island:Rect,full:u64,partial:u64,media_rev:u64,music:Rect,minute:u32,focus_seconds:u64,island_key:u64,skipped:u64}
impl Drop for Frame{fn drop(&mut self){unsafe{SelectObject(self.dc,self.previous);DeleteObject(self.bitmap);DeleteDC(self.dc);}}}
thread_local!{static FRAME:RefCell<Option<Frame>>=const{RefCell::new(None)};}
unsafe fn surface(w:i32,h:i32)->Option<Frame>{let dc=CreateCompatibleDC(0);if dc==0{return None}let info=Info{header:Header{size:40,width:w,height:-h,planes:1,bits:32,compression:0,size_image:(w*h*4)as U,x:0,y:0,used:0,important:0},color:0};let mut bits:*mut c_void=null_mut();let bitmap=CreateDIBSection(dc,&info,0,&mut bits,0,0);if bitmap==0||bits.is_null(){if bitmap!=0{DeleteObject(bitmap);}DeleteDC(dc);return None}let previous=SelectObject(dc,bitmap);Some(Frame{w,h,dc,bitmap,previous,bits:bits as *mut u32,key:0,island:Rect::default(),full:0,partial:0,media_rev:0,music:Rect::default(),minute:0,focus_seconds:0,island_key:u64::MAX,skipped:0})}
fn fingerprint()->u64{use std::hash::{Hash,Hasher};let mut h=std::collections::hash_map::DefaultHasher::new();STATE.with(|c|{let s=c.borrow();s.theme.hash(&mut h);s.habits.hash(&mut h);s.show_week.hash(&mut h);s.show_right.hash(&mut h);s.show_calendar.hash(&mut h);s.show_dash.hash(&mut h);discord_notice::covering_island().hash(&mut h);s.top_tabs.hash(&mut h);s.show_moon.hash(&mut h);s.show_focus.hash(&mut h);s.show_lyrics.hash(&mut h);s.clock_position.hash(&mut h);s.music_position.hash(&mut h);s.week_position.hash(&mut h);s.moon_position.hash(&mut h);s.calendar_position.hash(&mut h);s.focus_position.hash(&mut h);s.clock12.hash(&mut h);s.date_style.hash(&mut h);s.clock_style.hash(&mut h);s.hover_dock.hash(&mut h);s.hover_scale.to_bits().hash(&mut h);s.focus_end.is_some().hash(&mut h);});dockbar::enabled().hash(&mut h);glass::revision().hash(&mut h);h.finish()}
fn mask_rect(data:&mut[u32],w:i32,h:i32,r:Rect){
 if r.right<=r.left||r.bottom<=r.top{return}let radius=if r.bottom-r.top<70{(r.bottom-r.top)as f32*0.45}else{16.};let margin=radius.max(12.).ceil()as i32+1;
 for y in r.top.max(0)..r.bottom.min(h){
  let inner_y=y>=r.top+margin&&y<r.bottom-margin;let yf=((y-r.top)as f32/(r.bottom-r.top).max(1)as f32).clamp(0.,1.);let glaze=(0.035*(1.-yf)).clamp(0.,0.18);
  for x in r.left.max(0)..r.right.min(w){
   let i=(y*w+x)as usize;if inner_y&&x>=r.left+margin&&x<r.right-margin{data[i]=reflect_core(data[i]&0x00ffffff,1.,glaze);continue}
   let d=distance(x as f32+0.5,y as f32+0.5,r,radius);let coverage=(0.5-d).clamp(0.,1.);data[i]=if coverage>0.{reflect(data[i]&0x00ffffff,coverage,(-d).max(0.),r,x,y)}else{0};
  }
 }
}
fn mask_reference(data:&mut[u32],w:i32,h:i32,r:Rect){if r.right<=r.left||r.bottom<=r.top{return}let radius=if r.bottom-r.top<70{(r.bottom-r.top)as f32*0.45}else{16.};for y in r.top.max(0)..r.bottom.min(h){for x in r.left.max(0)..r.right.min(w){let d=distance(x as f32+0.5,y as f32+0.5,r,radius);let coverage=(0.5-d).clamp(0.,1.);let i=(y*w+x)as usize;data[i]=if coverage>0.{reflect(data[i]&0x00ffffff,coverage,(-d).max(0.),r,x,y)}else{0};}}}
pub(super) fn mask_bench()->bool{
 let mut oldms=0.;let mut newms=0.;let mut exact=true;
 for (w,h) in [(390,145),(550,224),(1010,50),(204,30),(200,120)]{let src=(0..w*h).map(|i|((i as u32).wrapping_mul(104729))&0xffffff).collect::<Vec<_>>();for _ in 0..5{let mut a=src.clone();let mut b=src.clone();let t=std::time::Instant::now();mask_reference(&mut a,w,h,rr(0,0,w,h));oldms+=t.elapsed().as_secs_f64()*1000.;let t=std::time::Instant::now();mask_rect(&mut b,w,h,rr(0,0,w,h));newms+=t.elapsed().as_secs_f64()*1000.;exact&=a==b;}}
 let _=fs::write("mask-bench.txt",format!("{} exact_pixel_equality={} old_ms={:.3} new_ms={:.3} speedup={:.2}x",if exact{"PASS"}else{"FAIL"},exact,oldms,newms,oldms/newms.max(0.0001)));exact
}

fn union_dirty(dst:&mut Option<Rect>,r:Rect){if r.right<=r.left||r.bottom<=r.top{return}*dst=Some(match *dst{None=>r,Some(a)=>Rect{left:a.left.min(r.left),top:a.top.min(r.top),right:a.right.max(r.right),bottom:a.bottom.max(r.bottom)}})}
unsafe fn upload_layer(hwnd:H,f:&Frame,dirty:Option<Rect>)->bool{let mut wr=Rect::default();GetWindowRect(hwnd,&mut wr);let origin=Point{x:wr.left,y:wr.top};let src=Point{x:0,y:0};let size=Size{cx:f.w,cy:f.h};let blend=Blend{op:0,flags:0,alpha:255,format:1};if let Some(r)=dirty{let info=LayerInfo{size:std::mem::size_of::<LayerInfo>()as U,dest_dc:0,dest:&origin,dimensions:&size,source_dc:f.dc,source:&src,key:0,blend:&blend,flags:2|8,dirty:&r};if UpdateLayeredWindowIndirect(hwnd,&info)!=0{return true}}UpdateLayeredWindow(hwnd,0,&origin,&size,f.dc,&src,0,&blend,2)!=0}
fn clear_rect(data:&mut[u32],w:i32,h:i32,r:Rect){let l=r.left.clamp(0,w);let right=r.right.clamp(0,w);if right<=l{return}for y in r.top.clamp(0,h)..r.bottom.clamp(0,h){data[(y*w+l)as usize..(y*w+right)as usize].fill(0);}}
fn island_key()->u64{use std::hash::{Hash,Hasher};let mut key=std::collections::hash_map::DefaultHasher::new();STATE.with(|s|{let s=s.borrow();s.control_anim.to_bits().hash(&mut key);s.control_tab.hash(&mut key);s.hover_top.hash(&mut key);s.top_hover_strength.to_bits().hash(&mut key);s.theme.hash(&mut key);if s.control_anim>=0.84{match s.control_tab{0=>{discord::revision().hash(&mut key);if discord::info().connected{discord::elapsed().hash(&mut key)}},1=>{media::revision().hash(&mut key);},2=>{audio::key().hash(&mut key);},3=>{s.focus_end.map(|t|t.saturating_duration_since(std::time::Instant::now()).as_secs()).hash(&mut key);},4=>{for t in &s.todos{t.text.hash(&mut key);t.done.hash(&mut key);}s.edit.hash(&mut key);s.editing.hash(&mut key);},_=>{}}}});glass::revision().hash(&mut key);key.finish()}
fn current_minute()->u32{let mut t=SysTime::default();unsafe{GetLocalTime(&mut t)};(t.day as u32)*1440+(t.hour as u32)*60+t.minute as u32}
fn focus_seconds()->u64{STATE.with(|s|s.borrow().focus_end.map(|i|i.saturating_duration_since(std::time::Instant::now()).as_secs()).unwrap_or(1500))}
unsafe fn redraw_card(f:&mut Frame,r:Rect,index:usize,scale:i32)->bool{
 let(w,h)=(f.w,f.h);if r.right<=r.left||r.bottom<=r.top{return true}let sw=(r.right-r.left)*scale;let sh=(r.bottom-r.top)*scale;let Some(hi)=surface(sw,sh)else{return false};
 STATE.with(|c|{let mut s=c.borrow_mut();s.hit.retain(|x|!(x.rect.left<r.right&&x.rect.right>r.left&&x.rect.top<r.bottom&&x.rect.bottom>r.top));let n=s.hit.len();desklook::render_card(hi.dc,w*scale,h*scale,&mut s,index);for hit in &mut s.hit[n..]{hit.rect.left=hit.rect.left/scale+r.left;hit.rect.top=hit.rect.top/scale+r.top;hit.rect.right=hit.rect.right/scale+r.left;hit.rect.bottom=hit.rect.bottom/scale+r.top;}});
 let data=std::slice::from_raw_parts_mut(f.bits,(w*h)as usize);clear_rect(data,w,h,r);SetStretchBltMode(f.dc,4);SetBrushOrgEx(f.dc,0,0,null_mut());StretchBlt(f.dc,r.left,r.top,r.right-r.left,r.bottom-r.top,hi.dc,0,0,sw,sh,0x00CC0020);mask_rect(data,w,h,r);true
}
unsafe fn full_frame(f:&mut Frame,scale:i32,key:u64)->bool{
 let(w,h)=(f.w,f.h);let ik=island_key();let data=std::slice::from_raw_parts_mut(f.bits,(w*h)as usize);data.fill(0);STATE.with(|c|c.borrow_mut().hit.clear());let rects=desklook::rects(w,h,STATE.with(|c|c.borrow().control_anim));for(index,r)in rects.iter().enumerate(){if !redraw_card(f,*r,index,scale){return false}}
 f.island=rects[9];f.music=rects[1];f.media_rev=media::revision();f.minute=current_minute();f.focus_seconds=focus_seconds();f.key=key;f.island_key=ik;f.full+=1;
 if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some(){let _=fs::write("diagnostic.txt",format!("glass_loaded={} icons_loaded={} media_session={} artwork_available={} native_widget_surfaces=true",glass::loaded(),dockapps::status(),media::info().available,!media::info().art.is_empty()));}true
}
unsafe fn island_frame(f:&mut Frame,scale:i32)->bool{
 let(w,h)=(f.w,f.h);let ik=island_key();let r=desklook::rects(w,h,STATE.with(|c|c.borrow().control_anim))[9];let sw=(r.right-r.left)*scale;let sh=(r.bottom-r.top)*scale;if sw<1||sh<1{return false}
 let hi=CreateCompatibleDC(f.dc);let bm=CreateCompatibleBitmap(f.dc,sw,sh);if hi==0||bm==0{if hi!=0{DeleteDC(hi);}if bm!=0{DeleteObject(bm);}return false}let old=SelectObject(hi,bm);fill(hi,rr(0,0,sw,sh),rgb(8,12,22),0);
 STATE.with(|c|{let mut s=c.borrow_mut();let prev=f.island;s.hit.retain(|x|!(x.rect.left<prev.right&&x.rect.right>prev.left&&x.rect.top<prev.bottom&&x.rect.bottom>prev.top));let n=s.hit.len();desklook::render_island(hi,w*scale,h*scale,&mut s,true);for hit in &mut s.hit[n..]{hit.rect.left=hit.rect.left/scale+r.left;hit.rect.top=hit.rect.top/scale+r.top;hit.rect.right=hit.rect.right/scale+r.left;hit.rect.bottom=hit.rect.bottom/scale+r.top;}});
 let data=std::slice::from_raw_parts_mut(f.bits,(w*h)as usize);clear_rect(data,w,h,f.island);SetStretchBltMode(f.dc,4);SetBrushOrgEx(f.dc,0,0,null_mut());StretchBlt(f.dc,r.left,r.top,r.right-r.left,r.bottom-r.top,hi,0,0,sw,sh,0x00CC0020);SelectObject(hi,old);DeleteObject(bm);DeleteDC(hi);mask_rect(data,w,h,r);f.island=r;f.island_key=ik;f.partial+=1;true
}
pub(super) unsafe fn paint(hwnd:H,w:i32,h:i32)->bool{if gpu_anim::active(){return true}
 if w<1||h<1{return false}let start=std::time::Instant::now();let theme=STATE.with(|s|s.borrow().theme);glass::refresh(w,h,theme,false);let key=fingerprint();
 FRAME.with(|cell|{let mut cache=cell.borrow_mut();if cache.as_ref().map(|x|x.w!=w||x.h!=h).unwrap_or(true){*cache=surface(w,h);}let Some(f)=cache.as_mut()else{return false};let full_scale=if w.saturating_mul(h)<=2_400_000{4}else if w.saturating_mul(h)<=4_000_000{2}else{1};let anim=STATE.with(|s|s.borrow().control_start.is_some());let partial=f.full>0&&(f.key==key||anim);let mut dirty=None;let ok=if partial{let mut good=true;if f.media_rev!=media::revision(){union_dirty(&mut dirty,f.music);good&=music_frame(f,full_scale);}let rects=desklook::rects(w,h,STATE.with(|c|c.borrow().control_anim));let minute=current_minute();if f.minute!=minute{for i in [0,4,5,8]{if rects[i].right>rects[i].left{union_dirty(&mut dirty,rects[i]);good&=redraw_card(f,rects[i],i,full_scale);}}f.minute=minute;}let focus=focus_seconds();if f.focus_seconds!=focus{if rects[6].right>rects[6].left{union_dirty(&mut dirty,rects[6]);good&=redraw_card(f,rects[6],6,full_scale);}f.focus_seconds=focus;}if f.island_key!=island_key(){union_dirty(&mut dirty,f.island);good&=island_frame(f,full_scale);union_dirty(&mut dirty,f.island);}good}else{full_frame(f,full_scale,key)};if !ok{return false}if partial&&dirty.is_none(){f.skipped+=1;return true}
 let ok=upload_layer(hwnd,f,dirty);
 if std::env::var_os("DOTA_DESK_DIAGNOSTICS").is_some()&&(!partial||f.partial%30==1){STATE.with(|c|{let s=c.borrow();let _=fs::write(s.dir.join("crystal-diagnostic.txt"),format!("per_pixel_alpha={ok} factor=4 full_frames={} island_frames={} skipped_frames={} last_ms={} last_type={}",f.full,f.partial,f.skipped,start.elapsed().as_millis(),if partial{"island-only"}else{"full"}));});}ok
 })
}
pub(super) unsafe fn steady_bench(hwnd:H)->bool{
 STATE.with(|s|{let mut s=s.borrow_mut();s.desktop=true;s.control=false;s.control_anim=0.;});if !paint(hwnd,1920,1032){return false}
 let n=50;let t=std::time::Instant::now();for _ in 0..n{if !paint(hwnd,1920,1032){return false}}let fast=t.elapsed().as_secs_f64()*1000.;
 let mut old=0.;let mut skipped=0;let ok=FRAME.with(|c|{let mut c=c.borrow_mut();let Some(f)=c.as_mut()else{return false};skipped=f.skipped;let t=std::time::Instant::now();for _ in 0..n{if !island_frame(f,4)||!upload_layer(hwnd,f,None){return false}}old=t.elapsed().as_secs_f64()*1000.;true});
 let exact=ok&&skipped>=n;let _=fs::write("idle-paint-bench.txt",format!("{} unchanged_skipped={}/{} old_render_ms={:.3} cached_check_ms={:.3} speedup={:.1}x",if exact{"PASS"}else{"FAIL"},skipped,n,old,fast,old/fast.max(0.00001)));exact
}
pub(super) unsafe fn voice_preview()->bool{
 discord::preview();let (w,h)=(11520,6192);let dc=CreateCompatibleDC(0);let mut bits:*mut c_void=null_mut();let info=Info{header:Header{size:40,width:w,height:-h,planes:1,bits:32,compression:0,size_image:(w*h*4)as U,x:0,y:0,used:0,important:0},color:0};let bmp=CreateDIBSection(dc,&info,0,&mut bits,0,0);if dc==0||bmp==0||bits.is_null(){return false}let old=SelectObject(dc,bmp);
 STATE.with(|c|{let mut s=c.borrow_mut();s.desktop=true;s.control=true;s.control_anim=1.;s.control_tab=0;desklook::render(dc,w,h,&mut s);});
 let q=desklook::rects(w,h,1.)[9];let ww=q.right-q.left;let hh=q.bottom-q.top;let pixels=std::slice::from_raw_parts(bits as *const u32,(w*h)as usize);let mut out=Vec::with_capacity(54+(ww*hh*4)as usize);out.extend_from_slice(b"BM");out.extend_from_slice(&(54+(ww*hh*4)as u32).to_le_bytes());out.extend_from_slice(&[0;4]);out.extend_from_slice(&54u32.to_le_bytes());out.extend_from_slice(&40u32.to_le_bytes());out.extend_from_slice(&ww.to_le_bytes());out.extend_from_slice(&(-hh).to_le_bytes());out.extend_from_slice(&1u16.to_le_bytes());out.extend_from_slice(&32u16.to_le_bytes());out.extend_from_slice(&[0;24]);for y in q.top..q.bottom{for x in q.left..q.right{out.extend_from_slice(&(pixels[(y*w+x)as usize]&0xFFFFFF).to_le_bytes());}}let ok=fs::write("voice-design-sample.bmp",out).is_ok();SelectObject(dc,old);DeleteObject(bmp);DeleteDC(dc);ok
}





pub(super) unsafe fn animation_bench()->bool{
 let (w,h)=(1920,1032);discord::preview();let t=std::time::Instant::now();let Some(mut frame)=surface(w,h)else{return false};STATE.with(|c|{let mut s=c.borrow_mut();s.desktop=true;s.control=true;s.control_anim=1.;s.control_tab=0;});glass::refresh(w,h,0,false);if !full_frame(&mut frame,4,fingerprint()){return false}let full_ms=t.elapsed().as_secs_f64()*1000.;let mut times=Vec::new();for i in 0..36{let x=(i%18)as f32/17.;STATE.with(|c|{let mut s=c.borrow_mut();s.control_anim=if i<18{x}else{1.-x};});let t=std::time::Instant::now();if !island_frame(&mut frame,4){return false}times.push(t.elapsed().as_secs_f64()*1000.);}
 times.sort_by(|a,b|a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));let med=times[times.len()/2];let p90=times[times.len()*9/10];fs::write("animation-bench.txt",format!("Full redraw: {:.1} ms | Island-only 4x: median {:.1} ms, p90 {:.1} ms | {} frames | Offscreen benchmark only",full_ms,med,p90,times.len())).is_ok()
}

pub(super) struct PanelPixels{pub w:i32,pub h:i32,pub pixels:Vec<u32>}
pub(super) unsafe fn panel_pixels(w:i32,h:i32,amount:f32)->Option<PanelPixels>{
 let r=desklook::rects(w,h,amount)[9];let pw=r.right-r.left;let ph=r.bottom-r.top;let scale=4;let(mut hi,mut native)=(surface(pw*scale,ph*scale)?,surface(pw,ph)?);fill(hi.dc,rr(0,0,hi.w,hi.h),rgb(8,12,22),0);
 STATE.with(|c|{let mut s=c.borrow_mut();let old=s.control_anim;let hits=std::mem::take(&mut s.hit);s.control_anim=amount;desklook::render_island(hi.dc,w*scale,h*scale,&mut s,true);s.hit=hits;s.control_anim=old;});
 SetStretchBltMode(native.dc,4);SetBrushOrgEx(native.dc,0,0,null_mut());StretchBlt(native.dc,0,0,pw,ph,hi.dc,0,0,hi.w,hi.h,0x00CC0020);let data=std::slice::from_raw_parts_mut(native.bits,(pw*ph)as usize);mask_rect(data,pw,ph,rr(0,0,pw,ph));Some(PanelPixels{w:pw,h:ph,pixels:data.to_vec()})
}
pub(super) unsafe fn erase_island(hwnd:H)->bool{FRAME.with(|c|{let mut c=c.borrow_mut();let Some(f)=c.as_mut()else{return false};let data=std::slice::from_raw_parts_mut(f.bits,(f.w*f.h)as usize);clear_rect(data,f.w,f.h,f.island);f.island_key=u64::MAX;upload_layer(hwnd,f,Some(f.island))})}


pub(super) unsafe fn dock_update(hwnd:H,bar:Rect,width:i32)->bool{
 let w=bar.right-bar.left;let h=bar.bottom-bar.top;if w<1||h<1||width>w{return false}let scale=4;let ph=50;let dx=(w-width)/2;let dy=(h-ph)/2;
 let Some(full)=surface(w,h)else{return false};let Some(hi)=surface(width*scale,ph*scale)else{return false};
 let theme=STATE.with(|s|s.borrow().theme);glass::refresh(GetSystemMetrics(0),GetSystemMetrics(1),theme,false);
 let screen=rr((bar.left+dx)*scale,(bar.top+dy)*scale,width*scale,ph*scale);
 dockbar::render(hi.dc,screen,scale,width*scale,ph*scale);
 let data=std::slice::from_raw_parts_mut(full.bits,(w*h)as usize);data.fill(0);SetStretchBltMode(full.dc,4);SetBrushOrgEx(full.dc,0,0,null_mut());StretchBlt(full.dc,dx,dy,width,ph,hi.dc,0,0,width*scale,ph*scale,0x00CC0020);mask_rect(data,w,h,rr(dx,dy,width,ph));
 let origin=Point{x:bar.left,y:bar.top};let src=Point{x:0,y:0};let size=Size{cx:w,cy:h};let blend=Blend{op:0,flags:0,alpha:255,format:1};UpdateLayeredWindow(hwnd,0,&origin,&size,full.dc,&src,0,&blend,2)!=0
}

unsafe fn music_frame(f:&mut Frame,scale:i32)->bool{
 let(w,h)=(f.w,f.h);let r=f.music;let sw=(r.right-r.left)*scale;let sh=(r.bottom-r.top)*scale;if sw<1||sh<1{f.media_rev=media::revision();return true}
 let Some(hi)=surface(sw,sh)else{return false};STATE.with(|c|{let mut s=c.borrow_mut();s.hit.retain(|x|!(x.rect.left<r.right&&x.rect.right>r.left&&x.rect.top<r.bottom&&x.rect.bottom>r.top));let n=s.hit.len();desklook::render_music(hi.dc,w*scale,h*scale,&mut s,true);for hit in &mut s.hit[n..]{hit.rect.left=hit.rect.left/scale+r.left;hit.rect.top=hit.rect.top/scale+r.top;hit.rect.right=hit.rect.right/scale+r.left;hit.rect.bottom=hit.rect.bottom/scale+r.top;}});
 let data=std::slice::from_raw_parts_mut(f.bits,(w*h)as usize);clear_rect(data,w,h,r);SetStretchBltMode(f.dc,4);SetBrushOrgEx(f.dc,0,0,null_mut());StretchBlt(f.dc,r.left,r.top,r.right-r.left,r.bottom-r.top,hi.dc,0,0,sw,sh,0x00CC0020);mask_rect(data,w,h,r);f.media_rev=media::revision();true
}
pub(super) unsafe fn theme_selftest()->bool{
 let(w,h)=(1920,1032);discord::preview();let Some(mut f)=surface(w,h)else{return false};STATE.with(|s|{let mut s=s.borrow_mut();s.desktop=true;s.control=true;s.control_anim=1.;s.show_week=false;s.show_right=true;});glass::refresh(w,h,0,false);
 let start=std::time::Instant::now();if !full_frame(&mut f,4,fingerprint()){return false}let full=start.elapsed().as_secs_f64()*1000.;let mut panels=Vec::new();let mut times=Vec::new();let mut ok=true;
 for tab in 0..8{STATE.with(|s|s.borrow_mut().control_tab=tab);let start=std::time::Instant::now();if let Some(px)=panel_pixels(w,h,1.){let count=px.pixels.iter().filter(|p|**p>>24>200).count();if count < (px.w*px.h/2)as usize{ok=false}panels.push(px);times.push(start.elapsed().as_secs_f64()*1000.);}else{ok=false;}}
 let start=std::time::Instant::now();ok&=music_frame(&mut f,4);let music_ms=start.elapsed().as_secs_f64()*1000.;let data=std::slice::from_raw_parts(f.bits,(w*h)as usize);let captured=data.iter().filter(|p|**p>>24>200).count();ok&=captured>100_000;
 if panels.len()==8{let pw=panels[0].w;let ph=panels[0].h;let(sw,sh)=(pw*2,ph*4);let mut out=Vec::with_capacity(54+(sw*sh*4)as usize);out.extend(b"BM");out.extend(((54+sw*sh*4)as u32).to_le_bytes());out.extend([0;4]);out.extend(54u32.to_le_bytes());out.extend(40u32.to_le_bytes());out.extend(sw.to_le_bytes());out.extend((-sh).to_le_bytes());out.extend(1u16.to_le_bytes());out.extend(32u16.to_le_bytes());out.extend([0;24]);for y in 0..sh{for x in 0..sw{let i=(y/ph*2+x/pw)as usize;let p=panels[i].pixels[((y%ph)*pw+x%pw)as usize];out.extend((p&0xffffff).to_le_bytes());}}let _=fs::write("theme-selftest.bmp",out);}
 let m=media::info();let _=fs::write("theme-selftest.txt",format!("{} tabs={} full_ms={:.1} music_only_ms={:.1} panel_max_ms={:.1} media_available={} artwork_available={} session_type={} ",if ok{"PASS"}else{"FAIL"},panels.len(),full,music_ms,times.into_iter().fold(0f64,f64::max),m.available,!m.art.is_empty(),if m.source.is_empty(){"none"}else{m.source.as_str()}));ok
}

pub(super) unsafe fn popup_render(hwnd:H,w:i32,h:i32,draw:impl FnOnce(H,i32))->bool{popup_render_scaled(hwnd,w,h,2,draw)}
pub(super) unsafe fn popup_render_scaled(hwnd:H,w:i32,h:i32,scale:i32,draw:impl FnOnce(H,i32))->bool{
 let Some(f)=surface(w,h)else{return false};let Some(hi)=surface(w*scale,h*scale)else{return false};
 let mut wr=Rect::default();GetWindowRect(hwnd,&mut wr);let theme=STATE.with(|s|s.borrow().theme);let sw=GetSystemMetrics(0);let sh=GetSystemMetrics(1);glass::refresh(sw,sh,theme,false);
 let screen=rr(wr.left*scale,wr.top*scale,w*scale,h*scale);glass::island_gradient(hi.dc,rr(0,0,w*scale,h*scale),screen,sw*scale,sh*scale,theme,28*scale);
 draw(hi.dc,scale);SetStretchBltMode(f.dc,4);SetBrushOrgEx(f.dc,0,0,null_mut());StretchBlt(f.dc,0,0,w,h,hi.dc,0,0,w*scale,h*scale,0x00CC0020);let data=std::slice::from_raw_parts_mut(f.bits,(w*h)as usize);mask_rect(data,w,h,rr(0,0,w,h));upload_layer(hwnd,&f,None)
}

#[link(name="msimg32")]extern "system" {fn AlphaBlend(dst:H,x:i32,y:i32,w:i32,h:i32,src:H,sx:i32,sy:i32,sw:i32,sh:i32,blend:Blend)->i32;}
pub(super) unsafe fn paste_alpha(dc:H,x:i32,y:i32,w:i32,h:i32,bytes:&[u8])->bool{
 if w<1||h<1||w>8192||h>2048||bytes.len()!=(w as usize)*(h as usize)*4{return false;}
 let Some(f)=surface(w,h)else{return false};std::ptr::copy_nonoverlapping(bytes.as_ptr(),f.bits as *mut u8,bytes.len());
 AlphaBlend(dc,x,y,w,h,f.dc,0,0,w,h,Blend{op:0,flags:0,alpha:255,format:1})!=0
}
pub(super) unsafe fn clock_styles_test()->bool{
 use std::hash::{Hash,Hasher};
 let(w,h)=(1920,1080);let Some(mut f)=surface(w,h)else{return false};STATE.with(|s|{let mut s=s.borrow_mut();s.desktop=true;s.control=false;s.control_anim=0.;s.clock_position=0;s.music_position=2;s.show_week=false;s.show_right=false;s.show_dash=false;});glass::refresh(w,h,0,false);
 let mut images=Vec::new();let mut hashes=std::collections::HashSet::new();let mut ok=true;let r=desklook::rects(w,h,0.)[0];let cw=r.right-r.left;let ch=r.bottom-r.top;
 if cw<1||ch<1{return false}
 for i in 0..6{STATE.with(|s|s.borrow_mut().clock_style=i);if !redraw_card(&mut f,r,0,4){ok=false;break;}let data=std::slice::from_raw_parts(f.bits,(w*h)as usize);let mut p=Vec::new();for y in r.top..r.bottom{p.extend_from_slice(&data[(y*w+r.left)as usize..(y*w+r.right)as usize]);}let mut hash=std::collections::hash_map::DefaultHasher::new();p.hash(&mut hash);hashes.insert(hash.finish());ok&=p.iter().filter(|v|**v>>24>100).count()>(cw*ch/2)as usize;images.push(p);}
 if images.len()==6{let(sw,sh)=(cw*2,ch*3);let mut out=Vec::with_capacity(54+(sw*sh*4)as usize);out.extend(b"BM");out.extend(((54+sw*sh*4)as u32).to_le_bytes());out.extend([0;4]);out.extend(54u32.to_le_bytes());out.extend(40u32.to_le_bytes());out.extend(sw.to_le_bytes());out.extend((-sh).to_le_bytes());out.extend(1u16.to_le_bytes());out.extend(32u16.to_le_bytes());out.extend([0;24]);for y in 0..sh{for x in 0..sw{let i=(y/ch*2+x/cw)as usize;let p=images[i][((y%ch)*cw+x%cw)as usize];out.extend((p&0xffffff).to_le_bytes());}}let _=fs::write("clock-styles-test.bmp",out);}
 ok&=hashes.len()==6;let _=fs::write("clock-styles-test.txt",format!("{} styles={} distinct={}",if ok{"PASS"}else{"FAIL"},images.len(),hashes.len()));ok
}