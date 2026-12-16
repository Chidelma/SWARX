use gtk::prelude::*;
use gtk::{Align, Label, Orientation};
use stats_core::{DeviceBatteryRow, DeviceBatterySummary, TextKey, UiText};

use crate::linux::ReadingState;

#[derive(Clone, Debug)]
pub struct DeviceListView {
    root: gtk::Box,
    headline: Label,
    rows: gtk::Box,
    message: Label,
}

impl DeviceListView {
    const TITLE: TextKey = TextKey::DevicesTitle;
    const SPACING: i32 = 8;
    const NAME_STYLE: &'static str = "dim-label";
    const TITLE_STYLE: &'static str = "heading";
    const NUMBER_STYLE: &'static str = "numeric";

    #[must_use]
    pub fn new() -> Self {
        let view = Self::create();
        view.assemble();
        view
    }

    #[must_use]
    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    pub fn update(&self, state: &ReadingState<DeviceBatterySummary>) {
        self.headline
            .set_label(&state.describe(|summary| summary.headline_text().to_owned()));
        self.show(state);
    }

    fn show(&self, state: &ReadingState<DeviceBatterySummary>) {
        match state {
            ReadingState::Loaded(summary) => self.show_rows(summary.rows(), summary.message_text()),
            ReadingState::Failed(message) => self.show_rows(&[], message),
            ReadingState::Waiting => self.show_rows(&[], ""),
        }
    }

    fn show_rows(&self, rows: &[DeviceBatteryRow], message: &str) {
        self.clear_rows();
        self.add_rows(rows);
        self.message.set_label(message);
        self.message.set_visible(!message.is_empty());
    }

    fn clear_rows(&self) {
        while let Some(child) = self.rows.first_child() {
            self.rows.remove(&child);
        }
    }

    fn add_rows(&self, rows: &[DeviceBatteryRow]) {
        for row in rows {
            self.rows.append(&Self::row_widget(row));
        }
    }

    fn row_widget(row: &DeviceBatteryRow) -> gtk::Box {
        let line = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        let name = Label::builder()
            .label(row.name())
            .halign(Align::Start)
            .hexpand(true)
            .build();
        name.add_css_class(Self::NAME_STYLE);
        let percent = Label::builder()
            .label(row.percent_text())
            .halign(Align::End)
            .build();
        percent.add_css_class(Self::NUMBER_STYLE);
        line.append(&name);
        line.append(&percent);
        line
    }

    fn create() -> Self {
        Self {
            root: gtk::Box::new(Orientation::Vertical, Self::SPACING),
            headline: Label::builder().halign(Align::End).hexpand(true).build(),
            rows: gtk::Box::new(Orientation::Vertical, Self::SPACING),
            message: Label::builder()
                .halign(Align::Start)
                .wrap(true)
                .visible(false)
                .build(),
        }
    }

    fn assemble(&self) {
        let title_row = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        let title = Label::builder()
            .label(UiText::get(Self::TITLE))
            .halign(Align::Start)
            .build();
        title.add_css_class(Self::TITLE_STYLE);
        title_row.append(&title);
        title_row.append(&self.headline);
        self.root.append(&title_row);
        self.root.append(&self.rows);
        self.root.append(&self.message);
    }
}

impl Default for DeviceListView {
    fn default() -> Self {
        Self::new()
    }
}
