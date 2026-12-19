use gtk::prelude::*;
use gtk::{Align, Label, Orientation, ProgressBar};
use swarx_core::{DriveRow, DriveSummary, LoadLevel, RateFormatter, TextKey, UiText};

use crate::linux::{CardStyle, ReadingState};

#[derive(Clone, Debug)]
pub struct DriveListView {
    root: gtk::Box,
    rows: gtk::Box,
}

impl DriveListView {
    const TITLE: TextKey = TextKey::MeterDrives;
    const SPACING: i32 = 8;
    const ROW_SPACING: i32 = 12;
    const LINE_SPACING: i32 = 4;
    const NAME_STYLE: &'static str = "dim-label";
    const NUMBER_STYLE: &'static str = "numeric";
    const MARK_SPACING: i32 = 2;
    const MARK_STYLE: &'static str = "heading";

    #[must_use]
    pub fn new() -> Self {
        let view = Self {
            root: gtk::Box::new(Orientation::Vertical, Self::SPACING),
            rows: gtk::Box::new(Orientation::Vertical, Self::ROW_SPACING),
        };
        view.assemble();
        view
    }

    #[must_use]
    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    pub fn update(&self, state: &ReadingState<DriveSummary>) {
        let rows = Self::loaded_rows(state);
        self.clear_rows();
        self.add_rows(rows);
        self.root.set_visible(!rows.is_empty());
    }

    fn loaded_rows(state: &ReadingState<DriveSummary>) -> &[DriveRow] {
        match state {
            ReadingState::Loaded(summary) => summary.rows(),
            ReadingState::Failed(_) | ReadingState::Waiting => &[],
        }
    }

    fn clear_rows(&self) {
        while let Some(child) = self.rows.first_child() {
            self.rows.remove(&child);
        }
    }

    fn add_rows(&self, rows: &[DriveRow]) {
        for row in rows {
            self.rows.append(&Self::row_widget(row));
        }
    }

    fn row_widget(row: &DriveRow) -> gtk::Box {
        let level = LoadLevel::for_fraction(row.fraction());
        let line = gtk::Box::new(Orientation::Vertical, Self::LINE_SPACING);
        line.append(&Self::title_line(row, level));
        line.append(&Self::bar(row, level));
        Self::add_speed_line(&line, row);
        line
    }

    fn add_speed_line(line: &gtk::Box, row: &DriveRow) {
        if row.has_speed() {
            line.append(&Self::speed_line(row));
        }
    }

    fn title_line(row: &DriveRow, level: LoadLevel) -> gtk::Box {
        let line = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        let name = Label::builder()
            .label(row.name())
            .halign(Align::Start)
            .hexpand(true)
            .ellipsize(gtk::pango::EllipsizeMode::Middle)
            .build();
        let percent = Label::builder()
            .label(row.percent_text())
            .halign(Align::End)
            .css_classes(Self::percent_classes(level))
            .build();
        line.append(&name);
        line.append(&percent);
        line
    }

    fn bar(row: &DriveRow, level: LoadLevel) -> ProgressBar {
        let bar = ProgressBar::builder()
            .fraction(row.fraction())
            .css_classes(Self::level_classes(level))
            .build();
        bar.update_property(&[gtk::accessible::Property::Label(row.name())]);
        bar
    }

    fn speed_line(row: &DriveRow) -> gtk::Box {
        let line = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        line.add_css_class(CardStyle::DETAIL);
        let read = Self::speed(
            CardStyle::DOWNLOAD,
            RateFormatter::read_mark(),
            row.read_text(),
        );
        read.set_hexpand(true);
        line.append(&read);
        line.append(&Self::speed(
            CardStyle::UPLOAD,
            RateFormatter::write_mark(),
            row.write_text(),
        ));
        line
    }

    fn speed(color: &str, mark: &str, value: &str) -> gtk::Box {
        let speed = gtk::Box::new(Orientation::Horizontal, Self::MARK_SPACING);
        let label = Label::new(Some(mark));
        label.add_css_class(color);
        label.add_css_class(Self::MARK_STYLE);
        let number = Label::new(Some(value));
        number.add_css_class(Self::NUMBER_STYLE);
        speed.append(&label);
        speed.append(&number);
        speed
    }

    fn percent_classes(level: LoadLevel) -> Vec<String> {
        [Self::NUMBER_STYLE]
            .into_iter()
            .chain(Self::level_classes(level).iter().map(String::as_str))
            .map(str::to_owned)
            .collect()
    }

    fn level_classes(level: LoadLevel) -> Vec<String> {
        match level {
            LoadLevel::Normal => Vec::new(),
            LoadLevel::High => vec![CardStyle::HIGH.to_owned()],
            LoadLevel::Critical => vec![CardStyle::CRITICAL.to_owned()],
        }
    }

    fn assemble(&self) {
        let title = Label::builder()
            .label(UiText::get(Self::TITLE))
            .halign(Align::Start)
            .build();
        title.add_css_class(Self::NAME_STYLE);
        self.root.add_css_class(CardStyle::CARD);
        self.root.append(&title);
        self.root.append(&self.rows);
        self.root.set_visible(false);
    }
}

impl Default for DriveListView {
    fn default() -> Self {
        Self::new()
    }
}
