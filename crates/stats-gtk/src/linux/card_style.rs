use gtk::{CssProvider, gdk};

pub struct CardStyle;

impl CardStyle {
    pub const CARD: &'static str = "stats-card";
    pub const VALUE: &'static str = "stats-value";
    pub const DETAIL: &'static str = "stats-detail";
    pub const HIGH: &'static str = "stats-high";
    pub const CRITICAL: &'static str = "stats-critical";
    pub const DOWNLOAD: &'static str = "stats-download";
    pub const UPLOAD: &'static str = "stats-upload";
    const PRIORITY: u32 = gtk::STYLE_PROVIDER_PRIORITY_APPLICATION;
    const RULES: &'static str = "
        .stats-card { background-color: alpha(currentColor, 0.06); border-radius: 10px; padding: 12px; }
        .stats-value { font-size: 1.3em; font-weight: 600; }
        .stats-detail { font-size: 0.9em; }
        .stats-high { color: @warning_color; }
        .stats-critical { color: @error_color; }
        .stats-download { color: #0078d4; }
        .stats-upload { color: #881798; }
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
