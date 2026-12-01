//! Minimal Wayland client toolkit for Torx's client binaries (screw,
//! torx-settings). An app owns a BGRA pixel buffer, receives events and
//! calls [`App::present`] to show it. Scope: one xdg_toplevel, wl_shm
//! single buffer, US keyboard layout, pointer position + buttons; SSD
//! decorations are requested from the compositor.

use std::os::fd::{AsRawFd, FromRawFd, RawFd};

use wayland_client::{
    protocol::{
        wl_buffer::WlBuffer,
        wl_compositor::WlCompositor,
        wl_data_device::{self, WlDataDevice},
        wl_data_device_manager::WlDataDeviceManager,
        wl_data_offer::{self, WlDataOffer},
        wl_data_source::{self, WlDataSource},
        wl_keyboard::{KeyState, KeymapFormat, WlKeyboard},
        wl_pointer::{ButtonState, WlPointer},
        wl_seat::WlSeat,
        wl_shm::{self, WlShm},
        wl_surface::WlSurface,
    },
    Connection, Dispatch, DispatchError, EventQueue, QueueHandle,
};
use wayland_client::globals::{registry_queue_init, GlobalList, GlobalListContents};
use wayland_client::Proxy as _;
use wayland_client::protocol::wl_registry::WlRegistry;
use wayland_protocols::xdg::decoration::zv1::client::{
    zxdg_decoration_manager_v1::ZxdgDecorationManagerV1,
    zxdg_toplevel_decoration_v1::{self, Mode as DecoMode},
};
use wayland_protocols::xdg::shell::client::{
    xdg_surface::XdgSurface, xdg_wm_base::XdgWmBase, xdg_toplevel::XdgToplevel,
};

/// A key event (US-layout interpreted).
#[derive(Debug, Clone)]
pub struct KeyEvent {
    /// Evdev keycode.
    pub code: u32,
    /// Interpreted character for printable keys (shift applied).
    pub ch: Option<char>,
    /// Control function name for non-printable keys: "enter" "backspace"
    /// "tab" "esc" "up" "down" "left" "right" "home" "end" "pgup" "pgdn"
    /// "delete" "f1".."f12".
    pub special: Option<&'static str>,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub pressed: bool,
}

#[derive(Debug, Clone)]
pub enum Event {
    Key(KeyEvent),
    Pointer { x: f64, y: f64, pressed: bool },
    /// Vertical scroll (wl_pointer axis); positive scrolls down. Roughly
    /// 10-15 units per wheel notch.
    Scroll { dy: f64 },
    /// The compositor asked for a new content size (resize, maximize,
    /// snap). The app must re-render at this size and present.
    Resize { width: u32, height: u32 },
    /// The requested clipboard contents arrived ([`Client::request_clipboard`]).
    Clipboard { text: String },
    Close,
    Configured,
}

/// Draw target: BGRA little-endian pixels (wl_shm Argb8888 memory order).
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

impl Frame {
    pub fn new(width: u32, height: u32) -> Frame {
        Frame { width, height, pixels: vec![0; (width * height * 4) as usize] }
    }

    pub fn fill(&mut self, color: (u8, u8, u8, u8)) {
        for px in self.pixels.chunks_exact_mut(4) {
            px[0] = color.2;
            px[1] = color.1;
            px[2] = color.0;
            px[3] = color.3;
        }
    }

    pub fn rect(&mut self, x: i32, y: i32, w: u32, h: u32, color: (u8, u8, u8, u8)) {
        for row in y.max(0)..(y + h as i32).min(self.height as i32) {
            for col in x.max(0)..(x + w as i32).min(self.width as i32) {
                let off = ((row as u32 * self.width + col as u32) * 4) as usize;
                let px = &mut self.pixels[off..off + 4];
                px[0] = color.2;
                px[1] = color.1;
                px[2] = color.0;
                px[3] = color.3;
            }
        }
    }

