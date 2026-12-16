use std::cell::{Cell, RefCell};
use std::f64::consts::{FRAC_PI_2, PI};
use std::rc::Rc;

use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{AccessibleRole, Align, DrawingArea, Grid, Label, Orientation, cairo};
use swarx_core::{
    BatteryForecast, FractionHistory, GraphPoint, LoadLevel, PercentList, TextKey, UiText,
};

use crate::linux::{CardStyle, ForecastRow, MeterReading, ReadingState};

#[derive(Clone, Debug)]
pub struct MeterView {
    root: gtk::Box,
    headline: Label,
    graph: DrawingArea,
    history: Rc<RefCell<FractionHistory>>,
    second_history: Rc<RefCell<FractionHistory>>,
    forecast: Rc<Cell<Option<BatteryForecast>>>,
    forecast_row: ForecastRow,
    shows_series: Rc<Cell<bool>>,
    level: Rc<Cell<LoadLevel>>,
    cores: DrawingArea,
    core_fractions: Rc<RefCell<Vec<f64>>>,
    details: Vec<Label>,
    dots: [Label; 2],
    message: Label,
}

impl MeterView {
    const SPACING: i32 = 8;
    const DETAIL_SPACING: i32 = 4;
    const COLUMN_SPACING: i32 = 12;
    const EMPTY_VALUE: &'static str = "--";
    const NAME_STYLE: &'static str = "dim-label";
    const NUMBER_STYLE: &'static str = "numeric";
    const GRAPH_HEIGHT: i32 = 36;
    const CORES_HEIGHT: i32 = 22;
    const GRAPH_RADIUS: f64 = 6.0;
    const GRAPH_COLOR: (f64, f64, f64, f64) = (0.21, 0.52, 0.89, 0.45);
    const HIGH_GRAPH_COLOR: (f64, f64, f64, f64) = (0.90, 0.65, 0.04, 0.55);
    const CRITICAL_GRAPH_COLOR: (f64, f64, f64, f64) = (0.88, 0.11, 0.16, 0.55);
    const DOWNLOAD_COLOR: (f64, f64, f64, f64) = (0.0, 0.47, 0.83, 0.55);
    const UPLOAD_COLOR: (f64, f64, f64, f64) = (0.53, 0.09, 0.6, 0.55);
    const DOT: &'static str = "\u{25CF}";
    const BAR_COLOR: (f64, f64, f64, f64) = (0.21, 0.52, 0.89, 1.0);
    const TRACK_COLOR: (f64, f64, f64, f64) = (0.5, 0.5, 0.5, 0.15);
    const BAR_GAP: f64 = 2.0;
    const CORES_LABEL: TextKey = TextKey::CpuCoresLabel;

    #[must_use]
    pub fn new(title: &str, detail_names: &[&str]) -> Self {
        let view = Self::create(detail_names.len());
        view.assemble(title, detail_names);
        view.label_for_screen_readers(title);
        view.connect_graph();
        view.connect_cores();
        view.show_message("");
        view
    }

    #[must_use]
    pub fn widget(&self) -> &gtk::Box {
        &self.root
    }

    pub fn update<T: MeterReading>(&self, state: &ReadingState<T>) {
        self.headline.set_label(&state.headline_text());
        self.graph
            .update_property(&[Property::Description(&state.headline_text())]);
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
        self.history.borrow_mut().push(reading.history_fraction());
        self.record_second(reading.second_fraction());
        self.show_forecast(reading.forecast());
        self.show_level(reading.level());
        self.graph.set_visible(true);
        self.graph.queue_draw();
        self.show_cores(reading.bar_fractions());
        self.show_details(&reading.detail_values());
        self.message.set_visible(false);
    }

    fn show_message(&self, message: &str) {
        self.cores.set_visible(false);
        self.show_forecast(None);
        self.show_level(LoadLevel::Normal);
        self.show_details(&vec![Self::EMPTY_VALUE; self.details.len()]);
        self.message.set_label(message);
        self.message.set_visible(!message.is_empty());
    }

    fn show_details(&self, values: &[&str]) {
        for (label, value) in self.details.iter().zip(values) {
            label.set_label(value);
        }
    }

    fn create(detail_count: usize) -> Self {
        Self {
            root: gtk::Box::new(Orientation::Vertical, Self::SPACING),
            headline: Self::headline_label(),
            graph: DrawingArea::builder()
                .content_height(Self::GRAPH_HEIGHT)
                .hexpand(true)
                .accessible_role(AccessibleRole::Img)
                .build(),
            history: Rc::new(RefCell::new(FractionHistory::new())),
            second_history: Rc::new(RefCell::new(FractionHistory::new())),
            forecast: Rc::new(Cell::new(None)),
            forecast_row: ForecastRow::new(),
            shows_series: Rc::new(Cell::new(false)),
            level: Rc::new(Cell::new(LoadLevel::Normal)),
            cores: DrawingArea::builder()
                .content_height(Self::CORES_HEIGHT)
                .hexpand(true)
                .visible(false)
                .accessible_role(AccessibleRole::Img)
                .build(),
            core_fractions: Rc::new(RefCell::new(Vec::new())),
            details: (0..detail_count).map(|_| Self::value_label()).collect(),
            dots: [
                Self::dot_label(CardStyle::DOWNLOAD),
                Self::dot_label(CardStyle::UPLOAD),
            ],
            message: Self::message_label(),
        }
    }

