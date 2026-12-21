use crate::MountEntry;

pub struct MountTableParser;

impl MountTableParser {
    const DEVICE_PREFIX: &'static str = "/dev/";
    const LOOP_PREFIX: &'static str = "/dev/loop";
    const DRIVE_FOLDERS: [&'static str; 3] = ["/media/", "/run/media/", "/mnt/"];
    const ROOT_FOLDER: &'static str = "/";
    const NETWORK_TYPES: [&'static str; 5] = ["nfs", "nfs4", "cifs", "smb3", "smbfs"];
    const ESCAPE: char = '\\';
    const ESCAPE_LENGTH: usize = 3;
    const OCTAL: u32 = 8;

    #[must_use]
    pub fn listed_drives(text: &str) -> Vec<MountEntry> {
        let mut drives: Vec<MountEntry> = Vec::new();
        for entry in text.lines().filter_map(Self::parse_line) {
            Self::add_new_drive(&mut drives, entry);
        }
        drives
    }

    fn parse_line(line: &str) -> Option<MountEntry> {
        let mut fields = line.split_whitespace();
        let device = Self::unescape(fields.next()?);
        let mount_point = Self::unescape(fields.next()?);
        let file_system = fields.next()?;
        if Self::NETWORK_TYPES.contains(&file_system) {
            return Some(MountEntry::network_share(device, mount_point));
        }
        Self::is_listed(&device, &mount_point).then(|| MountEntry::new(device, mount_point))
    }

    fn add_new_drive(drives: &mut Vec<MountEntry>, entry: MountEntry) {
        if drives.iter().any(|drive| drive.device() == entry.device()) {
            return;
        }
        drives.push(entry);
    }

    fn is_listed(device: &str, mount_point: &str) -> bool {
        device.starts_with(Self::DEVICE_PREFIX)
            && !device.starts_with(Self::LOOP_PREFIX)
            && Self::is_drive_folder(mount_point)
    }

    fn is_drive_folder(mount_point: &str) -> bool {
        mount_point == Self::ROOT_FOLDER
            || Self::DRIVE_FOLDERS
                .iter()
                .any(|folder| mount_point.starts_with(folder))
    }

    #[must_use]
    pub fn unescape(field: &str) -> String {
        let mut text = String::new();
        let mut rest = field;
        while let Some(index) = rest.find(Self::ESCAPE) {
            text.push_str(&rest[..index]);
            rest = Self::push_escaped(&mut text, &rest[index + 1..]);
        }
        text.push_str(rest);
        text
    }

    fn push_escaped<'a>(text: &mut String, rest: &'a str) -> &'a str {
        let code = rest
            .get(..Self::ESCAPE_LENGTH)
            .and_then(|digits| u32::from_str_radix(digits, Self::OCTAL).ok())
            .and_then(char::from_u32);
        let Some(character) = code else {
            text.push(Self::ESCAPE);
            return rest;
        };
        text.push(character);
        &rest[Self::ESCAPE_LENGTH..]
    }
}
