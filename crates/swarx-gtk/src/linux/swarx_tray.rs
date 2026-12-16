use async_channel::Sender;
use ksni::menu::StandardItem;
use ksni::{Category, MenuItem, Status, ToolTip, Tray};
use swarx_core::{TextKey, UiText};

use crate::linux::{MeterReadings, TrayEvent};

#[derive(Debug)]
pub struct SwarxTray {
    sender: Sender<TrayEvent>,
    status_text: String,
    attention: bool,
}

impl SwarxTray {
    const ID: &'static str = "com.chidelma.Swarx";
    const TITLE: &'static str = "Swarx";
    const ICON_NAME: &'static str = "utilities-system-monitor";
    const TOGGLE_LABEL: TextKey = TextKey::TrayToggle;
    const QUIT_LABEL: TextKey = TextKey::AppQuit;

    #[must_use]
    pub fn new(sender: Sender<TrayEvent>) -> Self {
        Self {
            sender,
            status_text: MeterReadings::waiting().status_text(),
            attention: false,
        }
    }

    pub fn set_status_text(&mut self, text: String) {
        self.status_text = text;
    }

    pub fn set_attention(&mut self, attention: bool) {
        self.attention = attention;
    }

    const fn status_for(attention: bool) -> Status {
        if attention {
            return Status::NeedsAttention;
        }
        Status::Active
    }

    fn send(&self, event: TrayEvent) {
        if let Err(error) = self.sender.send_blocking(event) {
            eprintln!("Swarx could not pass a tray event to the window: {error}");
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

impl Tray for SwarxTray {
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

    fn status(&self) -> Status {
        Self::status_for(self.attention)
    }

    fn tool_tip(&self) -> ToolTip {
        ToolTip {
            title: Self::TITLE.to_owned(),
            description: self.status_text.clone(),
            ..ToolTip::default()
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        self.send(TrayEvent::ToggleOverview);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            Self::menu_item(UiText::get(Self::TOGGLE_LABEL), TrayEvent::ToggleOverview),
            MenuItem::Separator,
            Self::menu_item(UiText::get(Self::QUIT_LABEL), TrayEvent::Quit),
        ]
    }
}
