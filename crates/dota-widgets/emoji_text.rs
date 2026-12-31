use super::*;
use windows_modern::{core::w,Win32::{Graphics::{Direct2D::*,Direct2D::Common::*,DirectWrite::*,Imaging::*,Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM},System::Com::{CoCreateInstance,CLSCTX_INPROC_SERVER}}};
pub(super) fn has_emoji(text:&str)->bool{text.chars().any(|c|matches!(c as u32,0x1f000..=0x1faff|0x2600..=0x27bf|0xfe0f|0x20e3))}
unsafe fn raster(text:&str,w:i32,h:i32,size:i32,weight:i32,color:U)->windows_modern::core::Result<Vec<u8>>{
 let dwrite:IDWriteFactory=DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
 let factory:ID2D1Factory=D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED,None)?;
 let wic:IWICImagingFactory=CoCreateInstance(&CLSID_WICImagingFactory,None,CLSCTX_INPROC_SERVER)?;
 let bitmap=wic.CreateBitmap(w as u32,h as u32,&GUID_WICPixelFormat32bppPBGRA,WICBitmapCacheOnLoad)?;
 let props=D2D1_RENDER_TARGET_PROPERTIES{r#type:D2D1_RENDER_TARGET_TYPE_DEFAULT,pixelFormat:D2D1_PIXEL_FORMAT{format:DXGI_FORMAT_B8G8R8A8_UNORM,alphaMode:D2D1_ALPHA_MODE_PREMULTIPLIED},dpiX:96.,dpiY:96.,usage:D2D1_RENDER_TARGET_USAGE_NONE,minLevel:D2D1_FEATURE_LEVEL_DEFAULT};
 let target=factory.CreateWicBitmapRenderTarget(&bitmap,&props)?;
 let format=dwrite.CreateTextFormat(w!("Segoe UI"),None,DWRITE_FONT_WEIGHT(weight),DWRITE_FONT_STYLE_NORMAL,DWRITE_FONT_STRETCH_NORMAL,size as f32,w!("en-US"))?;
 format.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP)?;
 let utf16:Vec<u16>=text.encode_utf16().collect();let layout=dwrite.CreateTextLayout(&utf16,&format,w as f32,h as f32)?;
 let col=D2D1_COLOR_F{r:(color&255)as f32/255.,g:((color>>8)&255)as f32/255.,b:((color>>16)&255)as f32/255.,a:1.};
 let brush=target.CreateSolidColorBrush(&col,None)?;
 target.BeginDraw();target.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
 target.Clear(Some(&D2D1_COLOR_F{r:0.,g:0.,b:0.,a:0.}));
 target.DrawTextLayout(windows_numerics::Vector2{X:0.,Y:0.},&layout,&brush,D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT|D2D1_DRAW_TEXT_OPTIONS_CLIP);
 target.EndDraw(None,None)?;
 let mut pixels=vec![0u8;w as usize*h as usize*4];bitmap.CopyPixels(std::ptr::null(),w as u32*4,&mut pixels)?;Ok(pixels)
}
pub(super) unsafe fn draw(dc:H,x:i32,y:i32,w:i32,text:&str,size:i32,weight:i32,color:U)->bool{
 if !has_emoji(text)||w<1||w>8192||size<8||size>160{return false;}let h=(size*2).clamp(16,320);
 if let Ok(bytes)=raster(text,w,h,size,weight,color){return crystal::paste_alpha(dc,x,y,w,h,&bytes);}false
}