use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

use swarx_core::{SettingsFile, SwarxSettings};

#[derive(Clone, Debug)]
pub struct FlashSetting {
    file: SettingsFile,
    enabled: Rc<Cell<bool>>,
}

impl FlashSetting {
    const FOLDER: &'static str = "swarx";
    const FILE_NAME: &'static str = "settings.txt";

    #[must_use]
    pub fn for_user() -> Self {
        Self::in_folder(&gtk::glib::user_config_dir().join(Self::FOLDER))
    }

    #[must_use]
    pub fn in_folder(folder: &Path) -> Self {
        let file = SettingsFile::new(folder.join(Self::FILE_NAME));
        let enabled = Rc::new(Cell::new(file.load().flash_on_jump()));
        Self { file, enabled }
    }

    #[must_use]
    pub fn is_enabled(&self) -> bool {
        self.enabled.get()
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.set(enabled);
        self.save(enabled);
    }

    fn save(&self, enabled: bool) {
        let settings = self.file.load();
        let updated = SwarxSettings::new(
            settings.hidden_meters().to_vec(),
            settings.tray_meter(),
            settings.show_icons(),
            enabled,
        )
        .with_check_updates(settings.check_updates());
        if let Err(error) = self.file.save(&updated) {
            eprintln!("Swarx could not save its settings: {error}");
        }
    }
}
