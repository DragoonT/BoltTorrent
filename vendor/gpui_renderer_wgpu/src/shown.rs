//! BoltTorrent: what a window shows, for a program that wants a picture of its own window (Wayland has no way to it), and a
//! word before a window's first frame is on the screen; and a window that is there and not seen yet. All of it goes by the
//! window's raw handle.

use std::sync::{
    Arc, Mutex,
    mpsc::{Receiver, SyncSender, sync_channel},
};

use anyhow::Context as _;
use raw_window_handle::RawWindowHandle;

/// A frame as the renderer gave it to the desktop: rows from the top, blue first, each colour already times its alpha.
pub struct Picture {
    pub px: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

/// The video card has drawn a frame by then.
const LONGEST: std::time::Duration = std::time::Duration::from_secs(2);

type Before = Box<dyn FnOnce() + Send>;

static ASKED: Mutex<Vec<(u64, SyncSender<Picture>)>> = Mutex::new(Vec::new());
static HELD: Mutex<Option<u64>> = Mutex::new(None);
static BEFORE: Mutex<Option<(u64, Before)>> = Mutex::new(None);

/// The number a window is known by here; 0 for one that is neither X11's nor Wayland's.
pub fn number(window: RawWindowHandle) -> u64 {
    match window {
        RawWindowHandle::Wayland(w) => w.surface.as_ptr() as u64,
        RawWindowHandle::Xcb(w) => u64::from(w.window.get()),
        RawWindowHandle::Xlib(w) => w.window as u64,
        _ => 0,
    }
}

/// The next frame that this window draws. Nothing comes if it draws none.
pub fn next_frame(window: u64) -> Receiver<Picture> {
    let (to, picture) = sync_channel(1);
    lock(&ASKED).push((window, to));
    picture
}

/// `what` is done right before the next frame of this window goes to the desktop, which waits for it: on Wayland a window is
/// on the screen with its first frame, and not sooner.
pub fn before_next_frame(window: u64, what: impl FnOnce() + Send + 'static) {
    *lock(&BEFORE) = Some((window, Box::new(what)));
}

/// From now on this window draws nothing at all, whatever is in it: it can be seen through until `lets_be_seen`. Desktops let a
/// new window grow or fade in, and that is over before anybody sees anything of it.
pub fn hold_back(window: u64) {
    *lock(&HELD) = Some(window);
}

/// With the next frame.
pub fn lets_be_seen(window: u64) {
    lock(&HELD).take_if(|held| *held == window);
}

pub(crate) fn is_held(window: u64) -> bool {
    *lock(&HELD) == Some(window)
}

fn lock<T>(of: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    of.lock().unwrap_or_else(|e| e.into_inner())
}

pub(crate) fn wanted(window: u64) -> Vec<SyncSender<Picture>> {
    let mut asked = lock(&ASKED);
    let (mine, others) = std::mem::take(&mut *asked).into_iter().partition(|(of, _)| *of == window);
    *asked = others;
    let mine: Vec<(u64, SyncSender<Picture>)> = mine;
    mine.into_iter().map(|(_, to)| to).collect()
}

pub(crate) fn goes_out(window: u64, device: &wgpu::Device) {
    let what = {
        let mut before = lock(&BEFORE);
        if before.as_ref().is_some_and(|(of, _)| *of == window) { before.take() } else { None }
    };
    if let Some((_, what)) = what {
        // The frame is ready first: after this there is nothing left to wait for.
        if let Err(error) = device.poll(wgpu::PollType::Wait { submission_index: None, timeout: Some(LONGEST) }) {
            log::warn!("The frame is late: {error:#}");
        }
        what();
    }
}

/// What `texture` holds, once the video card has drawn it.
pub(crate) fn read(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture) -> anyhow::Result<Picture> {
    let (w, h) = (texture.width(), texture.height());
    let row = w * 4;
    let wide = row.next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("shown"),
        size: u64::from(wide) * u64::from(h),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("shown") });
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { texture, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::TexelCopyBufferInfo {
            buffer: &buffer,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(wide), rows_per_image: Some(h) },
        },
        wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
    );
    let submission = queue.submit(std::iter::once(encoder.finish())).context("the copy did not start")?;
    let (to, done) = sync_channel(1);
    let done_in = Arc::new(to);
    buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| {
        let _ = done_in.send(r);
    });
    device
        .poll(wgpu::PollType::Wait { submission_index: Some(submission), timeout: Some(LONGEST) })
        .context("waiting for the copy")?;
    done.recv_timeout(LONGEST).context("the copy did not come")?.context("the copy cannot be read")?;
    let mapped = buffer.slice(..).get_mapped_range()?;
    let mut px = Vec::with_capacity(row as usize * h as usize);
    for line in mapped.chunks_exact(wide as usize).take(h as usize) {
        px.extend_from_slice(&line[..row as usize]);
    }
    drop(mapped);
    buffer.unmap();
    if matches!(texture.format(), wgpu::TextureFormat::Rgba8Unorm | wgpu::TextureFormat::Rgba8UnormSrgb) {
        px.chunks_exact_mut(4).for_each(|p| p.swap(0, 2));
    }
    Ok(Picture { px, w, h })
}
