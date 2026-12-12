use anyhow::{Context, Result};
use std::fs;
use std::io::Write;
use std::path::Path;

pub const CLASS: &str = "klad.drawing";
pub const INI: &str = "desktop.ini";
const ICON_PREFIX: &str = "klad-";
const ICON_SUFFIX: &str = ".ico";
const HIDDEN: u32 = 0x2;
const SYSTEM: u32 = 0x4;

pub fn icon_name(fingerprint: u64) -> String {
    format!("{ICON_PREFIX}{fingerprint:016x}{ICON_SUFFIX}")
}

pub fn ini(icon: &str) -> String {
    format!(
        "[.ShellClassInfo]\r\nDirectoryClass={CLASS}\r\nIconResource={}\\{icon},0\r\n",
        crate::preview::FOLDER
    )
}

pub fn ico(png: &[u8], side: u32) -> Vec<u8> {
    let byte = |n: u32| if n >= 256 { 0 } else { n as u8 };
    let mut out = Vec::with_capacity(22 + png.len());
    out.extend_from_slice(&[0, 0, 1, 0, 1, 0]);
    out.extend_from_slice(&[byte(side), byte(side), 0, 0]);
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&(png.len() as u32).to_le_bytes());
    out.extend_from_slice(&22u32.to_le_bytes());
    out.extend_from_slice(png);
    out
}

pub fn show(root: &Path, icon: &[u8], fingerprint: u64) -> Result<()> {
    let folder = root.join(crate::preview::FOLDER);
    fs::create_dir_all(&folder)?;
    let name = icon_name(fingerprint);
    crate::bundle::write_atomic(&folder.join(&name), icon)?;
    fs::read_dir(&folder)?
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .filter(|old| old.starts_with(ICON_PREFIX) && old.ends_with(ICON_SUFFIX) && *old != name)
        .for_each(|old| {
            let _ = fs::remove_file(folder.join(old));
        });
    let path = root.join(INI);
    let text = ini(&name);
    if fs::read_to_string(&path).ok().as_deref() != Some(text.as_str()) {
        hidden_write(&path, text.as_bytes()).with_context(|| format!("writing {}", path.display()))?;
    }
    let _ = fs::remove_file(root.join(crate::preview::EXPLORER));
    customised(root);
    Ok(())
}

fn hidden_write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::attributes(&mut options, HIDDEN | SYSTEM);
    options.open(path)?.write_all(bytes)
}

#[cfg(windows)]
fn customised(root: &Path) {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        FILE_ATTRIBUTE_READONLY, GetFileAttributesW, INVALID_FILE_ATTRIBUTES, SetFileAttributesW,
    };
    use windows_sys::Win32::UI::Shell::{SHCNE_UPDATEDIR, SHCNE_UPDATEITEM, SHCNF_PATHW, SHChangeNotify};
    let wide: Vec<u16> = root.as_os_str().encode_wide().chain(Some(0)).collect();
    unsafe {
        let now = GetFileAttributesW(wide.as_ptr());
        if now != INVALID_FILE_ATTRIBUTES && now & FILE_ATTRIBUTE_READONLY == 0 {
            SetFileAttributesW(wide.as_ptr(), now | FILE_ATTRIBUTE_READONLY);
        }
        SHChangeNotify(
            SHCNE_UPDATEITEM as i32,
            SHCNF_PATHW,
            wide.as_ptr().cast(),
            std::ptr::null(),
        );
        SHChangeNotify(
            SHCNE_UPDATEDIR as i32,
            SHCNF_PATHW,
            wide.as_ptr().cast(),
            std::ptr::null(),
        );
    }
}

#[cfg(not(windows))]
fn customised(_root: &Path) {
    let _ = (HIDDEN, SYSTEM);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_is_one_png_image_in_an_ico_header() {
        let png = [0x89, b'P', b'N', b'G', 1, 2, 3];
        let icon = ico(&png, 256);
        assert_eq!(&icon[..6], &[0, 0, 1, 0, 1, 0], "an icon file with one image");
        assert_eq!(&icon[6..8], &[0, 0], "256 is written as 0");
        assert_eq!(u16::from_le_bytes([icon[12], icon[13]]), 32);
        assert_eq!(u32::from_le_bytes(icon[14..18].try_into().unwrap()), png.len() as u32);
        assert_eq!(u32::from_le_bytes(icon[18..22].try_into().unwrap()), 22);
        assert_eq!(&icon[22..], &png);
        assert_eq!(&ico(&png, 48)[6..8], &[48, 48]);
    }

    #[test]
    fn the_folder_gets_its_class_and_an_icon_that_is_renamed_when_the_drawing_changes() {
        let dir = std::env::temp_dir().join(format!("klad-explorer-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(crate::preview::EXPLORER), b"old picture").unwrap();
        show(&dir, b"first", 1).unwrap();
        let first = icon_name(1);
        assert_eq!(
            fs::read_to_string(dir.join(INI)).unwrap(),
            format!("[.ShellClassInfo]\r\nDirectoryClass=klad.drawing\r\nIconResource=QuickLook\\{first},0\r\n")
        );
        assert_eq!(fs::read(dir.join("QuickLook").join(&first)).unwrap(), b"first");
        assert!(!dir.join(crate::preview::EXPLORER).exists(), "the old folder.jpg goes");
        show(&dir, b"second", 2).unwrap();
        let second = icon_name(2);
        assert!(fs::read_to_string(dir.join(INI)).unwrap().contains(&second));
        assert!(!dir.join("QuickLook").join(&first).exists(), "one icon at a time");
        assert_eq!(fs::read(dir.join("QuickLook").join(&second)).unwrap(), b"second");
        show(&dir, b"second", 2).unwrap();
        let _ = fs::remove_dir_all(&dir);
    }
}
