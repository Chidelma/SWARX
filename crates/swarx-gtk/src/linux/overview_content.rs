use gtk::prelude::*;
use gtk::{
    Align, Button, Grid, Label, Orientation, PolicyType, ScrolledWindow, Separator, Switch, Widget,
};
use swarx_core::{TextKey, UiText};

use crate::linux::{
    AutostartEntry, FailureView, FlashSetting, HostDetailsView, MeterViews, OverviewState,
};

pub struct OverviewContent;

impl OverviewContent {
    const SPACING: i32 = 12;
    const MARGIN: i32 = 18;
    const QUIT_LABEL: TextKey = TextKey::AppQuit;
    const LAUNCH_LABEL: TextKey = TextKey::SettingsLaunchAtLogin;
    const FLASH_LABEL: TextKey = TextKey::SettingsFlashTray;
    const MAX_METERS_HEIGHT: i32 = 640;
    const COLUMNS: i32 = 2;

    #[must_use]
    pub fn build(
        state: &OverviewState,
        meters: &MeterViews,
        application: &gtk::Application,
        flash: &FlashSetting,
    ) -> gtk::Box {
        let content = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(Self::SPACING)
            .margin_top(Self::MARGIN)
            .margin_bottom(Self::MARGIN)
            .margin_start(Self::MARGIN)
            .margin_end(Self::MARGIN)
            .build();
        content.append(&Self::state_view(state));
        content.append(&Separator::new(Orientation::Horizontal));
        content.append(&Self::scrolling_meters(meters));
        content.append(&Self::launch_row(AutostartEntry::for_user()));
        content.append(&Self::flash_row(flash.clone()));
        content.append(&Self::quit_button(application));
        content
    }

    fn scrolling_meters(meters: &MeterViews) -> ScrolledWindow {
        let list = gtk::Box::new(Orientation::Vertical, Self::SPACING);
        Self::append_meters(&list, meters);
        ScrolledWindow::builder()
            .child(&list)
            .hscrollbar_policy(PolicyType::Never)
            .propagate_natural_height(true)
            .max_content_height(Self::MAX_METERS_HEIGHT)
            .vexpand(true)
            .build()
    }

    fn append_meters(content: &gtk::Box, meters: &MeterViews) {
        content.append(&Self::meter_grid(meters));
        content.append(meters.devices().widget());
    }

    fn meter_grid(meters: &MeterViews) -> Grid {
        let grid = Grid::builder()
            .row_spacing(Self::SPACING)
            .column_spacing(Self::SPACING)
            .column_homogeneous(true)
            .build();
        for (index, meter) in (0..).zip(meters.all()) {
            grid.attach(
                meter.widget(),
                index % Self::COLUMNS,
                index / Self::COLUMNS,
                1,
                1,
            );
        }
        grid
    }

    fn state_view(state: &OverviewState) -> Widget {
        match state {
            OverviewState::Loaded(summary) => HostDetailsView::build(summary).upcast(),
            OverviewState::Failed(message) => FailureView::build(message).upcast(),
        }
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

    fn quit_button(application: &gtk::Application) -> Button {
        let button = Button::builder()
            .label(UiText::get(Self::QUIT_LABEL))
            .halign(Align::End)
            .build();
        let application = application.clone();
        button.connect_clicked(move |_| application.quit());
        button
    }
}
