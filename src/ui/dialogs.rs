use super::*;
thread_local! {static IMPORT:RefCell<Option<Import>>=const{RefCell::new(None)};}
struct Import {
    base: Crosshair,
    candidate: Option<Crosshair>,
    result: Option<Crosshair>,
    done: bool,
    brush: HBRUSH,
}
pub unsafe fn import_crosshair(owner: HWND, base: &Crosshair, font: HFONT) -> Option<Crosshair> {
    if native::register_class(w!("KausshairImport"), Some(import_proc)).is_err() {
        return None;
    }
    let mut owner_rect = RECT::default();
    let _ = GetWindowRect(owner, &mut owner_rect);
    let p = THEME.with(|p| p.get());
    IMPORT.with(|i| {
        *i.borrow_mut() = Some(Import {
            base: base.clone(),
            candidate: None,
            result: None,
            done: false,
            brush: CreateSolidBrush(COLORREF(p.paper)),
        })
    });
    let scale = GetDpiForWindow(owner).max(96) as f32 / 96.;
    let px = |v: i32| (v as f32 * scale).round() as i32;
    let mut rect = RECT {
        right: px(536),
        bottom: px(344),
        ..Default::default()
    };
    let _ = AdjustWindowRectExForDpi(
        &mut rect,
        WS_CAPTION | WS_SYSMENU,
        false,
        WS_EX_DLGMODALFRAME | WS_EX_CONTROLPARENT,
        (scale * 96.) as u32,
    );
    let hwnd = match CreateWindowExW(
        WS_EX_DLGMODALFRAME | WS_EX_CONTROLPARENT,
        w!("KausshairImport"),
        w!("Import crosshair"),
        WS_CAPTION | WS_SYSMENU,
        owner_rect.left + px(20),
        owner_rect.top + px(64),
        rect.right - rect.left,
        rect.bottom - rect.top,
        Some(owner),
        None,
        Some(GetModuleHandleW(None).ok()?.into()),
        None,
    ) {
        Ok(h) => h,
        Err(_) => {
            IMPORT.with(|i| {
                if let Some(i) = i.borrow_mut().take() {
                    let _ = DeleteObject(i.brush.into());
                }
            });
            return None;
        }
    };
    let Some((edit, _)) = build_import(hwnd, font, scale) else {
        let _ = DestroyWindow(hwnd);
        IMPORT.with(|i| {
            if let Some(i) = i.borrow_mut().take() {
                let _ = DeleteObject(i.brush.into());
            }
        });
        return None;
    };
    let dark = BOOL(p.dark as i32);
    let _ = DwmSetWindowAttribute(
        hwnd,
        DWMWA_USE_IMMERSIVE_DARK_MODE,
        &dark as *const _ as *const _,
        size_of::<BOOL>() as u32,
    );
    let _ = EnableWindow(owner, false);
    let _ = ShowWindow(hwnd, SW_SHOWNORMAL);
    let _ = SetFocus(Some(edit));
    let mut msg = MSG::default();
    loop {
        if IMPORT.with(|i| i.borrow().as_ref().is_none_or(|i| i.done)) {
            break;
        }
        let state = GetMessageW(&mut msg, None, 0, 0);
        if state.0 <= 0 {
            if state.0 == 0 {
                PostQuitMessage(msg.wParam.0 as i32);
            }
            break;
        }
        if !IsDialogMessageW(hwnd, &msg).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    let _ = EnableWindow(owner, true);
    let _ = DestroyWindow(hwnd);
    let _ = SetForegroundWindow(owner);
    IMPORT.with(|i| {
        let state = i.borrow_mut().take()?;
        let _ = DeleteObject(state.brush.into());
        state.result
    })
}
unsafe fn build_import(hwnd: HWND, font: HFONT, scale: f32) -> Option<(HWND, HWND)> {
    let px = |v: i32| (v as f32 * scale).round() as i32;
    let make = |id: i32, class: PCWSTR, text: &str, style: WINDOW_STYLE, x, y, w, h| {
        let t = wide(text);
        let c = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class,
            PCWSTR(t.as_ptr()),
            WS_CHILD | WS_VISIBLE | style,
            px(x),
            px(y),
            px(w),
            px(h),
            Some(hwnd),
            Some(HMENU(id as usize as *mut _)),
            None,
            None,
        )
        .ok()?;
        SendMessageW(
            c,
            WM_SETFONT,
            Some(WPARAM(font.0 as usize)),
            Some(LPARAM(1)),
        );
        let dark = THEME.with(|p| p.get().dark);
        let _ = SetWindowTheme(
            c,
            if dark {
                w!("DarkMode_Explorer")
            } else {
                w!("Explorer")
            },
            None,
        );
        if class.to_string().ok().as_deref() == Some("BUTTON") {
            controls::style(c, 0);
        }
        Some(c)
    };
    make(
        10,
        w!("STATIC"),
        "Paste a KAU1 code, check the preview, then apply.",
        WINDOW_STYLE(0),
        24,
        24,
        488,
        24,
    );
    let edit = make(
        11,
        w!("EDIT"),
        "",
        WS_TABSTOP | WS_BORDER | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
        24,
        64,
        488,
        36,
    )?;
    make(
        12,
        w!("STATIC"),
        "Waiting for a complete crosshair code.",
        WINDOW_STYLE(0),
        24,
        112,
        488,
        24,
    );
    make(
        13,
        w!("BUTTON"),
        "Imported crosshair preview",
        WINDOW_STYLE(BS_OWNERDRAW as u32),
        24,
        152,
        488,
        96,
    );
    let apply = make(
        IDOK.0,
        w!("BUTTON"),
        "Apply",
        WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        296,
        280,
        100,
        36,
    )?;
    make(
        IDCANCEL.0,
        w!("BUTTON"),
        "Cancel",
        WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
        412,
        280,
        100,
        36,
    );
    let _ = EnableWindow(apply, false);
    Some((edit, apply))
}
pub unsafe fn verify(dir: &std::path::Path, lines: &mut Vec<String>) -> Result<(), String> {
    native::register_class(w!("KausshairImport"), Some(import_proc)).map_err(|e| e.to_string())?;
    let base = Crosshair::default();
    let p = THEME.with(|p| p.get());
    IMPORT.with(|i| {
        *i.borrow_mut() = Some(Import {
            base: base.clone(),
            candidate: None,
            result: None,
            done: false,
            brush: CreateSolidBrush(COLORREF(p.paper)),
        })
    });
    let hwnd = CreateWindowExW(
        WS_EX_CONTROLPARENT | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
        w!("KausshairImport"),
        w!("Import verification"),
        WS_CAPTION | WS_SYSMENU,
        -32000,
        -32000,
        552,
        383,
        None,
        None,
        None,
        None,
    )
    .map_err(|e| e.to_string())?;
    let result = (|| -> Result<(), String> {
        let font = APP.with(|a| a.borrow().as_ref().unwrap().font);
        let (edit, apply) = build_import(hwnd, font, 1.).ok_or("Import controls failed")?;
        set_text(edit, "invalid");
        if IsWindowEnabled(apply).as_bool() {
            return Err("Invalid import was enabled".into());
        }
        set_text(edit, &base.code());
        if !IsWindowEnabled(apply).as_bool() {
            return Err("Valid import was disabled".into());
        }
        let default = SendMessageW(hwnd, DM_GETDEFID, None, None).0;
        if default & 0xffff != IDOK.0 as isize {
            return Err("Import lost its default action".into());
        }
        save_window_bitmap(hwnd, &dir.join("kausshair-import.bmp"))?;
        SendMessageW(hwnd, WM_COMMAND, Some(WPARAM(IDOK.0 as usize)), None);
        if !IMPORT.with(|i| {
            i.borrow()
                .as_ref()
                .unwrap()
                .result
                .as_ref()
                .is_some_and(|c| c.code() == base.code())
        }) {
            return Err("Import changed the crosshair code".into());
        }
        Ok(())
    })();
    let _ = DestroyWindow(hwnd);
    IMPORT.with(|i| {
        if let Some(i) = i.borrow_mut().take() {
            let _ = DeleteObject(i.brush.into());
        }
    });
    result?;
    lines.push("PASS themed crosshair import, invalid-code rejection, valid-code preview and default Apply action".into());
    Ok(())
}
unsafe extern "system" fn import_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_ERASEBKGND {
        let mut rect = RECT::default();
        let _ = GetClientRect(hwnd, &mut rect);
        let brush = CreateSolidBrush(COLORREF(THEME.with(|p| p.get().paper)));
        FillRect(HDC(wp.0 as *mut _), &rect, brush);
        let _ = DeleteObject(brush.into());
        return LRESULT(1);
    }
    if msg == DM_GETDEFID {
        return LRESULT(((DC_HASDEFID as isize) << 16) | IDOK.0 as isize);
    }
    if msg == WM_DRAWITEM {
        let d = &*(lp.0 as *const DRAWITEMSTRUCT);
        if d.CtlID != 13 {
            draw_button(d);
            return LRESULT(1);
        }
        IMPORT.with(|i| {
            if let Ok(i) = i.try_borrow()
                && let Some(i) = i.as_ref()
            {
                draw_preview(d, i.candidate.as_ref().unwrap_or(&i.base));
            }
        });
        return LRESULT(1);
    }
    if [
        WM_CTLCOLORSTATIC,
        WM_CTLCOLOREDIT,
        WM_CTLCOLORDLG,
        WM_CTLCOLORBTN,
    ]
    .contains(&msg)
    {
        let p = THEME.with(|p| p.get());
        SetTextColor(HDC(wp.0 as *mut _), COLORREF(p.ink));
        SetBkColor(HDC(wp.0 as *mut _), COLORREF(p.paper));
        return LRESULT(IMPORT.with(|i| {
            i.try_borrow()
                .ok()
                .and_then(|i| i.as_ref().map(|i| i.brush.0 as isize))
                .unwrap_or(0)
        }));
    }
    let handled = IMPORT.with(|i| {
        let Ok(mut i) = i.try_borrow_mut() else {
            return false;
        };
        let Some(i) = i.as_mut() else {
            return false;
        };
        match msg {
            WM_COMMAND => {
                let id = (wp.0 & 0xffff) as i32;
                let code = (wp.0 >> 16) as u32;
                if id == 11 && code == EN_CHANGE {
                    let edit = GetDlgItem(Some(hwnd), 11).unwrap_or_default();
                    i.candidate = i.base.with_code(&window_text(edit)).ok();
                    let ok = i.candidate.is_some();
                    if let Ok(apply) = GetDlgItem(Some(hwnd), IDOK.0) {
                        let _ = EnableWindow(apply, ok);
                    }
                    if let Ok(label) = GetDlgItem(Some(hwnd), 12) {
                        set_text(
                            label,
                            if ok {
                                "Ready to apply."
                            } else {
                                "Paste the complete, valid KAU1 code."
                            },
                        );
                    }
                    if let Ok(preview) = GetDlgItem(Some(hwnd), 13) {
                        let _ = InvalidateRect(Some(preview), None, false);
                    }
                } else if id == IDOK.0 && i.candidate.is_some() {
                    i.result = i.candidate.clone();
                    i.done = true;
                } else if id == IDCANCEL.0 {
                    i.done = true;
                }
                true
            }
            WM_CLOSE => {
                i.done = true;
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
