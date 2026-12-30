//! Thư mục lưu ảnh/tệp gần nhất, riêng theo tài khoản và hồ sơ.
//! Chỉ ghi sau lần lưu ra vị trí do người dùng chọn thành công, không đổi thư mục
//! tự tải trong Settings. Các hàm có I/O được gọi từ luồng nền.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

const FILE_NAME: &str = "last-download-dir.json";
const MAX_RECORD_BYTES: u64 = 128 * 1024;

fn record_path(profile_dir: &Path, uid: &str) -> Option<PathBuf> {
    // Không dùng thư mục tạm chung, UID rỗng hay fallback tài khoản hiện hành.
    if !profile_dir.is_absolute() {
        return None;
    }
    zalo_app::db::account_dir(profile_dir, uid).map(|dir| dir.join(FILE_NAME))
}

fn valid_dir(path: &Path) -> bool {
    path.is_absolute() && path.is_dir()
}

fn load_from(profile_dir: &Path, uid: &str) -> Option<PathBuf> {
    let path = record_path(profile_dir, uid)?;
    if !fs::symlink_metadata(&path).ok()?.is_file() {
        return None;
    }
    let mut raw = Vec::new();
    File::open(path)
        .ok()?
        .take(MAX_RECORD_BYTES + 1)
        .read_to_end(&mut raw)
        .ok()?;
    if raw.len() as u64 > MAX_RECORD_BYTES {
        return None;
    }
    let dir: PathBuf = serde_json::from_slice(&raw).ok()?;
    valid_dir(&dir).then_some(dir)
}

