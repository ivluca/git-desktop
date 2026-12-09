pub mod dialogs;
pub mod diff_view;
pub mod lists;
pub mod selftest;
pub mod style;
pub mod window;

use libadwaita as adw;
use libadwaita::prelude::*;
use std::future::Future;

/// Runs `fut` on the Tokio runtime and delivers the result on the GTK main thread.
pub fn spawn_ui<T, F, C>(fut: F, on_done: C)
where
    T: Send + 'static,
    F: Future<Output = T> + Send + 'static,
    C: FnOnce(T) + 'static,
{
    let (tx, rx) = tokio::sync::oneshot::channel::<T>();
    tokio::spawn(async move {
        let _ = tx.send(fut.await);
    });
    gtk4::glib::MainContext::default().spawn_local(async move {
        if let Ok(val) = rx.await {
            on_done(val);
        }
    });
}

pub fn run_app() {
    let mut b = adw::Application::builder().application_id("io.github.shiftkey.DesktopLite");
    if std::env::var("GHD_PROBE").is_ok() || std::env::var("GHD_TEST_REPO").is_ok() {
        b = b.flags(gtk4::gio::ApplicationFlags::NON_UNIQUE);
    }
    let app = b.build();
    app.connect_activate(|app| {
        if let Some(w) = app.active_window() {
            w.present();
            return;
        }
        window::build_ui(app);
    });
    app.run();
}
