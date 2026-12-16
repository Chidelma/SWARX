use gtk::prelude::*;
use gtk::{Align, Grid, Label, Orientation, glib};
use stats_core::{HostSummary, TextKey, UiText};

pub struct HostDetailsView;

impl HostDetailsView {
    const SPACING: i32 = 8;
    const COLUMN_SPACING: i32 = 24;
    const PROCESSOR_LABEL: TextKey = TextKey::HostProcessorCores;
    const MEMORY_LABEL: TextKey = TextKey::MeterMemory;
    const NAME_STYLE: &'static str = "dim-label";

    #[must_use]
    pub fn build(summary: &HostSummary) -> gtk::Box {
        let view = gtk::Box::new(Orientation::Vertical, Self::SPACING);
        view.append(&Self::model_label(summary.model()));
        view.append(&Self::details_grid(summary));
        view
    }

    fn model_label(model: &str) -> Label {
        let label = Label::new(None);
        label.set_markup(&format!(
            "<big><b>{}</b></big>",
            glib::markup_escape_text(model)
        ));
        label.set_halign(Align::Start);
        label
    }

    fn details_grid(summary: &HostSummary) -> Grid {
        let grid = Grid::builder()
            .row_spacing(Self::SPACING)
            .column_spacing(Self::COLUMN_SPACING)
            .build();
        Self::add_row(
            &grid,
            0,
            UiText::get(Self::PROCESSOR_LABEL),
            summary.processor_count_text(),
        );
        Self::add_row(
            &grid,
            1,
            UiText::get(Self::MEMORY_LABEL),
            summary.memory_text(),
        );
        grid
    }

    fn add_row(grid: &Grid, row: i32, name: &str, value: &str) {
        let name_label = Label::builder().label(name).halign(Align::Start).build();
        name_label.add_css_class(Self::NAME_STYLE);
        let value_label = Label::builder()
            .label(value)
            .halign(Align::End)
            .hexpand(true)
            .build();
        grid.attach(&name_label, 0, row, 1, 1);
        grid.attach(&value_label, 1, row, 1, 1);
    }
}