    fn assemble(&self, title: &str, detail_names: &[&str]) {
        self.root.add_css_class(CardStyle::CARD);
        self.root.append(&self.title_row(title));
        self.root.append(&self.graph);
        self.root.append(self.forecast_row.widget());
        self.root.append(&self.cores);
        self.root.append(&self.details_grid(detail_names));
        self.root.append(&self.message);
    }

    fn label_for_screen_readers(&self, title: &str) {
        self.graph.update_property(&[Property::Label(&UiText::fill(
            TextKey::MeterUseLabel,
            &[("title", title)],
        ))]);
        self.cores
            .update_property(&[Property::Label(UiText::get(Self::CORES_LABEL))]);
    }

    fn show_cores(&self, fractions: &[f64]) {
        fractions.clone_into(&mut self.core_fractions.borrow_mut());
        self.cores
            .update_property(&[Property::Description(&PercentList::describe(fractions))]);
        self.cores.set_visible(!fractions.is_empty());
        self.cores.queue_draw();
    }

    fn connect_cores(&self) {
        let fractions = Rc::clone(&self.core_fractions);
        self.cores.set_draw_func(move |_, context, width, height| {
            Self::draw_cores(
                &fractions.borrow(),
                context,
                f64::from(width),
                f64::from(height),
            );
        });
    }

    fn draw_cores(fractions: &[f64], context: &cairo::Context, width: f64, height: f64) {
        let slot = width / fractions.len().max(1) as f64;
        for (index, fraction) in fractions.iter().enumerate() {
            Self::draw_core(
                context,
                index as f64 * slot,
                (slot - Self::BAR_GAP).max(1.0),
                height,
                *fraction,
            );
        }
    }

    fn draw_core(context: &cairo::Context, left: f64, bar_width: f64, height: f64, fraction: f64) {
        Self::paint_rectangle(context, (left, 0.0, bar_width, height), Self::TRACK_COLOR);
        Self::paint_rectangle(
            context,
            (
                left,
                height * (1.0 - fraction),
                bar_width,
                height * fraction,
            ),
            Self::BAR_COLOR,
        );
    }

    fn paint_rectangle(
        context: &cairo::Context,
        area: (f64, f64, f64, f64),
        color: (f64, f64, f64, f64),
    ) {
        let (left, top, width, height) = area;
        let (red, green, blue, alpha) = color;
        context.rectangle(left, top, width, height);
        context.set_source_rgba(red, green, blue, alpha);
        Self::fill(context);
    }

    fn connect_graph(&self) {
        let history = Rc::clone(&self.history);
        let second_history = Rc::clone(&self.second_history);
        let level = Rc::clone(&self.level);
        let shows_series = Rc::clone(&self.shows_series);
        let forecast = Rc::clone(&self.forecast);
        self.graph.set_draw_func(move |_, context, width, height| {
            let color = Self::first_color(level.get(), shows_series.get());
            let size = (f64::from(width), f64::from(height));
            let first = Self::first_points(forecast.get(), &history.borrow(), size);
            let second = second_history.borrow().area_points(size.0, size.1);
            Self::draw_graph((&first, &second), color, context, size);
        });
    }

    fn first_points(
        forecast: Option<BatteryForecast>,
        history: &FractionHistory,
        size: (f64, f64),
    ) -> Vec<GraphPoint> {
        match forecast {
            Some(forecast) => forecast.area_points(size.0, size.1),
            None => history.area_points(size.0, size.1),
        }
    }

    fn show_forecast(&self, forecast: Option<BatteryForecast>) {
        self.forecast.set(forecast);
        self.forecast_row.show(forecast);
    }

    fn record_second(&self, fraction: Option<f64>) {
        self.shows_series.set(fraction.is_some());
        self.dots[0].set_visible(fraction.is_some());
        self.dots[1].set_visible(fraction.is_some());
        if let Some(fraction) = fraction {
            self.second_history.borrow_mut().push(fraction);
        }
    }

    fn first_color(level: LoadLevel, shows_series: bool) -> (f64, f64, f64, f64) {
        if shows_series {
            return Self::DOWNLOAD_COLOR;
        }
        Self::graph_color(level)
    }

