use gtk::prelude::*;
use gtk::{Align, Button, Orientation, Separator, Widget};

use crate::linux::{FailureView, HostDetailsView, MeterViews, OverviewState};

pub struct OverviewContent;

impl OverviewContent {
    const SPACING: i32 = 12;
    const MARGIN: i32 = 18;
    const QUIT_LABEL: &'static str = "Quit Stats";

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
