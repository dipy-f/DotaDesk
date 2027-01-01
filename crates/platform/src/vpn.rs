//! The VPN connections that are set up in Windows: which there are, and connecting them.
use windows::core::{Interface, Result};
use windows::Networking::Vpn::*;

pub const PAGE: &str = "ms-settings:network-vpn";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vpn {
    pub name: String,
    pub connected: bool,
}

fn profiles() -> Result<(VpnManagementAgent, Vec<IVpnProfile>)> {
    let a = VpnManagementAgent::new()?;
    let all = a.GetProfilesAsync()?.join()?.into_iter().collect();
    Ok((a, all))
}
pub fn list() -> Vec<Vpn> {
    let one = |p: &IVpnProfile| {
        // Those of apps from the Store have a type of their own.
        let state = p.cast::<VpnNativeProfile>().and_then(|p| p.ConnectionStatus()).or_else(|_| p.cast::<VpnPlugInProfile>()?.ConnectionStatus());
        Some(Vpn { name: p.ProfileName().ok()?.to_string(), connected: state == Ok(VpnManagementConnectionStatus::Connected) })
    };
    profiles().map_or(vec![], |(_, all)| all.iter().filter_map(one).collect())
}
/// Whether that worked. It can take long, and somebody may have to approve it on a phone.
pub fn switch(name: &str, on: bool) -> bool {
    let done = || {
        let (a, all) = profiles().ok()?;
        let p = all.into_iter().find(|p| p.ProfileName().is_ok_and(|n| n == name))?;
        let a = if on { a.ConnectProfileAsync(&p) } else { a.DisconnectProfileAsync(&p) };
        a.ok()?.join().ok()
    };
    done() == Some(VpnManagementErrorStatus::Ok)
}


/// Optional provider setup. DotaDesk is not a VPN server and never supplies a shared account.
pub const PROTON_DOWNLOAD: &str = "https://protonvpn.com/download-windows";
pub const OPENVPN_GUIDE: &str = "https://protonvpn.com/support/openvpn-windows-setup";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenVpnAction { Connect, Disconnect, Status }

fn program_files() -> Option<std::path::PathBuf> {
    use windows::Win32::UI::Shell::FOLDERID_ProgramFiles;
    crate::apps::known_dir(&FOLDERID_ProgramFiles)?.canonicalize().ok()
}
fn installed_under(base: &std::path::Path, path: &std::path::Path) -> Option<std::path::PathBuf> {
    let path = path.canonicalize().ok()?;
    (path.starts_with(base) && path.is_file()).then_some(path)
}
fn openvpn_gui() -> Option<std::path::PathBuf> {
    let base = program_files()?;
    installed_under(&base, &base.join("OpenVPN").join("bin").join("openvpn-gui.exe"))
}
/// Explicitly open the official installed VPN app; otherwise offer its official download.
pub fn open_proton() -> bool {
    let app = || -> Option<std::path::PathBuf> {
        let base = program_files()?;
        let root = base.join("Proton").join("VPN");
        let mut paths = vec![root.join("ProtonVPN.Client.exe"), root.join("ProtonVPN.exe")];
        if let Ok(entries) = std::fs::read_dir(&root) {
            for entry in entries.flatten().take(32).filter(|e| e.file_type().is_ok_and(|t| t.is_dir())) {
                paths.push(entry.path().join("ProtonVPN.Client.exe"));
                paths.push(entry.path().join("ProtonVPN.exe"));
            }
        }
        paths.into_iter().filter_map(|p| installed_under(&base, &p))
            .max_by_key(|p| p.metadata().ok().and_then(|m| m.modified().ok()))
    };
    if let Some(path) = app() {
        return crate::util::open(&path.to_string_lossy());
    }
    crate::util::open(PROTON_DOWNLOAD)
}

fn profile_name(name: &str) -> bool {
    name.len() <= 128 && !name.starts_with('-') && name.to_ascii_lowercase().ends_with(".ovpn")
        && !name.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | '"' | ':' | '\0'))
}
/// Read only filenames of existing, locally imported OpenVPN GUI profiles, not their contents or secrets.
fn profiles_in(root: &std::path::Path) -> Vec<String> {
    let Ok(root) = root.canonicalize() else { return Vec::new() };
    let mut all = Vec::new();
    let mut dirs = vec![root.clone()];
    if let Ok(entries) = std::fs::read_dir(&root) {
        dirs.extend(entries.flatten().take(64).filter(|e| e.file_type().is_ok_and(|t| t.is_dir() && !t.is_symlink())).map(|e| e.path()));
    }
    for dir in dirs {
        let Ok(dir) = dir.canonicalize() else { continue };
        if !dir.starts_with(&root) { continue; }
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten().take(256).filter(|e| e.file_type().is_ok_and(|t| t.is_file() && !t.is_symlink())) {
                let name = entry.file_name().to_string_lossy().into_owned();
                if profile_name(&name) && entry.path().canonicalize().is_ok_and(|p| p.starts_with(&root)) {
                    all.push(name);
                }
            }
        }
    }
    all.sort_by_key(|s| s.to_ascii_lowercase());
    // Ambiguous duplicate names cannot be safely sent to the GUI.
    let mut unique = Vec::new();
    for (i, name) in all.iter().enumerate() {
        if !i.checked_sub(1).is_some_and(|j| all[j].eq_ignore_ascii_case(name))
            && !all.get(i + 1).is_some_and(|next| next.eq_ignore_ascii_case(name)) {
            unique.push(name.clone());
        }
    }
    unique.truncate(32);
    unique
}
pub fn openvpn_profiles() -> Vec<String> {
    use windows::Win32::UI::Shell::FOLDERID_Profile;
    if openvpn_gui().is_none() { return Vec::new() }
    crate::apps::known_dir(&FOLDERID_Profile).map_or_else(Vec::new, |p| profiles_in(&p.join("OpenVPN").join("config")))
}
/// A successful spawn means the request reached the official GUI, not that the tunnel is connected.
/// The official Status action opens the provider's own connection-status window, never fakes success.
pub fn openvpn(name: &str, action: OpenVpnAction) -> bool {
    use std::{os::windows::process::CommandExt, process::{Command, Stdio}};
    let Some(path) = openvpn_gui() else { return false };
    if !profile_name(name) || !openvpn_profiles().iter().any(|s| s == name) { return false; }
    let verb = match action { OpenVpnAction::Connect => "connect", OpenVpnAction::Disconnect => "disconnect", OpenVpnAction::Status => "status" };
    let Some(parent) = path.parent() else { return false };
    Command::new(&path).current_dir(parent).args(["--command", verb, name])
        .creation_flags(windows::Win32::System::Threading::CREATE_NO_WINDOW.0)
        .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().is_ok()
}

#[cfg(test)]
mod openvpn_tests {
    use super::*;
    #[test]
    fn only_imported_safe_profile_names_are_eligible() {
        assert!(profile_name("Proton US Free.ovpn"));
        assert!(profile_name("example.OVPN"));
        for value in ["--command.ovpn", "..\\secret.ovpn", "dir/file.ovpn", "x\".ovpn", "a:stream.ovpn", "account.txt", "file\n.ovpn"] {
            assert!(!profile_name(value));
        }
    }
}
