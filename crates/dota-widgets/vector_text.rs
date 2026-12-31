use super::*;
use std::sync::OnceLock;
#[repr(C)] struct Startup{version:u32,debug:usize,suppress_thread:i32,suppress_codecs:i32}
#[repr(C)] struct FRect{x:f32,y:f32,w:f32,h:f32}
#[link(name="kernel32")]extern "system"{fn LoadLibraryExW(name:*const u16,file:H,flags:U)->H;fn GetProcAddress(m:H,name:*const u8)->*const c_void;}
macro_rules! make_api {($($n:ident($($arg:ident:$t:ty),*)->$ret:ty;)*)=>{#[allow(non_snake_case)]struct Api{$($n:unsafe extern "system" fn($($t),*)->$ret,)*}impl Api{unsafe fn load()->Option<Self>{let m=LoadLibraryExW(wide("gdiplus.dll").as_ptr(),0,0x800);if m==0{return None}Some(Self{$($n:{let p=GetProcAddress(m,concat!(stringify!($n),"\0").as_ptr());if p.is_null(){return None;}std::mem::transmute::<*const c_void,unsafe extern "system" fn($($t),*)->$ret>(p)},)*})}}};}
make_api!{
 GdiplusStartup(token:*mut usize,input:*const Startup,output:*mut c_void)->i32;
 GdipCreateFromHDC(dc:H,g:*mut H)->i32;
 GdipDeleteGraphics(g:H)->i32;
 GdipSetTextRenderingHint(g:H,hint:i32)->i32;
 GdipSetSmoothingMode(g:H,mode:i32)->i32;
 GdipSetPixelOffsetMode(g:H,mode:i32)->i32;
 GdipCreateFontFamilyFromName(name:*const u16,collection:H,f:*mut H)->i32;
 GdipDeleteFontFamily(f:H)->i32;
 GdipCreateFont(f:H,size:f32,style:i32,unit:i32,out:*mut H)->i32;
 GdipDeleteFont(f:H)->i32;
 GdipCreateSolidFill(argb:u32,b:*mut H)->i32;
 GdipCreatePen1(argb:u32,width:f32,unit:i32,pen:*mut H)->i32;
 GdipDeletePen(pen:H)->i32;
 GdipSetPenStartCap(pen:H,cap:i32)->i32;
 GdipSetPenEndCap(pen:H,cap:i32)->i32;
 GdipSetPenLineJoin(pen:H,join:i32)->i32;
 GdipDrawLines(g:H,pen:H,pts:*const FPoint,n:i32)->i32;
 GdipDrawArc(g:H,pen:H,x:f32,y:f32,w:f32,h:f32,start:f32,sweep:f32)->i32;
 GdipDrawEllipse(g:H,pen:H,x:f32,y:f32,w:f32,h:f32)->i32;
 GdipFillEllipse(g:H,brush:H,x:f32,y:f32,w:f32,h:f32)->i32;
 GdipDeleteBrush(b:H)->i32;
 GdipFillEllipseI(g:H,brush:H,x:i32,y:i32,w:i32,h:i32)->i32;
 GdipCreateStringFormat(flags:i32,lang:u16,s:*mut H)->i32;
 GdipSetStringFormatAlign(s:H,align:i32)->i32;
 GdipDeleteStringFormat(s:H)->i32;
 GdipDrawString(g:H,text:*const u16,len:i32,font:H,rect:*const FRect,fmt:H,brush:H)->i32;
}
static API:OnceLock<Option<Api>>=OnceLock::new();
struct FontEntry{family:String,size:i32,bold:bool,font:H}
impl Drop for FontEntry{fn drop(&mut self){if let Some(a)=API.get().and_then(|x|x.as_ref()){unsafe{(a.GdipDeleteFont)(self.font);}}}}
thread_local!{static FONTS:RefCell<std::collections::VecDeque<FontEntry>>=const{RefCell::new(std::collections::VecDeque::new())};}
unsafe fn font_for(a:&Api,family:&str,size:i32,bold:bool)->Option<H>{
 FONTS.with(|c|{let mut c=c.borrow_mut();if let Some(i)=c.iter().position(|f|f.family==family&&f.size==size&&f.bold==bold){let f=c.remove(i)?;let h=f.font;c.push_back(f);return Some(h)}
 let mut fam=0;let mut font=0;let name=wide(family);if (a.GdipCreateFontFamilyFromName)(name.as_ptr(),0,&mut fam)!=0||fam==0{return None}
 let ok=(a.GdipCreateFont)(fam,size.max(8)as f32,if bold{1}else{0},2,&mut font)==0&&font!=0;(a.GdipDeleteFontFamily)(fam);if !ok{return None}
 c.push_back(FontEntry{family:family.to_owned(),size,bold,font});while c.len()>32{c.pop_front();}Some(font)})
}
pub(super) unsafe fn text(dc:H,x:i32,y:i32,s:&str,size:i32,weight:i32,c:U,align:i32,family:&str)->bool{
 if s.is_empty(){return true}
 let Some(a)=get_api()else{return false;};
 let(mut g,mut brush,mut fmt)=(0,0,0);let Some(font)=font_for(a,family,size,weight>=600)else{return false};
 let utf16:Vec<u16>=s.encode_utf16().collect();
 let mut ok=false;
 if (a.GdipCreateFromHDC)(dc,&mut g)==0&&g!=0{(a.GdipSetTextRenderingHint)(g,4);(a.GdipSetSmoothingMode)(g,4);(a.GdipSetPixelOffsetMode)(g,2);
 let r=c&255;let gr=(c>>8)&255;let b=(c>>16)&255;
 if (a.GdipCreateSolidFill)(0xff000000|(r<<16)|(gr<<8)|b,&mut brush)==0&&brush!=0&&(a.GdipCreateStringFormat)(0x5000,0,&mut fmt)==0&&fmt!=0{
 (a.GdipSetStringFormatAlign)(fmt,align.clamp(0,2));
 let ww=(size.max(9)*400)as f32;let left=match align{1=>x as f32-ww/2.,2=>x as f32-ww,_=>x as f32-size as f32*0.08};
 let rect=FRect{x:left,y:y as f32-size as f32*0.075,w:ww,h:(size.max(9)*3)as f32};
 ok=(a.GdipDrawString)(g,utf16.as_ptr(),utf16.len()as i32,font,&rect,fmt,brush)==0;
 }}
 if fmt!=0{(a.GdipDeleteStringFormat)(fmt);}if brush!=0{(a.GdipDeleteBrush)(brush);}if g!=0{(a.GdipDeleteGraphics)(g);}ok
}


unsafe fn get_api()->Option<&'static Api>{API.get_or_init(||{let a=Api::load()?;let mut token=0;if (a.GdiplusStartup)(&mut token,&Startup{version:1,debug:0,suppress_thread:0,suppress_codecs:1},null_mut())==0{Some(a)}else{None}}).as_ref()}
pub(super) unsafe fn ellipses(dc:H,rs:&[Rect],col:U)->bool{
 let Some(a)=get_api()else{return false;};let(mut gr,mut brush)=(0,0);let mut ok=false;
 if (a.GdipCreateFromHDC)(dc,&mut gr)==0&&gr!=0{(a.GdipSetSmoothingMode)(gr,4);(a.GdipSetPixelOffsetMode)(gr,2);let rgb=0xff000000|((col&255)<<16)|(col&0xff00)|((col>>16)&255);if (a.GdipCreateSolidFill)(rgb,&mut brush)==0&&brush!=0{ok=rs.iter().all(|r|(a.GdipFillEllipseI)(gr,brush,r.left,r.top,r.right-r.left,r.bottom-r.top)==0);}}
 if brush!=0{(a.GdipDeleteBrush)(brush);}if gr!=0{(a.GdipDeleteGraphics)(gr);}ok
}

#[repr(C)]struct FPoint{x:f32,y:f32}
pub(super) unsafe fn island_icon(dc:H,cx:i32,cy:i32,size:i32,index:usize,col:U)->bool{
 let Some(a)=get_api()else{return false;};let(mut gr,mut pen,mut brush)=(0,0,0);let k=size.max(8)as f32/24.;let x=cx as f32-size as f32/2.;let y=cy as f32-size as f32/2.;let argb=0xff000000|((col&255)<<16)|(col&0xff00)|((col>>16)&255);
 if (a.GdipCreateFromHDC)(dc,&mut gr)!=0||gr==0{return false}if (a.GdipCreatePen1)(argb,(k*1.75).max(1.),2,&mut pen)!=0||pen==0{(a.GdipDeleteGraphics)(gr);return false;}
 (a.GdipSetSmoothingMode)(gr,4);(a.GdipSetPixelOffsetMode)(gr,2);(a.GdipSetPenStartCap)(pen,2);(a.GdipSetPenEndCap)(pen,2);(a.GdipSetPenLineJoin)(pen,2);
 let mut ok=true;let mut line=|ps:&[(f32,f32)]|{let v:Vec<FPoint>=ps.iter().map(|&(px,py)|FPoint{x:x+px*k,y:y+py*k}).collect();ok&=(a.GdipDrawLines)(gr,pen,v.as_ptr(),v.len() as i32)==0;};
 match index{
 0=>{line(&[(7.,3.),(5.,3.),(3.,6.),(4.,10.),(7.,15.),(11.,19.),(15.,21.),(18.,20.),(21.,17.),(17.,13.),(14.,15.),(11.,13.),(9.,10.),(11.,7.),(7.,3.)]);},
 1=>{line(&[(10.,18.),(10.,3.),(20.,6.),(20.,9.),(10.,6.)]);},
 2=>{line(&[(3.,9.),(7.,9.),(12.,5.),(12.,19.),(7.,15.),(3.,15.),(3.,9.)]);},
 3=>{line(&[(9.,2.),(15.,2.)]);line(&[(18.,4.),(20.,6.)]);line(&[(12.,8.),(12.,12.)]);},
 4=>{for q in [5.,12.,19.]{line(&[(3.,q),(5.,q+2.),(8.,q-2.)]);line(&[(11.,q),(21.,q)]);}},
 5=>{line(&[(5.,5.),(10.,5.),(10.,3.),(14.,3.),(14.,5.),(19.,5.),(19.,20.),(5.,20.),(5.,5.)]);line(&[(8.,8.),(16.,8.)]);line(&[(8.,12.),(16.,12.)]);line(&[(8.,16.),(14.,16.)]);},
 6=>{line(&[(3.,6.),(9.,6.),(11.,8.),(21.,8.),(21.,19.),(3.,19.),(3.,6.)]);},
 8=>{line(&[(6.,6.),(18.,18.)]);line(&[(18.,6.),(6.,18.)]);},_=>{}
 }
 drop(line);
 let arc=|xx:f32,yy:f32,ww:f32,hh:f32,start:f32,sweep:f32|(a.GdipDrawArc)(gr,pen,x+xx*k,y+yy*k,ww*k,hh*k,start,sweep)==0;
 match index {1=>{ok&=(a.GdipDrawEllipse)(gr,pen,x+4.*k,y+15.*k,6.*k,5.*k)==0;},2=>{ok&=arc(10.,7.,10.,10.,-60.,120.);ok&=arc(9.,3.,16.,18.,-60.,120.);},3=>{ok&=(a.GdipDrawEllipse)(gr,pen,x+4.*k,y+5.*k,16.*k,16.*k)==0;},7=>{if (a.GdipCreateSolidFill)(argb,&mut brush)==0&&brush!=0{for (xx,yy) in [(5.,5.),(14.,5.),(5.,14.),(14.,14.)]{ok&=(a.GdipFillEllipse)(gr,brush,x+xx*k,y+yy*k,5.*k,5.*k)==0;}}else{ok=false}},_=>{}}
 if brush!=0{(a.GdipDeleteBrush)(brush);}(a.GdipDeletePen)(pen);(a.GdipDeleteGraphics)(gr);ok
}
