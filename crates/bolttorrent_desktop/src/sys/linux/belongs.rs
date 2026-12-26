//! A window of one program that belongs to a window of another, on Wayland (`xdg-foreign`): programs that show a dialog for
//! others use it, the one that asks for files first of all. GPUI's own connection is used, with a queue of ours beside its own.

use gpui_kit::Window;
use wayland_client::{
    Connection, Dispatch, EventQueue, Proxy as _, QueueHandle,
    backend::{Backend, ObjectId},
    globals::{GlobalListContents, registry_queue_init},
    protocol::{wl_registry, wl_surface::WlSurface},
};
use wayland_protocols::xdg::foreign::zv2::client::{
    zxdg_exported_v2::{self, ZxdgExportedV2},
    zxdg_exporter_v2::{self, ZxdgExporterV2},
    zxdg_imported_v2::{self, ZxdgImportedV2},
    zxdg_importer_v2::{self, ZxdgImporterV2},
};

#[derive(Default)]
struct Told {
    name: Option<String>,
}

macro_rules! silent {
    ($($proxy:ty, $event:ty, $data:ty);* $(;)?) => {$(
        impl Dispatch<$proxy, $data> for Told {
            fn event(_: &mut Self, _: &$proxy, _: $event, _: &$data, _: &Connection, _: &QueueHandle<Self>) {}
        }
    )*};
}
silent! {
    wl_registry::WlRegistry, wl_registry::Event, GlobalListContents;
    ZxdgExporterV2, zxdg_exporter_v2::Event, ();
    ZxdgImporterV2, zxdg_importer_v2::Event, ();
    ZxdgImportedV2, zxdg_imported_v2::Event, ();
}

impl Dispatch<ZxdgExportedV2, ()> for Told {
    fn event(told: &mut Self, _: &ZxdgExportedV2, e: zxdg_exported_v2::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {
        if let zxdg_exported_v2::Event::Handle { handle } = e {
            told.name = Some(handle);
        }
    }
}

/// The connection this program has to it.
pub struct Desktop {
    conn: Connection,
    queue: EventQueue<Told>,
    told: Told,
}

impl Desktop {
    pub fn of(window: &Window) -> Option<Self> {
        Self::new(window).map(|(desktop, ..)| desktop)
    }

    /// None on X11.
    fn new(window: &Window) -> Option<(Desktop, wayland_client::globals::GlobalList, WlSurface)> {
        let (display, surface) = super::wayland(window)?;
        // SAFETY: both belong to a window that is open now, and GPUI keeps its connection for as long as the program runs.
        let (conn, surface) = unsafe {
            let conn = Connection::from_backend(Backend::from_foreign_display(display.cast()));
            (conn, ObjectId::from_ptr(WlSurface::interface(), surface.cast()).ok()?)
        };
        let surface = WlSurface::from_id(&conn, surface).ok()?;
        let (globals, queue) = registry_queue_init::<Told>(&conn).ok()?;
        Some((Desktop { conn, queue, told: Told::default() }, globals, surface))
    }

    /// Until the desktop has done all that was asked of it.
    pub fn done(&mut self) {
        let _ = self.queue.roundtrip(&mut self.told);
    }
}

/// The window has a name others can belong to, until this is dropped.
pub struct Named {
    line: Desktop,
    it: ZxdgExportedV2,
}

impl Drop for Named {
    fn drop(&mut self) {
        self.it.destroy();
        self.line.done();
    }
}

pub fn name(window: &Window) -> Option<(Named, String)> {
    let (line, globals, surface) = Desktop::new(window)?;
    let exporter: ZxdgExporterV2 = globals.bind(&line.queue.handle(), 1..=1, ()).ok()?;
    let it = exporter.export_toplevel(&surface, &line.queue.handle(), ());
    exporter.destroy();
    let mut named = Named { line, it };
    named.line.done();
    let name = named.line.told.name.take()?;
    Some((named, name))
}

/// The window belongs to another one, until this is dropped.
pub struct Belongs {
    line: Desktop,
    it: ZxdgImportedV2,
}

impl Drop for Belongs {
    fn drop(&mut self) {
        self.it.destroy();
        self.line.done();
    }
}

pub fn to(window: &Window, name: &str) -> Option<Belongs> {
    let (line, globals, surface) = Desktop::new(window)?;
    let importer: ZxdgImporterV2 = globals.bind(&line.queue.handle(), 1..=1, ()).ok()?;
    let it = importer.import_toplevel(name.to_owned(), &line.queue.handle(), ());
    it.set_parent_of(&surface);
    importer.destroy();
    line.conn.flush().ok()?;
    Some(Belongs { line, it })
}
