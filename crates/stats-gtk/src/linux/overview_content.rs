use gtk::prelude::*;
use gtk::{Align, Button, Label, Orientation, Separator, Switch, Widget};

use crate::linux::{AutostartEntry, FailureView, HostDetailsView, MeterViews, OverviewState};

pub struct OverviewContent;

impl OverviewContent {
    const SPACING: i32 = 12;
    const MARGIN: i32 = 18;
    const QUIT_LABEL: &'static str = "Quit Stats";
    const LAUNCH_LABEL: &'static str = "Launch at login";

    #[must_use]
    pub fn build(
        state: &OverviewState,
        meters: &MeterViews,
        application: &gtk::Application,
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
        Self::append_meters(&content, meters);
        content.append(&Self::launch_row(AutostartEntry::for_user()));
        content.append(&Self::quit_button(application));
        content
    }

    fn append_meters(content: &gtk::Box, meters: &MeterViews) {
        for meter in meters.all() {
            content.append(meter.widget());
            content.append(&Separator::new(Orientation::Horizontal));
        }
        content.append(meters.devices().widget());
        content.append(&Separator::new(Orientation::Horizontal));
    }

    fn state_view(state: &OverviewState) -> Widget {
        match state {
            OverviewState::Loaded(summary) => HostDetailsView::build(summary).upcast(),
            OverviewState::Failed(message) => FailureView::build(message).upcast(),
        }
    }

    fn launch_row(entry: AutostartEntry) -> gtk::Box {
        let row = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        let label = Label::builder()
            .label(Self::LAUNCH_LABEL)
            .halign(Align::Start)
            .hexpand(true)
            .build();
        let switch = Switch::builder()
            .active(entry.is_enabled())
            .valign(Align::Center)
            .build();
        switch.update_property(&[gtk::accessible::Property::Label(Self::LAUNCH_LABEL)]);
        switch.connect_active_notify(move |switch| Self::apply_launch(&entry, switch));
        row.append(&label);
        row.append(&switch);
        row
    }

    fn apply_launch(entry: &AutostartEntry, switch: &Switch) {
        if let Err(error) = entry.set_enabled(switch.is_active()) {
            eprintln!("Stats could not change launch at login: {error}");
            switch.set_active(entry.is_enabled());
        }
    }

    fn quit_button(application: &gtk::Application) -> Button {
        let button = Button::builder()
            .label(Self::QUIT_LABEL)
            .halign(Align::End)
            .build();
        let application = application.clone();
        button.connect_clicked(move |_| application.quit());
        button
    }
}
