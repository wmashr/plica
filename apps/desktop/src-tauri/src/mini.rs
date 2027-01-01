//! Mini runs before Tauri initializes. All GDI objects and document state belong to this thread.
#![allow(unsafe_op_in_unsafe_fn)]
use pdf_core::render::MiniPdf;
use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    process::Command,
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::LibraryLoader::GetModuleHandleW,
        UI::{Controls::Dialogs::*, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
    core::w,
};
thread_local! {static APP: RefCell<Option<Reader>> = const { RefCell::new(None) };}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
fn pos_file(p: &Path) -> Option<PathBuf> {
    use std::hash::{Hash, Hasher};
    let mut key = std::collections::hash_map::DefaultHasher::new();
    p.hash(&mut key);
    Some(
        PathBuf::from(std::env::var_os("LOCALAPPDATA")?)
            .join("com.wmashr.plica")
            .join("pages")
            .join(format!("{:016x}", key.finish())),
    )
}
struct Book {
    path: PathBuf,
    pdf: MiniPdf,
    dims: Vec<(f32, f32)>,
    page: usize,
    cache: Vec<(usize, i32, (i32, i32, Vec<u8>))>,
}
impl Book {
    fn open(path: PathBuf, start: Option<usize>) -> Option<Self> {
        let pdf = MiniPdf::open(&path).ok()?;
        let dims = pdf.dimensions();
        let page = start
            .or_else(|| std::fs::read_to_string(pos_file(&path)?).ok()?.parse().ok())
            .unwrap_or(0)
            .min(dims.len() - 1);
        Some(Self {
            path,
            pdf,
            dims,
            page,
            cache: vec![],
        })
    }
    fn save(&self) {
        if let Some(p) = pos_file(&self.path) {
            let _ = std::fs::create_dir_all(p.parent().unwrap());
            let _ = std::fs::write(p, self.page.to_string());
        }
    }
    fn height(&self, i: usize, width: i32) -> i32 {
        let (w, h) = self.dims[i];
        (width as f32 * h / w.max(1.)).round().clamp(1., 100000.) as i32
    }
}
struct Reader {
    book: Option<Book>,
    width: i32,
    height: i32,
    dpi: i32,
    zoom: f32,
    x: i32,
    y: i32,
    pin: bool,
    tools: bool,
    drag: Option<(i32, i32)>,
    auto: bool,
    benchmark: bool,
    step: usize,
}
impl Reader {
    fn px(&self, n: i32) -> i32 {
        n * self.dpi / 96
    }
    fn paper(&self) -> i32 {
        ((self.width - self.px(16)).max(1) as f32 * self.zoom) as i32
    }
    fn go(&mut self, p: usize) {
        if let Some(b) = &mut self.book {
            b.page = p.min(b.dims.len() - 1);
            self.y = 0;
            self.x = 0;
        }
    }
    fn index(&self) -> usize {
        self.book.as_ref().map_or(0, |b| b.page)
    }
    fn scroll(&mut self, dy: i32) {
        let width = self.paper();
        let gap = self.px(8);
        let view = self.height - self.px(40);
        let Some(b) = self.book.as_mut() else { return };
        self.y += dy;
        while self.y < 0 && b.page > 0 {
            b.page -= 1;
            self.y += b.height(b.page, width) + gap
        }
        while b.page + 1 < b.dims.len() && self.y >= b.height(b.page, width) + gap {
            self.y -= b.height(b.page, width) + gap;
            b.page += 1;
        }
        if b.page + 1 == b.dims.len() {
            self.y = self.y.min(b.height(b.page, width) - view + gap * 2)
        }
        self.y = self.y.max(0);
    }
    fn scale(&mut self, z: f32) {
        let old = self.zoom;
        self.zoom = z.clamp(0.5, 5.);
        self.y = (self.y as f32 * self.zoom / old) as i32;
        self.x = 0;
        self.scroll(0);
    }
    unsafe fn open(&mut self, h: HWND) {
        let mut file = [0u16; 32768];
        let mut dialog: OPENFILENAMEW = std::mem::zeroed();
        dialog.lStructSize = std::mem::size_of_val(&dialog) as u32;
        dialog.hwndOwner = h;
        dialog.lpstrFilter = w!("PDF documents\0*.pdf\0");
        dialog.lpstrFile = file.as_mut_ptr();
        dialog.nMaxFile = file.len() as u32;
        dialog.Flags = OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_PATHMUSTEXIST;
        if GetOpenFileNameW(&mut dialog) != 0 {
            let path = PathBuf::from(String::from_utf16_lossy(
                &file[..file.iter().position(|&n| n == 0).unwrap_or(0)],
            ));
            if let Some(book) = Book::open(path, None) {
                if let Some(b) = &self.book {
                    b.save()
                }
                self.book = Some(book);
                self.x = 0;
                self.y = 0;
                self.zoom = 1.;
            } else {
                MessageBoxW(
                    h,
                    w!("Could not open this document in Mini. Try Studio."),
                    w!("Plica"),
                    MB_ICONWARNING,
                );
            }
        }
    }
    unsafe fn launch(&self, h: HWND, mode: &str) {
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let mut cmd = Command::new(exe);
        cmd.arg(mode);
        if let Some(b) = &self.book {
            b.save();
            cmd.arg(&b.path).arg(format!("--page={}", b.page));
        }
        if cmd.spawn().is_ok() && mode != "--mini" {
            PostMessageW(h, WM_CLOSE, 0, 0);
        }
    }
    unsafe fn menu(&mut self, h: HWND) {
        let m = CreatePopupMenu();
        for (id, name) in [
            (1, "Open PDF…\tCtrl+O"),
            (2, "Mini"),
            (3, "Compact\tF3"),
            (4, "Studio\tEsc"),
            (5, "Auto on resize"),
            (6, "Duplicate window\tCtrl+Shift+N"),
            (7, "Always on top"),
            (8, "Fit width\tCtrl+0"),
        ] {
            let checked =
                (id == 7 && self.pin) || (id == 5 && self.auto) || (id == 2 && !self.auto);
            AppendMenuW(
                m,
                if checked { MF_CHECKED } else { MF_STRING },
                id,
                wide(name).as_ptr(),
            );
        }
        let mut pt = POINT {
            x: self.px(32),
            y: self.px(39),
        };
        ClientToScreen(h, &mut pt);
        let choice = TrackPopupMenu(m, TPM_RETURNCMD | TPM_NONOTIFY, pt.x, pt.y, 0, h, null());
        DestroyMenu(m);
        match choice {
            1 => self.open(h),
            2 => self.auto = false,
            3 => self.launch(h, "--compact"),
            4 => self.launch(h, "--studio"),
            5 => self.auto = true,
            6 => self.launch(h, "--mini"),
            7 => self.toggle_pin(h),
            8 => self.scale(1.),
            _ => {}
        }
    }
    unsafe fn toggle_pin(&mut self, h: HWND) {
        self.pin = !self.pin;
        SetWindowPos(
            h,
            if self.pin {
                HWND_TOPMOST
            } else {
                HWND_NOTOPMOST
            },
            0,
            0,
            0,
            0,
            SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE,
        );
    }
    unsafe fn reveal(&mut self, h: HWND) {
        if !self.tools {
            self.tools = true;
            InvalidateRect(h, null(), 0);
        }
        SetTimer(h, 1, 2100, None);
    }
    unsafe fn paint(&mut self, h: HWND) {
        let mut ps = PAINTSTRUCT::default();
        let screen = BeginPaint(h, &mut ps);
        let (w, hgt) = (self.width, self.height);
        if w < 1 || hgt < 1 {
            EndPaint(h, &ps);
            return;
        }
        let dc = CreateCompatibleDC(screen);
        let bitmap = CreateCompatibleBitmap(screen, w, hgt);
        let old = SelectObject(dc, bitmap);
        let unit = |n: i32| n * self.dpi / 96;
        let top = unit(40);
        let fill = |x, y, right, bottom, c| {
            let brush = CreateSolidBrush(c);
            FillRect(
                dc,
                &RECT {
                    left: x,
                    top: y,
                    right,
                    bottom,
                },
                brush,
            );
            DeleteObject(brush);
        };
        let label = |s: &str,
                     x: i32,
                     y: i32,
                     right: i32,
                     bottom: i32,
                     size: i32,
                     color: u32,
                     center: bool| {
            let font = CreateFontW(
                -unit(size),
                0,
                0,
                0,
                450,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                w!("Segoe UI"),
            );
            let before = SelectObject(dc, font);
            SetTextColor(dc, color);
            SetBkMode(dc, TRANSPARENT as i32);
            DrawTextW(
                dc,
                wide(s).as_ptr(),
                -1,
                &mut RECT {
                    left: x,
                    top: y,
                    right,
                    bottom,
                },
                DT_VCENTER
                    | DT_SINGLELINE
                    | DT_END_ELLIPSIS
                    | DT_NOPREFIX
                    | if center { DT_CENTER } else { 0 },
            );
            SelectObject(dc, before);
            DeleteObject(font);
        };
        let pill = |x: i32, y: i32, r: i32, b: i32, radius: i32, col| {
            let brush = CreateSolidBrush(col);
            let prev = SelectObject(dc, brush);
            let pen = SelectObject(dc, GetStockObject(NULL_PEN));
            RoundRect(dc, x, y, r, b, unit(radius), unit(radius));
            SelectObject(dc, pen);
            SelectObject(dc, prev);
            DeleteObject(brush);
        };
        let white = 0xfafafa;
        fill(0, 0, w, hgt, 0x141111);
        fill(0, 0, w, top, 0x191616);
        let icon = LoadIconW(GetModuleHandleW(null()), 32512usize as _);
        DrawIconEx(
            dc,
            unit(9),
            unit(10),
            icon,
            unit(20),
            unit(20),
            0,
            null_mut(),
            DI_NORMAL,
        );
        pill(unit(36), unit(5), unit(124), unit(35), 10, 0x272322);
        label(
            if self.auto {
                "Auto · Mini ˅"
            } else {
                "Mini    ˅"
            },
            unit(37),
            0,
            unit(123),
            top,
            12,
            white,
            true,
        );
        let name = self
            .book
            .as_ref()
            .and_then(|b| b.path.file_name())
            .and_then(|s| s.to_str())
            .unwrap_or("Plica");
        label(name, unit(132), 0, w - unit(100), top, 12, white, false);
        label(
            "⚲",
            w - unit(99),
            0,
            w - unit(66),
            top,
            19,
            if self.pin { 0xffb950 } else { white },
            true,
        );
        label("−", w - unit(66), 0, w - unit(33), top, 17, white, true);
        label("×", w - unit(33), 0, w, top, 19, white, true);
        let pw = self.paper();
        let gap = unit(8);
        let left = (w - pw) / 2 + self.x;
        if let Some(b) = self.book.as_mut() {
            SaveDC(dc);
            IntersectClipRect(dc, 0, top, w, hgt);
            SetStretchBltMode(dc, HALFTONE as i32);
            let mut y = top + gap - self.y;
            b.cache
                .retain(|(n, width, _)| *width == pw && n.abs_diff(b.page) <= 1);
            for i in b.page..b.dims.len() {
                if y >= hgt {
                    break;
                }
                let ph = b.height(i, pw);
                if !b.cache.iter().any(|v| v.0 == i) {
                    if b.cache.len() >= 3 {
                        b.cache.remove(0);
                    }
                    b.cache.push((i, pw, b.pdf.raster(i, pw)));
                }
                let (rw, rh, raw) = &b.cache.iter().find(|v| v.0 == i).unwrap().2;
                let mut info = BITMAPINFO::default();
                info.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
                info.bmiHeader.biWidth = *rw;
                info.bmiHeader.biHeight = -*rh;
                info.bmiHeader.biPlanes = 1;
                info.bmiHeader.biBitCount = 32;
                StretchDIBits(
                    dc,
                    left,
                    y,
                    pw,
                    ph,
                    0,
                    0,
                    *rw,
                    *rh,
                    raw.as_ptr().cast(),
                    &info,
                    DIB_RGB_COLORS,
                    SRCCOPY,
                );
                y += ph + gap;
            }
            RestoreDC(dc, -1);
            if self.tools {
                let x = w / 2 - unit(117);
                let y = hgt - unit(49);
                pill(x, y, x + unit(234), y + unit(37), 34, 0x302b28);
                let percent = format!(
                    "{}%",
                    (pw as f32 * 100. / b.dims[b.page].0.max(1.)).round() as u32
                );
                let page = format!("{} / {}", b.page + 1, b.dims.len());
                for (l, r, s, sz) in [
                    (0, 32, "‹", 20),
                    (32, 91, page.as_str(), 12),
                    (91, 121, "›", 20),
                    (121, 151, "−", 16),
                    (151, 202, percent.as_str(), 12),
                    (202, 234, "+", 16),
                ] {
                    label(
                        s,
                        x + unit(l),
                        y,
                        x + unit(r),
                        y + unit(37),
                        sz,
                        white,
                        true,
                    );
                }
            }
        } else {
            let cy = hgt / 2;
            label("Plica", 0, cy - unit(85), w, cy - unit(34), 32, white, true);
            pill(
                w / 2 - unit(90),
                cy - unit(20),
                w / 2 + unit(90),
                cy + unit(22),
                16,
                0xf45220,
            );
            label(
                "Open PDF",
                0,
                cy - unit(20),
                w,
                cy + unit(22),
                15,
                white,
                true,
            );
            label(
                "Open Studio  →",
                0,
                cy + unit(32),
                w,
                cy + unit(70),
                14,
                white,
                true,
            );
            label(
                "Plica by wmashr",
                0,
                hgt - unit(33),
                w,
                hgt,
                12,
                0xb7b7b7,
                true,
            );
        }
        BitBlt(screen, 0, 0, w, hgt, dc, 0, 0, SRCCOPY);
        SelectObject(dc, old);
        DeleteObject(bitmap);
        DeleteDC(dc);
        EndPaint(h, &ps);
    }
}

