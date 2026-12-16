use std::rc::Rc;

use async_channel::Receiver;
use gtk::glib;
use gtk::prelude::*;
use ksni::blocking::{Handle, TrayMethods};

use crate::linux::{
    CardStyle, FlashSetting, MeterRefreshLoop, MeterViews, OverviewState, OverviewWindow,
    StatsTray, TrayEvent, TrayEventLoop,
};

pub struct StatsApplication;

impl StatsApplication {
    const APPLICATION_ID: &'static str = "com.chidelma.Stats";

    #[must_use]
    pub fn run() -> glib::ExitCode {
        let application = gtk::Application::builder()
            .application_id(Self::APPLICATION_ID)
            .build();
        application.connect_startup(Self::start);
        application.connect_activate(Self::present_windows);
        application.run()
    }

    fn start(application: &gtk::Application) {
        CardStyle::install();
        let meters = MeterViews::new();
        let flash = FlashSetting::for_user();
        let window = OverviewWindow::new(application, &OverviewState::read(), &meters, &flash);
        let (sender, receiver) = async_channel::unbounded();
        let tray = StatsTray::new(sender).spawn().map(Rc::new);
        MeterRefreshLoop::spawn(meters, tray.as_ref().ok().cloned(), flash);
        Self::connect_tray(window, receiver, tray);
    }

    fn connect_tray(
        window: OverviewWindow,
        receiver: Receiver<TrayEvent>,
        tray: Result<Rc<Handle<StatsTray>>, ksni::Error>,
    ) {
        match tray {
            Ok(handle) => TrayEventLoop::spawn(window, receiver, handle),
            Err(error) => window.show_without_tray(&error.to_string()),
        }
    }

    fn present_windows(application: &gtk::Application) {
        application
            .windows()
            .iter()
            .for_each(|window| window.present());
    }
}
