use super::*;

pub unsafe fn font(size: i32, weight: i32, scale: f32) -> HFONT {
    CreateFontW(
        -(size as f32 * scale).round() as i32,
        0,
        0,
        0,
        weight,
        0,
        0,
        0,
        DEFAULT_CHARSET,
        OUT_DEFAULT_PRECIS,
        CLIP_DEFAULT_PRECIS,
        CLEARTYPE_QUALITY,
        DEFAULT_PITCH.0 as u32,
        w!("Segoe UI"),
    )
}
pub fn value(id: i32, value: i32) -> String {
    match id {
        1013 => format!("{value}%"),
        1110..=1112 => format!("{value:+}"),
        _ => value.to_string(),
    }
}
unsafe fn fill(dc: HDC, r: &RECT, color: u32) {
    let brush = CreateSolidBrush(COLORREF(color));
    FillRect(dc, r, brush);
    let _ = DeleteObject(brush.into());
}
unsafe fn rounded(dc: HDC, r: &RECT, color: u32, radius: i32) {
    let brush = CreateSolidBrush(COLORREF(color));
    let pen = CreatePen(PS_SOLID, 1, COLORREF(color));
    let old_brush = SelectObject(dc, brush.into());
    let old_pen = SelectObject(dc, pen.into());
    let _ = RoundRect(dc, r.left, r.top, r.right, r.bottom, radius, radius);
    SelectObject(dc, old_pen);
    SelectObject(dc, old_brush);
    let _ = DeleteObject(pen.into());
    let _ = DeleteObject(brush.into());
}
unsafe fn text(
    dc: HDC,
    text: &str,
    mut rect: RECT,
    color: u32,
    font: HFONT,
    format: DRAW_TEXT_FORMAT,
) {
    let old = SelectObject(dc, font.into());
    SetBkMode(dc, TRANSPARENT);
    SetTextColor(dc, COLORREF(color));
    let mut label = wide(text);
    label.pop();
    DrawTextW(dc, &mut label, &mut rect, format | DT_NOPREFIX);
    SelectObject(dc, old);
}
unsafe fn focus(dc: HDC, mut r: RECT) {
    r.left += 3;
    r.top += 3;
    r.right -= 3;
    r.bottom -= 3;
    let _ = DrawFocusRect(dc, &r);
}
pub unsafe fn style(hwnd: HWND, kind: usize) {
    let _ = SetWindowSubclass(hwnd, Some(control_proc), 1, kind);
    if kind == 3 {
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}
unsafe extern "system" fn control_proc(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
    _id: usize,
    kind: usize,
) -> LRESULT {
    // The hotkey class adds its own sunken nonclient frame, independently of WS_BORDER.
    if kind == 3 && (msg == WM_NCCALCSIZE || msg == WM_NCPAINT) {
        return LRESULT(0);
    }
    if msg == WM_NCDESTROY {
        let _ = RemovePropW(hwnd, w!("KausshairHot"));
        let _ = RemovePropW(hwnd, w!("KausshairSelected"));
        let _ = RemoveWindowSubclass(hwnd, Some(control_proc), 1);
        return DefSubclassProc(hwnd, msg, wp, lp);
    }
    if msg == WM_MOUSEMOVE && GetPropW(hwnd, w!("KausshairHot")).is_invalid() {
        let _ = SetPropW(hwnd, w!("KausshairHot"), Some(HANDLE(hwnd.0)));
        let mut track = TRACKMOUSEEVENT {
            cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
            dwFlags: TME_LEAVE,
            hwndTrack: hwnd,
            ..Default::default()
        };
        let _ = TrackMouseEvent(&mut track);
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
    if msg == WM_MOUSELEAVE {
        let _ = RemovePropW(hwnd, w!("KausshairHot"));
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
    if kind != 0 && (msg == WM_PAINT || msg == WM_PRINTCLIENT) {
        let mut paint = PAINTSTRUCT::default();
        let dc = if msg == WM_PAINT {
            BeginPaint(hwnd, &mut paint)
        } else {
            HDC(wp.0 as *mut _)
        };
        field(hwnd, dc, kind);
        if msg == WM_PAINT {
            let _ = EndPaint(hwnd, &paint);
        }
        return LRESULT(0);
    }
    let result = DefSubclassProc(hwnd, msg, wp, lp);
    if [
        WM_SETFOCUS,
        WM_KILLFOCUS,
        WM_ENABLE,
        BM_SETCHECK,
        CB_SETCURSEL,
        HKM_SETHOTKEY,
        WM_KEYDOWN,
        WM_KEYUP,
        WM_SYSKEYDOWN,
        WM_SYSKEYUP,
    ]
    .contains(&msg)
    {
        let _ = InvalidateRect(Some(hwnd), None, false);
    }
    result
}
unsafe fn field(hwnd: HWND, dc: HDC, kind: usize) {
    let p = THEME.with(|p| p.get());
    let scale = GetDpiForWindow(hwnd).max(96) as f32 / 96.;
    let px = |n: i32| (n as f32 * scale).round() as i32;
    let mut r = RECT::default();
    let _ = GetClientRect(hwnd, &mut r);
    let enabled = IsWindowEnabled(hwnd).as_bool();
    let hot = !GetPropW(hwnd, w!("KausshairHot")).is_invalid();
    let focused = GetFocus() == hwnd;
    let font = HFONT(SendMessageW(hwnd, WM_GETFONT, None, None).0 as *mut _);
    let ink = if enabled { p.ink } else { p.muted };
    fill(dc, &r, p.paper);
    if kind == 2 {
        let checked = SendMessageW(hwnd, BM_GETCHECK, None, None).0 != 0;
        let top = (r.bottom - px(18)) / 2;
        let box_rect = RECT {
            left: px(1),
            top,
            right: px(19),
            bottom: top + px(18),
        };
        rounded(
            dc,
            &box_rect,
            if checked && enabled {
                p.accent
            } else if hot || focused {
                p.ink
            } else {
                p.line
            },
            px(5),
        );
        if checked {
            let pen = CreatePen(PS_SOLID, px(2), COLORREF(p.paper));
            let old = SelectObject(dc, pen.into());
            let _ = MoveToEx(dc, px(5), top + px(9), None);
            let _ = LineTo(dc, px(9), top + px(13));
            let _ = LineTo(dc, px(15), top + px(5));
            SelectObject(dc, old);
            let _ = DeleteObject(pen.into());
        } else {
            let inner = RECT {
                left: box_rect.left + px(1),
                top: top + px(1),
                right: box_rect.right - px(1),
                bottom: box_rect.bottom - px(1),
            };
            rounded(dc, &inner, p.paper, px(3));
        }
        let label_rect = RECT { left: px(30), ..r };
        text(
            dc,
            &window_text(hwnd),
            label_rect,
            ink,
            font,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE,
        );
    } else {
        rounded(dc, &r, if focused { p.accent } else { p.line }, px(8));
        let inside = RECT {
            left: px(1),
            top: px(1),
            right: r.right - px(1),
            bottom: r.bottom - px(1),
        };
        rounded(dc, &inside, p.surface, px(7));
        let label_rect = RECT {
            left: px(12),
            right: r.right - px(30),
            ..r
        };
        let label = if kind == 3 {
            hotkey_name(SendMessageW(hwnd, HKM_GETHOTKEY, None, None).0 as u16)
        } else {
            window_text(hwnd)
        };
        text(
            dc,
            &label,
            label_rect,
            ink,
            font,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS,
        );
        if kind == 3 {
            if focused {
                focus(dc, r);
            }
            return;
        }
        let pen = CreatePen(PS_SOLID, px(1), COLORREF(ink));
        let old = SelectObject(dc, pen.into());
        let x = r.right - px(18);
        let y = r.bottom / 2;
        let _ = MoveToEx(dc, x - px(4), y - px(2), None);
        let _ = LineTo(dc, x, y + px(2));
        let _ = LineTo(dc, x + px(4), y - px(2));
        SelectObject(dc, old);
        let _ = DeleteObject(pen.into());
    }
    if focused {
        focus(dc, r);
    }
}
pub unsafe fn hotkey_name(key: u16) -> String {
    if key & 255 == 0 {
        return "None".into();
    }
    let mut parts = Vec::new();
    if key >> 8 & 2 != 0 {
        parts.push("Ctrl".to_string());
    }
    if key >> 8 & 1 != 0 {
        parts.push("Shift".to_string());
    }
    if key >> 8 & 4 != 0 {
        parts.push("Alt".to_string());
    }
    let scan = MapVirtualKeyW((key & 255) as u32, MAPVK_VK_TO_VSC);
    let extended = if key >> 8 & 8 != 0 { 1 << 24 } else { 0 };
    let mut buffer = [0u16; 128];
    let len = GetKeyNameTextW((scan << 16) as i32 | extended, &mut buffer);
    parts.push(if len > 0 {
        String::from_utf16_lossy(&buffer[..len as usize])
    } else {
        format!("Key {:02X}", key & 255)
    });
    parts.join(" + ")
}
pub unsafe fn button(d: &DRAWITEMSTRUCT) {
    let p = THEME.with(|p| p.get());
    let scale = GetDpiForWindow(d.hwndItem).max(96) as f32 / 96.;
    let px = |n: i32| (n as f32 * scale).round() as i32;
    let pressed = d.itemState.0 & ODS_SELECTED.0 != 0;
    let enabled = d.itemState.0 & ODS_DISABLED.0 == 0;
    let hot = !GetPropW(d.hwndItem, w!("KausshairHot")).is_invalid();
    let active = !GetPropW(d.hwndItem, w!("KausshairSelected")).is_invalid();
    let id = d.CtlID as i32;
    let nav = (10..=13).contains(&id);
    let primary = matches!(id, 1 | 1100 | 1305);
    let chooser = id == 101 || id == 102;
    let quiet = nav || matches!(id, 100 | 103 | 104);
    let font = HFONT(SendMessageW(d.hwndItem, WM_GETFONT, None, None).0 as *mut _);
    let (strong, small, brand) = APP
        .with(|a| {
            a.try_borrow()
                .ok()
                .and_then(|a| a.as_ref().map(|a| (a.strong, a.small, a.brand)))
        })
        .unwrap_or((font, font, font));
    let mut background = if primary {
        p.accent
    } else if active || hot || pressed || !quiet {
        p.surface
    } else {
        p.paper
    };
    if pressed {
        background = p.line;
    }
    fill(d.hDC, &d.rcItem, p.paper);
    let border = if hot || active { p.accent } else { p.line };
    if !quiet || active || hot {
        rounded(
            d.hDC,
            &d.rcItem,
            if quiet { background } else { border },
            px(8),
        );
        if !quiet {
            let r = RECT {
                left: d.rcItem.left + px(1),
                top: d.rcItem.top + px(1),
                right: d.rcItem.right - px(1),
                bottom: d.rcItem.bottom - px(1),
            };
            rounded(d.hDC, &r, background, px(7));
        }
    }
    let ink = if !enabled {
        p.muted
    } else if primary && !pressed {
        p.paper
    } else {
        p.ink
    };
    let mut r = d.rcItem;
    if chooser {
        r.left += px(24);
        r.right -= px(24);
        r.top += px(24);
        r.bottom = r.top + px(30);
        text(
            d.hDC,
            &window_text(d.hwndItem),
            r,
            ink,
            brand,
            DT_LEFT | DT_SINGLELINE,
        );
        r.top += px(42);
        r.bottom = d.rcItem.bottom - px(16);
        text(
            d.hDC,
            if id == 101 {
                "Crosshair tools for any game"
            } else {
                "Crosshair, spray guide\r\nand color filter"
            },
            r,
            p.muted,
            font,
            DT_LEFT | DT_WORDBREAK,
        );
    } else {
        let label = window_text(d.hwndItem);
        let format = if nav {
            r.left += px(16);
            DT_LEFT
        } else {
            DT_CENTER
        };
        text(
            d.hDC,
            &label,
            r,
            ink,
            if active || primary {
                strong
            } else if id == 103 {
                small
            } else {
                font
            },
            format | DT_VCENTER | DT_SINGLELINE,
        );
    }
    if d.itemState.0 & ODS_FOCUS.0 != 0 {
        focus(d.hDC, d.rcItem);
    }
}
pub unsafe fn track(d: &NMCUSTOMDRAW) -> LRESULT {
    let p = THEME.with(|p| p.get());
    if d.dwDrawStage == CDDS_PREPAINT {
        fill(d.hdc, &d.rc, p.paper);
        return LRESULT(CDRF_NOTIFYITEMDRAW as isize);
    }
    if d.dwDrawStage == CDDS_ITEMPREPAINT {
        if d.dwItemSpec == TBCD_CHANNEL as usize {
            let mut r = d.rc;
            r.top = (r.top + r.bottom) / 2 - 2;
            r.bottom = r.top + 4;
            rounded(d.hdc, &r, p.line, 4);
            let min = SendMessageW(d.hdr.hwndFrom, WM_USER + 1, None, None).0 as i32;
            let max = SendMessageW(d.hdr.hwndFrom, WM_USER + 2, None, None).0 as i32;
            let value = SendMessageW(d.hdr.hwndFrom, TBM_GETPOS, None, None).0 as i32;
            r.right = r.left + (r.right - r.left) * (value - min) / (max - min).max(1);
            if r.right > r.left {
                rounded(d.hdc, &r, p.accent, 4);
            }
        } else if d.dwItemSpec == TBCD_THUMB as usize {
            let mut r = d.rc;
            let center = (r.top + r.bottom) / 2;
            let radius = ((GetDpiForWindow(d.hdr.hwndFrom).max(96) * 6) / 96) as i32;
            let x = (r.left + r.right) / 2;
            r = RECT {
                left: x - radius,
                right: x + radius,
                top: center - radius,
                bottom: center + radius,
            };
            rounded(d.hdc, &r, p.accent, radius * 2);
            if GetFocus() == d.hdr.hwndFrom {
                focus(d.hdc, d.rc);
            }
        }
        return LRESULT(CDRF_SKIPDEFAULT as isize);
    }
    LRESULT(CDRF_DODEFAULT as isize)
}
pub unsafe fn background(hwnd: HWND, dc: HDC) {
    let p = THEME.with(|p| p.get());
    let mut r = RECT::default();
    let _ = GetClientRect(hwnd, &mut r);
    fill(dc, &r, p.paper);
    if GetDlgItem(Some(hwnd), 10).is_ok() {
        let scale = GetDpiForWindow(hwnd).max(96) as f32 / 96.;
        let x = (192. * scale).round() as i32 - GetScrollPos(hwnd, SB_HORZ);
        fill(
            dc,
            &RECT {
                left: x,
                right: x + 1,
                ..r
            },
            p.surface,
        );
        let y = (600. * scale).round() as i32 - GetScrollPos(hwnd, SB_VERT);
        fill(
            dc,
            &RECT {
                left: (216. * scale).round() as i32 - GetScrollPos(hwnd, SB_HORZ),
                top: y,
                right: r.right - (32. * scale).round() as i32,
                bottom: y + 1,
            },
            p.surface,
        );
    }
}
