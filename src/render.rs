use crate::{
    crosshair,
    gpu::{Gpu, Parameters},
    native::{self},
    recoil::Recoil,
    settings::{Mode, Settings},
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, AtomicU64, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};
use windows::Win32::{
    Foundation::*,
    System::WinRT::*,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

pub struct Shared {
    pub settings: Mutex<(Settings, Option<Mode>)>,
    pub revision: AtomicU64,
    pub filter: AtomicBool,
    pub guide: AtomicBool,
    pub pressed: AtomicBool,
    pub stop: AtomicBool,
    pub surface: Mutex<isize>,
    pub wake: Arc<native::Event>,
    pub status: Mutex<String>,
    pub announce: AtomicBool,
    pub guide_live: AtomicBool,
    pub crouched: AtomicBool,
    pub reset_guide: AtomicBool,
}
impl Shared {
    pub fn new(settings: Settings) -> windows::core::Result<Arc<Self>> {
        Ok(Arc::new(Self {
            settings: Mutex::new((settings, None)),
            revision: AtomicU64::new(1),
            filter: AtomicBool::new(false),
            guide: AtomicBool::new(false),
            pressed: AtomicBool::new(false),
            stop: AtomicBool::new(false),
            surface: Mutex::new(0),
            wake: Arc::new(native::Event::new()?),
            status: Mutex::new("Ready".into()),
            announce: AtomicBool::new(false),
            guide_live: AtomicBool::new(false),
            crouched: AtomicBool::new(false),
            reset_guide: AtomicBool::new(false),
        }))
    }
    pub fn update(&self, s: &Settings, mode: Option<Mode>) {
        *self.settings.lock().unwrap() = (s.clone(), mode);
        self.revision.fetch_add(1, Ordering::Release);
        self.wake.signal();
    }
    pub fn say(&self, s: impl Into<String>) {
        *self.status.lock().unwrap() = s.into();
    }
    pub fn off(&self) {
        self.filter.store(false, Ordering::Release);
        self.wake.signal();
        let hwnd = self.surface.lock().unwrap();
        if *hwnd != 0 {
            unsafe {
                let _ = ShowWindowAsync(HWND(*hwnd as *mut _), SW_HIDE);
            }
        }
    }
    pub fn finish(&self) {
        self.guide.store(false, Ordering::Release);
        self.off();
        self.stop.store(true, Ordering::Release);
        self.wake.signal();
    }
}
pub struct Worker {
    pub shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}
impl Worker {
    pub fn start(s: Settings) -> Result<Self, String> {
        let shared = Shared::new(s).map_err(|e| e.to_string())?;
        let state = shared.clone();
        let thread = thread::Builder::new()
            .name("Kausshair renderer".into())
            .spawn(move || {
                if let Err(e) = unsafe { run(&state) } {
                    state.off();
                    state.say(format!("Renderer stopped: {e}"));
                }
            })
            .map_err(|e| e.to_string())?;
        Ok(Self {
            shared,
            thread: Some(thread),
        })
    }
    pub fn finished(&mut self) -> bool {
        if self.thread.as_ref().is_some_and(|t| t.is_finished()) {
            let _ = self.thread.take().unwrap().join();
            true
        } else {
            self.thread.is_none()
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        self.shared.finish();
    }
}
struct Surface(HWND);
struct ActiveSurface(Surface, Arc<Shared>);
impl Drop for ActiveSurface {
    fn drop(&mut self) {
        let mut handle = self.1.surface.lock().unwrap();
        if *handle == self.0.0.0 as isize {
            *handle = 0;
        }
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            native::hide(self.0);
            let _ = DestroyWindow(self.0);
        }
    }
}
pub fn filter_allowed(
    mode: Option<Mode>,
    enabled: bool,
    game_only: bool,
    is_game: bool,
    own: bool,
) -> bool {
    mode == Some(Mode::Valorant) && enabled && !own && (!game_only || is_game)
}

pub struct Samples {
    values: Vec<f64>,
    next: usize,
}
impl Default for Samples {
    fn default() -> Self {
        Self {
            values: Vec::with_capacity(8192),
            next: 0,
        }
    }
}
impl Samples {
    pub fn push(&mut self, v: f64) {
        if self.values.len() < 8192 {
            self.values.push(v);
        } else {
            self.values[self.next] = v;
            self.next = (self.next + 1) % 8192;
        }
    }
}
#[derive(Default)]
pub struct Metrics {
    pub intervals: Samples,
    pub ages: Samples,
    pub submit: Samples,
    pub captured: u64,
    pub presented: u64,
    pub skipped: u64,
    pub busy: u64,
    pub last_stamp: i64,
    pub display_samples: Vec<String>,
    pub context: String,
}
impl Metrics {
    pub fn capture(&mut self, stamp: i64, skipped: u32) {
        self.captured += 1;
        self.skipped += skipped as u64;
        if stamp > 0 {
            if self.last_stamp > 0 && stamp > self.last_stamp {
                self.intervals
                    .push((stamp - self.last_stamp) as f64 / 10_000.);
            }
            self.last_stamp = stamp;
            self.ages
                .push((native::now_100ns() - stamp) as f64 / 10_000.);
        }
    }
    fn summary(v: &[f64]) -> String {
        if v.is_empty() {
            return "unavailable".into();
        }
        let mut a = v.to_vec();
        a.sort_by(f64::total_cmp);
        format!(
            "median {:.3} ms; p95 {:.3} ms; n={}",
            a[a.len() / 2],
            a[((a.len() - 1) * 95) / 100],
            a.len()
        )
    }
    pub fn report(&self) -> String {
        format!(
            "Kausshair 0.6.1 — numeric capture/presentation report\n{}\nCaptured: {}\nSubmitted: {}\nSuperseded: {}\nPresentation busy: {}\nUnique source-frame intervals: {}\nCapture-clock delta (acquire minus source): {}\nCPU Present call: {}\nDisplay-statistics samples:\n{}\n\nClock deltas are signed; negative values cannot be treated as frame age. Submission rate is not physical display cadence or end-to-end mouse latency. No images or input contents are saved.\n",
            self.context,
            self.captured,
            self.presented,
            self.skipped,
            self.busy,
            Self::summary(&self.intervals.values),
            Self::summary(&self.ages.values),
            Self::summary(&self.submit.values),
            if self.display_samples.is_empty() {
                "Unavailable on this presentation path.".into()
            } else {
                self.display_samples.join("\n")
            }
        )
    }
    fn save(&self, stream: bool) {
        if self.captured == 0 {
            return;
        }
        let dir = crate::settings::settings_path()
            .parent()
            .unwrap()
            .to_path_buf();
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join(if stream {
            "performance-stream.txt"
        } else {
            "performance-screen-proof.txt"
        });
        let _ = std::fs::write(path, self.report());
    }
}
pub fn advance(deadline: i64, now: i64, interval: i64) -> i64 {
    let next = deadline + interval;
    if next > now {
        next
    } else {
        next + ((now - next) / interval + 1) * interval
    }
}

unsafe fn run(shared: &Arc<Shared>) -> Result<(), String> {
    RoInitialize(RO_INIT_MULTITHREADED).map_err(|e| e.to_string())?;
    struct Apartment;
    impl Drop for Apartment {
        fn drop(&mut self) {
            unsafe {
                RoUninitialize();
            }
        }
    }
    let _apartment = Apartment;
    let timer = native::Timer::new().map_err(|e| e.to_string())?;
    let mut list = native::displays();
    if list.is_empty() {
        return Err("No display is available.".into());
    }
    let start = native::display_for(&list, "").unwrap().clone();
    let tiny = Surface(
        native::overlay(
            RECT {
                left: start.rect.left,
                top: start.rect.top,
                right: start.rect.left + 1,
                bottom: start.rect.top + 1,
            },
            true,
            false,
        )
        .map_err(|e| e.to_string())?,
    );
    let marker = Surface(
        native::overlay(
            RECT {
                left: 0,
                top: 0,
                right: 11,
                bottom: 11,
            },
            true,
            false,
        )
        .map_err(|e| e.to_string())?,
    );
    let notice = Surface(
        native::overlay(
            RECT {
                left: 0,
                top: 0,
                right: 240,
                bottom: 28,
            },
            true,
            false,
        )
        .map_err(|e| e.to_string())?,
    );
    let marker_pixels: Vec<u32> = (0..121)
        .map(|i| {
            let d = ((i % 11) as f64 - 5.).hypot((i / 11) as f64 - 5.);
            if d <= 2. {
                0xffffc1ed
            } else if d <= 4. {
                0xff151019
            } else {
                0
            }
        })
        .collect();
    native::bitmap(marker.0, -32000, -32000, 11, 11, &marker_pixels, 255)
        .map_err(|e| e.to_string())?;
    let mut full: Option<ActiveSurface> = None;
    let mut gpu: Option<Gpu> = None;
    let mut gpu_key: Option<(String, bool, bool, isize, i32, i32)> = None;
    let mut last_revision = 0;
    let mut s = Settings::default();
    let mut mode = None;
    let mut shape = (0, 0, Vec::new());
    let mut small_dirty = true;
    let mut small_visible = false;
    let mut full_visible = false;
    let mut marker_position = None;
    let mut recoil = Recoil::default();
    let mut previous = Instant::now();
    let mut previous_weapon = usize::MAX;
    let mut notice_until = None;
    let mut last_foreground = HWND::default();
    let mut game = false;
    let mut own = false;
    let mut checked = Instant::now() - Duration::from_secs(2);
    let mut stats = Metrics::default();
    let mut stats_stream = false;
    let mut last_stats = Instant::now();
    let mut batch = 0u64;
    let mut deadline = 0;
    let mut current_limit = 0;
    let mut paused = false;
    let mut was_enabled = false;
    let mut force_compatible = false;
    let mut guide_deadline = 0;
    while !shared.stop.load(Ordering::Acquire) && native::pump() {
        let rev = shared.revision.load(Ordering::Acquire);
        if rev != last_revision {
            let state = shared.settings.lock().unwrap();
            s = state.0.clone();
            mode = state.1;
            drop(state);
            last_revision = rev;
            list = native::displays();
            if list.is_empty() {
                return Err("Display configuration changed. Reopen Kausshair.".into());
            }
            let d = native::display_for(&list, &s.crosshair.display).unwrap();
            shape = crosshair::bitmap(&s.crosshair, d.width(), d.height());
            small_dirty = true;
            for hwnd in [tiny.0, marker.0, notice.0] {
                native::affinity(hwnd, s.filter.screen_proof).map_err(|e| e.to_string())?;
            }
        }
        let cross_display = native::display_for(&list, &s.crosshair.display).unwrap();
        let filter_display = native::display_for(&list, &s.filter.display).unwrap();
        let fg = GetForegroundWindow();
        if fg != last_foreground || checked.elapsed() > Duration::from_millis(500) {
            game = native::is_game(fg);
            own = native::own_foreground(fg);
            last_foreground = fg;
            checked = Instant::now();
        }
        let now = Instant::now();
        let dt = (now - previous).as_secs_f64();
        previous = now;
        let guide_on =
            mode == Some(Mode::Valorant) && shared.guide.load(Ordering::Acquire) && game && !own;
        if previous_weapon != s.guide.weapon {
            recoil = Recoil::default();
            previous_weapon = s.guide.weapon;
        }
        if shared.reset_guide.swap(false, Ordering::AcqRel) {
            recoil = Recoil::default();
        }
        recoil.tick(dt, s.guide.weapon);
        if guide_on {
            recoil.pressed = shared.pressed.load(Ordering::Acquire);
            recoil.crouch(
                GetAsyncKeyState(s.guide.crouch_key as i32) < 0,
                s.guide.crouch_toggle,
            );
        } else {
            recoil = Recoil::default();
        }
        let point = if guide_on && recoil.pressed && s.crosshair.visible {
            Some(recoil.point(s.guide.weapon, cross_display.height() as f64 / 1080.))
        } else {
            None
        };
        shared.guide_live.store(guide_on, Ordering::Release);
        shared.crouched.store(recoil.crouched, Ordering::Release);
        if shared.announce.swap(false, Ordering::AcqRel) && mode == Some(Mode::Valorant) && !own {
            let title = crate::settings::WEAPONS[s.guide.weapon];
            let pixels = native::text_bitmap(title, 240, 28).map_err(|e| e.to_string())?;
            native::bitmap(
                notice.0,
                cross_display.rect.left + cross_display.width() / 2 - 120,
                cross_display.rect.top + cross_display.height() / 2 + 70,
                240,
                28,
                &pixels,
                255,
            )
            .map_err(|e| e.to_string())?;
            native::show_overlay(notice.0);
            notice_until = Some(Instant::now() + Duration::from_secs(2));
        }
        if own || notice_until.is_some_and(|until| Instant::now() > until) {
            native::hide(notice.0);
            notice_until = None;
        }
        let enabled = shared.filter.load(Ordering::Acquire);
        let allowed = filter_allowed(mode, enabled, s.filter.effective_game_only(), game, own);
        if !enabled && was_enabled {
            force_compatible = false;
            stats.save(stats_stream);
            stats = Metrics::default();
            gpu = None;
            full = None;
            *shared.surface.lock().unwrap() = 0;
            gpu_key = None;
            full_visible = false;
            shared.say("Filter off");
        }
        was_enabled = enabled;
        let integrated = allowed && cross_display.name == filter_display.name;
        let show_small = mode.is_some() && s.crosshair.visible && !own && !integrated;
        if show_small && (small_dirty || !small_visible) {
            let (w, h, ref pixels) = shape;
            let x = cross_display.rect.left + (cross_display.width() - w) / 2 + s.crosshair.dx;
            let y = cross_display.rect.top + (cross_display.height() - h) / 2 + s.crosshair.dy;
            native::bitmap(
                tiny.0,
                x,
                y,
                w,
                h,
                pixels,
                (255 * s.crosshair.opacity / 100) as u8,
            )
            .map_err(|e| e.to_string())?;
            native::show_overlay(tiny.0);
            small_visible = true;
            small_dirty = false;
        } else if !show_small && small_visible {
            native::hide(tiny.0);
            small_visible = false;
        }
        if let Some(p) = point.filter(|_| !integrated) {
            let pos = (
                cross_display.rect.left
                    + cross_display.width() / 2
                    + s.crosshair.dx
                    + p[0].round() as i32
                    - 5,
                cross_display.rect.top
                    + cross_display.height() / 2
                    + s.crosshair.dy
                    + p[1].round() as i32
                    - 5,
            );
            if marker_position != Some(pos) {
                SetWindowPos(
                    marker.0,
                    Some(HWND_TOPMOST),
                    pos.0,
                    pos.1,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
                )
                .map_err(|e| e.to_string())?;
                marker_position = Some(pos);
            }
        } else if marker_position.take().is_some() {
            native::hide(marker.0);
        }
        if !allowed {
            if full_visible {
                if let Some(f) = &full {
                    native::hide(f.0.0);
                }
                full_visible = false;
            }
            if let Some(g) = &mut gpu {
                g.discard();
            }
            deadline = 0;
            paused = true;
            if enabled {
                shared.say(if own {
                    "Paused while settings are open"
                } else {
                    "Waiting for VALORANT"
                });
            }
            if guide_on && recoil.pressed {
                let now = native::now_100ns();
                let interval = 10_000_000 / cross_display.hz.max(30) as i64;
                if guide_deadline == 0 {
                    guide_deadline = now + interval;
                } else if guide_deadline <= now {
                    guide_deadline = advance(guide_deadline, now, interval);
                }
                timer
                    .until(guide_deadline, &shared.wake)
                    .map_err(|e| e.to_string())?;
            } else {
                guide_deadline = 0;
                shared.wake.wait(30);
            }
            continue;
        }
        guide_deadline = 0;
        let target = if s.filter.screen_proof {
            HWND::default()
        } else {
            fg
        };
        let low = s.filter.low_latency && !force_compatible;
        let key = (
            filter_display.name.as_str(),
            s.filter.screen_proof,
            low,
            target.0 as isize,
            filter_display.width(),
            filter_display.height(),
        );
        if gpu_key
            .as_ref()
            .is_none_or(|k| (k.0.as_str(), k.1, k.2, k.3, k.4, k.5) != key)
        {
            stats.save(stats_stream);
            stats = Metrics::default();
            gpu = None;
            full = None;
            full_visible = false;
            *shared.surface.lock().unwrap() = 0;
            let create = (|| -> windows::core::Result<(Surface, Gpu)> {
                let surface = Surface(native::overlay(
                    filter_display.rect,
                    s.filter.screen_proof,
                    true,
                )?);
                let g = Gpu::new(
                    surface.0,
                    filter_display.width() as u32,
                    filter_display.height() as u32,
                    Some(&filter_display.name),
                    if target.is_invalid() {
                        None
                    } else {
                        Some(target)
                    },
                    low,
                )?;
                Ok((surface, g))
            })();
            match create {
                Ok((surface, mut g)) => {
                    if force_compatible {
                        g.mode = "Compatible fallback · tearing rejected".into();
                    }
                    *shared.surface.lock().unwrap() = surface.0.0 as isize;
                    stats_stream = !s.filter.screen_proof;
                    stats.context = format!(
                        "Adapter: {}\nSource: {}\nPresentation: {}\nWGC unrestricted update request: {}\nFrame limit: {}\nDisplay: {} Hz\nDefault WGC minimum interval (100 ns): {:?}",
                        g.adapter,
                        g.source,
                        g.mode,
                        g.unrestricted,
                        s.filter.frame_limit,
                        filter_display.hz,
                        g.default_interval
                    );
                    shared.say(format!("{} · {}", g.source, g.mode));
                    full = Some(ActiveSurface(surface, shared.clone()));
                    gpu = Some(g);
                    gpu_key = Some((key.0.to_string(), key.1, key.2, key.3, key.4, key.5));
                    deadline = 0;
                }
                Err(e) => {
                    shared.off();
                    shared.say(format!("Filter off: {e}"));
                    continue;
                }
            }
        }
        let g = gpu.as_mut().unwrap();
        if paused {
            g.discard();
            paused = false;
        }
        if !g.wait_slot() {
            continue;
        }
        if s.filter.frame_limit != current_limit {
            deadline = 0;
            current_limit = s.filter.frame_limit;
        }
        if current_limit > 0 && deadline > native::now_100ns() {
            timer
                .until(deadline, &shared.wake)
                .map_err(|e| e.to_string())?;
            if shared.stop.load(Ordering::Acquire) {
                break;
            }
            if native::now_100ns() < deadline {
                continue;
            }
        }
        let fresh = match g.capture(8) {
            Ok(f) => f,
            Err(e) => {
                shared.off();
                shared.say(format!("Capture stopped: {e}"));
                continue;
            }
        };
        if !fresh {
            continue;
        }
        stats.capture(g.stamp, g.skipped);
        // Discard old pool contents after Alt-Tab instead of displaying a frozen game frame.
        if g.stamp > 0 && native::now_100ns() - g.stamp > 500_000 {
            continue;
        }
        if shared.stop.load(Ordering::Acquire) || !shared.filter.load(Ordering::Acquire) {
            continue;
        }
        let foreground = GetForegroundWindow();
        if foreground != last_foreground {
            continue;
        }
        let p = Parameters::new(
            &s,
            g.rotation,
            g.width,
            g.height,
            integrated,
            if integrated { point } else { None },
        );
        g.draw(p);
        let before = native::now_100ns();
        match g.present() {
            Ok(true) => {
                stats.presented += 1;
                batch += 1;
            }
            Ok(false) => {
                stats.busy += 1;
                continue;
            }
            Err(e) if g.tearing && matches!(e.code().0 as u32, 0x887a0001 | 0x80070057) => {
                force_compatible = true;
                gpu_key = None;
                continue;
            }
            Err(e) => {
                shared.off();
                shared.say(format!("Presentation stopped: {e}"));
                continue;
            }
        }
        stats
            .submit
            .push((native::now_100ns() - before) as f64 / 10_000.);
        if current_limit > 0 {
            let now = native::now_100ns();
            deadline = advance(
                if deadline == 0 { now } else { deadline },
                now,
                10_000_000 / current_limit as i64,
            );
        }
        if !full_visible {
            native::show_overlay(full.as_ref().unwrap().0.0);
            full_visible = true;
        }
        if last_stats.elapsed() >= Duration::from_secs(1) {
            let rate = batch as f64 / last_stats.elapsed().as_secs_f64();
            shared.say(format!("{rate:.0} updates/s · {}", g.mode));
            batch = 0;
            last_stats = Instant::now();
            if stats.display_samples.len() < 120
                && let Some(d) = g.display_statistics()
            {
                stats.display_samples.push(format!(
                    "present={} refresh={} sync={} qpc={}",
                    d.PresentCount, d.PresentRefreshCount, d.SyncRefreshCount, d.SyncQPCTime
                ));
            }
        }
    }
    *shared.surface.lock().unwrap() = 0;
    if let Some(f) = &full {
        native::hide(f.0.0);
    }
    native::hide(tiny.0);
    native::hide(marker.0);
    native::hide(notice.0);
    stats.save(stats_stream);
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn settings_are_never_covered() {
        for game_only in [false, true] {
            assert!(!filter_allowed(
                Some(Mode::Valorant),
                true,
                game_only,
                true,
                true
            ));
        }
        assert!(filter_allowed(
            Some(Mode::Valorant),
            true,
            false,
            false,
            false
        ));
        assert!(!filter_allowed(
            Some(Mode::Universal),
            true,
            false,
            true,
            false
        ));
        assert!(!filter_allowed(None, true, false, true, false));
    }
    #[test]
    fn no_catch_up_burst() {
        let i = 10_000_000 / 120;
        assert_eq!(advance(0, 0, i), i);
        assert!(advance(i, 5 * i, i) > 5 * i);
    }
}
