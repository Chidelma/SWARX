use std::rc::Rc;
use std::time::Duration;

use gtk::glib;
use ksni::blocking::Handle;

use crate::linux::{CpuMeter, CpuView, StatsTray};

pub struct CpuRefreshLoop;

impl CpuRefreshLoop {
    const INTERVAL: Duration = Duration::from_secs(1);

    pub fn spawn(meter: CpuMeter, view: CpuView, tray: Option<Rc<Handle<StatsTray>>>) {
        glib::spawn_future_local(Self::run(meter, view, tray));
    }

    async fn run(mut meter: CpuMeter, view: CpuView, tray: Option<Rc<Handle<StatsTray>>>) {
        loop {
            glib::timeout_future(Self::INTERVAL).await;
            let state = meter.read();
            view.update(&state);
            Self::show_in_tray(tray.as_deref(), state.tray_text());
        }
    }

    fn show_in_tray(tray: Option<&Handle<StatsTray>>, text: String) {
        if let Some(handle) = tray {
            handle.update(move |tray| tray.set_cpu_text(text));
        }
    }
}
