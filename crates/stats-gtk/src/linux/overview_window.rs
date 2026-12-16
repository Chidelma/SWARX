use gtk::prelude::*;
use gtk::{ApplicationWindow, gio};

use crate::linux::{FlashSetting, MeterViews, OverviewContent, OverviewState, TrayEvent};

pub struct OverviewWindow {
    application: gtk::Application,
    window: ApplicationWindow,
}

impl OverviewWindow {
    const TITLE: &'static str = "Stats";
    const WIDTH: i32 = 640;
    const QUIT_SHORTCUT: &'static str = "<Control>q";
    const QUIT_ACTION: &'static str = "quit";

    #[must_use]
    pub fn new(
        application: &gtk::Application,
        state: &OverviewState,
        meters: &MeterViews,
        flash: &FlashSetting,
    ) -> Self {
        let window = ApplicationWindow::builder()
            .application(application)
            .title(Self::TITLE)
            .default_width(Self::WIDTH)
            .resizable(false)
            .hide_on_close(true)
            .child(&OverviewContent::build(state, meters, application, flash))
            .build();
        Self::add_quit_shortcut(application);
        Self {
            application: application.clone(),
            window,
        }
    }

    pub fn handle(&self, event: TrayEvent) {
        self.dispatch(event);
    }

    pub fn show_without_tray(&self, reason: &str) {
        eprintln!("Stats could not add a tray icon, so it shows its window instead: {reason}");
        self.window.set_hide_on_close(false);
        self.window.present();
    }

    fn dispatch(&self, event: TrayEvent) {
        match event {
            TrayEvent::ToggleOverview => self.window.set_visible(!self.window.is_visible()),
            TrayEvent::Quit => self.application.quit(),
        }
    }

    fn add_quit_shortcut(application: &gtk::Application) {
        let action = gio::SimpleAction::new(Self::QUIT_ACTION, None);
        let target = application.clone();
        action.connect_activate(move |_, _| target.quit());
        application.add_action(&action);
        application.set_accels_for_action(
            &format!("app.{}", Self::QUIT_ACTION),
            &[Self::QUIT_SHORTCUT],
        );
    }
}