thread_local! {
    static SIZING: std::cell::Cell<Option<(u32,i32,i32,RECT)>> = const { std::cell::Cell::new(None) };
}

unsafe extern "system" fn proc(h: HWND, msg: u32, wp: usize, lp: isize) -> isize {
    // Keep synchronous Win32 callbacks outside the Reader borrow.
    let dpi = GetDpiForWindow(h).max(96) as i32;
    let u = |n: i32| n * dpi / 96;
    let (x, y) = (lp as i16 as i32, (lp >> 16) as i16 as i32);
    match msg {
        WM_NCCALCSIZE | WM_NCPAINT => return 0,
        WM_NCACTIVATE => return 1,
        WM_NCLBUTTONDOWN if (HTLEFT..=HTBOTTOMRIGHT).contains(&(wp as u32)) => {
            let mut rect = RECT::default();
            GetWindowRect(h, &mut rect);
            SetCapture(h);
            SIZING.set(Some((wp as u32, x, y, rect)));
            return 0;
        }
        WM_MOUSEMOVE if SIZING.get().is_some() => {
            if let Some((edge, sx, sy, mut r)) = SIZING.get() {
                let mut point = POINT { x, y };
                ClientToScreen(h, &mut point);
                let (dx, dy) = (point.x - sx, point.y - sy);
                if matches!(edge, HTLEFT | HTTOPLEFT | HTBOTTOMLEFT) {
                    r.left = (r.left + dx).min(r.right - u(280));
                }
                if matches!(edge, HTRIGHT | HTTOPRIGHT | HTBOTTOMRIGHT) {
                    r.right = (r.right + dx).max(r.left + u(280));
                }
                if matches!(edge, HTTOP | HTTOPLEFT | HTTOPRIGHT) {
                    r.top = (r.top + dy).min(r.bottom - u(240));
                }
                if matches!(edge, HTBOTTOM | HTBOTTOMLEFT | HTBOTTOMRIGHT) {
                    r.bottom = (r.bottom + dy).max(r.top + u(240));
                }
                SetWindowPos(
                    h,
                    null_mut(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            return 0;
        }
        WM_CAPTURECHANGED | WM_LBUTTONUP | WM_CANCELMODE if SIZING.get().is_some() => {
            SIZING.set(None);
            if msg != WM_CAPTURECHANGED {
                ReleaseCapture();
            }
            SetTimer(h, 3, 350, None);
            return 0;
        }
        WM_ERASEBKGND => return 1,
        WM_GETMINMAXINFO => {
            let mm = &mut *(lp as *mut MINMAXINFO);
            mm.ptMinTrackSize = POINT {
                x: u(280),
                y: u(240),
            };
            return 0;
        }
        WM_NCHITTEST => {
            let mut p = POINT { x, y };
            ScreenToClient(h, &mut p);
            let mut r = RECT::default();
            GetClientRect(h, &mut r);
            let edge = u(5);
            let hit = match (
                p.x < edge,
                p.x >= r.right - edge,
                p.y < edge,
                p.y >= r.bottom - edge,
            ) {
                (true, _, true, _) => HTTOPLEFT,
                (_, true, true, _) => HTTOPRIGHT,
                (true, _, _, true) => HTBOTTOMLEFT,
                (_, true, _, true) => HTBOTTOMRIGHT,
                (true, _, _, _) => HTLEFT,
                (_, true, _, _) => HTRIGHT,
                (_, _, true, _) => HTTOP,
                (_, _, _, true) => HTBOTTOM,
                _ if p.y < u(40) && p.x >= u(124) && p.x < r.right - u(99) => HTCAPTION,
                _ => HTCLIENT,
            };
            return hit as isize;
        }
        WM_DPICHANGED => {
            let r = &*(lp as *const RECT);
            SetWindowPos(
                h,
                null_mut(),
                r.left,
                r.top,
                r.right - r.left,
                r.bottom - r.top,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            return 0;
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            return 0;
        }
        WM_CLOSE => {
            DestroyWindow(h);
            return 0;
        }
        _ => {}
    }
    let handled = APP.with(|app| {
        let Ok(mut slot) = app.try_borrow_mut() else {
            return false;
        };
        let Some(a) = slot.as_mut() else { return false };
        let ctrl = GetKeyState(17) < 0;
        match msg {
            WM_PAINT => {
                a.paint(h);
                return true;
            }
            WM_SIZE if wp != SIZE_MINIMIZED as usize => {
                let old = a.paper();
                a.dpi = dpi;
                a.width = lp as u16 as i32;
                a.height = (lp >> 16) as u16 as i32;
                a.y = (a.y as f32 * a.paper() as f32 / old.max(1) as f32) as i32;
                a.x = 0;
                a.scroll(0);
                a.reveal(h);
                if a.auto {
                    SetTimer(h, 3, 350, None);
                }
            }
            WM_TIMER if wp == 3 => {
                KillTimer(h, 3);
                if SIZING.get().is_none() && a.auto && a.width >= u(420) && a.height >= u(330) {
                    a.launch(
                        h,
                        if a.width >= u(960) && a.height >= u(560) {
                            "--studio"
                        } else {
                            "--compact"
                        },
                    )
                }
            }
            WM_TIMER if wp == 2 && a.benchmark => {
                a.step += 1;
                if a.step >= a.book.as_ref().map_or(0, |b| b.dims.len()) {
                    KillTimer(h, 2);
                    PostMessageW(h, WM_CLOSE, 0, 0);
                } else {
                    a.go(a.step)
                }
            }
            WM_TIMER if wp == 1 => {
                a.tools = false;
                KillTimer(h, 1);
            }
            WM_MOUSEMOVE => {
                a.reveal(h);
                if let Some((ox, oy)) = a.drag {
                    let limit = ((a.paper() - a.width) / 2 + u(8)).max(0);
                    a.x = (a.x + x - ox).clamp(-limit, limit);
                    a.scroll(oy - y);
                    a.drag = Some((x, y));
                } else {
                    return true;
                }
            }
            WM_LBUTTONUP | WM_CAPTURECHANGED => {
                a.drag = None;
                if msg == WM_LBUTTONUP {
                    ReleaseCapture();
                }
                return true;
            }
            WM_MOUSEWHEEL => {
                let delta = (wp >> 16) as i16 as i32;
                if ctrl {
                    a.scale(a.zoom + delta as f32 / 1200.)
                } else {
                    a.scroll(-delta * u(65) / 120)
                }
                a.reveal(h);
            }
            WM_RBUTTONUP => a.menu(h),
            WM_LBUTTONDOWN => {
                let tx = (x - a.width / 2 + u(117)) * 96 / dpi;
                if y < u(40) {
                    if x >= a.width - u(33) {
                        PostMessageW(h, WM_CLOSE, 0, 0);
                    } else if x >= a.width - u(66) {
                        ShowWindow(h, SW_MINIMIZE);
                    } else if x >= a.width - u(99) {
                        a.toggle_pin(h);
                    } else {
                        a.menu(h);
                    }
                } else if a.book.is_none() {
                    if (y - a.height / 2).abs() < u(23) {
                        a.open(h)
                    } else if y > a.height / 2 + u(30) {
                        a.launch(h, "--studio")
                    }
                } else if a.tools
                    && y >= a.height - u(49)
                    && y <= a.height - u(12)
                    && (0..234).contains(&tx)
                {
                    match tx {
                        0..32 => a.go(a.index().saturating_sub(1)),
                        32..91 => a.menu(h),
                        91..121 => a.go(a.index() + 1),
                        121..151 => a.scale(a.zoom - 0.1),
                        151..202 => a.scale(1.),
                        _ => a.scale(a.zoom + 0.1),
                    }
                } else {
                    SetCapture(h);
                    a.drag = Some((x, y));
                }
                a.reveal(h);
            }
            WM_KEYDOWN => {
                match wp {
                    27 => a.launch(h, "--studio"),
                    114 => a.launch(h, "--compact"),
                    79 if ctrl => a.open(h),
                    78 if ctrl && GetKeyState(16) < 0 => a.launch(h, "--mini"),
                    80 if ctrl => a.toggle_pin(h),
                    87 if ctrl => {
                        PostMessageW(h, WM_CLOSE, 0, 0);
                    }
                    33 | 37 => a.go(a.index().saturating_sub(1)),
                    34 | 39 => a.go(a.index() + 1),
                    38 => a.scroll(-u(48)),
                    40 => a.scroll(u(48)),
                    32 => a.scroll(a.height - u(90)),
                    36 => a.go(0),
                    35 => a.go(usize::MAX),
                    187 | 107 => a.scale(a.zoom + 0.1),
                    189 | 109 => a.scale(a.zoom - 0.1),
                    48 => a.scale(1.),
                    _ => return false,
                }
                a.reveal(h);
            }
            _ => return false,
        }
        InvalidateRect(h, null(), 0);
        true
    });
    if handled {
        0
    } else {
        DefWindowProcW(h, msg, wp, lp)
    }
}

pub fn run() -> bool {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.iter().any(|v| v == "--studio" || v == "--compact") {
        return false;
    }
    let paths: Vec<_> = args
        .iter()
        .map(PathBuf::from)
        .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("pdf")) && p.is_file())
        .collect();
    if paths.len() > 1
        || (!args.is_empty() && paths.is_empty() && !args.iter().any(|v| v == "--mini"))
    {
        return false;
    }
    let benchmark = args.iter().any(|v| v == "--benchmark-mini");
    let start = args
        .iter()
        .find_map(|v| v.to_str()?.strip_prefix("--page=")?.parse::<usize>().ok());
    let book = if let Some(path) = paths.first() {
        let Some(b) = Book::open(path.clone(), if benchmark { Some(0) } else { start }) else {
            return false;
        };
        Some(b)
    } else {
        None
    };
    // Tauri and WebView2 have not been initialized at this point.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let inst = GetModuleHandleW(null());
        let class = w!("PlicaMiniWindow");
        let wc = WNDCLASSW {
            hInstance: inst,
            lpfnWndProc: Some(proc),
            lpszClassName: class,
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            hIcon: LoadIconW(inst, 32512usize as _),
            ..Default::default()
        };
        if RegisterClassW(&wc) == 0 {
            return false;
        }
        let dpi = GetDpiForSystem().max(96) as i32;
        let width = 386 * dpi / 96;
        let height = 530 * dpi / 96;
        APP.with(|app| {
            *app.borrow_mut() = Some(Reader {
                book,
                width,
                height,
                dpi,
                zoom: 1.,
                x: 0,
                y: 0,
                pin: false,
                tools: true,
                drag: None,
                auto: !args.iter().any(|v| v == "--mini"),
                benchmark,
                step: 0,
            })
        });
        let h = CreateWindowExW(
            WS_EX_APPWINDOW,
            class,
            w!("Plica — Mini"),
            WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            width,
            height,
            null_mut(),
            null_mut(),
            inst,
            null(),
        );
        if h.is_null() {
            return false;
        }
        // Disable the automatic Windows 11 outline. A user-selected border is painted inside the client area.
        #[link(name = "dwmapi")]
        unsafe extern "system" {
            fn DwmSetWindowAttribute(hwnd: HWND, attr: u32, value: *const u32, size: u32) -> i32;
        }
        let _ = DwmSetWindowAttribute(h, 34, &0xfffffffe, 4);
        let _ = DwmSetWindowAttribute(h, 20, &1, 4);
        ShowWindow(h, SW_SHOW);
        UpdateWindow(h);
        SetTimer(h, 1, 2100, None);
        if benchmark {
            SetTimer(h, 2, 550, None);
        }
        let mut msg = MSG::default();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        APP.with(|app| {
            if let Some(a) = app.borrow_mut().take() {
                if !benchmark {
                    if let Some(b) = a.book {
                        b.save()
                    }
                }
            }
        });
    }
    true
}
