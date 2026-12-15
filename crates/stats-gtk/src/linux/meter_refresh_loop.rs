use std::rc::Rc;
use std::time::Duration;

use gtk::glib;
use ksni::blocking::Handle;

use crate::linux::{FlashSetting, LiveMeters, LoadJumps, MeterViews, StatsTray};

pub struct MeterRefreshLoop;

impl MeterRefreshLoop {
    const INTERVAL: Duration = Duration::from_secs(1);

    pub fn spawn(views: MeterViews, tray: Option<Rc<Handle<StatsTray>>>, flash: FlashSetting) {
        glib::spawn_future_local(Self::run(LiveMeters::start(), views, tray, flash));
    }

    async fn run(
        mut meters: LiveMeters,
        views: MeterViews,
        tray: Option<Rc<Handle<StatsTray>>>,
        flash: FlashSetting,
    ) {
        let mut jumps = LoadJumps::new();
        loop {
            glib::timeout_future(Self::INTERVAL).await;
            let readings = meters.read();
            views.update(&readings);
            let attention = jumps.next(&readings) && flash.is_enabled();
            Self::show_in_tray(tray.as_deref(), readings.status_text(), attention);
        }
    }

    fn show_in_tray(tray: Option<&Handle<StatsTray>>, text: String, attention: bool) {
        if let Some(handle) = tray {
            handle.update(move |tray| {
                tray.set_status_text(text);
                tray.set_attention(attention);
            });
        }
    }
}
