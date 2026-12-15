use std::rc::Rc;
use std::time::Duration;

use gtk::glib;
use ksni::blocking::Handle;
use stats_core::{CpuMeter, MemorySummary, NetworkMeter};
use stats_probe::{MemoryReader, ProbeError};

use crate::linux::{MeterViews, ReadingState, StatsTray};

pub struct MeterRefreshLoop;

impl MeterRefreshLoop {
    const INTERVAL: Duration = Duration::from_secs(1);

    pub fn spawn(views: MeterViews, tray: Option<Rc<Handle<StatsTray>>>) {
        glib::spawn_future_local(Self::run(
            CpuMeter::start(),
            NetworkMeter::start(),
            views,
            tray,
        ));
    }

    async fn run(
        mut cpu_meter: CpuMeter,
        mut network_meter: NetworkMeter,
        views: MeterViews,
        tray: Option<Rc<Handle<StatsTray>>>,
    ) {
        loop {
            glib::timeout_future(Self::INTERVAL).await;
            let cpu = ReadingState::from_result(cpu_meter.read());
            let memory = ReadingState::from_result(Self::read_memory());
            let network = ReadingState::from_result(network_meter.read());
            views.cpu().update(&cpu);
            views.memory().update(&memory);
            views.network().update(&network);
            Self::show_in_tray(
                tray.as_deref(),
                StatsTray::status_text(&cpu, &memory, &network),
            );
        }
    }

    fn read_memory() -> Result<MemorySummary, ProbeError> {
        let info = MemoryReader.read()?;
        Ok(MemorySummary::from_info(&info))
    }

    fn show_in_tray(tray: Option<&Handle<StatsTray>>, text: String) {
        if let Some(handle) = tray {
            handle.update(move |tray| tray.set_status_text(text));
        }
    }
}
