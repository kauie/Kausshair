use std::{mem::size_of, sync::OnceLock};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::*, Performance::*, Threading::*},
        UI::WindowsAndMessaging::*,
    },
    core::{BOOL, PCWSTR, Result, w},
};
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
pub fn text(v: &[u16]) -> String {
    String::from_utf16_lossy(&v[..v.iter().position(|c| *c == 0).unwrap_or(v.len())])
}
pub fn qpc() -> i64 {
    unsafe {
        let mut t = 0;
        let _ = QueryPerformanceCounter(&mut t);
        t
    }
}
pub fn frequency() -> i64 {
    static F: OnceLock<i64> = OnceLock::new();
    *F.get_or_init(|| unsafe {
        let mut f = 0;
        let _ = QueryPerformanceFrequency(&mut f);
        f
    })
}
pub fn now_100ns() -> i64 {
    ticks_100ns(qpc())
}
pub fn ticks_100ns(v: i64) -> i64 {
    ((v as i128) * 10_000_000 / frequency() as i128) as i64
}
pub unsafe fn error_box(s: &str) {
    let s = wide(s);
    MessageBoxW(
        None,
        PCWSTR(s.as_ptr()),
        w!("Kausshair"),
        MB_OK | MB_ICONERROR,
    );
}

#[derive(Clone, Debug)]
pub struct Display {
    pub name: String,
    pub rect: RECT,
    pub primary: bool,
    pub hz: u32,
}
impl Display {
    pub fn width(&self) -> i32 {
        self.rect.right - self.rect.left
    }
    pub fn height(&self) -> i32 {
        self.rect.bottom - self.rect.top
    }
    pub fn title(&self) -> String {
        format!(
            "{}  ·  {} × {}  ·  {} Hz",
            self.name.replace("\\\\.\\", ""),
            self.width(),
            self.height(),
            self.hz
        )
    }
}
unsafe extern "system" fn enum_monitor(m: HMONITOR, _: HDC, _: *mut RECT, data: LPARAM) -> BOOL {
    let list = &mut *(data.0 as *mut Vec<Display>);
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    if GetMonitorInfoW(m, &mut info as *mut _ as *mut MONITORINFO).as_bool() {
        let name = text(&info.szDevice);
        let mut dm = DEVMODEW {
            dmSize: size_of::<DEVMODEW>() as u16,
            ..Default::default()
        };
        let hz = if EnumDisplaySettingsW(
            PCWSTR(info.szDevice.as_ptr()),
            ENUM_CURRENT_SETTINGS,
            &mut dm,
        )
        .as_bool()
        {
            if dm.dmDisplayFrequency > 1 {
                dm.dmDisplayFrequency
            } else {
                60
            }
        } else {
            60
        };
        list.push(Display {
            name,
            rect: info.monitorInfo.rcMonitor,
            primary: info.monitorInfo.dwFlags & 1 != 0,
            hz,
        });
    }
    true.into()
}
pub fn displays() -> Vec<Display> {
    let mut list = Vec::new();
    unsafe {
        let _ = EnumDisplayMonitors(
            None,
            None,
            Some(enum_monitor),
            LPARAM(&mut list as *mut _ as isize),
        );
    }
    list
}
pub fn display_for<'a>(list: &'a [Display], name: &str) -> Option<&'a Display> {
    list.iter()
        .find(|d| d.name == name)
        .or_else(|| list.iter().find(|d| d.primary))
        .or_else(|| list.first())
}
pub unsafe fn process_id(hwnd: HWND) -> u32 {
    let mut id = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut id));
    id
}
pub unsafe fn is_game(hwnd: HWND) -> bool {
    let id = process_id(hwnd);
    if id == 0 {
        return false;
    }
    let Ok(handle) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id) else {
        return false;
    };
    let mut buf = [0u16; 1024];
    let mut n = buf.len() as u32;
    let ok = QueryFullProcessImageNameW(
        handle,
        PROCESS_NAME_WIN32,
        windows::core::PWSTR(buf.as_mut_ptr()),
        &mut n,
    )
    .is_ok();
    let _ = CloseHandle(handle);
    ok && text(&buf).rsplit('\\').next().is_some_and(|s| {
        s.eq_ignore_ascii_case("VALORANT-Win64-Shipping.exe")
            || s.eq_ignore_ascii_case("VALORANT.exe")
    })
}
pub unsafe fn own_foreground(hwnd: HWND) -> bool {
    let pid = GetCurrentProcessId();
    let owner = GetAncestor(hwnd, GA_ROOTOWNER);
    process_id(hwnd) == pid || (!owner.is_invalid() && process_id(owner) == pid)
}

