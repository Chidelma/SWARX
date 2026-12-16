use gtk::prelude::*;
use gtk::{
    Align, Button, Grid, Image, Label, Orientation, PolicyType, ScrolledWindow, Separator, Widget,
};
use swarx_core::{TextKey, UiText};

use crate::linux::{
    FailureView, FlashSetting, HostDetailsView, MeterViews, OverviewState, SettingsWindow,
};

pub struct OverviewContent;

impl OverviewContent {
    const SPACING: i32 = 12;
    const MARGIN: i32 = 18;
    const QUIT_LABEL: TextKey = TextKey::AppQuit;
    const SETTINGS_LABEL: TextKey = TextKey::SettingsTitle;
    const SETTINGS_ICON: &'static str = "emblem-system-symbolic";
    const BUTTON_SPACING: i32 = 8;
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
        content.append(&Self::footer(application, flash.clone()));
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

    fn footer(application: &gtk::Application, flash: FlashSetting) -> gtk::Box {
        let footer = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        footer.append(&Self::settings_button(SettingsWindow::build(
            application,
            flash,
        )));
        footer.append(&Self::quit_button(application));
        footer
    }

    fn settings_button(settings: gtk::Window) -> Button {
        let label = gtk::Box::new(Orientation::Horizontal, Self::BUTTON_SPACING);
        label.append(&Image::from_icon_name(Self::SETTINGS_ICON));
        label.append(&Label::new(Some(UiText::get(Self::SETTINGS_LABEL))));
        let button = Button::builder().child(&label).halign(Align::Start).build();
        button.connect_clicked(move |_| settings.present());
        button
    }

    fn quit_button(application: &gtk::Application) -> Button {
        let button = Button::builder()
            .label(UiText::get(Self::QUIT_LABEL))
            .halign(Align::End)
            .hexpand(true)
            .build();
        let application = application.clone();
        button.connect_clicked(move |_| application.quit());
        button
    }
}
