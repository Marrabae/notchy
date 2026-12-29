//! Icon system tray: menu (buka halaman update, keluar) + notifikasi saat ada versi baru.
use crate::state::State;
use std::{
    cell::RefCell,
    sync::atomic::{AtomicIsize, AtomicU32, Ordering},
};
use windows::Win32::{
    Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
    System::LibraryLoader::GetModuleHandleW,
    UI::{Shell::*, WindowsAndMessaging::*},
};
use windows::core::{PCWSTR, w};

const WM_TRAY: u32 = WM_APP + 1;
const ID_UPDATE: usize = 1;
const ID_QUIT: usize = 2;

static HWND_TRAY: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
thread_local!(static STATE: RefCell<Option<State>> = const { RefCell::new(None) });

fn copy(dst: &mut [u16], s: &str) {
    let n = dst.len() - 1;
    for (d, c) in dst.iter_mut().take(n).zip(s.encode_utf16()) {
        *d = c;
    }
}

fn data(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW { cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32, hWnd: hwnd, uID: 1, ..Default::default() }
}

unsafe fn add_icon(hwnd: HWND) {
    unsafe {
        let mut d = data(hwnd);
        d.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
        d.uCallbackMessage = WM_TRAY;
        // id 1 = icon yang di-embed winresource (build.rs)
        d.hIcon = GetModuleHandleW(None)
            .and_then(|m| LoadIconW(Some(m.into()), PCWSTR(1 as *const u16)))
            .or_else(|_| LoadIconW(None, IDI_APPLICATION))
            .unwrap_or_default();
        copy(&mut d.szTip, concat!("notchy ", env!("CARGO_PKG_VERSION")));
        let _ = Shell_NotifyIconW(NIM_ADD, &d);
    }
}

fn update() -> Option<String> {
    STATE.with_borrow(|s| s.as_ref()?.lock().unwrap().update.clone())
}

unsafe fn menu(hwnd: HWND) {
    unsafe {
        let Ok(m) = CreatePopupMenu() else { return };
        if let Some(v) = update() {
            let label: Vec<u16> = format!("Unduh update {v}\0").encode_utf16().collect();
            let _ = AppendMenuW(m, MF_STRING, ID_UPDATE, PCWSTR(label.as_ptr()));
        }
        let _ = AppendMenuW(m, MF_STRING, ID_QUIT, w!("Keluar"));
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        // tanpa ini menu tidak menutup saat klik di luar
        let _ = SetForegroundWindow(hwnd);
        let id = TrackPopupMenu(m, TPM_RETURNCMD | TPM_RIGHTBUTTON, p.x, p.y, None, hwnd, None).0 as usize;
        let _ = DestroyMenu(m);
        match id {
            ID_UPDATE => open_release(),
            ID_QUIT => STATE.with_borrow(|s| {
                if let Some(s) = s {
                    s.lock().unwrap().quit = true;
                }
            }),
            _ => {}
        }
    }
}

fn open_release() {
    super::open_path(std::path::Path::new(crate::update::PAGE));
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TRAY => match lp.0 as u32 {
                WM_LBUTTONUP | WM_RBUTTONUP => menu(hwnd),
                NIN_BALLOONUSERCLICK => open_release(),
                _ => {}
            },
            // tunggu hasil cek update, lalu tampilkan notifikasi sekali
            WM_TIMER => {
                if let Some(v) = update() {
                    let _ = KillTimer(Some(hwnd), 1);
                    let mut d = data(hwnd);
                    d.uFlags = NIF_INFO;
                    d.dwInfoFlags = NIIF_INFO;
                    copy(&mut d.szInfoTitle, "Update notchy tersedia");
                    copy(&mut d.szInfo, &format!("Versi {v} sudah rilis. Klik untuk mengunduh."));
                    let _ = Shell_NotifyIconW(NIM_MODIFY, &d);
                }
            }
            // explorer restart -> icon hilang, pasang lagi
            m if m == TASKBAR_CREATED.load(Ordering::Relaxed) => add_icon(hwnd),
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
        LRESULT(0)
    }
}

/// Jalankan icon tray di thread sendiri (punya message loop sendiri).
pub fn spawn(state: State) {
    std::thread::spawn(move || unsafe {
        STATE.set(Some(state));
        TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Ordering::Relaxed);
        let class = w!("notchy-tray");
        let wc = WNDCLASSW { lpfnWndProc: Some(wndproc), lpszClassName: class, ..Default::default() };
        RegisterClassW(&wc);
        // window tersembunyi (bukan message-only, supaya menerima broadcast TaskbarCreated)
        let Ok(hwnd) = CreateWindowExW(WINDOW_EX_STYLE(0), class, class, WINDOW_STYLE(0), 0, 0, 0, 0, None, None, None, None)
        else {
            return;
        };
        HWND_TRAY.store(hwnd.0 as isize, Ordering::Relaxed);
        add_icon(hwnd);
        SetTimer(Some(hwnd), 1, 1000, None);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
            DispatchMessageW(&msg);
        }
    });
}

/// Lepas icon saat keluar, supaya tidak tertinggal sebagai "hantu" di tray.
pub fn remove() {
    let h = HWND_TRAY.load(Ordering::Relaxed);
    if h != 0 {
        unsafe {
            let _ = Shell_NotifyIconW(NIM_DELETE, &data(HWND(h as *mut _)));
        }
    }
}
