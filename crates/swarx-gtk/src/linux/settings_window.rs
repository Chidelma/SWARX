use gtk::prelude::*;
use gtk::{Align, Label, Orientation, Switch, Window};
use swarx_core::{TextKey, UiText};

use crate::linux::{AutostartEntry, FlashSetting, UpdateSetting, UpdatesSection};

pub struct SettingsWindow;

impl SettingsWindow {
    const SPACING: i32 = 12;
    const MARGIN: i32 = 24;
    const WIDTH: i32 = 380;
    const APP_NAME: &'static str = "Swarx";
    const TITLE: TextKey = TextKey::SettingsTitle;
    const LAUNCH_LABEL: TextKey = TextKey::SettingsLaunchAtLogin;
    const FLASH_LABEL: TextKey = TextKey::SettingsFlashTray;
    const DAILY_LABEL: TextKey = TextKey::SettingsCheckDaily;
    const HEADING_STYLE: &'static str = "title-3";

    #[must_use]
    pub fn build(flash: FlashSetting) -> Window {
        let window = Window::builder()
            .title(Self::APP_NAME)
            .default_width(Self::WIDTH)
            .resizable(false)
            .hide_on_close(true)
            .build();
        window.set_child(Some(&Self::content(flash)));
        window
    }

    fn content(flash: FlashSetting) -> gtk::Box {
        let content = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(Self::SPACING)
            .margin_top(Self::MARGIN)
            .margin_bottom(Self::MARGIN)
            .margin_start(Self::MARGIN)
            .margin_end(Self::MARGIN)
            .build();
        content.append(&Self::heading());
        content.append(&Self::launch_row(AutostartEntry::for_user()));
        content.append(&Self::flash_row(flash));
        content.append(&Self::updates(&UpdateSetting::for_user()));
        content
    }

    fn heading() -> Label {
        let label = Label::builder()
            .label(UiText::get(Self::TITLE))
            .halign(Align::Start)
            .build();
        label.add_css_class(Self::HEADING_STYLE);
        label
    }

    fn launch_row(entry: AutostartEntry) -> gtk::Box {
        let (row, switch) = Self::switch_row(UiText::get(Self::LAUNCH_LABEL), entry.is_enabled());
        switch.connect_active_notify(move |switch| Self::apply_launch(&entry, switch));
        row
    }

    fn flash_row(flash: FlashSetting) -> gtk::Box {
        let (row, switch) = Self::switch_row(UiText::get(Self::FLASH_LABEL), flash.is_enabled());
        switch.connect_active_notify(move |switch| flash.set_enabled(switch.is_active()));
        row
    }

    fn updates(setting: &UpdateSetting) -> gtk::Box {
        let (content, section) = UpdatesSection::build(setting);
        let (row, switch) = Self::switch_row(UiText::get(Self::DAILY_LABEL), setting.is_enabled());
        let setting = setting.clone();
        switch.connect_active_notify(move |switch| Self::apply_daily(&setting, &section, switch));
        content.insert_child_after(&row, content.first_child().as_ref());
        content
    }

    fn apply_daily(setting: &UpdateSetting, section: &UpdatesSection, switch: &Switch) {
        setting.set_enabled(switch.is_active());
        if switch.is_active() {
            section.check_now();
        }
    }

    fn switch_row(text: &str, active: bool) -> (gtk::Box, Switch) {
        let row = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        let label = Label::builder()
            .label(text)
            .halign(Align::Start)
            .hexpand(true)
            .build();
        let switch = Switch::builder()
            .active(active)
            .valign(Align::Center)
            .build();
        label.set_mnemonic_widget(Some(&switch));
        row.append(&label);
        row.append(&switch);
        (row, switch)
    }

    fn apply_launch(entry: &AutostartEntry, switch: &Switch) {
        if let Err(error) = entry.set_enabled(switch.is_active()) {
            eprintln!("Swarx could not change launch at login: {error}");
            switch.set_active(entry.is_enabled());
        }
    }
}
