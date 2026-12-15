use std::rc::Rc;
use std::time::Duration;

use gtk::glib;
use ksni::blocking::Handle;

use crate::linux::{LiveMeters, MeterViews, StatsTray};

pub struct MeterRefreshLoop;

impl MeterRefreshLoop {
    const INTERVAL: Duration = Duration::from_secs(1);

    pub fn spawn(views: MeterViews, tray: Option<Rc<Handle<StatsTray>>>) {
        glib::spawn_future_local(Self::run(LiveMeters::start(), views, tray));
    }

    async fn run(mut meters: LiveMeters, views: MeterViews, tray: Option<Rc<Handle<StatsTray>>>) {
        loop {
            glib::timeout_future(Self::INTERVAL).await;
            let readings = meters.read();
            views.update(&readings);
            Self::show_in_tray(tray.as_deref(), readings.status_text());
        }
    }

    fn show_in_tray(tray: Option<&Handle<StatsTray>>, text: String) {
        if let Some(handle) = tray {
            handle.update(move |tray| tray.set_status_text(text));
        }
    }
}