    /// Rounded rectangle fill (per-corner radius, alpha-blended).
    pub fn rounded_rect(&mut self, x: i32, y: i32, w: u32, h: u32, radius: f32, color: (u8, u8, u8, u8)) {
        let a = color.3 as f32 / 255.0;
        let (w, h) = (w as i32, h as i32);
        let r = radius.min((w.min(h) as f32) / 2.0);
        let cx = x as f32 + w as f32 / 2.0;
        let cy = y as f32 + h as f32 / 2.0;
        for row in y.max(0)..(y + h).min(self.height as i32) {
            for col in x.max(0)..(x + w).min(self.width as i32) {
                // signed distance to rounded box
                let px = col as f32 + 0.5;
                let py = row as f32 + 0.5;
                let qx = (px - cx).abs() - (w as f32 / 2.0 - r);
                let qy = (py - cy).abs() - (h as f32 / 2.0 - r);
                let dist = qx.max(qy).max(0.0).hypot(qx.min(qy).max(0.0).min(qy.max(0.0))) + qx.max(qy).min(0.0) - r;
                if dist <= 0.5 {
                    let cov = (0.5 - dist).clamp(0.0, 1.0);
                    let off = ((row as u32 * self.width + col as u32) * 4) as usize;
                    let px = &mut self.pixels[off..off + 4];
                    let alpha = a * cov;
                    if alpha <= 0.0 { continue; }
                    px[0] = blend(px[0], color.2, alpha);
                    px[1] = blend(px[1], color.1, alpha);
                    px[2] = blend(px[2], color.0, alpha);
                    px[3] = 255;
                }
            }
        }
    }

    /// Draw a horizontal 1px hairline.
    pub fn hline(&mut self, x: i32, y: i32, w: u32, color: (u8, u8, u8, u8)) {
        self.rect(x, y, w, 1, color);
    }

    /// Draw an embedded PNG icon (RGBA, straight alpha), scaled into a
    /// (size x size) box, tinted with `color` when the icon is a glyph
    /// mask (white source). `tint: None` keeps original colors.
    pub fn icon(&mut self, png: &'static [u8], x: i32, y: i32, size: u32, tint: Option<(u8, u8, u8, u8)>) {
        let Some((data, iw, ih)) = decode_png_rgba(png) else { return };
        let (iw, ih) = (iw as u32, ih as u32);
        for row in 0..size {
            for col in 0..size {
                // nearest-neighbour sample
                let sx = (col * iw / size).min(iw - 1) as usize;
                let sy = (row * ih / size).min(ih - 1) as usize;
                let src = &data[(sy * iw as usize + sx) * 4..(sy * iw as usize + sx) * 4 + 4];
                let mut c = (src[0], src[1], src[2], src[3]);
                if let Some(t) = tint {
                    c = (t.0, t.1, t.2, ((c.0 as u32 * t.3 as u32) / 255) as u8);
                }
                let a = c.3 as f32 / 255.0;
                if a <= 0.0 { continue; }
                let dx = x + col as i32;
                let dy = y + row as i32;
                if dx < 0 || dy < 0 || dx >= self.width as i32 || dy >= self.height as i32 { continue; }
                let off = ((dy as u32 * self.width + dx as u32) * 4) as usize;
                let px = &mut self.pixels[off..off + 4];
                px[0] = blend(px[0], c.2, a);
                px[1] = blend(px[1], c.1, a);
                px[2] = blend(px[2], c.0, a);
                px[3] = 255;
            }
        }
    }

    /// Draw a text run (top-left position) with the cosmic-text stack.
    /// Buffer::draw + SwashCache rasterize glyphs; we blend per pixel.
    pub fn text(&mut self, cache: &mut cosmic_text::SwashCache,
                font: &mut cosmic_text::FontSystem, x: f32, y: f32,
                size: f32, color: (u8, u8, u8, u8), content: &str) {
        if content.is_empty() { return; }
        let metrics = cosmic_text::Metrics { font_size: size, line_height: size * 1.2 };
        let mut buffer = cosmic_text::Buffer::new(font, metrics);
        let attrs = cosmic_text::Attrs::new().family(cosmic_text::Family::Monospace);
        buffer.set_text(content, &attrs, cosmic_text::Shaping::Advanced, None);
        buffer.shape_until_scroll(font, false);
        let (w, h) = (self.width as i32, self.height as i32);
        buffer.draw(font, cache, cosmic_text::Color::rgba(color.0, color.1, color.2, color.3),
            |px, py, pw, ph, c| {
                let a = ((c.0 >> 24) & 0xFF) as f32 / 255.0;
                if a <= 0.0 { return; }
                for row in 0..ph as i32 {
                    for col in 0..pw as i32 {
                        let dx = x as i32 + px + col;
                        let dy = y as i32 + py + row;
                        if dx < 0 || dy < 0 || dx >= w || dy >= h { continue; }
                        let off = ((dy as u32 * self.width + dx as u32) * 4) as usize;
                        let px = &mut self.pixels[off..off + 4];
                        px[0] = blend(px[0], color.2, a);
                        px[1] = blend(px[1], color.1, a);
                        px[2] = blend(px[2], color.0, a);
                        px[3] = 255;
                    }
                }
            });
    }

