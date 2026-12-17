use gtk::{CssProvider, gdk};

pub struct CardStyle;

impl CardStyle {
    pub const CARD: &'static str = "swarx-card";
    pub const VALUE: &'static str = "swarx-value";
    pub const DETAIL: &'static str = "swarx-detail";
    pub const HIGH: &'static str = "swarx-high";
    pub const CRITICAL: &'static str = "swarx-critical";
    pub const DOWNLOAD: &'static str = "swarx-download";
    pub const UPLOAD: &'static str = "swarx-upload";
    const PRIORITY: u32 = gtk::STYLE_PROVIDER_PRIORITY_APPLICATION;
    const RULES: &'static str = "
        .swarx-card { background-color: alpha(currentColor, 0.06); border-radius: 10px; padding: 12px; }
        .swarx-value { font-size: 1.3em; font-weight: 600; }
        .swarx-detail { font-size: 0.9em; }
        .swarx-high { color: @warning_color; }
        .swarx-critical { color: @error_color; }
        progressbar.swarx-high > trough > progress { background-color: @warning_color; }
        progressbar.swarx-critical > trough > progress { background-color: @error_color; }
        .swarx-download { color: #0078d4; }
        .swarx-upload { color: #881798; }
    ";

    pub fn install() {
        let provider = CssProvider::new();
        provider.load_from_data(Self::RULES);
        Self::add_to_display(&provider);
    }

    fn add_to_display(provider: &CssProvider) {
        if let Some(display) = gdk::Display::default() {
            gtk::style_context_add_provider_for_display(&display, provider, Self::PRIORITY);
        }
    }
}
