//! DotaDesk only. The official HTTPS channel is built in; an explicit valid override can replace it. All releases require a signed manifest.
use smooth_core::release::{Release,Version,Note,LARGEST};
use serde_json::Value;
use std::{io::Read,path::{Path,PathBuf},sync::{Mutex,OnceLock}};
use windows::Win32::Security::Cryptography::*;
const PUBLIC_KEY:&[u8]=include_bytes!("dota-update-public.blob");
static PROOF:OnceLock<Mutex<Option<(Release,String)>>>=OnceLock::new();
fn proof_store()->&'static Mutex<Option<(Release,String)>>{PROOF.get_or_init(||Mutex::new(None))}
pub fn https_url(s:&str)->bool{
 if s.len()>2048||!s.starts_with("https://")||s.bytes().any(|c|c.is_ascii_control()||c==b' '||c==b'\\'){return false}
 let host=s[8..].split(['/', '?','#']).next().unwrap_or("");!host.is_empty()&&!host.contains('@')&&!host.starts_with('.')&&!host.ends_with('.')
}
/// The public DotaDesk release manifest. Its contents still have to pass the embedded RSA key.
pub const OFFICIAL_CHANNEL: &str = "https://github.com/dipy-f/DotaDesk/releases/latest/download/dotadesk-update.json";

fn valid_channel_url(s: &str) -> bool {
    if !https_url(s) || s.chars().any(char::is_whitespace) { return false; }
    let authority = s[8..].split(['/', '?', '#']).next().unwrap_or("");
    let valid_port = |p: &str| p.bytes().all(|c| c.is_ascii_digit()) && p.parse::<u16>().is_ok_and(|n| n > 0);
    if let Some(rest) = authority.strip_prefix('[') {
        let Some((ip, port)) = rest.split_once(']') else { return false; };
        return ip.parse::<std::net::Ipv6Addr>().is_ok() && (port.is_empty() || port.strip_prefix(':').is_some_and(valid_port));
    }
    let host = if let Some((h, p)) = authority.rsplit_once(':') {
        if !valid_port(p) { return false; }
        h
    } else { authority };
    !host.is_empty() && host.split('.').all(|label| !label.is_empty() && !label.starts_with('-') && !label.ends_with('-') && label.chars().all(|c| c.is_alphanumeric() || c == '-'))
}

/// Missing means the only situation in which a default is allowed. An unreadable, invalid,
/// oversize, or dangling link override must fail closed rather than silently choose another server.
fn override_at(p: &Path) -> Result<Option<String>, ()> {
    match std::fs::symlink_metadata(p) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(()),
        Ok(_) => {}
    }
    let f = std::fs::File::open(p).map_err(|_| ())?;
    let meta = f.metadata().map_err(|_| ())?;
    if !meta.is_file() || meta.len() > 2048 { return Err(()); }
    let mut bytes = Vec::new();
    f.take(2049).read_to_end(&mut bytes).map_err(|_| ())?;
    if bytes.len() > 2048 { return Err(()); }
    let s = std::str::from_utf8(&bytes).map_err(|_| ())?.trim();
    if !valid_channel_url(s) { return Err(()); }
    Ok(Some(s.to_owned()))
}
fn override_path() -> Result<PathBuf, ()> {
    Ok(std::env::current_exe().map_err(|_| ())?.parent().ok_or(())?.join("DotaDesk.update-url.txt"))
}
/// Used by Install to copy an explicit override, but never overwrite an installed override
/// merely because a raw download now contains a built-in default.
pub fn explicit_channel() -> Result<Option<String>, ()> {
    override_at(&override_path()?)
}
fn channel_at(p: &Path) -> Option<String> {
    override_at(p).ok().map(|c| c.unwrap_or_else(|| OFFICIAL_CHANNEL.to_owned()))
}
pub fn channel() -> Option<String> {
    channel_at(&override_path().ok()?)
}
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
/// Distinguish a valid release with no newer version from an untrusted response.
pub fn remember(envelope: String) -> Result<Option<Release>, ()> {
    let r = verify(&envelope).ok_or(())?;
    if r.version <= Version::own() { return Ok(None); }
    let mut p = proof_store().lock().map_err(|_| ())?;
    *p = Some((r.clone(), envelope));
    Ok(Some(r))
}
pub fn proof(r:&Release)->Option<String>{if r.version<=Version::own(){return None;}proof_store().lock().ok()?.as_ref().filter(|(known,_)|known==r).map(|(_,body)|body.clone())}
pub fn journal(exe:&std::path::Path)->PathBuf{exe.with_extension("update-signed.json")}
pub fn check_file(path:&std::path::Path)->bool{let Ok(meta)=std::fs::metadata(path)else{return false};if meta.len()>64*1024{return false}std::fs::read_to_string(path).ok().and_then(|s|verify(&s)).is_some()}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn official_channel_fallback_and_explicit_overrides_fail_closed() {
        let base = std::env::temp_dir().join(format!("dotadesk-channel-test-{}", std::process::id()));
        std::fs::create_dir(&base).unwrap();
        let p = base.join("DotaDesk.update-url.txt");
        assert_eq!(override_at(&p), Ok(None));
        assert_eq!(channel_at(&p).as_deref(), Some(OFFICIAL_CHANNEL));
        std::fs::write(&p, " https://updates.example.org:8443/manifest.json?channel=beta\r\n").unwrap();
        assert_eq!(channel_at(&p).as_deref(), Some("https://updates.example.org:8443/manifest.json?channel=beta"));
        std::fs::write(&p, "https://[::1]:443/update.json").unwrap();
        assert_eq!(channel_at(&p).as_deref(), Some("https://[::1]:443/update.json"));
        for invalid in ["", " ", "http://example.org/update.json", "https:///manifest.json", "https://name@host/update.json", "https://host:abc/update.json", "https://host:0/update.json", "https://host:65536/update.json", "https://a..b/update.json", "https://host/a b", "https://host/a\nb", "https://host/\\test"] {
            std::fs::write(&p, invalid).unwrap();
            assert_eq!(override_at(&p), Err(()), "{invalid:?}");
            assert!(channel_at(&p).is_none(), "{invalid:?}");
        }
        std::fs::write(&p, [255, 254]).unwrap();
        assert!(channel_at(&p).is_none());
        std::fs::write(&p, format!("https://example.org/{}", "a".repeat(2048))).unwrap();
        assert!(channel_at(&p).is_none());
        std::fs::remove_file(&p).unwrap();
        std::fs::create_dir(&p).unwrap();
        assert!(channel_at(&p).is_none());
        std::fs::remove_dir(&p).unwrap();
        assert_eq!(channel_at(&p).as_deref(), Some(OFFICIAL_CHANNEL));
        std::fs::remove_dir(&base).unwrap();
        assert!(remember("{}".into()).is_err());
    }
}