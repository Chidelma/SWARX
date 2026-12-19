use crate::MeterKind;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwarxSettings {
    hidden_meters: Vec<MeterKind>,
    tray_meter: MeterKind,
    show_icons: bool,
    flash_on_jump: bool,
    check_updates: bool,
}

impl SwarxSettings {
    const HIDDEN_KEY: &'static str = "hidden_meters";
    const TRAY_KEY: &'static str = "tray_meter";
    const ICONS_KEY: &'static str = "show_icons";
    const FLASH_KEY: &'static str = "flash_on_jump";
    const UPDATES_KEY: &'static str = "check_updates";
    const LIST_SEPARATOR: char = ',';
    const VALUE_SEPARATOR: char = '=';

    #[must_use]
    pub const fn new(
        hidden_meters: Vec<MeterKind>,
        tray_meter: MeterKind,
        show_icons: bool,
        flash_on_jump: bool,
    ) -> Self {
        Self {
            hidden_meters,
            tray_meter,
            show_icons,
            flash_on_jump,
            check_updates: true,
        }
    }

    #[must_use]
    pub fn with_check_updates(self, check_updates: bool) -> Self {
        Self {
            check_updates,
            ..self
        }
    }

    #[must_use]
    pub fn from_text(text: &str) -> Self {
        text.lines()
            .filter_map(|line| line.split_once(Self::VALUE_SEPARATOR))
            .fold(Self::default(), |settings, (key, value)| {
                settings.apply(key.trim(), value.trim())
            })
    }

    #[must_use]
    pub fn to_text(&self) -> String {
        let hidden: Vec<&str> = self.hidden_meters.iter().map(|kind| kind.key()).collect();
        format!(
            "{}={}\n{}={}\n{}={}\n{}={}\n{}={}\n",
            Self::HIDDEN_KEY,
            hidden.join(","),
            Self::TRAY_KEY,
            self.tray_meter.key(),
            Self::ICONS_KEY,
            self.show_icons,
            Self::FLASH_KEY,
            self.flash_on_jump,
            Self::UPDATES_KEY,
            self.check_updates
        )
    }

    #[must_use]
    pub fn hidden_meters(&self) -> &[MeterKind] {
        &self.hidden_meters
    }

    #[must_use]
    pub const fn tray_meter(&self) -> MeterKind {
        self.tray_meter
    }

    #[must_use]
    pub const fn show_icons(&self) -> bool {
        self.show_icons
    }

    #[must_use]
    pub const fn flash_on_jump(&self) -> bool {
        self.flash_on_jump
    }

    #[must_use]
    pub const fn check_updates(&self) -> bool {
        self.check_updates
    }

    fn apply(self, key: &str, value: &str) -> Self {
        match key {
            Self::HIDDEN_KEY => Self {
                hidden_meters: Self::parse_list(value),
                ..self
            },
            Self::TRAY_KEY => Self {
                tray_meter: MeterKind::from_key(value).unwrap_or(self.tray_meter),
                ..self
            },
            Self::ICONS_KEY => Self {
                show_icons: value.parse().unwrap_or(self.show_icons),
                ..self
            },
            Self::FLASH_KEY => Self {
                flash_on_jump: value.parse().unwrap_or(self.flash_on_jump),
                ..self
            },
            Self::UPDATES_KEY => Self {
                check_updates: value.parse().unwrap_or(self.check_updates),
                ..self
            },
            _ => self,
        }
    }

    fn parse_list(value: &str) -> Vec<MeterKind> {
        value
            .split(Self::LIST_SEPARATOR)
            .filter_map(|key| MeterKind::from_key(key.trim()))
            .collect()
    }
}

impl Default for SwarxSettings {
    fn default() -> Self {
        Self::new(Vec::new(), MeterKind::Cpu, true, true)
    }
}
