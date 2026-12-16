use std::rc::Rc;

use gtk::glib;
use ksni::blocking::Handle;

use crate::linux::{
    FlashSetting, LiveMeters, LoadJumps, MeterReadings, MeterViews, SwarxTray, TrayBadge, TrayMeter,
};

pub struct MeterRefreshLoop;

impl MeterRefreshLoop {
    const INTERVAL_SECONDS: u32 = 1;

    pub fn spawn(
        views: MeterViews,
        trays: Option<Rc<Vec<Handle<SwarxTray>>>>,
        flash: FlashSetting,
    ) {
        glib::spawn_future_local(Self::run(LiveMeters::start(), views, trays, flash));
    }

    async fn run(
        mut meters: LiveMeters,
        views: MeterViews,
        trays: Option<Rc<Vec<Handle<SwarxTray>>>>,
        flash: FlashSetting,
    ) {
        let mut jumps = LoadJumps::new();
        loop {
            glib::timeout_future_seconds(Self::INTERVAL_SECONDS).await;
            let readings = meters.read();
            views.update(&readings);
            let attention = jumps.next(&readings) && flash.is_enabled();
            Self::show_in_trays(trays.as_deref(), &readings, attention);
        }
    }

    fn show_in_trays(
        trays: Option<&Vec<Handle<SwarxTray>>>,
        readings: &MeterReadings,
        attention: bool,
    ) {
        for (handle, meter) in trays.into_iter().flatten().zip(TrayMeter::ALL) {
            Self::show_in_tray(handle, meter, readings, attention);
        }
    }

    fn show_in_tray(
        handle: &Handle<SwarxTray>,
        meter: TrayMeter,
        readings: &MeterReadings,
        attention: bool,
    ) {
        let rows = meter.rows(readings);
        let badge = TrayBadge::render(&rows);
        let text = rows.text();
        handle.update(move |tray| {
            tray.set_badge(badge);
            tray.set_status_text(text);
            tray.set_attention(attention);
        });
    }
}
