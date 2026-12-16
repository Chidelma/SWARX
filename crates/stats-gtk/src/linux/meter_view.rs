use std::cell::RefCell;
use std::rc::Rc;

use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{AccessibleRole, Align, DrawingArea, Grid, Label, LevelBar, Orientation, cairo};
use stats_core::{FractionHistory, GraphPoint, PercentList, TextKey, UiText};

use crate::linux::{MeterReading, ReadingState};

#[derive(Clone, Debug)]
pub struct MeterView {
    root: gtk::Box,
    headline: Label,
    bar: LevelBar,
    graph: DrawingArea,
    history: Rc<RefCell<FractionHistory>>,
    cores: DrawingArea,
    core_fractions: Rc<RefCell<Vec<f64>>>,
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
    const GRAPH_HEIGHT: i32 = 28;
    const GRAPH_COLOR: (f64, f64, f64, f64) = (0.21, 0.52, 0.89, 0.45);
    const BAR_COLOR: (f64, f64, f64, f64) = (0.21, 0.52, 0.89, 1.0);
    const TRACK_COLOR: (f64, f64, f64, f64) = (0.5, 0.5, 0.5, 0.15);
    const BAR_GAP: f64 = 2.0;
    const CORES_LABEL: TextKey = TextKey::CpuCoresLabel;

    #[must_use]
    pub fn new(title: &str, detail_names: [&str; 2]) -> Self {
        let view = Self::create();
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
        self.history.borrow_mut().push(reading.fraction());
        self.graph.set_visible(true);
        self.graph.queue_draw();
        self.show_cores(reading.bar_fractions());
        let [first, second] = reading.detail_values();
        self.details[0].set_label(first);
        self.details[1].set_label(second);
        self.message.set_visible(false);
    }

    fn show_message(&self, message: &str) {
        self.bar.set_value(0.0);
        self.graph.set_visible(false);
        self.cores.set_visible(false);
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
            graph: DrawingArea::builder()
                .content_height(Self::GRAPH_HEIGHT)
                .hexpand(true)
                .accessible_role(AccessibleRole::Presentation)
                .build(),
            history: Rc::new(RefCell::new(FractionHistory::new())),
            cores: DrawingArea::builder()
                .content_height(Self::GRAPH_HEIGHT)
                .hexpand(true)
                .visible(false)
                .accessible_role(AccessibleRole::Img)
                .build(),
            core_fractions: Rc::new(RefCell::new(Vec::new())),
            details: [Self::value_label(), Self::value_label()],
            message: Label::builder().halign(Align::Start).wrap(true).build(),
        }
    }

    fn assemble(&self, title: &str, detail_names: [&str; 2]) {
        self.root.append(&self.title_row(title));
        self.root.append(&self.bar);
        self.root.append(&self.graph);
        self.root.append(&self.cores);
        self.root.append(&self.details_grid(detail_names));
        self.root.append(&self.message);
    }

    fn label_for_screen_readers(&self, title: &str) {
        self.bar.update_property(&[Property::Label(&UiText::fill(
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
        self.graph.set_draw_func(move |_, context, width, height| {
            Self::draw_graph(&history.borrow(), context, width, height);
        });
    }

    fn draw_graph(history: &FractionHistory, context: &cairo::Context, width: i32, height: i32) {
        let points = history.area_points(f64::from(width), f64::from(height));
        Self::trace_area(context, &points);
        let (red, green, blue, alpha) = Self::GRAPH_COLOR;
        context.set_source_rgba(red, green, blue, alpha);
        Self::fill(context);
    }

    fn trace_area(context: &cairo::Context, points: &[GraphPoint]) {
        for point in points {
            context.line_to(point.x(), point.y());
        }
    }

    fn fill(context: &cairo::Context) {
        if let Err(error) = context.fill() {
            eprintln!("Stats could not draw a history graph: {error}");
        }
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
