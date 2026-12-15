use gtk::prelude::*;
use gtk::{Image, Label, Orientation};

pub struct FailureView;

impl FailureView {
    const SPACING: i32 = 8;
    const ICON_NAME: &'static str = "dialog-warning-symbolic";
    const MESSAGE_STYLE: &'static str = "dim-label";

    #[must_use]
    pub fn build(message: &str) -> gtk::Box {
        let view = gtk::Box::new(Orientation::Horizontal, Self::SPACING);
        view.append(&Image::from_icon_name(Self::ICON_NAME));
        view.append(&Self::message_label(message));
        view
    }

    fn message_label(message: &str) -> Label {
        let label = Label::builder()
            .label(message)
            .wrap(true)
            .xalign(0.0)
            .selectable(true)
            .build();
        label.add_css_class(Self::MESSAGE_STYLE);
        label
    }
}
