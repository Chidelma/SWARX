use std::rc::Rc;

use async_channel::{Receiver, Sender};
use gtk::glib;
use gtk::prelude::*;
use ksni::blocking::{Handle, TrayMethods};

use crate::linux::{
    CardStyle, FlashSetting, MeterRefreshLoop, MeterViews, OverviewState, OverviewWindow,
    SwarxTray, TrayEvent, TrayEventLoop, TrayMeter,
};

pub struct SwarxApplication;

impl SwarxApplication {
    const APPLICATION_ID: &'static str = "com.chidelma.Swarx";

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
        gtk::Window::set_default_icon_name(Self::APPLICATION_ID);
        let meters = MeterViews::new();
        let flash = FlashSetting::for_user();
        let window = OverviewWindow::new(application, &OverviewState::read(), &meters, &flash);
        let (sender, receiver) = async_channel::unbounded();
        let tray = Self::spawn_trays(&sender).map(Rc::new);
        MeterRefreshLoop::spawn(meters, tray.as_ref().ok().cloned(), flash);
        Self::connect_tray(window, receiver, tray);
    }

    fn connect_tray(
        window: OverviewWindow,
        receiver: Receiver<TrayEvent>,
        tray: Result<Rc<Vec<Handle<SwarxTray>>>, ksni::Error>,
    ) {
        match tray {
            Ok(handle) => TrayEventLoop::spawn(window, receiver, handle),
            Err(error) => window.show_without_tray(&error.to_string()),
        }
    }

    fn spawn_trays(sender: &Sender<TrayEvent>) -> Result<Vec<Handle<SwarxTray>>, ksni::Error> {
        TrayMeter::ALL
            .iter()
            .map(|meter| SwarxTray::new(sender.clone(), *meter).spawn())
            .collect()
    }

    fn present_windows(application: &gtk::Application) {
        application
            .windows()
            .iter()
            .for_each(|window| window.present());
    }
}
