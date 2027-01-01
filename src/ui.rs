use crate::{
    native::{self, wide},
    render::Worker,
    settings::{self, COLORS, Crosshair, Mode, Settings, WEAPONS},
};
use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    mem::size_of,
    path::PathBuf,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{Dwm::*, Gdi::*},
        System::{DataExchange::*, LibraryLoader::*, Memory::*, Registry::*},
        UI::{
            Controls::Dialogs::*, Controls::*, HiDpi::*, Input::KeyboardAndMouse::*, Input::*,
            Shell::*, WindowsAndMessaging::*,
        },
    },
    core::{BOOL, PCWSTR, PWSTR, w},
};
mod controls;
mod dialogs;
const TRAY: u32 = WM_APP + 1;
const TBM_GETPOS: u32 = WM_USER;
const ID_PREVIEW: i32 = 900;
const LIMITS: [u32; 7] = [0, 60, 90, 120, 144, 165, 240];
thread_local! {static APP:RefCell<Option<App>>=const{RefCell::new(None)};static THEME:Cell<Palette>=const{Cell::new(Palette::LIGHT)};}
#[derive(Clone, Copy)]
struct Palette {
    paper: u32,
    ink: u32,
    muted: u32,
    surface: u32,
    accent: u32,
    line: u32,
    dark: bool,
}
impl Palette {
    const LIGHT: Self = Self {
        paper: 0xfaf9f7,
        surface: 0xf0eeeb,
        ink: 0x24201b,
        muted: 0x706459,
        line: 0x95877c,
        accent: 0x80461f,
        dark: false,
    };
    const DARK: Self = Self {
        paper: 0x1f1b19,
        surface: 0x2d2724,
        ink: 0xf5f3f1,
        muted: 0xbfb4ad,
        line: 0x82746a,
        accent: 0xf6c4ab,
        dark: true,
    };
}
pub struct App {
    hwnd: HWND,
    settings: Settings,
    path: PathBuf,
    mode: Option<Mode>,
    tab: u32,
    children: HashMap<i32, HWND>,
    font: HFONT,
    heading: HFONT,
    small: HFONT,
    strong: HFONT,
    brand: HFONT,
    muted: HashSet<i32>,
    brush: HBRUSH,
    scale: f32,
    content: SIZE,
    scroll: POINT,
    worker: Option<Worker>,
    displays: Vec<native::Display>,
    closing: Option<Instant>,
    save_blocked: bool,
    status: String,
    last_status: String,
    tray: NOTIFYICONDATAW,
    keys_ready: bool,
    emergency_ready: bool,
    local_notice: Instant,
    taskbar_msg: u32,
}
impl App {
    unsafe fn create(hwnd: HWND, start_worker: bool) -> Result<Self, String> {
        let path = settings::settings_path();
        let (settings, status, blocked) = match settings::load(&path) {
            Ok((s, n)) => (s, n, false),
            Err(e) => (
                Settings {
                    version: 1,
                    ..Default::default()
                },
                e,
                true,
            ),
        };
        let scale = GetDpiForWindow(hwnd).max(96) as f32 / 96.;
        let font = controls::font(15, 400, scale);
        let heading = controls::font(28, 600, scale);
        let small = controls::font(13, 400, scale);
        let strong = controls::font(16, 600, scale);
        let brand = controls::font(20, 600, scale);
        let worker = if start_worker {
            Some(Worker::start(settings.clone())?)
        } else {
            None
        };
        let mut a = Self {
            hwnd,
            settings,
            path,
            mode: None,
            tab: 0,
            children: HashMap::new(),
            font,
            heading,
            small,
            strong,
            brand,
            muted: HashSet::new(),
            brush: HBRUSH::default(),
            scale,
            content: SIZE::default(),
            scroll: POINT::default(),
            worker,
            displays: native::displays(),
            closing: None,
            save_blocked: blocked,
            status,
            last_status: String::new(),
            tray: NOTIFYICONDATAW::default(),
            keys_ready: true,
            emergency_ready: false,
            local_notice: Instant::now(),
            taskbar_msg: RegisterWindowMessageW(w!("TaskbarCreated")),
        };
        a.apply_theme();
        a.build()?;
        if start_worker {
            a.emergency_ready =
                RegisterHotKey(Some(hwnd), 6, MOD_NOREPEAT | MOD_CONTROL | MOD_ALT, 0x78).is_ok();
            if !a.emergency_ready {
                a.status =
                    "Emergency shortcut is busy. Close the other Kausshair / Outline Lab instance."
                        .into();
            }
            a.add_tray();
            SetTimer(Some(hwnd), 1, 150, None);
        }
        Ok(a)
    }
    unsafe fn set_scale(&mut self, scale: f32) -> Result<(), String> {
        for (_, h) in self.children.drain() {
            let _ = DestroyWindow(h);
        }
        for font in [self.font, self.heading, self.small, self.strong, self.brand] {
            let _ = DeleteObject(font.into());
        }
        self.scale = scale;
        self.font = controls::font(15, 400, scale);
        self.heading = controls::font(28, 600, scale);
        self.small = controls::font(13, 400, scale);
        self.strong = controls::font(16, 600, scale);
        self.brand = controls::font(20, 600, scale);
        self.build()
    }
    fn px(&self, v: i32) -> i32 {
        (v as f32 * self.scale).round() as i32
    }
    #[allow(clippy::too_many_arguments)]
    unsafe fn control(
        &mut self,
        id: i32,
        class: PCWSTR,
        label: &str,
        style: WINDOW_STYLE,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
    ) -> Result<HWND, String> {
        let t = wide(label);
        let child = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            PCWSTR(t.as_ptr()),
            WS_CHILD | WS_VISIBLE | style,
            self.px(x) - self.scroll.x,
            self.px(y) - self.scroll.y,
            self.px(w),
            self.px(h),
            Some(self.hwnd),
            Some(HMENU(id as usize as *mut _)),
            Some(GetModuleHandleW(None).map_err(|e| e.to_string())?.into()),
            None,
        )
        .map_err(|e| e.to_string())?;
        SendMessageW(
            child,
            WM_SETFONT,
            Some(WPARAM(self.font.0 as usize)),
            Some(LPARAM(1)),
        );
        let dark = THEME.with(|p| p.get().dark);
        let _ = SetWindowTheme(
            child,
            if dark {
                w!("DarkMode_Explorer")
            } else {
                w!("Explorer")
            },
            None,
        );
        let class_name = class.to_string().unwrap_or_default();
        let kind = if class_name == "COMBOBOX" {
            1
        } else if class_name == "BUTTON" && style.0 & 15 == BS_AUTOCHECKBOX as u32 {
            2
        } else if class_name == "BUTTON" {
            0
        } else if class_name == "msctls_hotkey32" {
            3
        } else {
            4
        };
        if kind < 4 {
            controls::style(child, kind);
        }
        self.children.insert(id, child);
        Ok(child)
    }
    unsafe fn label(
        &mut self,
        id: i32,
        text: &str,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
    ) -> Result<HWND, String> {
        self.control(id, w!("STATIC"), text, WINDOW_STYLE(0), x, y, w, h)
    }
    unsafe fn caption(
        &mut self,
        id: i32,
        text: &str,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
    ) -> Result<HWND, String> {
        let child = self.label(id, text, x, y, w, h)?;
        self.muted.insert(id);
        SendMessageW(
            child,
            WM_SETFONT,
            Some(WPARAM(self.small.0 as usize)),
            Some(LPARAM(1)),
        );
        Ok(child)
    }
    unsafe fn button(
        &mut self,
        id: i32,
        text: &str,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
    ) -> Result<HWND, String> {
        self.control(
            id,
            w!("BUTTON"),
            text,
            WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
            x,
            y,
            w,
            h,
        )
    }
    unsafe fn check(
        &mut self,
        id: i32,
        text: &str,
        value: bool,
        x: i32,
        y: i32,
        w: i32,
    ) -> Result<(), String> {
        let h = self.control(
            id,
            w!("BUTTON"),
            text,
            WS_TABSTOP | WINDOW_STYLE(BS_AUTOCHECKBOX as u32),
            x,
            y,
            w,
            32,
        )?;
        SendMessageW(h, BM_SETCHECK, Some(WPARAM(value as usize)), None);
        Ok(())
    }
    #[allow(clippy::too_many_arguments)]
    unsafe fn combo(
        &mut self,
        id: i32,
        label: &str,
        items: &[String],
        selected: usize,
        x: i32,
        y: i32,
        w: i32,
    ) -> Result<(), String> {
        self.caption(id + 4000, label, x, y, w, 20)?;
        let h = self.control(
            id,
            w!("COMBOBOX"),
            "",
            WS_TABSTOP
                | WS_VSCROLL
                | WINDOW_STYLE((CBS_DROPDOWNLIST | CBS_OWNERDRAWFIXED | CBS_HASSTRINGS) as u32),
            x,
            y + 22,
            w,
            240,
        )?;
        for item in items {
            let t = wide(item);
            SendMessageW(h, CB_ADDSTRING, None, Some(LPARAM(t.as_ptr() as isize)));
        }
        SendMessageW(h, CB_SETCURSEL, Some(WPARAM(selected)), None);
        SendMessageW(
            h,
            CB_SETITEMHEIGHT,
            Some(WPARAM(usize::MAX)),
            Some(LPARAM(self.px(30) as isize)),
        );
        Ok(())
    }
    unsafe fn edit(
        &mut self,
        id: i32,
        label: &str,
        value: &str,
        x: i32,
        y: i32,
        w: i32,
    ) -> Result<(), String> {
        self.caption(id + 4000, label, x, y, w, 20)?;
        let h = self.control(
            id,
            w!("EDIT"),
            value,
            WS_TABSTOP | WS_BORDER | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
            x,
            y + 24,
            w,
            34,
        )?;
        SendMessageW(h, EM_SETLIMITTEXT, Some(WPARAM(128)), None);
        Ok(())
    }
    unsafe fn slider(
        &mut self,
        id: i32,
        label: &str,
        min: i32,
        max: i32,
        value: i32,
        y: i32,
    ) -> Result<(), String> {
        self.label(id + 4000, label, 216, y, 276, 22)?;
        let v = self.label(id + 5000, &controls::value(id, value), 496, y, 72, 22)?;
        SetWindowLongW(
            v,
            GWL_STYLE,
            GetWindowLongW(v, GWL_STYLE) | 2, /* SS_RIGHT */
        );
        let h = self.control(
            id,
            w!("msctls_trackbar32"),
            label,
            WS_TABSTOP | WINDOW_STYLE(TBS_NOTICKS),
            212,
            y + 24,
            360,
            26,
        )?;
        SendMessageW(
            h,
            TBM_SETRANGE,
            Some(WPARAM(1)),
            Some(LPARAM(
                ((min as u16 as u32) | ((max as u16 as u32) << 16)) as isize,
            )),
        );
        SendMessageW(h, TBM_SETPOS, Some(WPARAM(1)), Some(LPARAM(value as isize)));
        Ok(())
    }
    unsafe fn resize(&mut self, w: i32, h: i32) {
        self.content = SIZE {
            cx: self.px(w),
            cy: self.px(h),
        };
        self.scroll = POINT::default();
        let _ = ShowScrollBar(self.hwnd, SB_BOTH, false);
        let style = WINDOW_STYLE(GetWindowLongW(self.hwnd, GWL_STYLE) as u32);
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: self.px(w),
            bottom: self.px(h),
        };
        let _ = AdjustWindowRectExForDpi(
            &mut rect,
            style,
            false,
            WINDOW_EX_STYLE(GetWindowLongW(self.hwnd, GWL_EXSTYLE) as u32),
            (self.scale * 96.) as u32,
        );
        let mut monitor = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let mut outer = RECT::default();
        let _ = GetWindowRect(self.hwnd, &mut outer);
        let mut width = rect.right - rect.left;
        let mut height = rect.bottom - rect.top;
        if GetMonitorInfoW(
            MonitorFromWindow(self.hwnd, MONITOR_DEFAULTTONEAREST),
            &mut monitor,
        )
        .as_bool()
        {
            width = width.min(monitor.rcWork.right - monitor.rcWork.left - 16);
            height = height.min(monitor.rcWork.bottom - monitor.rcWork.top - 16);
            if self.worker.is_some() {
                outer.left = outer
                    .left
                    .clamp(monitor.rcWork.left, monitor.rcWork.right - width);
                outer.top = outer
                    .top
                    .clamp(monitor.rcWork.top, monitor.rcWork.bottom - height);
            }
        }
        let _ = SetWindowPos(
            self.hwnd,
            None,
            outer.left,
            outer.top,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
        self.sync_scroll();
    }
    unsafe fn sync_scroll(&mut self) {
        for _ in 0..2 {
            let mut r = RECT::default();
            let _ = GetClientRect(self.hwnd, &mut r);
            for (bar, length, page, position) in [
                (SB_HORZ, self.content.cx, r.right, self.scroll.x),
                (SB_VERT, self.content.cy, r.bottom, self.scroll.y),
            ] {
                let info = SCROLLINFO {
                    cbSize: size_of::<SCROLLINFO>() as u32,
                    fMask: SIF_RANGE | SIF_PAGE | SIF_POS,
                    nMin: 0,
                    nMax: length - 1,
                    nPage: page.max(1) as u32,
                    nPos: position,
                    ..Default::default()
                };
                SetScrollInfo(self.hwnd, bar, &info, true);
            }
        }
        self.scroll_to(self.scroll.x, self.scroll.y);
    }
    unsafe fn scroll_to(&mut self, x: i32, y: i32) {
        let mut r = RECT::default();
        let _ = GetClientRect(self.hwnd, &mut r);
        let x = x.clamp(0, (self.content.cx - r.right).max(0));
        let y = y.clamp(0, (self.content.cy - r.bottom).max(0));
        let dx = self.scroll.x - x;
        let dy = self.scroll.y - y;
        self.scroll = POINT { x, y };
        if dx != 0 || dy != 0 {
            for &h in self.children.values() {
                let mut r = RECT::default();
                let _ = GetWindowRect(h, &mut r);
                let mut origin = POINT {
                    x: r.left,
                    y: r.top,
                };
                let _ = ScreenToClient(self.hwnd, &mut origin);
                let _ = SetWindowPos(
                    h,
                    None,
                    origin.x + dx,
                    origin.y + dy,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            let _ = InvalidateRect(Some(self.hwnd), None, true);
        }
        for (bar, position) in [(SB_HORZ, x), (SB_VERT, y)] {
            let info = SCROLLINFO {
                cbSize: size_of::<SCROLLINFO>() as u32,
                fMask: SIF_POS,
                nPos: position,
                ..Default::default()
            };
            SetScrollInfo(self.hwnd, bar, &info, true);
        }
    }
    unsafe fn scroll_bar(&mut self, horizontal: bool, code: u32) {
        let bar = if horizontal { SB_HORZ } else { SB_VERT };
        let mut info = SCROLLINFO {
            cbSize: size_of::<SCROLLINFO>() as u32,
            fMask: SIF_ALL,
            ..Default::default()
        };
        let _ = GetScrollInfo(self.hwnd, bar, &mut info);
        let next = match code {
            0 => info.nPos - self.px(40),
            1 => info.nPos + self.px(40),
            2 => info.nPos - info.nPage as i32,
            3 => info.nPos + info.nPage as i32,
            4 | 5 => info.nTrackPos,
            6 => info.nMin,
            7 => info.nMax,
            _ => info.nPos,
        };
        if horizontal {
            self.scroll_to(next, self.scroll.y);
        } else {
            self.scroll_to(self.scroll.x, next);
        }
    }
    unsafe fn reveal(&mut self, child: HWND) {
        if !IsChild(self.hwnd, child).as_bool() {
            return;
        }
        let mut r = RECT::default();
        let _ = GetWindowRect(child, &mut r);
        let mut origin = POINT {
            x: r.left,
            y: r.top,
        };
        let _ = ScreenToClient(self.hwnd, &mut origin);
        let mut client = RECT::default();
        let _ = GetClientRect(self.hwnd, &mut client);
        let x = self.scroll.x
            + if origin.x < 0 || r.right - r.left > client.right {
                origin.x
            } else {
                (origin.x + r.right - r.left - client.right).max(0)
            };
        let y = self.scroll.y
            + if origin.y < 0 || r.bottom - r.top > client.bottom {
                origin.y
            } else {
                (origin.y + r.bottom - r.top - client.bottom).max(0)
            };
        self.scroll_to(x, y);
    }
    unsafe fn build(&mut self) -> Result<(), String> {
        for (_, h) in self.children.drain() {
            let _ = DestroyWindow(h);
        }
        self.muted.clear();
        self.last_status.clear();
        if self.mode.is_none() {
            self.resize(760, 448);
            let brand = self.label(400, "Kausshair", 32, 28, 300, 32)?;
            SendMessageW(
                brand,
                WM_SETFONT,
                Some(WPARAM(self.brand.0 as usize)),
                Some(LPARAM(1)),
            );
            self.button(103, "@kauie / GitHub", 552, 28, 176, 36)?;
            let title = self.label(401, "Choose a mode", 32, 112, 696, 40)?;
            SendMessageW(
                title,
                WM_SETFONT,
                Some(WPARAM(self.heading.0 as usize)),
                Some(LPARAM(1)),
            );
            self.caption(402, "Pick the tools you want to use.", 32, 160, 696, 24)?;
            self.button(101, "Universal", 32, 216, 336, 144)?;
            self.button(102, "VALORANT", 392, 216, 336, 144)?;
            self.caption(403, "You can change modes at any time.", 32, 400, 480, 24)?;
            self.button(104, "Quit", 632, 392, 96, 36)?;
            let _ = InvalidateRect(Some(self.hwnd), None, true);
            return Ok(());
        }
        self.resize(912, 704);
        let brand = self.label(400, "Kausshair", 24, 28, 152, 32)?;
        SendMessageW(
            brand,
            WM_SETFONT,
            Some(WPARAM(self.brand.0 as usize)),
            Some(LPARAM(1)),
        );
        self.caption(
            401,
            if self.mode == Some(Mode::Valorant) {
                "VALORANT"
            } else {
                "Universal"
            },
            24,
            72,
            152,
            24,
        )?;
        let tabs: &[(i32, &str)] = if self.mode == Some(Mode::Valorant) {
            &[
                (10, "Crosshair"),
                (11, "Color filter"),
                (12, "Spray guide"),
                (13, "Shortcuts"),
            ]
        } else {
            &[(10, "Crosshair"), (13, "Shortcuts")]
        };
        for (i, &(id, title)) in tabs.iter().enumerate() {
            let h = self.button(id, title, 16, 128 + i as i32 * 48, 160, 40)?;
            if self.tab == (id - 10) as u32 {
                let _ = SetPropW(h, w!("KausshairSelected"), Some(HANDLE(h.0)));
            }
        }
        self.button(100, "Change mode", 16, 568, 160, 36)?;
        self.button(104, "Quit", 16, 616, 160, 36)?;
        self.button(103, "@kauie / GitHub", 16, 664, 160, 28)?;
        let (title, subtitle) = match self.tab {
            0 => (
                "Crosshair",
                "Shape, color and placement. Changes apply as you adjust.",
            ),
            1 => (
                "Color filter",
                "A grayscale scene with your outline color kept visible.",
            ),
            2 => (
                "Spray guide",
                "A visual reference for the weapon you choose.",
            ),
            _ => ("Shortcuts", "Select a binding, press the keys, then apply."),
        };
        let h = self.label(402, title, 216, 28, 664, 40)?;
        SendMessageW(
            h,
            WM_SETFONT,
            Some(WPARAM(self.heading.0 as usize)),
            Some(LPARAM(1)),
        );
        self.caption(403, subtitle, 216, 76, 664, 24)?;
        match self.tab {
            0 => self.crosshair_page()?,
            1 => self.filter_page()?,
            2 => self.guide_page()?,
            _ => self.keys_page()?,
        }
        self.button(200, "Hide to tray", 216, 616, 152, 36)?;
        self.caption(
            404,
            if self.mode == Some(Mode::Valorant) {
                "Emergency off: Ctrl + Alt + F9"
            } else {
                "Double-click the tray icon to return."
            },
            392,
            626,
            488,
            24,
        )?;
        self.caption(300, "", 216, 668, 664, 32)?;
        self.refresh_status();
        let _ = InvalidateRect(Some(self.hwnd), None, true);
        Ok(())
    }
    unsafe fn crosshair_page(&mut self) -> Result<(), String> {
        let c = self.settings.crosshair.clone();
        self.combo(
            1000,
            "Shape",
            &["Cross", "X", "Circle", "Dot", "T"].map(String::from),
            c.shape as usize,
            216,
            120,
            352,
        )?;
        self.button(
            1001,
            &format!("Fill  #{:06X}", settings::colorref_to_rgb(c.fill)),
            216,
            196,
            168,
            36,
        )?;
        self.button(
            1002,
            &format!("Edge  #{:06X}", settings::colorref_to_rgb(c.edge)),
            400,
            196,
            168,
            36,
        )?;
        for (id, label, min, max, value, y) in [
            (1010, "Size", 2, 128, c.size, 256),
            (1011, "Thickness", 1, 32, c.stroke, 320),
            (1012, "Gap", 0, 126, c.gap, 384),
            (1013, "Opacity", 1, 100, c.opacity, 448),
        ] {
            self.slider(id, label, min, max, value as i32, y)?;
        }
        self.check(1014, "Outline", c.outline, 216, 520, 152)?;
        self.check(1015, "Center dot", c.dot, 400, 520, 168)?;
        self.check(1024, "Show crosshair", c.visible, 216, 564, 352)?;
        self.caption(405, "Preview / actual size", 600, 120, 280, 20)?;
        self.control(
            ID_PREVIEW,
            w!("BUTTON"),
            "Crosshair preview on light and dark backgrounds",
            WINDOW_STYLE(BS_OWNERDRAW as u32),
            600,
            148,
            280,
            144,
        )?;
        self.button(105, "Import code", 600, 308, 132, 36)?;
        self.button(106, "Copy code", 748, 308, 132, 36)?;
        let list: Vec<String> = self.displays.iter().map(|d| d.title()).collect();
        let selected = self
            .displays
            .iter()
            .position(|d| d.name == c.display)
            .unwrap_or_else(|| self.displays.iter().position(|d| d.primary).unwrap_or(0));
        self.combo(1020, "Display", &list, selected, 600, 368, 280)?;
        self.edit(1021, "Offset X", &c.dx.to_string(), 600, 448, 132)?;
        self.edit(1022, "Offset Y", &c.dy.to_string(), 748, 448, 132)?;
        self.combo(
            1023,
            "Appearance",
            &["System", "Light", "Dark"].map(String::from),
            c.theme as usize,
            600,
            528,
            280,
        )?;
        Ok(())
    }
    unsafe fn filter_page(&mut self) -> Result<(), String> {
        let f = self.settings.filter.clone();
        let on = self
            .worker
            .as_ref()
            .is_some_and(|w| w.shared.filter.load(std::sync::atomic::Ordering::Acquire));
        self.combo(
            1103,
            "In-game outline",
            &COLORS.map(String::from),
            COLORS.iter().position(|c| *c == f.source).unwrap_or(0),
            216,
            120,
            168,
        )?;
        self.combo(
            1104,
            "Show as",
            &["Purple", "Yellow", "Red", "Custom"].map(String::from),
            ["Purple", "Yellow", "Red", "Custom"]
                .iter()
                .position(|c| *c == f.output)
                .unwrap_or(0),
            400,
            120,
            168,
        )?;
        self.edit(
            1105,
            "Custom color / #RRGGBB",
            &f.custom_color,
            216,
            200,
            224,
        )?;
        self.button(1106, "Pick color", 456, 224, 112, 34)?;
        for (id, label, min, max, value, y) in [
            (1110, "Background brightness", -35, 35, f.background, 280),
            (1111, "Outline brightness", -30, 50, f.outline, 352),
            (1112, "Contrast", -30, 50, f.contrast, 424),
            (1113, "Color matching", 0, 100, f.matching, 496),
        ] {
            self.slider(id, label, min, max, value, y)?;
        }
        self.caption(
            1119,
            "Matching also affects scenery with the same color.",
            216,
            572,
            352,
            32,
        )?;
        self.button(
            1100,
            if on {
                "Disable filter"
            } else {
                "Enable filter"
            },
            600,
            120,
            280,
            44,
        )?;
        self.caption(
            1120,
            "Settings minimize when enabled.\r\nToggle: Ctrl + Alt + F8",
            600,
            176,
            280,
            40,
        )?;
        self.button(1101, "Recommended tuning", 600, 232, 280, 36)?;
        let list: Vec<String> = self.displays.iter().map(|d| d.title()).collect();
        let selected = self
            .displays
            .iter()
            .position(|d| d.name == f.display)
            .unwrap_or_else(|| self.displays.iter().position(|d| d.primary).unwrap_or(0));
        self.combo(1102, "Display", &list, selected, 600, 292, 280)?;
        self.combo(
            1107,
            "Frame rate",
            &LIMITS.map(|v| {
                if v == 0 {
                    "Auto".into()
                } else {
                    format!("{v} fps")
                }
            }),
            LIMITS.iter().position(|v| *v == f.frame_limit).unwrap_or(0),
            600,
            368,
            280,
        )?;
        self.check(1115, "Low delay", f.low_latency, 600, 436, 280)?;
        self.check(1116, "Boost thin outlines", f.boost_outlines, 600, 472, 280)?;
        self.check(
            1114,
            "VALORANT only",
            f.effective_game_only(),
            600,
            508,
            280,
        )?;
        self.check(1117, "Screen proof", f.screen_proof, 600, 544, 280)?;
        self.caption(
            1118,
            if f.screen_proof {
                "Hidden from supported screen captures."
            } else {
                "Stream visible. Share the whole display."
            },
            600,
            584,
            280,
            28,
        )?;
        self.capture_controls();
        Ok(())
    }
    unsafe fn guide_page(&mut self) -> Result<(), String> {
        let g = self.settings.guide.clone();
        let on = self
            .worker
            .as_ref()
            .is_some_and(|w| w.shared.guide.load(std::sync::atomic::Ordering::Acquire));
        self.check(1200, "Enable visual spray guide", on, 216, 120, 352)?;
        self.combo(
            1201,
            "Weapon",
            &WEAPONS.map(String::from),
            g.weapon,
            216,
            208,
            352,
        )?;
        let keys = crouch_keys();
        self.combo(
            1202,
            "Crouch key",
            &keys.iter().map(|(_, s)| s.clone()).collect::<Vec<_>>(),
            keys.iter()
                .position(|(k, _)| *k == g.crouch_key)
                .unwrap_or(0),
            216,
            296,
            168,
        )?;
        self.combo(
            1203,
            "Crouch behavior",
            &["Hold", "Toggle"].map(String::from),
            g.crouch_toggle as usize,
            400,
            296,
            168,
        )?;
        self.label(1205, "Guide off", 216, 400, 352, 28)?;
        self.caption(
            1206,
            "The guide starts off each time you open Kausshair.",
            216,
            444,
            352,
            48,
        )?;
        self.label(1207, "Using the guide", 600, 208, 280, 28)?;
        self.caption(1204, "Choose a weapon, then hold the left mouse button to see its estimated spray path.\r\n\r\nAres and Odin use ADS. Other profiles use normal fire.\r\n\r\nSelect weapons manually.", 600, 252, 280, 216)?;
        Ok(())
    }
    unsafe fn keys_page(&mut self) -> Result<(), String> {
        let c = self.settings.crosshair.clone();
        let g = self.settings.guide.clone();
        let fields = if self.mode == Some(Mode::Valorant) {
            vec![
                (1300, "Toggle crosshair", c.toggle_key),
                (1301, "Toggle spray guide", g.toggle_key),
                (1302, "Next weapon", g.next_key),
                (1303, "Previous weapon", g.prev_key),
            ]
        } else {
            vec![(1300, "Toggle crosshair", c.toggle_key)]
        };
        for (i, (id, label, key)) in fields.into_iter().enumerate() {
            let y = 120 + i as i32 * 64;
            self.label(id + 4000, label, 216, y + 8, 200, 28)?;
            let h = self.control(
                id,
                w!("msctls_hotkey32"),
                label,
                WS_TABSTOP,
                432,
                y,
                168,
                36,
            )?;
            SendMessageW(h, HKM_SETHOTKEY, Some(WPARAM(key as usize)), None);
        }
        if self.mode == Some(Mode::Valorant) {
            self.label(1309, "Always available", 640, 120, 240, 28)?;
            self.caption(1304, "Ctrl + Alt + F8\r\nToggle color filter\r\n\r\nCtrl + Alt + F9\r\nEmergency off and show settings", 640, 168, 240, 160)?;
        }
        self.button(1305, "Apply shortcuts", 216, 404, 176, 36)?;
        self.button(1306, "Import saved settings", 408, 404, 192, 36)?;
        self.check(
            1307,
            "Screen proof",
            self.settings.filter.screen_proof,
            216,
            488,
            384,
        )?;
        self.caption(1308, "Hide overlays from supported screen captures. Turn off to share the overlays with your display.", 216, 532, 384, 48)?;
        self.combo(
            1023,
            "Appearance",
            &["System", "Light", "Dark"].map(String::from),
            c.theme as usize,
            640,
            488,
            240,
        )?;
        Ok(())
    }
    unsafe fn apply_theme(&mut self) {
        let mut light = 1u32;
        let mut bytes = 4;
        let _ = RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some(&mut light as *mut _ as *mut _),
            Some(&mut bytes),
        );
        let dark = self.settings.crosshair.theme == 2
            || (self.settings.crosshair.theme == 0 && light == 0);
        let p = if dark { Palette::DARK } else { Palette::LIGHT };
        THEME.with(|t| t.set(p));
        if !self.brush.is_invalid() {
            let _ = DeleteObject(self.brush.into());
        }
        self.brush = CreateSolidBrush(COLORREF(p.paper));
        let v = BOOL(dark as i32);
        let _ = DwmSetWindowAttribute(
            self.hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            &v as *const _ as *const _,
            size_of::<BOOL>() as u32,
        );
        let _ = InvalidateRect(Some(self.hwnd), None, true);
    }
    unsafe fn capture_controls(&self) {
        let f = &self.settings.filter;
        for id in [1105, 1106] {
            if let Some(h) = self.children.get(&id) {
                let _ = EnableWindow(*h, f.output == "Custom");
            }
        }
        if let Some(h) = self.children.get(&1114) {
            let _ = EnableWindow(*h, f.screen_proof);
            SendMessageW(
                *h,
                BM_SETCHECK,
                Some(WPARAM(f.effective_game_only() as usize)),
                None,
            );
        }
    }
    fn changed(&mut self) {
        unsafe {
            if let Err(e) = native::affinity(self.hwnd, self.settings.filter.screen_proof) {
                self.status = format!("Screen proof could not be applied to settings: {e}");
                self.local_notice = Instant::now();
            }
        }
        if let Some(w) = &self.worker {
            w.shared.update(&self.settings, self.mode);
        }
        unsafe {
            SetTimer(Some(self.hwnd), 2, 400, None);
            if let Some(h) = self.children.get(&ID_PREVIEW) {
                let _ = InvalidateRect(Some(*h), None, false);
            }
        }
    }
    fn persist(&mut self) {
        if self.save_blocked {
            return;
        }
        if let Err(e) = settings::save(&self.path, &self.settings) {
            self.status = format!("Could not save settings: {e}");
            self.local_notice = Instant::now();
        }
    }
    unsafe fn add_tray(&mut self) {
        self.tray = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.hwnd,
            uID: 1,
            uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
            uCallbackMessage: TRAY,
            hIcon: LoadIconW(
                Some(GetModuleHandleW(None).unwrap_or_default().into()),
                PCWSTR(std::ptr::without_provenance(1)),
            )
            .unwrap_or_default(),
            ..Default::default()
        };
        let tip = wide("Kausshair â€” double-click for settings");
        self.tray.szTip[..tip.len()].copy_from_slice(&tip);
        let _ = Shell_NotifyIconW(NIM_ADD, &self.tray);
    }
    unsafe fn register_keys(&mut self) -> bool {
        if !self.emergency_ready && self.worker.is_some() {
            self.emergency_ready = RegisterHotKey(
                Some(self.hwnd),
                6,
                MOD_NOREPEAT | MOD_CONTROL | MOD_ALT,
                0x78,
            )
            .is_ok();
        }
        let mut bindings = vec![(1, self.settings.crosshair.toggle_key)];
        if self.mode == Some(Mode::Valorant) {
            bindings.extend([
                (2, self.settings.guide.toggle_key),
                (3, self.settings.guide.next_key),
                (4, self.settings.guide.prev_key),
                (5, 0x06_77),
            ]);
        }
        let mut seen = vec![0x0678];
        for (_, key) in &bindings {
            if *key != 0 {
                if seen.contains(key) {
                    self.status = "Two actions use the same shortcut.".into();
                    self.keys_ready = false;
                    if let Some(w) = &self.worker {
                        w.shared.off();
                    }
                    return false;
                }
                seen.push(*key);
            }
        }
        for id in 1..=5 {
            let _ = UnregisterHotKey(Some(self.hwnd), id);
        }
        let mut ok = self.emergency_ready;
        for (id, key) in bindings {
            if key == 0 {
                continue;
            }
            let flags = key >> 8;
            let mods = MOD_NOREPEAT
                | if flags & 1 != 0 {
                    MOD_SHIFT
                } else {
                    HOT_KEY_MODIFIERS(0)
                }
                | if flags & 2 != 0 {
                    MOD_CONTROL
                } else {
                    HOT_KEY_MODIFIERS(0)
                }
                | if flags & 4 != 0 {
                    MOD_ALT
                } else {
                    HOT_KEY_MODIFIERS(0)
                };
            if RegisterHotKey(Some(self.hwnd), id, mods, (key & 255) as u32).is_err() {
                ok = false;
            }
        }
        self.keys_ready = ok;
        if !ok {
            self.status = if self.emergency_ready {
                "A shortcut is already in use. Change it under Shortcuts."
            } else {
                "Close older overlays, then Apply shortcuts (Ctrl+Alt+F9 is busy)."
            }
            .into();
            if let Some(w) = &self.worker {
                w.shared.off();
            }
        }
        ok
    }
    unsafe fn guide_enable(&mut self, on: bool) {
        let on = on && self.mode == Some(Mode::Valorant);
        let device = RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 2,
            dwFlags: if on {
                RIDEV_INPUTSINK | RIDEV_DEVNOTIFY
            } else {
                RIDEV_REMOVE
            },
            hwndTarget: if on { self.hwnd } else { HWND::default() },
        };
        let ok = RegisterRawInputDevices(&[device], size_of::<RAWINPUTDEVICE>() as u32).is_ok();
        if let Some(w) = &self.worker {
            w.shared
                .guide
                .store(on && ok, std::sync::atomic::Ordering::Release);
            w.shared
                .reset_guide
                .store(true, std::sync::atomic::Ordering::Release);
            w.shared
                .pressed
                .store(false, std::sync::atomic::Ordering::Release);
            w.shared.wake.signal();
        }
        if !ok && on {
            self.status = "Could not register mouse input for the guide.".into();
        }
        if let Some(h) = self.children.get(&1200) {
            SendMessageW(*h, BM_SETCHECK, Some(WPARAM((on && ok) as usize)), None);
        }
    }
    unsafe fn choose_mode(&mut self, mode: Option<Mode>) {
        self.guide_enable(false);
        if let Some(w) = &self.worker {
            w.shared.off();
        }
        self.mode = mode;
        self.tab = 0;
        self.register_keys();
        self.changed();
        if let Err(e) = self.build() {
            self.status = e;
        }
    }
    unsafe fn toggle_filter(&mut self) {
        if self.mode != Some(Mode::Valorant) || !self.keys_ready {
            self.status = "Set available shortcuts before enabling the filter.".into();
            return;
        }
        if let Some(w) = &self.worker {
            let on = w.shared.filter.load(std::sync::atomic::Ordering::Acquire);
            if on {
                w.shared.off();
            } else {
                w.shared
                    .filter
                    .store(true, std::sync::atomic::Ordering::Release);
                w.shared.wake.signal();
                let _ = ShowWindow(self.hwnd, SW_MINIMIZE);
            }
        }
        self.refresh_status();
    }
    unsafe fn refresh_status(&mut self) {
        let mut status = self.status.clone();
        if let Some(w) = &self.worker {
            let message = w.shared.status.lock().unwrap().clone();
            if !self.save_blocked
                && (self.status == "Ready"
                    || self.status.is_empty()
                    || self.local_notice.elapsed() > Duration::from_secs(5))
            {
                status = message;
            }
            let on = w.shared.filter.load(std::sync::atomic::Ordering::Acquire);
            if let Some(h) = self.children.get(&1100) {
                set_text(
                    *h,
                    if on {
                        "Disable filter"
                    } else {
                        "Enable filter"
                    },
                );
            }
            if let Some(h) = self.children.get(&1205) {
                let text = if !w.shared.guide.load(std::sync::atomic::Ordering::Acquire) {
                    "Guide off"
                } else if !w
                    .shared
                    .guide_live
                    .load(std::sync::atomic::Ordering::Acquire)
                {
                    "Guide paused outside VALORANT"
                } else if w.shared.crouched.load(std::sync::atomic::Ordering::Acquire) {
                    "Crouching profile active"
                } else {
                    "Standing profile active"
                };
                if window_text(*h) != text {
                    set_text(*h, text);
                }
            }
        }
        if self.tab == 1
            && self.settings.filter.output == "Custom"
            && self.children.contains_key(&1105)
            && settings::hex_rgb(&self.get_text(1105)).is_none()
        {
            status = "Custom color needs six hex digits, for example #12ABEF.".into();
        }
        if status != self.last_status {
            if let Some(h) = self.children.get(&300) {
                set_text(*h, &status);
            }
            self.last_status = status;
        }
    }
    unsafe fn show(&self) {
        let _ = ShowWindow(self.hwnd, SW_RESTORE);
        let _ = SetForegroundWindow(self.hwnd);
    }
    unsafe fn tray_menu(&mut self) {
        let Ok(menu) = CreatePopupMenu() else {
            return;
        };
        let _ = AppendMenuW(menu, MF_STRING, 1, w!("Settings"));
        let title = wide(if self.settings.crosshair.visible {
            "Hide crosshair"
        } else {
            "Show crosshair"
        });
        let _ = AppendMenuW(menu, MF_STRING, 2, PCWSTR(title.as_ptr()));
        if self.mode == Some(Mode::Valorant) {
            let _ = AppendMenuW(menu, MF_STRING, 3, w!("Toggle spray guide"));
            let _ = AppendMenuW(menu, MF_STRING, 4, w!("Toggle filter"));
            let _ = AppendMenuW(menu, MF_STRING, 5, w!("Emergency off"));
        }
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, None);
        let _ = AppendMenuW(menu, MF_STRING, 6, w!("Quit"));
        let mut p = POINT::default();
        let _ = GetCursorPos(&mut p);
        let _ = SetForegroundWindow(self.hwnd);
        let item = TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
            p.x,
            p.y,
            Some(0),
            self.hwnd,
            None,
        )
        .0;
        let _ = DestroyMenu(menu);
        match item {
            1 => self.show(),
            2 => self.hotkey_action(1),
            3 => self.hotkey_action(2),
            4 => self.toggle_filter(),
            5 => self.hotkey_action(6),
            6 => self.quit(),
            _ => {}
        }
        let _ = PostMessageW(Some(self.hwnd), WM_NULL, WPARAM(0), LPARAM(0));
    }
    unsafe fn quit(&mut self) {
        if self.closing.is_some() {
            return;
        }
        self.guide_enable(false);
        self.persist();
        if let Some(w) = &self.worker {
            w.shared.finish();
        }
        self.closing = Some(Instant::now());
        self.status = "Closingâ€¦".into();
        let _ = Shell_NotifyIconW(NIM_DELETE, &self.tray);
        SetTimer(Some(self.hwnd), 1, 20, None);
    }
    unsafe fn command(&mut self, id: i32, notification: u32) {
        if self.closing.is_some() {
            return;
        }
        let old_status = self.status.clone();
        match id {
            101 => self.choose_mode(Some(Mode::Universal)),
            102 => self.choose_mode(Some(Mode::Valorant)),
            100 => self.choose_mode(None),
            103 => {
                let _ = ShellExecuteW(
                    Some(self.hwnd),
                    w!("open"),
                    w!("https://github.com/kauie"),
                    None,
                    None,
                    SW_SHOWNORMAL,
                );
            }
            104 => self.quit(),
            10..=13 => {
                self.tab = (id - 10) as u32;
                if let Err(e) = self.build() {
                    self.status = e;
                }
            }
            200 => {
                let _ = ShowWindow(self.hwnd, SW_HIDE);
            }
            105 => {
                if let Some(c) =
                    dialogs::import_crosshair(self.hwnd, &self.settings.crosshair, self.font)
                {
                    self.settings.crosshair = c;
                    self.changed();
                }
            }
            106 => {
                if copy_text(self.hwnd, &self.settings.crosshair.code()).is_ok() {
                    self.status = "Crosshair code copied.".into();
                } else {
                    self.status = "Clipboard busy. Try again.".into();
                }
            }
            1000 if notification == CBN_SELCHANGE => {
                self.settings.crosshair.shape = self.selection(id) as u32;
                self.changed();
            }
            1001 | 1002 => {
                let old = if id == 1001 {
                    self.settings.crosshair.fill
                } else {
                    self.settings.crosshair.edge
                };
                if let Some(color) = choose_color(self.hwnd, old) {
                    if id == 1001 {
                        self.settings.crosshair.fill = color;
                    } else {
                        self.settings.crosshair.edge = color;
                    }
                    self.changed();
                    let _ = self.build();
                }
            }
            1014 => {
                self.settings.crosshair.outline = self.checked(id);
                self.changed();
            }
            1015 => {
                self.settings.crosshair.dot = self.checked(id);
                self.changed();
            }
            1024 => {
                self.settings.crosshair.visible = self.checked(id);
                self.changed();
            }
            1020 if notification == CBN_SELCHANGE => {
                let i = self.selection(id);
                if let Some(d) = self.displays.get(i) {
                    self.settings.crosshair.display = d.name.clone();
                    self.changed();
                }
            }
            1021 | 1022 if notification == EN_KILLFOCUS => {
                let parsed = self
                    .get_text(id)
                    .parse::<i32>()
                    .ok()
                    .filter(|v| (-8192..=8192).contains(v));
                if let Some(v) = parsed {
                    if id == 1021 {
                        self.settings.crosshair.dx = v;
                    } else {
                        self.settings.crosshair.dy = v;
                    }
                    self.changed();
                } else {
                    self.status = "Offsets must be between -8192 and 8192.".into();
                }
            }
            1023 if notification == CBN_SELCHANGE => {
                self.settings.crosshair.theme = self.selection(id) as u32;
                self.apply_theme();
                self.changed();
                let _ = self.build();
            }
            1100 => self.toggle_filter(),
            1101 => {
                self.settings.filter.recommended();
                self.changed();
                let _ = self.build();
            }
            1102 if notification == CBN_SELCHANGE => {
                if let Some(d) = self.displays.get(self.selection(id)) {
                    self.settings.filter.display = d.name.clone();
                    self.changed();
                }
            }
            1103 if notification == CBN_SELCHANGE => {
                self.settings.filter.source = COLORS[self.selection(id).min(2)].into();
                self.settings.filter.recommended();
                self.changed();
                let _ = self.build();
            }
            1104 if notification == CBN_SELCHANGE => {
                self.settings.filter.output =
                    ["Purple", "Yellow", "Red", "Custom"][self.selection(id).min(3)].into();
                self.capture_controls();
                self.changed();
            }
            1105 if notification == EN_CHANGE => {
                let t = self.get_text(id);
                if let Some(c) = settings::hex_rgb(&t) {
                    self.settings.filter.custom_color = format!("#{c:06X}");
                    self.changed();
                } else {
                    self.status = "Custom color needs six hex digits: #RRGGBB.".into();
                }
            }
            1106 => {
                let old = settings::hex_rgb(&self.settings.filter.custom_color).unwrap_or(0xdc75ff);
                if let Some(c) = choose_color(self.hwnd, settings::colorref_to_rgb(old)) {
                    self.settings.filter.custom_color =
                        format!("#{:06X}", settings::colorref_to_rgb(c));
                    self.changed();
                    let _ = self.build();
                }
            }
            1107 if notification == CBN_SELCHANGE => {
                self.settings.filter.frame_limit = LIMITS[self.selection(id).min(6)];
                self.changed();
            }
            1114 => {
                self.settings.filter.game_only = self.checked(id);
                self.changed();
            }
            1115 => {
                self.settings.filter.low_latency = self.checked(id);
                self.changed();
            }
            1116 => {
                self.settings.filter.boost_outlines = self.checked(id);
                self.changed();
            }
            1117 | 1307 => {
                self.settings.filter.screen_proof = self.checked(id);
                self.changed();
                let _ = self.build();
            }
            1200 => self.guide_enable(self.checked(id)),
            1201 if notification == CBN_SELCHANGE => {
                self.settings.guide.weapon = self.selection(id).min(6);
                self.changed();
            }
            1202 if notification == CBN_SELCHANGE => {
                if let Some((k, _)) = crouch_keys().get(self.selection(id)) {
                    self.settings.guide.crouch_key = *k;
                    self.changed();
                }
            }
            1203 if notification == CBN_SELCHANGE => {
                self.settings.guide.crouch_toggle = self.selection(id) == 1;
                self.changed();
            }
            1305 => {
                let previous = (
                    self.settings.crosshair.toggle_key,
                    self.settings.guide.clone(),
                );
                self.settings.crosshair.toggle_key = self.hotkey(1300);
                if self.mode == Some(Mode::Valorant) {
                    self.settings.guide.toggle_key = self.hotkey(1301);
                    self.settings.guide.next_key = self.hotkey(1302);
                    self.settings.guide.prev_key = self.hotkey(1303);
                }
                if self.register_keys() {
                    self.status = "Shortcuts saved.".into();
                    self.changed();
                } else {
                    let error = self.status.clone();
                    self.settings.crosshair.toggle_key = previous.0;
                    self.settings.guide = previous.1;
                    self.register_keys();
                    self.status = error;
                }
            }
            1306 => {
                if let Some(path) = open_settings_file(self.hwnd) {
                    let mut candidate = self.settings.clone();
                    match candidate.import_file(&path) {
                        Ok(()) => {
                            self.guide_enable(false);
                            if let Some(w) = &self.worker {
                                w.shared.off();
                            }
                            if self.save_blocked {
                                let backup = self
                                    .path
                                    .with_extension(format!("json.backup-{}", native::now_100ns()));
                                if std::fs::copy(&self.path, &backup).is_err() {
                                    self.status="Could not back up the existing file; import was cancelled.".into();
                                    return;
                                }
                            }
                            self.save_blocked = false;
                            self.settings = candidate;
                            self.status = "Settings imported; originals kept.".into();
                            self.register_keys();
                            self.apply_theme();
                            self.changed();
                            let _ = self.build();
                        }
                        Err(e) => self.status = e,
                    }
                }
            }
            _ => {}
        }
        if self.status != old_status {
            self.local_notice = Instant::now();
        }
        self.refresh_status();
    }
    unsafe fn slider_changed(&mut self, id: i32) {
        let v = SendMessageW(self.children[&id], TBM_GETPOS, None, None).0 as i32;
        match id {
            1010 => {
                self.settings.crosshair.size = v as u32;
                "Size"
            }
            1011 => {
                self.settings.crosshair.stroke = v as u32;
                "Thickness"
            }
            1012 => {
                self.settings.crosshair.gap = v as u32;
                "Gap"
            }
            1013 => {
                self.settings.crosshair.opacity = v as u32;
                "Opacity"
            }
            1110 => {
                self.settings.filter.background = v;
                "Background"
            }
            1111 => {
                self.settings.filter.outline = v;
                "Outline brightness"
            }
            1112 => {
                self.settings.filter.contrast = v;
                "Contrast"
            }
            1113 => {
                self.settings.filter.matching = v;
                "Color matching"
            }
            _ => return,
        };
        set_text(self.children[&(id + 5000)], &controls::value(id, v));
        self.changed();
    }
    unsafe fn checked(&self, id: i32) -> bool {
        self.children
            .get(&id)
            .is_some_and(|h| SendMessageW(*h, BM_GETCHECK, None, None).0 != 0)
    }
    unsafe fn selection(&self, id: i32) -> usize {
        self.children
            .get(&id)
            .map(|h| SendMessageW(*h, CB_GETCURSEL, None, None).0.max(0) as usize)
            .unwrap_or(0)
    }
    unsafe fn hotkey(&self, id: i32) -> u16 {
        self.children
            .get(&id)
            .map(|h| SendMessageW(*h, HKM_GETHOTKEY, None, None).0 as u16)
            .unwrap_or(0)
    }
    unsafe fn get_text(&self, id: i32) -> String {
        self.children
            .get(&id)
            .map(|h| window_text(*h))
            .unwrap_or_default()
    }
    unsafe fn hotkey_action(&mut self, id: usize) {
        match id {
            1 => {
                self.settings.crosshair.visible = !self.settings.crosshair.visible;
                if let Some(h) = self.children.get(&1024) {
                    SendMessageW(
                        *h,
                        BM_SETCHECK,
                        Some(WPARAM(self.settings.crosshair.visible as usize)),
                        None,
                    );
                }
                self.changed();
            }
            2 => {
                let on = self
                    .worker
                    .as_ref()
                    .is_some_and(|w| w.shared.guide.load(std::sync::atomic::Ordering::Acquire));
                self.guide_enable(!on);
            }
            3 | 4 => {
                if self.mode != Some(Mode::Valorant) {
                    return;
                }
                self.settings.guide.weapon =
                    (self.settings.guide.weapon + if id == 3 { 1 } else { 6 }) % 7;
                if let Some(h) = self.children.get(&1201) {
                    SendMessageW(
                        *h,
                        CB_SETCURSEL,
                        Some(WPARAM(self.settings.guide.weapon)),
                        None,
                    );
                }
                if let Some(w) = &self.worker {
                    w.shared
                        .announce
                        .store(true, std::sync::atomic::Ordering::Release);
                }
                self.changed();
            }
            5 => self.toggle_filter(),
            6 => {
                self.guide_enable(false);
                if let Some(w) = &self.worker {
                    w.shared.off();
                }
                self.show();
            }
            _ => {}
        }
    }
}
impl Drop for App {
    fn drop(&mut self) {
        unsafe {
            for id in 1..=6 {
                let _ = UnregisterHotKey(Some(self.hwnd), id);
            }
            self.guide_enable(false);
            let _ = Shell_NotifyIconW(NIM_DELETE, &self.tray);
            let _ = DeleteObject(self.font.into());
            let _ = DeleteObject(self.heading.into());
            let _ = DeleteObject(self.small.into());
            let _ = DeleteObject(self.strong.into());
            let _ = DeleteObject(self.brand.into());
            let _ = DeleteObject(self.brush.into());
        }
    }
}

