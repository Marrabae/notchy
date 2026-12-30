//! Log ke <data_dir>/notchy.log: build release tidak punya konsol, jadi crash harus meninggalkan jejak di file.
use std::{fs, io::Write, path::Path};

const MAX_BYTES: u64 = 256 * 1024;

pub fn write(msg: &str) {
    if let Some(dir) = crate::platform::data_dir() {
        write_to(&dir, msg);
    }
}

fn write_to(dir: &Path, msg: &str) {
    let _ = fs::create_dir_all(dir);
    let path = dir.join("notchy.log");
    if fs::metadata(&path).is_ok_and(|m| m.len() > MAX_BYTES) {
        let _ = fs::rename(&path, dir.join("notchy.log.old"));
    }
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(path) {
        let t = crate::platform::local_time();
        let _ = writeln!(f, "{}-{:02}-{:02} {:02}:{:02} v{} {msg}", t.year, t.month, t.day, t.hour, t.minute, env!("CARGO_PKG_VERSION"));
    }
}

/// Catat setiap panic (pesan + lokasi) sebelum `panic = "abort"` menutup proses.
pub fn catch_panics() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        write(&info.to_string());
        default(info);
    }));
}

#[cfg(test)]
mod tests {
    #[test]
    fn appends_then_rotates_when_too_big() {
        let dir = std::env::temp_dir().join(format!("notchy-log-test-{}", std::process::id()));
        super::write_to(&dir, "satu");
        super::write_to(&dir, "dua");
        let log = dir.join("notchy.log");
        let text = std::fs::read_to_string(&log).unwrap();
        assert!(text.lines().count() == 2 && text.contains("satu") && text.contains("dua"));

        std::fs::write(&log, vec![b'x'; super::MAX_BYTES as usize + 1]).unwrap();
        super::write_to(&dir, "tiga");
        assert_eq!(std::fs::read_to_string(&log).unwrap().lines().count(), 1);
        assert!(dir.join("notchy.log.old").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
