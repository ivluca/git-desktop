//! Developer-only helpers (enabled through environment variables):
//! - `GHD_PROBE=1`      measures main-loop stalls while a scripted scenario runs
//! - `GHD_SCREENSHOT=…` renders the window to a PNG file, so UI can be reviewed headlessly
use gtk4::{glib, prelude::*};
use std::{cell::Cell, rc::Rc, time::{Duration, Instant}};

#[derive(Clone)]
pub struct Probe {
    last: Rc<Cell<Instant>>,
    max_gap_ms: Rc<Cell<u128>>,
    stalls: Rc<Cell<u32>>,
    ticks: Rc<Cell<u32>>,
}

impl Probe {
    pub fn start() -> Self {
        let p = Probe {
            last: Rc::new(Cell::new(Instant::now())),
            max_gap_ms: Rc::new(Cell::new(0)),
            stalls: Rc::new(Cell::new(0)),
            ticks: Rc::new(Cell::new(0)),
        };
        let q = p.clone();
        glib::timeout_add_local(Duration::from_millis(10), move || {
            let now = Instant::now();
            let gap = now.duration_since(q.last.get()).as_millis();
            q.last.set(now);
            q.ticks.set(q.ticks.get() + 1);
            if gap > q.max_gap_ms.get() {
                q.max_gap_ms.set(gap);
            }
            if gap > 100 {
                q.stalls.set(q.stalls.get() + 1);
            }
            glib::ControlFlow::Continue
        });
        p
    }

    pub fn report(&self, label: &str) {
        println!(
            "PROBE {label}: max_stall={}ms stalls_over_100ms={} ticks={}",
            self.max_gap_ms.get(),
            self.stalls.get(),
            self.ticks.get()
        );
        self.max_gap_ms.set(0);
        self.stalls.set(0);
    }
}

pub fn screenshot(widget: &impl IsA<gtk4::Widget>, path: &str) {
    let paintable = gtk4::WidgetPaintable::new(Some(widget));
    let (w, h) = (widget.width(), widget.height());
    let snap = gtk4::Snapshot::new();
    paintable.snapshot(&snap, w as f64, h as f64);
    let Some(node) = snap.to_node() else {
        println!("SCREENSHOT failed: empty render node");
        return;
    };
    let Some(renderer) = widget.native().and_then(|n| n.renderer()) else {
        println!("SCREENSHOT failed: no renderer");
        return;
    };
    let tex = renderer.render_texture(&node, None);
    match tex.save_to_png(path) {
        Ok(()) => println!("SCREENSHOT saved {path} ({w}x{h})"),
        Err(e) => println!("SCREENSHOT failed: {e}"),
    }
}
