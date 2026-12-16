use gtk::prelude::*;
use gtk::{Align, Label, Orientation, glib};
use stats_core::{HostSummary, TextKey, UiText};

pub struct HostDetailsView;

impl HostDetailsView {
    const SPACING: i32 = 2;
    const CORE_COUNT: TextKey = TextKey::HostCoreCount;
    const SEPARATOR: &'static str = " \u{00B7} ";
    const NAME_STYLE: &'static str = "dim-label";
    const CAPTION_STYLE: &'static str = "caption";

    #[must_use]
    pub fn build(summary: &HostSummary) -> gtk::Box {
        let view = gtk::Box::new(Orientation::Vertical, Self::SPACING);
        view.append(&Self::name_label(&Self::computer_name()));
        view.append(&Self::summary_label(&Self::summary_text(summary)));
        view
    }

    fn computer_name() -> String {
        glib::host_name().to_string()
    }

    fn summary_text(summary: &HostSummary) -> String {
        let cores = UiText::fill(
            Self::CORE_COUNT,
            &[("count", summary.processor_count_text())],
        );
        [summary.model(), cores.as_str(), summary.memory_text()].join(Self::SEPARATOR)
    }

    fn name_label(name: &str) -> Label {
        let label = Label::new(None);
        label.set_markup(&format!(
            "<big><b>{}</b></big>",
            glib::markup_escape_text(name)
        ));
        label.set_halign(Align::Start);
        label
    }

    fn summary_label(text: &str) -> Label {
        let label = Label::builder().label(text).halign(Align::Start).build();
        label.add_css_class(Self::NAME_STYLE);
        label.add_css_class(Self::CAPTION_STYLE);
        label
    }
}
