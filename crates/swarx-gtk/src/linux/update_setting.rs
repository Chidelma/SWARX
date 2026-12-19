use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

use swarx_core::SettingsFile;

#[derive(Clone, Debug)]
pub struct UpdateSetting {
    file: SettingsFile,
    enabled: Rc<Cell<bool>>,
}

impl UpdateSetting {
    const FOLDER: &'static str = "swarx";
    const FILE_NAME: &'static str = "settings.txt";

    #[must_use]
    pub fn for_user() -> Self {
        Self::in_folder(&gtk::glib::user_config_dir().join(Self::FOLDER))
    }

    #[must_use]
    pub fn in_folder(folder: &Path) -> Self {
        let file = SettingsFile::new(folder.join(Self::FILE_NAME));
        let enabled = Rc::new(Cell::new(file.load().check_updates()));
        Self { file, enabled }
    }

    #[must_use]
    pub fn is_enabled(&self) -> bool {
        self.enabled.get()
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.set(enabled);
        let updated = self.file.load().with_check_updates(enabled);
        if let Err(error) = self.file.save(&updated) {
            eprintln!("Swarx could not save its settings: {error}");
        }
    }
}
