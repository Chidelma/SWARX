use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use gtk::glib;
use gtk::prelude::*;
use gtk::{Align, Button, Label, Orientation};
use swarx_core::{TextKey, UiText, UpdateOffer};

use crate::linux::{UpdateFlow, UpdateSetting};

#[derive(Clone)]
pub struct UpdatesSection {
    status: Label,
    check_button: Button,
    install_button: Button,
    offer: Rc<RefCell<Option<UpdateOffer>>>,
}

impl UpdatesSection {
    const SPACING: i32 = 8;
    const ONE_DAY_SECONDS: u32 = 24 * 60 * 60;
    const VERSION_NAME: &'static str = "version";
    const STATUS_STYLE: &'static str = "dim-label";
    const INSTALL_STYLE: &'static str = "suggested-action";
    const HEADING_STYLE: &'static str = "heading";
    const OPENER: &'static str = "xdg-open";

    #[must_use]
    pub fn build(setting: &UpdateSetting) -> (gtk::Box, Self) {
        let section = Self::new();
        let content = gtk::Box::new(Orientation::Vertical, Self::SPACING);
        content.append(&Self::heading());
        content.append(&section.status);
        content.append(&section.buttons());
        section.connect();
        section.start_daily(setting.clone());
        (content, section)
    }

    fn new() -> Self {
        let status = Label::builder()
            .halign(Align::Start)
            .wrap(true)
            .xalign(0.0)
            .visible(false)
            .build();
        status.add_css_class(Self::STATUS_STYLE);
        let install_button = Button::builder().visible(false).build();
        install_button.add_css_class(Self::INSTALL_STYLE);
        Self {
            status,
            check_button: Button::with_label(UiText::get(TextKey::SettingsCheckNow)),
            install_button,
            offer: Rc::new(RefCell::new(None)),
        }
    }

    fn heading() -> Label {
        let label = Label::builder()
            .label(UiText::get(TextKey::SettingsUpdates))
            .halign(Align::Start)
            .build();
        label.add_css_class(Self::HEADING_STYLE);
        label
    }

    fn buttons(&self) -> gtk::Box {
        let row = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        row.append(&self.check_button);
        row.append(&self.install_button);
        row
    }

    fn connect(&self) {
        let section = self.clone();
        self.check_button
            .connect_clicked(move |_| section.check_now());
        let section = self.clone();
        self.install_button.connect_clicked(move |_| {
            glib::spawn_future_local(section.clone().install());
        });
    }

    pub fn check_now(&self) {
        glib::spawn_future_local(self.clone().check());
    }

    fn start_daily(&self, setting: UpdateSetting) {
        glib::spawn_future_local(self.clone().check_every_day(setting));
    }

    async fn check_every_day(self, setting: UpdateSetting) {
        loop {
            self.check_when(setting.is_enabled()).await;
            glib::timeout_future_seconds(Self::ONE_DAY_SECONDS).await;
        }
    }

    async fn check_when(&self, enabled: bool) {
        if enabled {
            self.clone().check().await;
        }
    }

    async fn check(self) {
        self.show_busy(TextKey::UpdateChecking);
        let current = UpdateFlow::current_version();
        let result = gtk::gio::spawn_blocking(move || UpdateFlow::check(current)).await;
        self.show_offer(Self::flatten(result));
    }

    async fn install(self) {
        let Some(offer) = self.offer.borrow().clone() else {
            return;
        };
        self.show_busy(TextKey::UpdateDownloading);
        let result =
            gtk::gio::spawn_blocking(move || UpdateFlow::download(&offer, &UpdateFlow::folder()))
                .await;
        self.show_opened(Self::flatten(result).and_then(Self::open));
    }

    fn flatten<T>(
        result: Result<Result<T, String>, Box<dyn std::any::Any + Send>>,
    ) -> Result<T, String> {
        result.unwrap_or_else(|_| Err(UiText::get(TextKey::ReadingUnavailable).to_owned()))
    }

    fn open(package: PathBuf) -> Result<(), String> {
        std::process::Command::new(Self::OPENER)
            .arg(&package)
            .spawn()
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    fn show_busy(&self, key: TextKey) {
        self.show_status(UiText::get(key));
        self.check_button.set_sensitive(false);
        self.install_button.set_visible(false);
    }

    fn show_offer(&self, result: Result<UpdateOffer, String>) {
        self.check_button.set_sensitive(true);
        match result {
            Ok(offer) => self.show_found(offer),
            Err(message) => self.show_status(&message),
        }
    }

    fn show_found(&self, offer: UpdateOffer) {
        let version = [(Self::VERSION_NAME, offer.latest_text())];
        let newer = offer.is_newer();
        self.show_status(&UiText::fill(Self::found_key(newer), &version));
        self.install_button
            .set_label(&UiText::fill(TextKey::UpdateTo, &version));
        self.install_button.set_visible(newer);
        self.offer
            .replace(Some(offer).filter(UpdateOffer::is_newer));
    }

    const fn found_key(newer: bool) -> TextKey {
        if newer {
            return TextKey::UpdateAvailable;
        }
        TextKey::UpdateCurrent
    }

    fn show_opened(&self, result: Result<(), String>) {
        self.check_button.set_sensitive(true);
        match result {
            Ok(()) => self.show_status(UiText::get(TextKey::UpdateInstallerOpened)),
            Err(message) => self.show_status(&message),
        }
    }

    fn show_status(&self, text: &str) {
        self.status.set_label(text);
        self.status.set_visible(!text.is_empty());
    }
}
