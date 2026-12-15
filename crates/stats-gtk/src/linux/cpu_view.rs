use gtk::prelude::*;
use gtk::{Align, Grid, Label, LevelBar, Orientation};
use stats_core::CpuSummary;

use crate::linux::CpuState;

#[derive(Clone, Debug)]
pub struct CpuView {
    root: gtk::Box,
    total: Label,
    bar: LevelBar,
    user: Label,
    system: Label,
    message: Label,
}

impl CpuView {
    const SPACING: i32 = 8;
    const COLUMN_SPACING: i32 = 24;
    const TITLE: &'static str = "CPU";
    const USER_LABEL: &'static str = "User";
    const SYSTEM_LABEL: &'static str = "System";
    const EMPTY_VALUE: &'static str = "--";
    const NAME_STYLE: &'static str = "dim-label";
    const TITLE_STYLE: &'static str = "heading";
    const NUMBER_STYLE: &'static str = "numeric";

    #[must_use]
    pub fn new() -> Self {
        let view = Self::create();
        view.assemble();
        view.update(&CpuState::Waiting);
        view
    }

    #[must_use]
    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    pub fn update(&self, state: &CpuState) {
        self.total.set_label(&state.total_text());
        self.show(state);
    }

    fn show(&self, state: &CpuState) {
        match state {
            CpuState::Loaded(summary) => self.show_summary(summary),
            CpuState::Failed(message) => self.show_message(message),
            CpuState::Waiting => self.show_message(""),
        }
    }

    fn show_summary(&self, summary: &CpuSummary) {
        self.bar.set_value(summary.total_fraction());
        self.user.set_label(summary.user_text());
        self.system.set_label(summary.system_text());
        self.message.set_visible(false);
    }

    fn show_message(&self, message: &str) {
        self.bar.set_value(0.0);
        self.user.set_label(Self::EMPTY_VALUE);
        self.system.set_label(Self::EMPTY_VALUE);
        self.message.set_label(message);
        self.message.set_visible(!message.is_empty());
    }

    fn create() -> Self {
        Self {
            root: gtk::Box::new(Orientation::Vertical, Self::SPACING),
            total: Self::value_label(),
            bar: LevelBar::builder().min_value(0.0).max_value(1.0).build(),
            user: Self::value_label(),
            system: Self::value_label(),
            message: Label::builder().halign(Align::Start).wrap(true).build(),
        }
    }

    fn assemble(&self) {
        self.root.append(&self.title_row());
        self.root.append(&self.bar);
        self.root.append(&self.details_grid());
        self.root.append(&self.message);
    }

    fn title_row(&self) -> gtk::Box {
        let row = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        let title = Label::builder()
            .label(Self::TITLE)
            .halign(Align::Start)
            .hexpand(true)
            .build();
        title.add_css_class(Self::TITLE_STYLE);
        row.append(&title);
        row.append(&self.total);
        row
    }

    fn details_grid(&self) -> Grid {
        let grid = Grid::builder()
            .row_spacing(Self::SPACING)
            .column_spacing(Self::COLUMN_SPACING)
            .build();
        Self::add_row(&grid, 0, Self::USER_LABEL, &self.user);
        Self::add_row(&grid, 1, Self::SYSTEM_LABEL, &self.system);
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

impl Default for CpuView {
    fn default() -> Self {
        Self::new()
    }
}
