use std::rc::Rc;

use gtk::glib;
use ksni::blocking::Handle;

use crate::linux::{FlashSetting, LiveMeters, LoadJumps, MeterViews, SwarxTray};

pub struct MeterRefreshLoop;

impl MeterRefreshLoop {
    const INTERVAL_SECONDS: u32 = 1;

    pub fn spawn(views: MeterViews, tray: Option<Rc<Handle<SwarxTray>>>, flash: FlashSetting) {
        glib::spawn_future_local(Self::run(LiveMeters::start(), views, tray, flash));
    }

    async fn run(
        mut meters: LiveMeters,
        views: MeterViews,
        tray: Option<Rc<Handle<SwarxTray>>>,
        flash: FlashSetting,
    ) {
        let mut jumps = LoadJumps::new();
        loop {
            glib::timeout_future_seconds(Self::INTERVAL_SECONDS).await;
            let readings = meters.read();
            views.update(&readings);
            let attention = jumps.next(&readings) && flash.is_enabled();
            Self::show_in_tray(tray.as_deref(), readings.status_text(), attention);
        }
    }

    fn show_in_tray(tray: Option<&Handle<SwarxTray>>, text: String, attention: bool) {
        if let Some(handle) = tray {
            handle.update(move |tray| {
                tray.set_status_text(text);
                tray.set_attention(attention);
            });
        }
    }
}