fn save_to(profile_dir: &Path, uid: &str, dir: &Path) -> io::Result<()> {
    let path = record_path(profile_dir, uid)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "invalid account"))?;
    let account_dir = path.parent().expect("record is in account directory");
    if !valid_dir(dir) || !account_dir.is_dir() {
        // Không tạo lại tài khoản đã bị xoá hoặc thư mục tải đã biến mất.
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "directory unavailable",
        ));
    }
    let raw = serde_json::to_vec(dir).map_err(io::Error::other)?;
    if raw.len() as u64 > MAX_RECORD_BYTES {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "path too long"));
    }
    static SEQ: AtomicU64 = AtomicU64::new(1);
    let tmp = path.with_extension(format!(
        "json.{}.{}.tmp",
        std::process::id(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    zalo_app::vault::set_dir_mode_0700(account_dir);
    let mut options = OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&tmp)?;
    let result = file.write_all(&raw).and_then(|_| file.sync_all());
    drop(file);
    let result = result.and_then(|_| fs::rename(&tmp, &path));
    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

fn initial_existing_dir(
    recent: Option<PathBuf>,
    previous_album: Option<PathBuf>,
    configured: PathBuf,
    os_default: PathBuf,
) -> Option<PathBuf> {
    [recent, previous_album, Some(configured), Some(os_default)]
        .into_iter()
        .flatten()
        .find(|dir| valid_dir(dir))
}

/// Ưu tiên thư mục gần nhất; fallback về thư mục album cũ hợp lệ, Settings,
/// Downloads của hệ điều hành hoặc mặc định của hộp thoại native.
pub fn initial_dir(
    uid: &str,
    previous_album: Option<PathBuf>,
    configured: PathBuf,
) -> Option<PathBuf> {
    let recent = zalo_app::default_data_dir()
        .ok()
        .and_then(|profile| load_from(&profile, uid));
    initial_existing_dir(
        recent,
        previous_album,
        configured,
        super::window_state::default_downloads_dir(),
    )
}

/// Giữ quy tắc chống trùng tên trong đúng thư mục mà hộp thoại sẽ mở.
pub fn suggested_name(dir: Option<&Path>, desired_name: &str) -> String {
    if let Some(dir) = dir {
        return crate::api::next_download_file_name(dir, desired_name);
    }
    let safe = zalo_app::media::sanitize_download_name(desired_name, "");
    if safe.is_empty() {
        "download".into()
    } else {
        safe
    }
}

/// Ghi best-effort, không ảnh hưởng kết quả lưu ảnh/tệp nếu I/O preferences lỗi.
pub fn remember_dir(uid: &str, dir: &Path) {
    if let Ok(profile) = zalo_app::default_data_dir() {
        let _ = save_to(&profile, uid, dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir() -> PathBuf {
        static SEQ: AtomicU64 = AtomicU64::new(0);
        let dir = std::env::temp_dir().join(format!(
            "zalux-recent-download-{}-{}-{}",
            std::process::id(),
            super::super::unix_ms(),
            SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn recent_directory_roundtrip_and_replacement_are_account_and_profile_scoped() {
        let root = temp_dir();
        let other_profile = root.join("profiles").join("profile-2");
        for (profile, uid) in [(&root, "123"), (&root, "456"), (&other_profile, "123")] {
            fs::create_dir_all(zalo_app::db::account_dir(profile, uid).unwrap()).unwrap();
        }
        let first = root.join("Hồ sơ Việt Nam");
        let second = root.join("Ảnh đã lưu");
        fs::create_dir_all(&first).unwrap();
        fs::create_dir_all(&second).unwrap();

        save_to(&root, "123", &first).unwrap();
        assert_eq!(load_from(&root, "123"), Some(first));
        assert_eq!(load_from(&root, "456"), None);
        assert_eq!(load_from(&other_profile, "123"), None);

        save_to(&root, "123", &second).unwrap();
        assert_eq!(load_from(&root, "123"), Some(second.clone()));
        // Một lần lưu khác không thành công/không hợp lệ không xoá vị trí cũ.
        for invalid in [root.join("not-saved"), PathBuf::from("relative")] {
            assert!(save_to(&root, "123", &invalid).is_err());
            assert_eq!(load_from(&root, "123"), Some(second.clone()));
        }
        // Từ chối ghi UID không an toàn và không tạo account chưa tồn tại.
        for uid in ["", "../456", "missing-account"] {
            assert!(save_to(&root, uid, &second).is_err());
            assert_eq!(load_from(&root, uid), None);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let record = record_path(&root, "123").unwrap();
            assert_eq!(
                fs::metadata(record).unwrap().permissions().mode() & 0o777,
                0o600
            );
        }
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn recent_directory_invalid_records_fall_back_without_recreation() {
        let root = temp_dir();
        let account = zalo_app::db::account_dir(&root, "123").unwrap();
        fs::create_dir_all(&account).unwrap();
        let recent = root.join("recent");
        let album = root.join("previous-album");
        let configured = root.join("configured");
        let os_default = root.join("Downloads");
        let file = root.join("file.txt");
        for dir in [&recent, &album, &configured, &os_default] {
            fs::create_dir_all(dir).unwrap();
        }
        fs::write(&file, b"not a directory").unwrap();
        save_to(&root, "123", &recent).unwrap();

        let resolve = || {
            initial_existing_dir(
                load_from(&root, "123"),
                Some(album.clone()),
                configured.clone(),
                os_default.clone(),
            )
        };
        assert_eq!(resolve(), Some(recent.clone()));
        fs::remove_dir(&recent).unwrap();
        assert_eq!(resolve(), Some(album.clone()));
        assert!(!recent.exists());
        assert!(save_to(&root, "123", &file).is_err());

        let record = account.join(FILE_NAME);
        for raw in [
            serde_json::to_vec(&file).unwrap(),
            serde_json::to_vec(Path::new("relative")).unwrap(),
            b"corrupt JSON".to_vec(),
            vec![b'x'; (MAX_RECORD_BYTES + 1) as usize],
        ] {
            fs::write(&record, raw).unwrap();
            assert_eq!(load_from(&root, "123"), None);
        }
        fs::remove_dir(&album).unwrap();
        assert_eq!(resolve(), Some(configured.clone()));
        fs::remove_dir(&configured).unwrap();
        assert_eq!(resolve(), Some(os_default.clone()));
        fs::remove_dir(&os_default).unwrap();
        assert_eq!(resolve(), None);
        assert!(!os_default.exists());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn suggested_filename_uses_selected_directory_and_sanitizes_fallback() {
        let root = temp_dir();
        fs::write(root.join("Ảnh đẹp.png"), b"old").unwrap();
        assert_eq!(
            suggested_name(Some(&root), "Ảnh đẹp.png"),
            "Ảnh đẹp (1).png"
        );
        assert_eq!(suggested_name(None, "Ảnh đẹp.png"), "Ảnh đẹp.png");
        assert_eq!(suggested_name(None, "a/b.png"), "a_b.png");
        assert_eq!(suggested_name(None, "..."), "download");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn missing_account_is_never_recreated_by_late_save() {
        let root = temp_dir();
        let account = zalo_app::db::account_dir(&root, "123").unwrap();
        fs::create_dir_all(&account).unwrap();
        save_to(&root, "123", &root).unwrap();
        fs::remove_dir_all(&account).unwrap();
        assert!(save_to(&root, "123", &root).is_err());
        assert!(!account.exists());
        let _ = fs::remove_dir_all(root);
    }
}
