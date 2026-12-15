use gtk::prelude::*;
use gtk::{Align, Grid, Label, LevelBar, Orientation};

use crate::linux::{MeterReading, ReadingState};

#[derive(Clone, Debug)]
pub struct MeterView {
    root: gtk::Box,
    headline: Label,
    bar: LevelBar,
    details: [Label; 2],
    message: Label,
}

impl MeterView {
    const SPACING: i32 = 8;
    const COLUMN_SPACING: i32 = 24;
    const EMPTY_VALUE: &'static str = "--";
    const NAME_STYLE: &'static str = "dim-label";
    const TITLE_STYLE: &'static str = "heading";
    const NUMBER_STYLE: &'static str = "numeric";

    #[must_use]
    pub fn new(title: &str, detail_names: [&str; 2]) -> Self {
        let view = Self::create();
        view.assemble(title, detail_names);
        view.show_message("");
        view
    }

    #[must_use]
    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    pub fn update<T: MeterReading>(&self, state: &ReadingState<T>) {
        self.headline.set_label(&state.headline_text());
        self.show(state);
    }

    fn show<T: MeterReading>(&self, state: &ReadingState<T>) {
        match state {
            ReadingState::Loaded(reading) => self.show_reading(reading),
            ReadingState::Failed(message) => self.show_message(message),
            ReadingState::Waiting => self.show_message(""),
        }
    }

    fn show_reading<T: MeterReading>(&self, reading: &T) {
        self.bar.set_value(reading.fraction());
        let [first, second] = reading.detail_values();
        self.details[0].set_label(first);
        self.details[1].set_label(second);
        self.message.set_visible(false);
    }

    fn show_message(&self, message: &str) {
        self.bar.set_value(0.0);
        self.details[0].set_label(Self::EMPTY_VALUE);
        self.details[1].set_label(Self::EMPTY_VALUE);
        self.message.set_label(message);
        self.message.set_visible(!message.is_empty());
    }

    fn create() -> Self {
        Self {
            root: gtk::Box::new(Orientation::Vertical, Self::SPACING),
            headline: Self::value_label(),
            bar: LevelBar::builder().min_value(0.0).max_value(1.0).build(),
            details: [Self::value_label(), Self::value_label()],
            message: Label::builder().halign(Align::Start).wrap(true).build(),
        }
    }

    fn assemble(&self, title: &str, detail_names: [&str; 2]) {
        self.root.append(&self.title_row(title));
        self.root.append(&self.bar);
        self.root.append(&self.details_grid(detail_names));
        self.root.append(&self.message);
    }

    fn title_row(&self, title: &str) -> gtk::Box {
        let row = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        let title = Label::builder()
            .label(title)
            .halign(Align::Start)
            .hexpand(true)
            .build();
        title.add_css_class(Self::TITLE_STYLE);
        row.append(&title);
        row.append(&self.headline);
        row
    }

    fn details_grid(&self, detail_names: [&str; 2]) -> Grid {
        let grid = Grid::builder()
            .row_spacing(Self::SPACING)
            .column_spacing(Self::COLUMN_SPACING)
            .build();
        Self::add_row(&grid, 0, detail_names[0], &self.details[0]);
        Self::add_row(&grid, 1, detail_names[1], &self.details[1]);
        grid
    }

    fn add_row(grid: &Grid, row: i32, name: &str, value: &Label) {
        let name_label = Label::builder().label(name).halign(Align::Start).build();
        name_label.add_css_class(Self::NAME_STYLE);
        grid.attach(&name_label, 0, row, 1, 1);
        grid.attach(value, 1, row, 1, 1);
    }

    fn value_label() -> Label {
        let label = Label::builder().halign(Align::End).hexpand(true).build();
        label.add_css_class(Self::NUMBER_STYLE);
        label
    }
}