pub unsafe fn set_text(hwnd: HWND, text: &str) {
    let t = wide(text);
    let _ = SetWindowTextW(hwnd, PCWSTR(t.as_ptr()));
}
pub unsafe fn window_text(hwnd: HWND) -> String {
    let n = GetWindowTextLengthW(hwnd).max(0) as usize;
    let mut buf = vec![0u16; n + 1];
    let count = GetWindowTextW(hwnd, &mut buf).max(0) as usize;
    String::from_utf16_lossy(&buf[..count])
}
unsafe fn choose_color(hwnd: HWND, color: u32) -> Option<u32> {
    let mut palette = [COLORREF(0); 16];
    let mut c = CHOOSECOLORW {
        lStructSize: size_of::<CHOOSECOLORW>() as u32,
        hwndOwner: hwnd,
        rgbResult: COLORREF(color),
        lpCustColors: palette.as_mut_ptr(),
        Flags: CC_RGBINIT | CC_FULLOPEN,
        ..Default::default()
    };
    if ChooseColorW(&mut c).as_bool() {
        Some(c.rgbResult.0)
    } else {
        None
    }
}
unsafe fn open_settings_file(hwnd: HWND) -> Option<PathBuf> {
    let mut buf = [0u16; 1024];
    let filter = wide("Kausshair / Outline Lab settings\0*.bin;*.json\0All files\0*.*\0");
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: hwnd,
        lpstrFilter: PCWSTR(filter.as_ptr()),
        lpstrFile: PWSTR(buf.as_mut_ptr()),
        nMaxFile: buf.len() as u32,
        Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    if GetOpenFileNameW(&mut dialog).as_bool() {
        Some(PathBuf::from(native::text(&buf)))
    } else {
        None
    }
}
unsafe fn copy_text(hwnd: HWND, text: &str) -> windows::core::Result<()> {
    OpenClipboard(Some(hwnd))?;
    struct Clipboard;
    impl Drop for Clipboard {
        fn drop(&mut self) {
            unsafe {
                let _ = CloseClipboard();
            }
        }
    }
    let _close = Clipboard;
    let text = wide(text);
    let mem = GlobalAlloc(GMEM_MOVEABLE, text.len() * 2)?;
    let ptr = GlobalLock(mem);
    if ptr.is_null() {
        let _ = GlobalFree(Some(mem));
        return Err(windows::core::Error::from_thread());
    }
    std::ptr::copy_nonoverlapping(text.as_ptr(), ptr as *mut u16, text.len());
    let _ = GlobalUnlock(mem);
    if let Err(e) =
        EmptyClipboard().and_then(|_| SetClipboardData(13, Some(HANDLE(mem.0))).map(|_| ()))
    {
        let _ = GlobalFree(Some(mem));
        return Err(e);
    }
    Ok(())
}
fn crouch_keys() -> Vec<(u16, String)> {
    let mut keys = vec![
        (0xa0, "Left Shift".into()),
        (0xa1, "Right Shift".into()),
        (0xa2, "Left Ctrl".into()),
        (0xa3, "Right Ctrl".into()),
        (0xa4, "Left Alt".into()),
        (0xa5, "Right Alt".into()),
    ];
    for c in b'A'..=b'Z' {
        keys.push((c as u16, (c as char).to_string()));
    }
    for c in b'0'..=b'9' {
        keys.push((c as u16, (c as char).to_string()));
    }
    keys
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_CTLCOLORSTATIC
        || msg == WM_CTLCOLORBTN
        || msg == WM_CTLCOLOREDIT
        || msg == WM_CTLCOLORDLG
    {
        let p = THEME.with(|t| t.get());
        let dc = HDC(wp.0 as *mut _);
        let id = GetDlgCtrlID(HWND(lp.0 as *mut _));
        let muted = APP.with(|a| {
            a.try_borrow()
                .ok()
                .is_some_and(|a| a.as_ref().is_some_and(|a| a.muted.contains(&id)))
        });
        SetTextColor(dc, COLORREF(if muted { p.muted } else { p.ink }));
        SetBkColor(dc, COLORREF(p.paper));
        return LRESULT(APP.with(|a| {
            a.try_borrow()
                .ok()
                .and_then(|v| v.as_ref().map(|a| a.brush.0 as isize))
                .unwrap_or(GetStockObject(WHITE_BRUSH).0 as isize)
        }));
    }
    if msg == WM_DRAWITEM {
        let d = &*(lp.0 as *const DRAWITEMSTRUCT);
        if d.CtlType == ODT_COMBOBOX {
            draw_combo(d);
        } else if d.CtlID as i32 == ID_PREVIEW {
            APP.with(|a| {
                if let Ok(a) = a.try_borrow()
                    && let Some(a) = a.as_ref()
                {
                    draw_preview(d, &a.settings.crosshair);
                }
            });
        } else {
            draw_button(d);
        }
        return LRESULT(1);
    }
    if msg == WM_NOTIFY {
        let hdr = &*(lp.0 as *const NMHDR);
        if hdr.code == NM_CUSTOMDRAW && matches!(hdr.idFrom, 1010..=1013 | 1110..=1113) {
            return controls::track(&*(lp.0 as *const NMCUSTOMDRAW));
        }
    }
    if msg == WM_MEASUREITEM {
        let m = &mut *(lp.0 as *mut MEASUREITEMSTRUCT);
        if m.CtlType == ODT_COMBOBOX {
            m.itemHeight = 32 * GetDpiForWindow(hwnd).max(96) / 96;
            return LRESULT(1);
        }
    }
    if msg == WM_ERASEBKGND {
        controls::background(hwnd, HDC(wp.0 as *mut _));
        return LRESULT(1);
    }
    if msg == WM_DESTROY {
        PostQuitMessage(0);
        return LRESULT(0);
    }
    let handled = APP.with(|slot| {
        let Ok(mut slot) = slot.try_borrow_mut() else {
            return false;
        };
        let Some(a) = slot.as_mut() else {
            return false;
        };
        if a.taskbar_msg != 0 && msg == a.taskbar_msg && a.worker.is_some() {
            a.add_tray();
            return true;
        }
        match msg {
            WM_COMMAND => {
                a.command((wp.0 & 0xffff) as i32, (wp.0 >> 16) as u32);
                true
            }
            WM_HSCROLL if lp.0 == 0 => {
                a.scroll_bar(true, (wp.0 & 0xffff) as u32);
                true
            }
            WM_VSCROLL => {
                a.scroll_bar(false, (wp.0 & 0xffff) as u32);
                true
            }
            WM_MOUSEWHEEL => {
                let delta = ((wp.0 >> 16) as u16 as i16) as i32;
                a.scroll_to(a.scroll.x, a.scroll.y - delta * a.px(48) / 120);
                true
            }
            WM_SIZE => {
                if a.content.cx > 0 {
                    a.sync_scroll();
                }
                true
            }
            WM_HSCROLL => {
                let id = GetDlgCtrlID(HWND(lp.0 as *mut _));
                a.slider_changed(id);
                true
            }
            WM_HOTKEY => {
                a.hotkey_action(wp.0);
                true
            }
            WM_TIMER => {
                if wp.0 == 2 {
                    let _ = KillTimer(Some(hwnd), 2);
                    a.persist();
                } else if let Some(start) = a.closing {
                    let done = a.worker.as_mut().is_none_or(|w| w.finished());
                    if done || start.elapsed() > Duration::from_secs(2) {
                        let _ = DestroyWindow(hwnd);
                    }
                } else {
                    a.refresh_status();
                }
                true
            }
            WM_CLOSE => {
                a.quit();
                true
            }
            WM_DPICHANGED => {
                let r = &*(lp.0 as *const RECT);
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    r.left,
                    r.top,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
                if let Err(e) = a.set_scale((wp.0 & 0xffff) as f32 / 96.) {
                    a.status = e;
                }
                true
            }
            WM_DISPLAYCHANGE => {
                a.displays = native::displays();
                a.changed();
                let _ = a.build();
                true
            }
            WM_SETTINGCHANGE => {
                a.apply_theme();
                let _ = a.build();
                true
            }
            WM_INPUT_DEVICE_CHANGE if wp.0 == GIDC_REMOVAL as usize => {
                if let Some(w) = &a.worker {
                    w.shared
                        .pressed
                        .store(false, std::sync::atomic::Ordering::Release);
                    w.shared
                        .reset_guide
                        .store(true, std::sync::atomic::Ordering::Release);
                    w.shared.wake.signal();
                }
                true
            }
            WM_INPUT => {
                if let Some(w) = &a.worker
                    && w.shared.guide.load(std::sync::atomic::Ordering::Acquire)
                {
                    let mut raw = RAWINPUT::default();
                    let mut size = size_of::<RAWINPUT>() as u32;
                    if GetRawInputData(
                        HRAWINPUT(lp.0 as *mut _),
                        RID_INPUT,
                        Some(&mut raw as *mut _ as *mut _),
                        &mut size,
                        size_of::<RAWINPUTHEADER>() as u32,
                    ) != u32::MAX
                        && raw.header.dwType == RIM_TYPEMOUSE.0
                    {
                        let flags = raw.data.mouse.Anonymous.Anonymous.usButtonFlags;
                        if flags & RI_MOUSE_LEFT_BUTTON_DOWN as u16 != 0 {
                            w.shared
                                .pressed
                                .store(true, std::sync::atomic::Ordering::Release);
                            w.shared.wake.signal();
                        }
                        if flags & RI_MOUSE_LEFT_BUTTON_UP as u16 != 0 {
                            w.shared
                                .pressed
                                .store(false, std::sync::atomic::Ordering::Release);
                            w.shared.wake.signal();
                        }
                    }
                }
                false
            }
            TRAY => {
                let event = (lp.0 & 0xffff) as u32;
                if event == WM_LBUTTONDBLCLK {
                    a.show();
                } else if event == WM_RBUTTONUP {
                    a.tray_menu();
                }
                true
            }
            _ => false,
        }
    });
    if handled {
        LRESULT(0)
    } else {
        DefWindowProcW(hwnd, msg, wp, lp)
    }
}
unsafe fn draw_button(d: &DRAWITEMSTRUCT) {
    controls::button(d);
}
unsafe fn draw_combo(d: &DRAWITEMSTRUCT) {
    let p = THEME.with(|p| p.get());
    let selected = d.itemState.0 & ODS_SELECTED.0 != 0;
    let b = CreateSolidBrush(COLORREF(if selected { p.accent } else { p.surface }));
    FillRect(d.hDC, &d.rcItem, b);
    let _ = DeleteObject(b.into());
    if d.itemID != u32::MAX {
        let length = SendMessageW(
            d.hwndItem,
            CB_GETLBTEXTLEN,
            Some(WPARAM(d.itemID as usize)),
            None,
        )
        .0;
        if (0..4096).contains(&length) {
            let mut label = vec![0u16; length as usize + 1];
            SendMessageW(
                d.hwndItem,
                CB_GETLBTEXT,
                Some(WPARAM(d.itemID as usize)),
                Some(LPARAM(label.as_mut_ptr() as isize)),
            );
            label.truncate(length as usize);
            SetBkMode(d.hDC, TRANSPARENT);
            SetTextColor(d.hDC, COLORREF(if selected { p.paper } else { p.ink }));
            let mut r = d.rcItem;
            r.left += 6;
            r.right -= 4;
            DrawTextW(
                d.hDC,
                &mut label,
                &mut r,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
            );
        }
    }
}
pub unsafe fn draw_preview(d: &DRAWITEMSTRUCT, c: &Crosshair) {
    let w = d.rcItem.right - d.rcItem.left;
    let h = d.rcItem.bottom - d.rcItem.top;
    if w <= 0 || h <= 0 {
        return;
    }
    let opacity = c.opacity as f64 / 100.;
    let mut pixels = vec![0u32; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let light = x < w / 2;
            let bg = if light { 236. } else { 35. };
            let cx = if light { w / 4 } else { w * 3 / 4 };
            let p = crate::crosshair::pixel(c, (x - cx) as f64 + 0.5, (y - h / 2) as f64 + 0.5);
            let a = (p >> 24) as f64 / 255. * opacity;
            let mut result = 0xff000000;
            for shift in [16, 8, 0] {
                let channel = (bg * (1. - a) + ((p >> shift) & 255) as f64 * opacity)
                    .round()
                    .clamp(0., 255.) as u32;
                result |= channel << shift;
            }
            pixels[(y * w + x) as usize] = result;
        }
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
    StretchDIBits(
        d.hDC,
        d.rcItem.left,
        d.rcItem.top,
        w,
        h,
        0,
        0,
        w,
        h,
        Some(pixels.as_ptr() as *const _),
        &info,
        DIB_RGB_COLORS,
        SRCCOPY,
    );
}
pub fn run() -> Result<(), String> {
    unsafe {
        use windows::Win32::System::Com::*;
        CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)
            .ok()
            .map_err(|e| e.to_string())?;
        struct Apartment;
        impl Drop for Apartment {
            fn drop(&mut self) {
                unsafe {
                    CoUninitialize();
                }
            }
        }
        let _apartment = Apartment;
        use std::os::windows::io::{FromRawHandle, OwnedHandle};
        let mutex = windows::Win32::System::Threading::CreateMutexW(
            None,
            false,
            w!("Local\\Kausshair.Rust"),
        )
        .map_err(|e| e.to_string())?;
        let exists = GetLastError() == ERROR_ALREADY_EXISTS;
        let _instance = OwnedHandle::from_raw_handle(mutex.0);
        if exists {
            if let Ok(hwnd) = FindWindowW(w!("KausshairSettings"), None) {
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
            }
            return Ok(());
        }
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = InitCommonControlsEx(&INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES | ICC_BAR_CLASSES | ICC_HOTKEY_CLASS,
        });
        native::register_class(w!("KausshairSettings"), Some(proc)).map_err(|e| e.to_string())?;
        let hwnd = CreateWindowExW(
            WS_EX_CONTROLPARENT,
            w!("KausshairSettings"),
            w!("Kausshair"),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            560,
            390,
            None,
            None,
            Some(GetModuleHandleW(None).map_err(|e| e.to_string())?.into()),
            None,
        )
        .map_err(|e| e.to_string())?;
        let app = App::create(hwnd, true)?;
        APP.with(|a| *a.borrow_mut() = Some(app));
        let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
        let _ = UpdateWindow(hwnd);
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            if !IsDialogMessageW(hwnd, &msg).as_bool() {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            if msg.message == WM_KEYDOWN {
                APP.with(|a| {
                    if let Some(a) = a.borrow_mut().as_mut() {
                        a.reveal(GetFocus());
                    }
                });
            }
        }
        APP.with(|a| a.borrow_mut().take());
        Ok(())
    }
}
pub fn verify(dir: &std::path::Path, lines: &mut Vec<String>) -> Result<(), String> {
    unsafe {
        let _ = InitCommonControlsEx(&INITCOMMONCONTROLSEX {
            dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
            dwICC: ICC_STANDARD_CLASSES | ICC_BAR_CLASSES | ICC_HOTKEY_CLASS,
        });
        native::register_class(w!("KausshairSettings"), Some(proc)).map_err(|e| e.to_string())?;
        let hwnd = CreateWindowExW(
            WS_EX_CONTROLPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            w!("KausshairSettings"),
            w!("Kausshair verification"),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            -32000,
            -32000,
            560,
            390,
            None,
            None,
            Some(GetModuleHandleW(None).map_err(|e| e.to_string())?.into()),
            None,
        )
        .map_err(|e| e.to_string())?;
        let mut app = App::create(hwnd, false)?;
        app.save_blocked = true;
        app.path = dir.join("unused-ui-settings.json");
        APP.with(|a| *a.borrow_mut() = Some(app));
        let result = (|| -> Result<(), String> {
            for (mode, tab, file) in [
                (None, 0, "kausshair-mode.bmp"),
                (Some(Mode::Universal), 0, "kausshair-crosshair.bmp"),
                (Some(Mode::Valorant), 1, "kausshair-filter.bmp"),
                (Some(Mode::Valorant), 2, "kausshair-guide.bmp"),
                (Some(Mode::Valorant), 3, "kausshair-shortcuts.bmp"),
            ] {
                APP.with(|a| {
                    let mut a = a.borrow_mut();
                    let a = a.as_mut().unwrap();
                    a.mode = mode;
                    a.tab = tab;
                    a.build()
                })?;
                APP.with(|a| {
                    let a = a.borrow();
                    let a = a.as_ref().unwrap();
                    if mode == Some(Mode::Universal) && a.children.contains_key(&11) {
                        return Err("Universal mode exposes the filter tab.".to_string());
                    }
                    if mode.is_none() && window_text(a.children[&103]) != "@kauie / GitHub" {
                        return Err("Opening credit missing.".into());
                    }
                    verify_layout(a)
                })?;
                save_window_bitmap(hwnd, &dir.join(file))?;
            }
            for theme in [1, 2] {
                for scale in [1., 1.25, 1.5, 2.] {
                    for (mode, tab) in [
                        (None, 0),
                        (Some(Mode::Universal), 0),
                        (Some(Mode::Universal), 3),
                        (Some(Mode::Valorant), 0),
                        (Some(Mode::Valorant), 1),
                        (Some(Mode::Valorant), 2),
                        (Some(Mode::Valorant), 3),
                    ] {
                        APP.with(|a| -> Result<(), String> {
                            let mut a = a.borrow_mut();
                            let a = a.as_mut().unwrap();
                            a.settings.crosshair.theme = theme;
                            a.mode = mode;
                            a.tab = tab;
                            a.apply_theme();
                            a.set_scale(scale)?;
                            verify_layout(a)
                        })?;
                        if theme == 1 && scale == 1. && mode == Some(Mode::Valorant) && tab == 1 {
                            save_window_bitmap(hwnd, &dir.join("kausshair-filter-light.bmp"))?;
                        }
                    }
                }
            }
            APP.with(|a| -> Result<(), String> {
                let mut a = a.borrow_mut();
                let a = a.as_mut().unwrap();
                let _ = SetWindowPos(
                    hwnd,
                    None,
                    0,
                    0,
                    640,
                    440,
                    SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
                );
                a.sync_scroll();
                a.scroll_to(a.content.cx, a.content.cy);
                verify_layout(a)?;
                for id in [1305, 10, 1307] {
                    let child = a.children[&id];
                    a.reveal(child);
                    let mut rect = RECT::default();
                    let _ = GetWindowRect(child, &mut rect);
                    let mut origin = POINT {
                        x: rect.left,
                        y: rect.top,
                    };
                    let _ = ScreenToClient(hwnd, &mut origin);
                    let mut viewport = RECT::default();
                    let _ = GetClientRect(hwnd, &mut viewport);
                    if origin.x < 0
                        || origin.y < 0
                        || origin.x + (rect.right - rect.left).min(viewport.right) > viewport.right
                        || origin.y + (rect.bottom - rect.top).min(viewport.bottom)
                            > viewport.bottom
                    {
                        return Err(format!("Scrolled control {id} is not reachable."));
                    }
                }
                Ok(())
            })?;
            lines.push("PASS constrained-viewport scrolling and bringing controls into view without activation".into());
            APP.with(|a| -> Result<(), String> {
                let mut a = a.borrow_mut();
                let a = a.as_mut().unwrap();
                a.mode = Some(Mode::Valorant);
                a.tab = 3;
                a.set_scale(1.)?;
                if SendMessageW(a.children[&1302], HKM_GETHOTKEY, None, None).0 as u16
                    != a.settings.guide.next_key
                {
                    return Err("Shortcut field lost the saved extended key.".into());
                }
                if controls::hotkey_name(0x0343) != "Ctrl + Shift + C"
                    || controls::hotkey_name(0) != "None"
                {
                    return Err("Shortcut display did not preserve modifiers.".into());
                }
                Ok(())
            })?;
            // Exercise native checkbox and keyboard processing without activating the fixture.
            let check = APP.with(|a| a.borrow().as_ref().unwrap().children[&1307]);
            let before = SendMessageW(check, BM_GETCHECK, None, None).0;
            SendMessageW(check, BM_CLICK, None, None);
            // Changing Screen proof rebuilds the page and replaces its control handles.
            let check = APP.with(|a| a.borrow().as_ref().unwrap().children[&1307]);
            if SendMessageW(check, BM_GETCHECK, None, None).0 == before {
                return Err("Restyled checkbox lost native activation.".into());
            }
            let key = APP.with(|a| a.borrow().as_ref().unwrap().children[&1300]);
            SendMessageW(key, WM_KEYDOWN, Some(WPARAM(b'K' as usize)), None);
            SendMessageW(key, WM_KEYUP, Some(WPARAM(b'K' as usize)), None);
            if SendMessageW(key, HKM_GETHOTKEY, None, None).0 as u16 & 255 != b'K' as u16 {
                return Err("Restyled shortcut lost native key handling.".into());
            }
            lines.push("PASS light and dark layouts at 100%, 125%, 150% and 200% logical scale, including wrapped label heights".into());
            lines.push("PASS restyled native checkbox activation, shortcut modifier display and shortcut key entry".into());
            lines.push("PASS opening selector, @kauie credit and all four settings panels; no overlapping controls or clipped label text".into());
            lines.push("PASS Universal omits VALORANT-only tabs; sidebar footer order is Change mode, Quit, GitHub credit".into());
            dialogs::verify(dir, lines)?;
            Ok(())
        })();
        APP.with(|a| a.borrow_mut().take());
        let _ = DestroyWindow(hwnd);
        result
    }
}
unsafe fn verify_layout(a: &App) -> Result<(), String> {
    let hwnd = a.hwnd;
    let mut client = RECT::default();
    let _ = GetClientRect(hwnd, &mut client);
    if !native::own_foreground(hwnd) {
        return Err("Settings fixture ownership check failed.".into());
    }
    if a.mode.is_some() {
        let mut previous_bottom = i32::MIN;
        for id in [100, 104, 103] {
            let mut rect = RECT::default();
            GetWindowRect(a.children[&id], &mut rect).map_err(|e| e.to_string())?;
            if rect.top < previous_bottom {
                return Err(
                    "Sidebar footer must read Change mode, Quit, then GitHub credit.".into(),
                );
            }
            previous_bottom = rect.bottom;
        }
    }
    let mut boxes = Vec::new();
    for (&id, &h) in &a.children {
        let mut r = RECT::default();
        let _ = GetWindowRect(h, &mut r);
        let mut origin = POINT {
            x: r.left,
            y: r.top,
        };
        let _ = ScreenToClient(hwnd, &mut origin);
        if origin.x + a.scroll.x < 0
            || origin.y + a.scroll.y < 0
            || origin.x + a.scroll.x + (r.right - r.left) > a.content.cx + 2
            || origin.y + a.scroll.y + (r.bottom - r.top) > a.content.cy + 2
        {
            return Err(format!("Control {id} is outside the client area."));
        }
        let mut class = [0u16; 64];
        GetClassNameW(h, &mut class);
        if native::text(&class).eq_ignore_ascii_case("Static") {
            let dc = GetDC(Some(h));
            let font = HFONT(SendMessageW(h, WM_GETFONT, None, None).0 as *mut _);
            let old = SelectObject(dc, font.into());
            let mut measured = RECT {
                right: r.right - r.left,
                ..Default::default()
            };
            let mut text = wide(&window_text(h));
            text.pop();
            DrawTextW(
                dc,
                &mut text,
                &mut measured,
                DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX,
            );
            SelectObject(dc, old);
            ReleaseDC(Some(h), dc);
            if measured.bottom > r.bottom - r.top + 1 {
                return Err(format!(
                    "Label {id} text is clipped: {} > {}",
                    measured.bottom,
                    r.bottom - r.top
                ));
            }
        }
        boxes.push((id, r));
    }
    for (i, (a, r)) in boxes.iter().enumerate() {
        for (b, s) in boxes.iter().skip(i + 1) {
            if r.left < s.right && r.right > s.left && r.top < s.bottom && r.bottom > s.top {
                return Err(format!("Controls {a} and {b} overlap."));
            }
        }
    }
    Ok(())
}
unsafe fn save_window_bitmap(hwnd: HWND, path: &std::path::Path) -> Result<(), String> {
    let mut outer = RECT::default();
    GetWindowRect(hwnd, &mut outer).map_err(|e| e.to_string())?;
    if !native::own_foreground(hwnd)
        || native::displays().iter().any(|d| {
            outer.left < d.rect.right
                && outer.right > d.rect.left
                && outer.top < d.rect.bottom
                && outer.bottom > d.rect.top
        })
    {
        return Err("UI fixtures must be app-owned and wholly off-screen.".into());
    }
    let _ = native::affinity(hwnd, false);
    let _ = SetWindowPos(
        hwnd,
        None,
        0,
        0,
        0,
        0,
        SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_SHOWWINDOW,
    );
    let _ = UpdateWindow(hwnd);
    let mut rect = RECT::default();
    GetClientRect(hwnd, &mut rect).map_err(|e| e.to_string())?;
    let w = rect.right;
    let h = rect.bottom;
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
    let bm = CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0)
        .map_err(|e| e.to_string())?;
    let old = SelectObject(dc, bm.into());
    let _ = windows::Win32::Storage::Xps::PrintWindow(
        hwnd,
        dc,
        windows::Win32::Storage::Xps::PW_CLIENTONLY,
    );
    native::hide(hwnd);
    let data = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize);
    let mut out = Vec::new();
    out.extend(b"BM");
    out.extend((54 + data.len() as u32).to_le_bytes());
    out.extend([0u8; 4]);
    out.extend(54u32.to_le_bytes());
    out.extend(40u32.to_le_bytes());
    out.extend(w.to_le_bytes());
    out.extend((-h).to_le_bytes());
    out.extend(1u16.to_le_bytes());
    out.extend(32u16.to_le_bytes());
    out.extend([0u8; 24]);
    out.extend(data);
    SelectObject(dc, old);
    let _ = DeleteObject(bm.into());
    let _ = DeleteDC(dc);
    std::fs::write(path, out).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::Palette;
    fn luminance(color: u32) -> f64 {
        let linear = |v: u32| {
            let v = v as f64 / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color & 255)
            + 0.7152 * linear((color >> 8) & 255)
            + 0.0722 * linear((color >> 16) & 255)
    }
    fn contrast(a: u32, b: u32) -> f64 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }
    #[test]
    fn themes_keep_text_and_controls_legible() {
        for p in [Palette::LIGHT, Palette::DARK] {
            for background in [p.paper, p.surface] {
                assert!(contrast(p.ink, background) >= 4.5);
                assert!(contrast(p.muted, background) >= 4.5);
                assert!(contrast(p.line, background) >= 3.);
            }
            assert!(contrast(p.accent, p.paper) >= 4.5);
        }
    }
}
