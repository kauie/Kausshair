use crate::{
    gpu::{Gpu, Parameters},
    native,
    settings::Settings,
};
use std::path::PathBuf;
use windows::Win32::{Foundation::*, System::WinRT::*, UI::WindowsAndMessaging::*};
pub fn run(args: &[String]) -> Result<(), String> {
    let output = args
        .windows(2)
        .find(|w| w[0] == "--report")
        .map(|w| PathBuf::from(&w[1]))
        .unwrap_or_else(|| PathBuf::from("verification.txt"));
    let mut lines = vec!["Kausshair 0.6.1 — owned-fixture verification".into()];
    unsafe {
        RoInitialize(RO_INIT_MULTITHREADED).map_err(|e| e.to_string())?;
        let rect = RECT {
            left: -32000,
            top: -32000,
            right: -31936,
            bottom: -31936,
        };
        let hwnd = native::overlay(rect, true, true).map_err(|e| e.to_string())?;
        let result = (|| -> Result<(), String> {
            let mut proof = 0;
            GetWindowDisplayAffinity(hwnd, &mut proof).map_err(|e| e.to_string())?;
            if proof != 0x11 {
                return Err("Screen proof ON affinity failed.".into());
            }
            lines.push("PASS screen proof on".into());
            native::affinity(hwnd, false).map_err(|e| e.to_string())?;
            GetWindowDisplayAffinity(hwnd, &mut proof).map_err(|e| e.to_string())?;
            if proof != 0 {
                return Err("Screen proof OFF affinity failed.".into());
            }
            lines.push("PASS screen proof off".into());
            let mut gpu = Gpu::new(hwnd, 64, 64, None, None, true).map_err(|e| e.to_string())?;
            lines.push(format!("Adapter: {}; {}", gpu.adapter, gpu.mode));
            let mut s = Settings::default();
            s.crosshair.visible = false;
            let original = 0xffae40cc;
            gpu.upload(&vec![original; 4096], 64, 64)
                .map_err(|e| e.to_string())?;
            let mut p = Parameters::new(&s, 1., 64, 64, false, None);
            p.flags[0] = 1.;
            gpu.draw(p);
            let pixels = gpu.read_back().map_err(|e| e.to_string())?;
            if pixels[2048] != original {
                return Err(format!("Original pixel mismatch: {:08X}", pixels[2048]));
            }
            lines.push("PASS uploaded GPU texture round trip".into());
            s.filter.output = "Custom".into();
            s.filter.custom_color = "#00FF99".into();
            gpu.draw(Parameters::new(&s, 1., 64, 64, false, None));
            let pixels = gpu.read_back().map_err(|e| e.to_string())?;
            if pixels[2048] >> 16 & 255 > 10 {
                return Err("Custom outline recolor did not suppress red.".into());
            }
            lines.push("PASS custom outline output".into());
            s.crosshair.visible = true;
            s.crosshair.shape = 3;
            s.crosshair.fill = 0x0000ff;
            s.crosshair.outline = false;
            s.crosshair.size = 16;
            gpu.draw(Parameters::new(&s, 1., 64, 64, true, None));
            let pixels = gpu.read_back().map_err(|e| e.to_string())?;
            if pixels[32 * 64 + 32] != 0xffff0000 {
                return Err("Crosshair was changed by the color grade.".into());
            }
            lines.push("PASS crosshair composited after grading".into());
            filter_behavior_checks(&mut gpu, &mut lines)?;
            drop(gpu);
            gpu_timing_check(hwnd, &mut lines)?;
            Ok(())
        })();
        let _ = DestroyWindow(hwnd);
        RoUninitialize();
        result?;
    }
    owned_capture_check(&mut lines)?;
    crate::ui::verify(
        output.parent().unwrap_or(std::path::Path::new(".")),
        &mut lines,
    )?;
    lines.push("Only generated pixels and app-owned off-screen windows were used. No desktop or game capture. Live-game cadence remains unverified.".into());
    std::fs::write(output, lines.join("\n")).map_err(|e| e.to_string())
}
unsafe fn filter_behavior_checks(gpu: &mut Gpu, lines: &mut Vec<String>) -> Result<(), String> {
    let mut s = Settings::default();
    s.crosshair.visible = false;
    s.filter.output = "Custom".into();
    s.filter.custom_color = "#0088FF".into();
    s.filter.outline = 0;
    for (source, color) in [
        ("Purple", 0xffdc75ff),
        ("Yellow", 0xffffff00),
        ("Red", 0xffff0000),
    ] {
        s.filter.source = source.into();
        let mut input = vec![0xff333333; 4096];
        input[32 * 64 + 32] = color;
        gpu.upload(&input, 64, 64).map_err(|e| e.to_string())?;
        gpu.draw(Parameters::new(&s, 1., 64, 64, false, None));
        let p = gpu.read_back().map_err(|e| e.to_string())?;
        if p[32 * 64 + 32] != 0xff0088ff {
            return Err(format!(
                "{source} source did not produce the exact custom core color."
            ));
        }
        let colored = p
            .iter()
            .filter(|p| {
                let r = (*p >> 16) & 255;
                let g = (*p >> 8) & 255;
                let b = *p & 255;
                r != g || g != b
            })
            .count();
        if colored != 1 {
            return Err(format!(
                "Thin {source} outline spread into adjacent pixels."
            ));
        }
        let before = p[0];
        s.filter.background += 10;
        gpu.draw(Parameters::new(&s, 1., 64, 64, false, None));
        let brighter = gpu.read_back().map_err(|e| e.to_string())?;
        if brighter[0] == before || brighter[32 * 64 + 32] != p[32 * 64 + 32] {
            return Err("Background brightness affected the outline core.".into());
        }
        s.filter.background -= 10;
    }
    s.filter.source = "Purple".into();
    let mut input = vec![0xff333333; 4096];
    input[0] = 0xffdc75ff;
    input[1] = 0xfff04ce8;
    gpu.upload(&input, 64, 64).map_err(|e| e.to_string())?;
    s.filter.boost_outlines = false;
    gpu.draw(Parameters::new(&s, 1., 64, 64, false, None));
    let before = gpu.read_back().map_err(|e| e.to_string())?;
    s.filter.boost_outlines = true;
    gpu.draw(Parameters::new(&s, 1., 64, 64, false, None));
    let after = gpu.read_back().map_err(|e| e.to_string())?;
    if before[0] != after[0] || before[2] != after[2] || before[1] == after[1] {
        return Err(
            "Faint-outline boost changed a core/background pixel or did not strengthen its fringe."
                .into(),
        );
    }
    lines.push("PASS Purple/Yellow/Red source matching, exact custom core colors and unchanged one-pixel outline width".into());
    lines.push("PASS independent background brightness and faint-outline boost".into());
    Ok(())
}
unsafe fn gpu_timing_check(hwnd: HWND, lines: &mut Vec<String>) -> Result<(), String> {
    use std::{
        ffi::c_void,
        mem::size_of,
        time::{Duration, Instant},
    };
    use windows::{Win32::Graphics::Direct3D11::*, core::Interface};
    let mut gpu = Gpu::new(hwnd, 1920, 1080, None, None, true).map_err(|e| e.to_string())?;
    let pixels: Vec<u32> = (0..1920 * 1080u32)
        .map(|i| 0xff000000 | ((i.wrapping_mul(37)) & 0xffffff))
        .collect();
    gpu.upload(&pixels, 1920, 1080).map_err(|e| e.to_string())?;
    let mut queries = Vec::new();
    for kind in [
        D3D11_QUERY_TIMESTAMP_DISJOINT,
        D3D11_QUERY_TIMESTAMP,
        D3D11_QUERY_TIMESTAMP,
    ] {
        let mut q = None;
        gpu.device
            .CreateQuery(
                &D3D11_QUERY_DESC {
                    Query: kind,
                    MiscFlags: 0,
                },
                Some(&mut q),
            )
            .map_err(|e| e.to_string())?;
        queries.push(q.unwrap());
    }
    let query_context = gpu.context.clone();
    let ready = |q: &ID3D11Query, p: *mut c_void, n: u32| {
        let r = (Interface::vtable(&query_context).GetData)(
            Interface::as_raw(&query_context),
            Interface::as_raw(q),
            p,
            n,
            D3D11_ASYNC_GETDATA_DONOTFLUSH.0 as u32,
        );
        if r.0 < 0 {
            Err(r.to_string())
        } else {
            Ok(r.0 == 0)
        }
    };
    let s = Settings::default();
    let p = Parameters::new(&s, 1., 1920, 1080, true, None);
    let mut samples = Vec::new();
    for i in 0..72 {
        gpu.context.Begin(&queries[0]);
        gpu.context.End(&queries[1]);
        gpu.draw(p);
        gpu.context.End(&queries[2]);
        gpu.context.End(&queries[0]);
        gpu.context.Flush();
        let limit = Instant::now();
        let mut info = D3D11_QUERY_DATA_TIMESTAMP_DISJOINT::default();
        loop {
            if ready(
                &queries[0],
                &mut info as *mut _ as *mut _,
                size_of::<D3D11_QUERY_DATA_TIMESTAMP_DISJOINT>() as u32,
            )? {
                break;
            }
            if limit.elapsed() > Duration::from_secs(2) {
                return Err("GPU timing query timed out.".into());
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let mut begin = 0u64;
        let mut end = 0u64;
        let valid = ready(&queries[1], &mut begin as *mut _ as *mut _, 8)?
            && ready(&queries[2], &mut end as *mut _ as *mut _, 8)?;
        if i >= 8 && valid && !info.Disjoint.as_bool() && info.Frequency > 0 && end >= begin {
            samples.push((end - begin) as f64 * 1000. / info.Frequency as f64);
        }
    }
    if samples.len() < 32 {
        return Err("Insufficient valid GPU timing samples.".into());
    }
    samples.sort_by(f64::total_cmp);
    lines.push(format!("1080p generated-texture GPU draw: median {:.3} ms; p95 {:.3} ms; {} samples. Includes grading and crosshair; excludes capture and display latency.",samples[samples.len()/2],samples[(samples.len()-1)*95/100],samples.len()));
    Ok(())
}
fn owned_capture_check(lines: &mut Vec<String>) -> Result<(), String> {
    use std::{
        sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
            mpsc,
        },
        time::{Duration, Instant},
    };
    let stop = Arc::new(AtomicBool::new(false));
    let quit = stop.clone();
    let (tx, rx) = mpsc::channel();
    let source = std::thread::spawn(move || unsafe {
        let list = native::displays();
        let left = list.iter().map(|d| d.rect.left).min().unwrap_or(0) - 256;
        let top = list.iter().map(|d| d.rect.top).min().unwrap_or(0) - 256;
        let init = (|| -> windows::core::Result<(HWND, Gpu)> {
            let hwnd = native::overlay(
                RECT {
                    left,
                    top,
                    right: left + 64,
                    bottom: top + 64,
                },
                false,
                true,
            )?;
            let gpu = match Gpu::new(hwnd, 64, 64, None, None, true) {
                Ok(g) => g,
                Err(e) => {
                    let _ = DestroyWindow(hwnd);
                    return Err(e);
                }
            };
            native::show_overlay(hwnd);
            Ok((hwnd, gpu))
        })();
        let (hwnd, gpu) = match init {
            Ok(v) => v,
            Err(e) => {
                let _ = tx.send(Err(e.to_string()));
                return 0u64;
            }
        };
        let _ = tx.send(Ok(hwnd.0 as isize));
        let timer = native::Timer::new().unwrap();
        let event = native::Event::new().unwrap();
        let mut due = native::now_100ns();
        let mut frames = 0u64;
        while !quit.load(Ordering::Acquire) && native::pump() {
            let _ = timer.until(due, &event);
            gpu.fixture_clear([(frames % 255) as f32 / 255., 0.25, 0.75, 1.]);
            if gpu.present().unwrap_or(false) {
                frames += 1;
            }
            let now = native::now_100ns();
            due = crate::render::advance(due, now, 10_000_000 / 120);
        }
        native::hide(hwnd);
        drop(gpu);
        let _ = DestroyWindow(hwnd);
        frames
    });
    let target = match rx.recv_timeout(Duration::from_secs(10)) {
        Ok(Ok(h)) => h,
        Ok(Err(e)) => {
            stop.store(true, Ordering::Release);
            let _ = source.join();
            return Err(e);
        }
        Err(e) => {
            stop.store(true, Ordering::Release);
            let _ = source.join();
            return Err(e.to_string());
        }
    };
    let result = (|| -> Result<(), String> {
        unsafe {
            RoInitialize(RO_INIT_MULTITHREADED).map_err(|e| e.to_string())?;
            let sink = native::overlay(
                RECT {
                    left: -31000,
                    top: -31000,
                    right: -30936,
                    bottom: -30936,
                },
                true,
                true,
            )
            .map_err(|e| e.to_string())?;
            let run = (|| -> Result<(), String> {
                let mut capture = Gpu::new(sink, 64, 64, None, Some(HWND(target as *mut _)), true)
                    .map_err(|e| e.to_string())?;
                let mut s = Settings::default();
                s.crosshair.visible = false;
                let mut p = Parameters::new(&s, 1., 64, 64, false, None);
                p.flags[0] = 1.;
                let timer = native::Timer::new().map_err(|e| e.to_string())?;
                let wake = native::Event::new().map_err(|e| e.to_string())?;
                for (label, interval, cap) in [
                    (
                        "Windows default interval",
                        capture.default_interval.unwrap_or(160000),
                        0,
                    ),
                    ("Unrestricted capture / Auto", 0, 0),
                    ("Unrestricted capture / 120 fps cap", 0, 120),
                ] {
                    if capture.unrestricted {
                        capture
                            .fixture_interval(interval)
                            .map_err(|e| e.to_string())?;
                    }
                    capture.discard();
                    let begin = Instant::now();
                    let mut deadline = 0;
                    let mut stats = crate::render::Metrics {
                        context: format!(
                            "Owned 64×64 source targeting 120 updates/s; {label}; WGC default interval {:?} × 100 ns; unrestricted interface {}",
                            capture.default_interval, capture.unrestricted
                        ),
                        ..Default::default()
                    };
                    while begin.elapsed() < Duration::from_millis(1900) {
                        if cap > 0 && deadline > native::now_100ns() {
                            timer.until(deadline, &wake).map_err(|e| e.to_string())?;
                        }
                        let fresh = capture.capture(8).map_err(|e| e.to_string())?;
                        native::pump();
                        if !fresh {
                            continue;
                        }
                        capture.draw(p);
                        let submitted = capture.present().map_err(|e| e.to_string())?;
                        if begin.elapsed() > Duration::from_millis(400) {
                            stats.capture(capture.stamp, capture.skipped);
                            if submitted {
                                stats.presented += 1;
                            } else {
                                stats.busy += 1;
                            }
                        }
                        if cap > 0 {
                            let now = native::now_100ns();
                            deadline = crate::render::advance(
                                if deadline == 0 { now } else { deadline },
                                now,
                                10_000_000 / cap,
                            );
                        }
                    }
                    if stats.captured < 20 {
                        return Err(format!("Too few owned-window frames: {label}"));
                    }
                    lines.push(stats.report());
                }
                let pixels = capture.read_back().map_err(|e| e.to_string())?;
                if pixels[32 * 64 + 32] & 255 < 175 {
                    return Err("Owned-window capture pixel check failed.".into());
                }
                lines
                    .push("PASS Windows Graphics Capture of an app-owned off-screen source".into());
                Ok(())
            })();
            let _ = DestroyWindow(sink);
            RoUninitialize();
            run
        }
    })();
    stop.store(true, Ordering::Release);
    let produced = source
        .join()
        .map_err(|_| "Owned source thread failed.".to_string())?;
    lines.push(format!(
        "Owned source submitted {produced} generated frames."
    ));
    result
}