    fn show_level(&self, level: LoadLevel) {
        self.level.set(level);
        self.headline
            .set_css_classes(&Self::headline_classes(level));
    }

    fn headline_classes(level: LoadLevel) -> Vec<&'static str> {
        let base = [Self::NUMBER_STYLE, CardStyle::VALUE];
        match level {
            LoadLevel::Normal => base.to_vec(),
            LoadLevel::High => [base.as_slice(), &[CardStyle::HIGH]].concat(),
            LoadLevel::Critical => [base.as_slice(), &[CardStyle::CRITICAL]].concat(),
        }
    }

    fn graph_color(level: LoadLevel) -> (f64, f64, f64, f64) {
        match level {
            LoadLevel::Normal => Self::GRAPH_COLOR,
            LoadLevel::High => Self::HIGH_GRAPH_COLOR,
            LoadLevel::Critical => Self::CRITICAL_GRAPH_COLOR,
        }
    }

    fn draw_graph(
        areas: (&[GraphPoint], &[GraphPoint]),
        color: (f64, f64, f64, f64),
        context: &cairo::Context,
        size: (f64, f64),
    ) {
        Self::trace_track(context, size.0, size.1);
        Self::clip(context);
        Self::draw_area(context, areas.0, color);
        Self::draw_area(context, areas.1, Self::UPLOAD_COLOR);
    }

    fn draw_area(context: &cairo::Context, points: &[GraphPoint], color: (f64, f64, f64, f64)) {
        context.new_path();
        Self::trace_area(context, points);
        let (red, green, blue, alpha) = color;
        context.set_source_rgba(red, green, blue, alpha);
        Self::fill(context);
    }

    fn trace_track(context: &cairo::Context, width: f64, height: f64) {
        let radius = Self::GRAPH_RADIUS;
        context.new_sub_path();
        context.arc(width - radius, radius, radius, -FRAC_PI_2, 0.0);
        context.arc(width - radius, height - radius, radius, 0.0, FRAC_PI_2);
        context.arc(radius, height - radius, radius, FRAC_PI_2, PI);
        context.arc(radius, radius, radius, PI, PI + FRAC_PI_2);
        context.close_path();
        let (red, green, blue, alpha) = Self::TRACK_COLOR;
        context.set_source_rgba(red, green, blue, alpha);
        Self::fill_keeping_path(context);
    }

    fn fill_keeping_path(context: &cairo::Context) {
        if let Err(error) = context.fill_preserve() {
            eprintln!("Swarx could not draw a history graph: {error}");
        }
    }

    fn clip(context: &cairo::Context) {
        context.clip();
        context.new_path();
    }

    fn trace_area(context: &cairo::Context, points: &[GraphPoint]) {
        for point in points {
            context.line_to(point.x(), point.y());
        }
    }

    fn fill(context: &cairo::Context) {
        if let Err(error) = context.fill() {
            eprintln!("Swarx could not draw a history graph: {error}");
        }
    }

    fn title_row(&self, title: &str) -> gtk::Box {
        let row = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        let title = Label::builder()
            .label(title)
            .halign(Align::Start)
            .hexpand(true)
            .build();
        title.add_css_class(Self::NAME_STYLE);
        row.append(&title);
        row.append(&self.headline);
        row
    }

    fn details_grid(&self, detail_names: &[&str]) -> Grid {
        let grid = Grid::builder()
            .row_spacing(Self::DETAIL_SPACING)
            .column_spacing(Self::COLUMN_SPACING)
            .build();
        grid.add_css_class(CardStyle::DETAIL);
        grid.attach(&self.dots[0], 0, 0, 1, 1);
        grid.attach(&self.dots[1], 0, 1, 1, 1);
        for (row, (name, value)) in (0..).zip(detail_names.iter().zip(&self.details)) {
            Self::add_row(&grid, row, name, value);
        }
        grid
    }

    fn add_row(grid: &Grid, row: i32, name: &str, value: &Label) {
        let name_label = Label::builder().label(name).halign(Align::Start).build();
        name_label.add_css_class(Self::NAME_STYLE);
        grid.attach(&name_label, 1, row, 1, 1);
        grid.attach(value, 2, row, 1, 1);
    }

    fn dot_label(style: &str) -> Label {
        let label = Label::builder().label(Self::DOT).visible(false).build();
        label.add_css_class(style);
        label
    }

    fn headline_label() -> Label {
        let label = Self::value_label();
        label.add_css_class(CardStyle::VALUE);
        label
    }

    fn message_label() -> Label {
        let label = Label::builder().halign(Align::Start).wrap(true).build();
        label.add_css_class(Self::NAME_STYLE);
        label.add_css_class(CardStyle::DETAIL);
        label
    }

    fn value_label() -> Label {
        let label = Label::builder().halign(Align::End).hexpand(true).build();
        label.add_css_class(Self::NUMBER_STYLE);
        label
    }
}
