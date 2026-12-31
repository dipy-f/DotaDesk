//! DotaDesk only. No updates are fetched without a locally configured HTTPS channel and a signed manifest.
use smooth_core::release::{Release,Version,Note,LARGEST};
use serde_json::Value;
use std::{path::PathBuf,sync::{Mutex,OnceLock}};
use windows::Win32::Security::Cryptography::*;
const PUBLIC_KEY:&[u8]=include_bytes!("dota-update-public.blob");
static PROOF:OnceLock<Mutex<Option<(Release,String)>>>=OnceLock::new();
fn proof_store()->&'static Mutex<Option<(Release,String)>>{PROOF.get_or_init(||Mutex::new(None))}
pub fn https_url(s:&str)->bool{
 if s.len()>2048||!s.starts_with("https://")||s.bytes().any(|c|c.is_ascii_control()||c==b' '||c==b'\\'){return false}
 let host=s[8..].split(['/', '?','#']).next().unwrap_or("");!host.is_empty()&&!host.contains('@')&&!host.starts_with('.')&&!host.ends_with('.')
}
pub fn channel()->Option<String>{let p=std::env::current_exe().ok()?.parent()?.join("DotaDesk.update-url.txt");if std::fs::metadata(&p).ok()?.len()>2048{return None}let s=std::fs::read_to_string(p).ok()?.trim().to_owned();https_url(&s).then_some(s)}
fn unhex(s:&str)->Option<Vec<u8>>{if s.len()%2!=0||s.len()>2048||!s.bytes().all(|b|b.is_ascii_hexdigit()){return None}s.as_bytes().chunks_exact(2).map(|b|u8::from_str_radix(std::str::from_utf8(b).ok()?,16).ok()).collect()}
fn verified(payload:&[u8],sig:&[u8])->bool{if sig.len()!=384||payload.len()>48*1024{return false}unsafe{
 let mut hash=[0u8;32];if !BCryptHash(BCRYPT_SHA256_ALG_HANDLE,None,payload,&mut hash).is_ok(){return false}
 let mut alg=BCRYPT_ALG_HANDLE::default();if !BCryptOpenAlgorithmProvider(&mut alg,BCRYPT_RSA_ALGORITHM,None,BCRYPT_OPEN_ALGORITHM_PROVIDER_FLAGS(0)).is_ok(){return false;}
 let mut key=BCRYPT_KEY_HANDLE::default();let ok=if BCryptImportKeyPair(alg,None,BCRYPT_RSAPUBLIC_BLOB,&mut key,PUBLIC_KEY,0).is_ok(){let pad=BCRYPT_PKCS1_PADDING_INFO{pszAlgId:BCRYPT_SHA256_ALGORITHM};let ok=BCryptVerifySignature(key,Some((&pad as *const BCRYPT_PKCS1_PADDING_INFO).cast()),&hash,sig,BCRYPT_PAD_PKCS1).is_ok();let _=BCryptDestroyKey(key);ok}else{false};let _=BCryptCloseAlgorithmProvider(alg,0);ok
}}
pub fn verify(envelope:&str)->Option<Release>{
 if envelope.len()>64*1024{return None}let e:Value=serde_json::from_str(envelope).ok()?;let payload=e.get("payload")?.as_str()?;let sig=unhex(e.get("signature")?.as_str()?)?;if !verified(payload.as_bytes(),&sig){return None}
 let v:Value=serde_json::from_str(payload).ok()?;if v.get("app")?.as_str()? != "DotaDesk"||v.get("arch")?.as_str()? != if cfg!(target_arch="aarch64"){"arm64"}else{"x64"}{return None}
 let version=Version::parse(v.get("version")?.as_str()?)?;let url=v.get("url")?.as_str()?.to_owned();let page=v.get("page")?.as_str()?.to_owned();let sum=v.get("sha256")?.as_str()?.to_ascii_lowercase();let size=v.get("size")?.as_u64()?;
 if !https_url(&url)||!https_url(&page)||!url.split('?').next().unwrap_or("").to_ascii_lowercase().ends_with(".exe")||sum.len()!=64||!sum.bytes().all(|b|b.is_ascii_hexdigit())||!(1..=LARGEST).contains(&size){return None;}
 let notes=v.get("notes").and_then(Value::as_array).map(|a|a.iter().filter_map(|s|s.as_str()).take(20).map(|s|Note::Item(s.chars().filter(|c|!c.is_control()).take(350).collect())).collect()).unwrap_or_default();
 Some(Release{version,notes,url,size,sum,page})
}
pub fn remember(envelope:String)->Option<Release>{let r=verify(&envelope)?;if r.version<=Version::own(){return None;}let mut p=proof_store().lock().ok()?;*p=Some((r.clone(),envelope));Some(r)}
pub fn proof(r:&Release)->Option<String>{if r.version<=Version::own(){return None;}proof_store().lock().ok()?.as_ref().filter(|(known,_)|known==r).map(|(_,body)|body.clone())}
pub fn journal(exe:&std::path::Path)->PathBuf{exe.with_extension("update-signed.json")}
pub fn check_file(path:&std::path::Path)->bool{let Ok(meta)=std::fs::metadata(path)else{return false};if meta.len()>64*1024{return false}std::fs::read_to_string(path).ok().and_then(|s|verify(&s)).is_some()}