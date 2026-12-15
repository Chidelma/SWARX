use async_channel::Sender;
use ksni::menu::StandardItem;
use ksni::{Category, MenuItem, ToolTip, Tray};

use crate::linux::TrayEvent;

#[derive(Debug)]
pub struct StatsTray {
    sender: Sender<TrayEvent>,
    cpu_text: String,
}

impl StatsTray {
    const ID: &'static str = "com.chidelma.Stats";
    const TITLE: &'static str = "Stats";
    const ICON_NAME: &'static str = "utilities-system-monitor";
    const TOGGLE_LABEL: &'static str = "Show or Hide Details";
    const QUIT_LABEL: &'static str = "Quit Stats";
    const WAITING_CPU_TEXT: &'static str = "CPU --";

    #[must_use]
    pub fn new(sender: Sender<TrayEvent>) -> Self {
        Self {
            sender,
            cpu_text: Self::WAITING_CPU_TEXT.to_owned(),
        }
    }

    pub fn set_cpu_text(&mut self, text: String) {
        self.cpu_text = text;
    }

    fn send(&self, event: TrayEvent) {
        if let Err(error) = self.sender.send_blocking(event) {
            eprintln!("Stats could not pass a tray event to the window: {error}");
        }
    }

    fn menu_item(label: &str, event: TrayEvent) -> MenuItem<Self> {
        StandardItem {
            label: label.to_owned(),
            activate: Box::new(move |tray: &mut Self| tray.send(event)),
            ..StandardItem::default()
        }
        .into()
    }
}

impl Tray for StatsTray {
    fn id(&self) -> String {
        Self::ID.to_owned()
    }

    fn title(&self) -> String {
        Self::TITLE.to_owned()
    }

    fn category(&self) -> Category {
        Category::Hardware
    }

    fn icon_name(&self) -> String {
        Self::ICON_NAME.to_owned()
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: Self::TITLE.to_owned(),
            description: self.cpu_text.clone(),
            ..ToolTip::default()
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        self.send(TrayEvent::ToggleOverview);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            Self::menu_item(Self::TOGGLE_LABEL, TrayEvent::ToggleOverview),
            MenuItem::Separator,
            Self::menu_item(Self::QUIT_LABEL, TrayEvent::Quit),
        ]
    }
}