    /// Measure a text run's width in px.
    pub fn measure(font: &mut cosmic_text::FontSystem, size: f32, content: &str) -> f32 {
        if content.is_empty() { return 0.0; }
        let metrics = cosmic_text::Metrics { font_size: size, line_height: size * 1.2 };
        let mut buffer = cosmic_text::Buffer::new(font, metrics);
        let attrs = cosmic_text::Attrs::new().family(cosmic_text::Family::Monospace);
        buffer.set_text(content, &attrs, cosmic_text::Shaping::Advanced, None);
        buffer.shape_until_scroll(font, false);
        buffer.layout_runs().map(|r| r.line_w).fold(0.0f32, f32::max)
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct Mods {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
}

/// The wayland connection wrapper: `App` is the dispatched state; the
/// queue must live OUTSIDE it (roundtrip borrows both).
pub struct Client {
    conn: Connection,
    queue: EventQueue<App>,
    pub app: App,
}

pub struct App {
    qh: QueueHandle<App>,
    compositor: WlCompositor,
    shm: WlShm,
    wm_base: XdgWmBase,
    surface: WlSurface,
    xdg_surface: XdgSurface,
    toplevel: XdgToplevel,
    buffer: Option<(WlBuffer, std::fs::File)>,
    configured: bool,
    pub width: u32,
    pub height: u32,
    pub mods: Mods,
    pub pointer_pos: (f64, f64),
    pub pointer_pressed: bool,
    pub events: Vec<Event>,
    pub font_system: cosmic_text::FontSystem,
    pub swash_cache: cosmic_text::SwashCache,
    data_device_manager: WlDataDeviceManager,
    data_device: WlDataDevice,
    /// The clipboard offer the compositor currently advertises.
    selection_offer: Option<WlDataOffer>,
    /// Mime types per offer, so receive() can pick a supported one.
    offer_mimes: std::collections::HashMap<wayland_client::backend::ObjectId, Vec<String>>,
    /// Text this client published (served on wl_data_source.send).
    source_text: Option<String>,
    /// Last input serial (keyboard/pointer), needed by set_selection.
    last_serial: u32,
    /// Pending paste: read end of the receive pipe + accumulated bytes.
    paste_read: Option<(std::fs::File, Vec<u8>)>,
    closed: bool,
}

// Bind globals with the real GlobalList flow.
fn connect(title: &str, app_id: &str, width: u32, height: u32) -> Client {
    let conn = Connection::connect_to_env().expect("WAYLAND_DISPLAY not set");
    let (globals, queue): (GlobalList, EventQueue<App>) =
        registry_queue_init(&conn).expect("registry init");
    let qh = queue.handle();
    let compositor = globals.bind::<WlCompositor, _, _>(&qh, 4..=5, ()).expect("wl_compositor");
    let shm = globals.bind::<WlShm, _, _>(&qh, 1..=1, ()).expect("wl_shm");
    let wm_base = globals.bind::<XdgWmBase, _, _>(&qh, 1..=6, ()).expect("xdg_wm_base");
    let seat = globals.bind::<WlSeat, _, _>(&qh, 1..=5, ()).expect("wl_seat");

    let surface = compositor.create_surface(&qh, ());
    let xdg_surface = wm_base.get_xdg_surface(&surface, &qh, ());
    let toplevel = xdg_surface.get_toplevel(&qh, ());
    toplevel.set_title(title.to_string());
    toplevel.set_app_id(app_id.to_string());
    if let Ok(deco_mgr) = globals.bind::<ZxdgDecorationManagerV1, _, _>(&qh, 1..=1, ()) {
        let deco = deco_mgr.get_toplevel_decoration(&toplevel, &qh, ());
        deco.set_mode(DecoMode::ServerSide);
    }
    let keyboard = seat.get_keyboard(&qh, ());
    let pointer = seat.get_pointer(&qh, ());
    let data_device_manager = globals
        .bind::<WlDataDeviceManager, _, _>(&qh, 1..=3, ())
        .expect("wl_data_device_manager");
    let data_device = data_device_manager.get_data_device(&seat, &qh, ());

    let mut app = App {
        qh: qh.clone(),
        compositor,
        shm,
        wm_base,
        surface,
        xdg_surface,
        toplevel,
        buffer: None,
        configured: false,
        width,
        height,
        mods: Mods::default(),
        pointer_pos: (0.0, 0.0),
        pointer_pressed: false,
        events: Vec::new(),
        font_system: cosmic_text::FontSystem::new(),
        swash_cache: cosmic_text::SwashCache::new(),
        data_device_manager,
        data_device,
        selection_offer: None,
        offer_mimes: std::collections::HashMap::new(),
        source_text: None,
        last_serial: 0,
        paste_read: None,
        closed: false,
    };
    let _ = (keyboard, pointer);
    app.surface.commit();
    let mut client = Client { conn, queue, app };
    client.queue.roundtrip(&mut client.app).expect("initial roundtrip");
    client
}

impl Client {
    /// Connect and map a window (blocks until the first configure).
    pub fn connect(title: &str, app_id: &str, width: u32, height: u32) -> Client {
        connect(title, app_id, width, height)
    }

    /// Dispatch pending events; waits up to timeout_ms on the wayland fd.
    pub fn poll(&mut self, timeout_ms: i32) -> Vec<Event> {
        let (evs, _) = self.poll_with_fds(&[], timeout_ms);
        evs
    }

    /// Wait for wayland events AND the extra file descriptors, then
    /// dispatch. Returns collected events; `ready` lists which extra fds
    /// (by index) became readable.
    pub fn poll_with_fds(&mut self, extra: &[RawFd], timeout_ms: i32) -> (Vec<Event>, Vec<usize>) {
        let mut ready = Vec::new();
        let mut paste_readable = false;
        if self.app.events.is_empty() {
            let guard = self.conn.prepare_read();
            let wl_fd = guard.as_ref().map(|g| g.connection_fd().as_raw_fd());
            let mut fds: Vec<libc::pollfd> = Vec::new();
            if let Some(fd) = wl_fd {
                fds.push(libc::pollfd { fd, events: libc::POLLIN, revents: 0 });
            }
            for fd in extra {
                fds.push(libc::pollfd { fd: *fd, events: libc::POLLIN, revents: 0 });
            }
            // The pending paste pipe reads alongside everything else.
            let paste_idx = self.app.paste_read.as_ref().map(|(f, _)| {
                // POLLHUP too: an empty pipe whose writer is gone must
                // still wake us, or the paste never completes.
                fds.push(libc::pollfd { fd: f.as_raw_fd(), events: libc::POLLIN | libc::POLLHUP, revents: 0 });
                fds.len() - 1
            });
            if !fds.is_empty() {
                unsafe { libc::poll(fds.as_mut_ptr(), fds.len() as libc::nfds_t, timeout_ms) };
            }
            // Read with the SAME guard that armed the read: calling
            // prepare_read() again would return None (a read is already
            // armed) and the events would never be consumed.
            let wayland_ready = wl_fd
                .map(|fd| fds[0].revents & libc::POLLIN != 0)
                .unwrap_or(false);
            if let Some(g) = guard {
                if wayland_ready {
                    if let Err(err) = g.read() {
                        eprintln!("client: read error: {err:?}");
                    }
                }
                // Dropping the guard without reading CANCELS the armed
                // read: correct, the next poll re-arms.
            }
            // Extra fds (checked after the wayland fd). The enumerate
            // index is relative to the skipped wl fd; compare absolute
            // positions for the paste fd.
            let skip = if wl_fd.is_some() { 1 } else { 0 };
            for (rel, fd) in fds.iter().skip(skip).enumerate() {
                if fd.revents & (libc::POLLIN | libc::POLLHUP) != 0 {
                    let abs = rel + skip;
                    if Some(abs) == paste_idx {
                        paste_readable = true;
                    } else {
                        ready.push(rel);
                    }
                }
            }
        }
        // A readable paste pipe carries clipboard data; EOF completes it.
        if paste_readable {
            self.read_paste_chunk();
        }
        if let Err(err) = self.queue.dispatch_pending(&mut self.app) {
            eprintln!("client: dispatch error: {err:?}");
        }
        (std::mem::take(&mut self.app.events), ready)
    }

    fn read_paste_chunk(&mut self) {
        use std::io::Read;
        let done = 'done: {
            if let Some((file, buf)) = &mut self.app.paste_read {
                let mut tmp = [0u8; 8192];
                match file.read(&mut tmp) {
                    Ok(0) => break 'done true,
                    Ok(n) => {
                        buf.extend_from_slice(&tmp[..n]);
                        break 'done false;
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => break 'done false,
                    Err(e) => {
                        eprintln!("client: paste read error: {e}");
                        break 'done true;
                    }
                }
            }
            break 'done true;
        };
        if done {
            if let Some((_, buf)) = self.app.paste_read.take() {
                if std::env::var("SCREW_DEBUG").is_ok() {
                    eprintln!("client: paste complete, {} bytes", buf.len());
                }
                let text = String::from_utf8_lossy(&buf).to_string();
                self.app.events.push(Event::Clipboard { text });
            }
        }
    }

    /// Publish text on the Wayland clipboard. Other clients (and other
    /// Wayland compositors via wlr-data-control) can read it from now on.
    pub fn set_clipboard(&mut self, text: &str) {
        let source = self.app.data_device_manager.create_data_source(&self.app.qh, ());
        source.offer("text/plain;charset=utf-8".to_string());
        source.offer("text/plain".to_string());
        source.offer("UTF8_STRING".to_string());
        self.app.source_text = Some(text.to_owned());
        self.app.data_device.set_selection(Some(&source), self.app.last_serial);
    }

    /// Ask for the current clipboard text; it arrives as
    /// [`Event::Clipboard`] once the source client has written it.
    pub fn request_clipboard(&mut self) {
        if std::env::var("SCREW_DEBUG").is_ok() {
            eprintln!("client: paste request, selection offer: {}", self.app.selection_offer.is_some());
        }
        let offer = self.app.selection_offer.clone();
        let mimes = offer.as_ref().and_then(|o| self.app.offer_mimes.get(&o.id()).cloned());
        let Some(offer) = offer else {
            // No offer: most likely our own recent copy (some compositors
            // do not echo the selection back to the source client).
            let text = self.app.source_text.clone().unwrap_or_default();
            self.app.events.push(Event::Clipboard { text });
            return;
        };
        let mime = mimes
            .unwrap_or_default()
            .into_iter()
            .find(|m| m == "text/plain;charset=utf-8" || m == "text/plain" || m == "UTF8_STRING")
            .unwrap_or_else(|| "text/plain;charset=utf-8".to_string());
        let mut pipe_fds = [0i32; 2];
        if unsafe { libc::pipe(pipe_fds.as_mut_ptr()) } != 0 {
            self.app.events.push(Event::Clipboard { text: String::new() });
            return;
        }
        let (read_fd, write_fd) = (pipe_fds[0], pipe_fds[1]);
        // Nonblocking: the source writes asynchronously.
        unsafe { libc::fcntl(read_fd, libc::F_SETFL, libc::O_NONBLOCK) };
        use std::os::fd::BorrowedFd;
        let borrowed = unsafe { BorrowedFd::borrow_raw(write_fd) };
        offer.receive(mime.clone(), borrowed);
        unsafe { libc::close(write_fd) };
        // A previous request was still pending; drop it.
        self.app.paste_read = None;
        let file = unsafe { std::fs::File::from_raw_fd(read_fd) };
        self.app.paste_read = Some((file, Vec::new()));
        if std::env::var("SCREW_DEBUG").is_ok() {
            eprintln!("client: receive started, mime={mime}, offer={:?}", offer.id());
        }
        self.queue.roundtrip(&mut self.app).expect("clipboard roundtrip");
    }

    pub fn closed(&self) -> bool {
        self.app.closed
    }

    /// Present a full frame (BGRA pixels).
    pub fn present(&mut self, frame: &Frame) {
        let app = &mut self.app;
        if !app.configured {
            self.queue.roundtrip(app).expect("configure roundtrip");
        }
        if app.width != frame.width || app.height != frame.height {
            // Destroy the old wl_buffer: dropping the proxy alone would
            // leak the server-side object on every resize.
            if let Some((old, _)) = app.buffer.take() {
                old.destroy();
            }
            app.width = frame.width;
            app.height = frame.height;
        }
        if app.buffer.is_none() {
            let stride = app.width * 4;
            let size = stride * app.height;
            let memfile = tempfile_shm(size as usize);
            use std::os::fd::BorrowedFd;
            let borrowed = unsafe { BorrowedFd::borrow_raw(memfile.as_raw_fd()) };
            let pool = app.shm.create_pool(borrowed, size as i32, &app.qh, ());
            let buffer = pool.create_buffer(
                0,
                app.width as i32,
                app.height as i32,
                stride as i32,
                wl_shm::Format::Argb8888,
                &app.qh,
                (),
            );
            app.buffer = Some((buffer, memfile));
        }
        if let Some((buffer, memfile)) = &app.buffer {
            // Re-open through /proc and write (simplest portable write).
            let mut f = std::fs::OpenOptions::new()
                .write(true)
                .open(format!("/proc/self/fd/{}", memfile.as_raw_fd()))
                .expect("reopen memfd");
            use std::io::{Seek, SeekFrom, Write};
            f.seek(SeekFrom::Start(0)).ok();
            f.write_all(&frame.pixels).expect("write frame");
            app.surface.attach(Some(buffer), 0, 0);
            app.surface.damage(0, 0, app.width as i32, app.height as i32);
            app.surface.commit();
        }
        self.queue.roundtrip(&mut self.app).expect("present roundtrip");
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.app.toplevel.destroy();
        self.app.xdg_surface.destroy();
        self.app.surface.destroy();
    }
}

fn tempfile_shm(size: usize) -> std::fs::File {
    let fd = unsafe { libc::memfd_create(c"torx-client-shm".as_ptr() as *const libc::c_char, 0) };
    if fd >= 0 {
        let f = unsafe { std::fs::File::from_raw_fd(fd) };
        f.set_len(size as u64).expect("memfd size");
        return f;
    }
    let path = format!("/dev/shm/torx-client-{}", std::process::id());
    let f = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(&path)
        .expect("shm temp file");
    f.set_len(size as u64).expect("shm size");
    f
}

fn blend(dst: u8, src: u8, a: f32) -> u8 {
    (src as f32 * a + dst as f32 * (1.0 - a)).round().clamp(0.0, 255.0) as u8
}

// Dispatch impls

impl Dispatch<WlRegistry, GlobalListContents> for App {
    fn event(_: &mut Self, _: &WlRegistry, _: <WlRegistry as wayland_client::Proxy>::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<WlCompositor, ()> for App {
    fn event(_: &mut Self, _: &WlCompositor, _: <WlCompositor as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<WlShm, ()> for App {
    fn event(_: &mut Self, _: &WlShm, _: <WlShm as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<wayland_client::protocol::wl_shm_pool::WlShmPool, ()> for App {
    fn event(_: &mut Self, _: &wayland_client::protocol::wl_shm_pool::WlShmPool, _: <wayland_client::protocol::wl_shm_pool::WlShmPool as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<WlBuffer, ()> for App {
    fn event(_: &mut Self, _: &WlBuffer, _: <WlBuffer as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<WlSurface, ()> for App {
    fn event(_: &mut Self, _: &WlSurface, _: <WlSurface as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<XdgWmBase, ()> for App {
    fn event(_: &mut Self, wm: &XdgWmBase, event: <XdgWmBase as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wayland_protocols::xdg::shell::client::xdg_wm_base::Event::Ping { serial } = event {
            wm.pong(serial);
        }
    }
}

impl Dispatch<XdgSurface, ()> for App {
    fn event(state: &mut Self, xdg: &XdgSurface, event: <XdgSurface as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wayland_protocols::xdg::shell::client::xdg_surface::Event::Configure { serial } = event {
            let first = !state.configured;
            state.configured = true;
            xdg.ack_configure(serial);
            if first {
                state.events.push(Event::Configured);
            }
        }
    }
}

impl Dispatch<XdgToplevel, ()> for App {
    fn event(state: &mut Self, _: &XdgToplevel, event: <XdgToplevel as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use wayland_protocols::xdg::shell::client::xdg_toplevel::Event as TEvent;
        match event {
            TEvent::Close => state.events.push(Event::Close),
            TEvent::Configure { width, height, .. } if width > 0 && height > 0 => {
                let (w, h) = (width as u32, height as u32);
                if (w, h) != (state.width, state.height) {
                    state.events.push(Event::Resize { width: w, height: h });
                }
            }
            _ => {}
        }
    }
}

impl Dispatch<ZxdgDecorationManagerV1, ()> for App {
    fn event(_: &mut Self, _: &ZxdgDecorationManagerV1, _: <ZxdgDecorationManagerV1 as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1, ()> for App {
    fn event(_: &mut Self, _: &zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1, _: <zxdg_toplevel_decoration_v1::ZxdgToplevelDecorationV1 as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<WlSeat, ()> for App {
    fn event(state: &mut Self, _: &WlSeat, event: <WlSeat as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wayland_client::protocol::wl_seat::Event::Capabilities { capabilities } = event {
            if std::env::var("SCREW_DEBUG").is_ok() {
                eprintln!("seat capabilities: {:?}", capabilities);
            }
        }
        let _ = state;
    }
}

impl Dispatch<WlKeyboard, ()> for App {
    fn event(state: &mut Self, _: &WlKeyboard, event: <WlKeyboard as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if std::env::var("SCREW_DEBUG").is_ok() {
            match &event {
                wayland_client::protocol::wl_keyboard::Event::Key { key, .. } => {
                    eprintln!("kbd key {}", key);
                }
                wayland_client::protocol::wl_keyboard::Event::Enter { .. } => {
                    eprintln!("kbd enter");
                }
                wayland_client::protocol::wl_keyboard::Event::Keymap { .. } => {
                    eprintln!("kbd keymap");
                }
                _ => {}
            }
        }
        use wayland_protocols::xdg::shell::client::xdg_toplevel as _;
        match event {
            wayland_client::protocol::wl_keyboard::Event::Enter { serial, .. } => {
                state.last_serial = serial;
            }
            wayland_client::protocol::wl_keyboard::Event::Key { key, state: kstate, serial, .. } => {
                if kstate == wayland_client::WEnum::Value(KeyState::Pressed) {
                    state.last_serial = serial;
                }
                let pressed = kstate == wayland_client::WEnum::Value(KeyState::Pressed);
                let (ch, special) = decode_key(key, state.mods.shift);
                state.events.push(Event::Key(KeyEvent {
                    code: key, ch, special, ctrl: state.mods.ctrl, alt: state.mods.alt,
                    shift: state.mods.shift, pressed,
                }));
            }
            wayland_client::protocol::wl_keyboard::Event::Modifiers { mods_depressed, .. } => {
                state.mods.shift = mods_depressed & 1 != 0;
                state.mods.ctrl = mods_depressed & 4 != 0;
                state.mods.alt = mods_depressed & 8 != 0;
            }
            _ => {}
        }
    }
}

impl Dispatch<WlPointer, ()> for App {
    fn event(state: &mut Self, _: &WlPointer, event: <WlPointer as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use wayland_client::protocol::wl_pointer::Event as PEvent;
        match event {
            PEvent::Motion { surface_x, surface_y, .. } => {
                state.pointer_pos = (surface_x, surface_y);
                // Drags need motion while the button is held; apps that
                // ignore pressed motion are unaffected.
                if state.pointer_pressed {
                    state.events.push(Event::Pointer { x: surface_x, y: surface_y, pressed: true });
                }
            }
            PEvent::Axis { axis, value, .. } => {
                if axis == wayland_client::WEnum::Value(wayland_client::protocol::wl_pointer::Axis::VerticalScroll) {
                    state.events.push(Event::Scroll { dy: value });
                }
            }
            PEvent::Button { state: bstate, serial, .. } => {
                state.pointer_pressed = bstate == wayland_client::WEnum::Value(ButtonState::Pressed);
                if state.pointer_pressed {
                    state.last_serial = serial;
                }
                let (x, y) = state.pointer_pos;
                state.events.push(Event::Pointer { x, y, pressed: state.pointer_pressed });
            }
            _ => {}
        }
    }
}

impl Dispatch<WlDataDeviceManager, ()> for App {
    fn event(_: &mut Self, _: &WlDataDeviceManager, _: <WlDataDeviceManager as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

impl Dispatch<WlDataDevice, ()> for App {
    fn event(state: &mut Self, _: &WlDataDevice, event: <WlDataDevice as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use wayland_client::protocol::wl_data_device::Event as DEvent;
        match event {
            DEvent::DataOffer { id } => {
                state.offer_mimes.entry(id.id()).or_default();
            }
            DEvent::Selection { id } => {
                state.selection_offer = id;
            }
            _ => {}
        }
    }

    // The data_offer event (opcode 0) creates a child wl_data_offer
    // object; without this override the queue panics on dispatch.
    wayland_client::event_created_child!(App, WlDataDevice, [
        0u16 => (WlDataOffer, ())
    ]);
}

impl Dispatch<WlDataSource, ()> for App {
    fn event(state: &mut Self, _: &WlDataSource, event: <WlDataSource as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        use wayland_client::protocol::wl_data_source::Event as SEvent;
        if let SEvent::Send { fd, .. } = event {
            use std::io::Write;
            if std::env::var("SCREW_DEBUG").is_ok() {
                eprintln!("client: source send event, writing {} bytes", state.source_text.as_ref().map(|t| t.len()).unwrap_or(0));
            }
            let mut file = std::fs::File::from(fd);
            if let Some(text) = &state.source_text {
                let _ = file.write_all(text.as_bytes());
            }
        }
    }
}

impl Dispatch<WlDataOffer, ()> for App {
    fn event(state: &mut Self, offer: &WlDataOffer, event: <WlDataOffer as wayland_client::Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let wl_data_offer::Event::Offer { mime_type } = event {
            state.offer_mimes.entry(offer.id()).or_default().push(mime_type);
        }
    }
}

// US-layout keymap (evdev code -> char / special name)

fn decode_key(code: u32, shift: bool) -> (Option<char>, Option<&'static str>) {
    let lower = |c: char| if shift { c.to_ascii_uppercase() } else { c };
    let shifted_pair = |base: char, shifted: char| if shift { shifted } else { base };
    match code {
        1 => (None, Some("esc")),
        2 => (Some(if shift { '!' } else { '1' }), None),
        3 => (Some(if shift { '@' } else { '2' }), None),
        4 => (Some(if shift { '#' } else { '3' }), None),
        5 => (Some(if shift { '$' } else { '4' }), None),
        6 => (Some(if shift { '%' } else { '5' }), None),
        7 => (Some(if shift { '^' } else { '6' }), None),
        8 => (Some(if shift { '&' } else { '7' }), None),
        9 => (Some(if shift { '*' } else { '8' }), None),
        10 => (Some(if shift { '(' } else { '9' }), None),
        11 => (Some(if shift { ')' } else { '0' }), None),
        12 => (Some(shifted_pair('_', '-')), None),
        13 => (Some(shifted_pair('+', '=')), None),
        14 => (None, Some("backspace")),
        15 => (None, Some("tab")),
        16..=25 => {
            let base = [b'q', b'w', b'e', b'r', b't', b'y', b'u', b'i', b'o', b'p'][(code - 16) as usize];
            (Some(lower(base as char)), None)
        }
        26 => (Some(shifted_pair('{', '[')), None),
        27 => (Some(shifted_pair('}', ']')), None),
        28 => (None, Some("enter")),
        29 | 97 | 56 | 100 => (None, None), // modifiers themselves
        30..=38 => {
            let base = [b'a', b's', b'd', b'f', b'g', b'h', b'j', b'k', b'l'][(code - 30) as usize];
            (Some(lower(base as char)), None)
        }
        39 => (Some(shifted_pair(':', ';')), None),
        40 => (Some(shifted_pair('"', '\'')), None),
        41 => (Some(shifted_pair('~', '`')), None),
        42 | 54 | 58 | 59..=70 | 105 | 106 | 108 | 110 | 111 | 113 | 114 | 115 | 116 | 125 | 126 | 127 => (None, None),
        43 => (Some(shifted_pair('|', '\\')), None),
        44..=50 => {
            let base = [b'z', b'x', b'c', b'v', b'b', b'n', b'm'][(code - 44) as usize];
            (Some(lower(base as char)), None)
        }
        51 => (Some(shifted_pair('<', ',')), None),
        52 => (Some(shifted_pair('>', '.')), None),
        53 => (Some(shifted_pair('?', '/')), None),
        57 => (Some(' '), None),
        102 => (None, Some("home")),
        103 => (None, Some("up")),
        104 => (None, Some("pgup")),
        105 => (None, Some("left")),
        106 => (None, Some("right")),
        107 => (None, Some("end")),
        108 => (None, Some("down")),
        109 => (None, Some("pgdn")),
        111 => (None, Some("delete")),
        59..=68 => (None, Some("f1")),
        87 => (None, Some("f11")),
        88 => (None, Some("f12")),
        _ => (None, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keymap_letters() {
        assert_eq!(decode_key(30, false).0, Some('a'));
        assert_eq!(decode_key(30, true).0, Some('A'));
        assert_eq!(decode_key(44, true).0, Some('Z'));
    }

    #[test]
    fn keymap_specials_and_shifted() {
        assert_eq!(decode_key(28, false).1, Some("enter"));
        assert_eq!(decode_key(103, false).1, Some("up"));
        assert_eq!(decode_key(2, false).0, Some('1'));
        assert_eq!(decode_key(2, true).0, Some('!'));
    }
}

/// Decode an in-memory PNG into straight-alpha RGBA.
fn decode_png_rgba(data: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    let mut decoder = png::Decoder::new(std::io::Cursor::new(data));
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let (w, h) = (info.width, info.height);
    let bytes = &buf[..info.buffer_size()];
    let rgba = match info.color_type {
        png::ColorType::Rgba => bytes.to_vec(),
        png::ColorType::Rgb => {
            let mut out = Vec::with_capacity(w as usize * h as usize * 4);
            for px in bytes.chunks_exact(3) {
                out.extend_from_slice(px);
                out.push(255);
            }
            out
        }
        _ => return None,
    };
    Some((rgba, w, h))
}