pub struct Event(pub HANDLE);
unsafe impl Send for Event {}
unsafe impl Sync for Event {}
impl Event {
    pub fn new() -> Result<Self> {
        unsafe { Ok(Self(CreateEventW(None, false, false, None)?)) }
    }
    pub fn signal(&self) {
        unsafe {
            let _ = SetEvent(self.0);
        }
    }
    pub fn wait(&self, ms: u32) -> bool {
        unsafe { WaitForSingleObject(self.0, ms) == WAIT_OBJECT_0 }
    }
}
impl Drop for Event {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
pub struct Timer(pub HANDLE);
impl Timer {
    pub fn new() -> Result<Self> {
        unsafe {
            Ok(Self(CreateWaitableTimerExW(
                None,
                None,
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_MODIFY_STATE.0 | 0x00100000,
            )?))
        }
    }
    pub fn until(&self, deadline: i64, wake: &Event) -> Result<()> {
        let remaining = deadline - now_100ns();
        if remaining <= 0 {
            return Ok(());
        }
        let due = -remaining.max(1);
        unsafe {
            SetWaitableTimerEx(self.0, &due, 0, None, None, None, 0)?;
            WaitForMultipleObjects(&[wake.0, self.0], false, 1000);
        }
        Ok(())
    }
}
impl Drop for Timer {
    fn drop(&mut self) {
        unsafe {
            let _ = CancelWaitableTimer(self.0);
            let _ = CloseHandle(self.0);
        }
    }
}

pub unsafe fn pump() -> bool {
    let mut m = MSG::default();
    for _ in 0..64 {
        if !PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
            break;
        }
        if m.message == WM_QUIT {
            return false;
        }
        let _ = TranslateMessage(&m);
        DispatchMessageW(&m);
    }
    true
}
pub unsafe fn affinity(hwnd: HWND, proof: bool) -> Result<()> {
    SetWindowDisplayAffinity(
        hwnd,
        if proof {
            WDA_EXCLUDEFROMCAPTURE
        } else {
            WDA_NONE
        },
    )
}
pub unsafe fn register_class(name: PCWSTR, proc: WNDPROC) -> Result<()> {
    let cls = WNDCLASSW {
        lpfnWndProc: proc,
        hInstance: GetModuleHandleW(None)?.into(),
        lpszClassName: name,
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        hIcon: LoadIconW(
            Some(GetModuleHandleW(None)?.into()),
            PCWSTR(std::ptr::without_provenance(1)),
        )
        .unwrap_or_default(),
        ..Default::default()
    };
    if RegisterClassW(&cls) == 0 {
        let e = windows::core::Error::from_thread();
        if e.code() != windows::core::HRESULT(0x80070582u32 as i32) {
            return Err(e);
        }
    }
    Ok(())
}
pub unsafe extern "system" fn overlay_proc(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
) -> LRESULT {
    match msg {
        WM_NCHITTEST => LRESULT(HTTRANSPARENT as isize),
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        WM_ERASEBKGND => LRESULT(1),
        WM_PAINT => {
            let mut p = PAINTSTRUCT::default();
            BeginPaint(hwnd, &mut p);
            let _ = EndPaint(hwnd, &p);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}
pub unsafe fn overlay(rect: RECT, proof: bool, opaque: bool) -> Result<HWND> {
    register_class(w!("KausshairSurface"), Some(overlay_proc))?;
    let hwnd = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TOPMOST,
        w!("KausshairSurface"),
        w!("Kausshair overlay"),
        WS_POPUP,
        rect.left,
        rect.top,
        rect.right - rect.left,
        rect.bottom - rect.top,
        None,
        None,
        Some(GetModuleHandleW(None)?.into()),
        None,
    )?;
    if let Err(e) = affinity(hwnd, proof) {
        let _ = DestroyWindow(hwnd);
        return Err(e);
    }
    if opaque && let Err(e) = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA) {
        let _ = DestroyWindow(hwnd);
        return Err(e);
    }
    Ok(hwnd)
}
pub unsafe fn show_overlay(hwnd: HWND) {
    let _ = SetWindowPos(
        hwnd,
        Some(HWND_TOPMOST),
        0,
        0,
        0,
        0,
        SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
    );
}
pub unsafe fn hide(hwnd: HWND) {
    if !hwnd.is_invalid() {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
}
pub unsafe fn bitmap(
    hwnd: HWND,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    pixels: &[u32],
    opacity: u8,
) -> Result<()> {
    if pixels.len() != (w * h) as usize {
        return Err(windows::core::Error::from_hresult(windows::core::HRESULT(
            0x80070057u32 as i32,
        )));
    }
    let dc = CreateCompatibleDC(None);
    if dc.is_invalid() {
        return Err(windows::core::Error::from_thread());
    }
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    let result = (|| {
        let bm = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
        let old = SelectObject(dc, bm.into());
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits as *mut u32, pixels.len());
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: opacity,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let r = UpdateLayeredWindow(
            hwnd,
            None,
            Some(&POINT { x, y }),
            Some(&SIZE { cx: w, cy: h }),
            Some(dc),
            Some(&POINT::default()),
            COLORREF(0),
            Some(&blend),
            ULW_ALPHA,
        );
        SelectObject(dc, old);
        let _ = DeleteObject(bm.into());
        r
    })();
    let _ = DeleteDC(dc);
    result
}
pub unsafe fn text_bitmap(text: &str, w: i32, h: i32) -> Result<Vec<u32>> {
    let dc = CreateCompatibleDC(None);
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: w,
            biHeight: -h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    let bm = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)?;
    let old = SelectObject(dc, bm.into());
    let brush = CreateSolidBrush(COLORREF(0x202020));
    let mut rect = RECT {
        left: 0,
        top: 0,
        right: w,
        bottom: h,
    };
    FillRect(dc, &rect, brush);
    let _ = DeleteObject(brush.into());
    SetTextColor(dc, COLORREF(0xf5f5f5));
    SetBkMode(dc, TRANSPARENT);
    SelectObject(dc, GetStockObject(DEFAULT_GUI_FONT));
    let mut t = wide(text);
    t.pop();
    DrawTextW(
        dc,
        &mut t,
        &mut rect,
        DT_CENTER | DT_VCENTER | DT_SINGLELINE,
    );
    let pixels = std::slice::from_raw_parts(bits as *const u32, (w * h) as usize)
        .iter()
        .map(|v| v | 0xff000000)
        .collect();
    SelectObject(dc, old);
    let _ = DeleteObject(bm.into());
    let _ = DeleteDC(dc);
    Ok(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn layered_crosshair_and_recovery_styles() {
        unsafe {
            let hwnd = overlay(
                RECT {
                    left: -32000,
                    top: -32000,
                    right: -31992,
                    bottom: -31992,
                },
                true,
                false,
            )
            .unwrap();
            let result = (|| -> Result<()> {
                bitmap(hwnd, -31990, -31990, 8, 8, &[0xffffffff; 64], 255)?;
                let style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
                assert_ne!(style & WS_EX_TRANSPARENT.0, 0);
                assert_ne!(style & WS_EX_NOACTIVATE.0, 0);
                assert_ne!(style & WS_EX_LAYERED.0, 0);
                assert_eq!(
                    SendMessageW(hwnd, WM_NCHITTEST, None, None).0,
                    HTTRANSPARENT as isize
                );
                let mut rect = RECT::default();
                GetWindowRect(hwnd, &mut rect)?;
                assert_eq!(
                    (rect.left, rect.top, rect.right - rect.left),
                    (-31990, -31990, 8)
                );
                Ok(())
            })();
            let _ = DestroyWindow(hwnd);
            result.unwrap();
        }
    }
    #[test]
    fn clock() {
        let a = now_100ns();
        std::thread::sleep(std::time::Duration::from_millis(2));
        assert!(now_100ns() > a);
        assert!(frequency() > 0);
    }
}
