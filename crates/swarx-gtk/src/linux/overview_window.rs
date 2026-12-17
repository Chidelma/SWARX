use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gtk::prelude::*;
use gtk::{ApplicationWindow, gio};

use crate::linux::{FlashSetting, MeterViews, OverviewContent, OverviewState, TrayEvent};

pub struct OverviewWindow {
    application: gtk::Application,
    window: ApplicationWindow,
    pinned: Rc<Cell<bool>>,
    hidden_at: Rc<Cell<Option<Instant>>>,
}

impl OverviewWindow {
    const TITLE: &'static str = "Swarx";
    const WIDTH: i32 = 640;
    const QUIT_SHORTCUT: &'static str = "<Control>q";
    const QUIT_ACTION: &'static str = "quit";
    const REOPEN_GUARD: Duration = Duration::from_millis(400);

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
            .decorated(false)
            .hide_on_close(true)
            .child(&OverviewContent::build(state, meters, application, flash))
            .build();
        Self::add_quit_shortcut(application);
        let overview = Self {
            application: application.clone(),
            window,
            pinned: Rc::new(Cell::new(false)),
            hidden_at: Rc::new(Cell::new(None)),
        };
        overview.hide_when_inactive();
        overview
    }

    fn hide_when_inactive(&self) {
        let pinned = Rc::clone(&self.pinned);
        let hidden_at = Rc::clone(&self.hidden_at);
        self.window.connect_is_active_notify(move |window| {
            Self::hide_if_left(window, pinned.get(), &hidden_at);
        });
    }

    fn hide_if_left(window: &ApplicationWindow, pinned: bool, hidden_at: &Cell<Option<Instant>>) {
        if pinned || window.is_active() || !window.is_visible() {
            return;
        }
        window.set_visible(false);
        hidden_at.set(Some(Instant::now()));
    }

    fn toggle(&self) {
        if self.window.is_visible() {
            self.window.set_visible(false);
            return;
        }
        self.show_unless_just_hidden();
    }

    fn show_unless_just_hidden(&self) {
        if self
            .hidden_at
            .get()
            .is_some_and(|moment| moment.elapsed() < Self::REOPEN_GUARD)
        {
            return;
        }
        self.window.present();
    }

    pub fn handle(&self, event: TrayEvent) {
        self.dispatch(event);
    }

    pub fn show_without_tray(&self, reason: &str) {
        eprintln!("Swarx could not add a tray icon, so it shows its window instead: {reason}");
        self.pinned.set(true);
        self.window.set_decorated(true);
        self.window.set_hide_on_close(false);
        self.window.present();
    }

    fn dispatch(&self, event: TrayEvent) {
        match event {
            TrayEvent::ToggleOverview => self.toggle(),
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
