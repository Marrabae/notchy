//! Cek rilis terbaru di GitHub sekali tiap notchy dijalankan.
use crate::state::State;
use std::{thread, time::Duration};

const API: &str = "https://api.github.com/repos/Marrabae/notchy/releases/latest";
pub const PAGE: &str = "https://github.com/Marrabae/notchy/releases/latest";

fn parse(v: &str) -> Option<[u32; 3]> {
    let mut it = v.trim().trim_start_matches('v').split('.').map(|p| p.parse().ok());
    let out = [it.next()??, it.next()??, it.next()??];
    it.next().is_none().then_some(out)
}

fn newer(latest: &str, current: &str) -> bool {
    matches!((parse(latest), parse(current)), (Some(l), Some(c)) if l > c)
}

fn fetch_tag() -> Option<String> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(10))).build().into();
    let body = agent.get(API).header("User-Agent", "notchy").call().ok()?.body_mut().read_to_string().ok()?;
    let v: serde_json::Value = serde_json::from_str(&body).ok()?;
    v.get("tag_name")?.as_str().map(str::to_string)
}

pub fn spawn(state: State) {
    thread::spawn(move || {
        // dijalankan saat startup Windows, jaringan bisa belum siap: coba beberapa kali
        for wait in [0, 30, 120] {
            thread::sleep(Duration::from_secs(wait));
            let Some(tag) = fetch_tag() else { continue };
            if newer(&tag, env!("CARGO_PKG_VERSION")) {
                let mut s = state.lock().unwrap();
                s.flash(format!("Update tersedia · {tag}"));
                s.update = Some(tag);
            }
            break;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::newer;

    #[test]
    fn newer_compares_numerically() {
        assert!(newer("v0.3.10", "0.3.9"));
        assert!(newer("v1.0.0", "0.9.9"));
        assert!(!newer("v0.3.6", "0.3.6"));
        assert!(!newer("v0.3.5", "0.3.6"));
        assert!(!newer("nightly", "0.3.6"));
    }
}
