use std::ffi::CString;

pub(crate) struct MacosVolumeName;

impl MacosVolumeName {
    const REPLY_CAPACITY: usize = 1024;
    const REFERENCE_START: usize = 4;
    const OFFSET_END: usize = 8;
    const LENGTH_END: usize = 12;
    const SUCCESS: i32 = 0;
    const NO_OPTIONS: u32 = 0;

    pub(crate) fn read(mount_point: &str) -> Option<String> {
        let path = CString::new(mount_point).ok()?;
        let mut request = Self::request();
        let mut reply = [0_u8; Self::REPLY_CAPACITY];
        let status = unsafe {
            libc::getattrlist(
                path.as_ptr(),
                (&raw mut request).cast(),
                reply.as_mut_ptr().cast(),
                reply.len(),
                Self::NO_OPTIONS,
            )
        };
        (status == Self::SUCCESS)
            .then(|| Self::name(&reply))
            .flatten()
    }

    const fn request() -> libc::attrlist {
        libc::attrlist {
            bitmapcount: libc::ATTR_BIT_MAP_COUNT,
            reserved: 0,
            commonattr: 0,
            volattr: libc::ATTR_VOL_INFO | libc::ATTR_VOL_NAME,
            dirattr: 0,
            fileattr: 0,
            forkattr: 0,
        }
    }

    fn name(reply: &[u8]) -> Option<String> {
        let offset = i32::from_ne_bytes(
            reply[Self::REFERENCE_START..Self::OFFSET_END]
                .try_into()
                .ok()?,
        );
        let length = u32::from_ne_bytes(reply[Self::OFFSET_END..Self::LENGTH_END].try_into().ok()?);
        let start = Self::REFERENCE_START.checked_add(usize::try_from(offset).ok()?)?;
        let bytes = reply.get(start..start.checked_add(usize::try_from(length).ok()?)?)?;
        let text = String::from_utf8_lossy(bytes)
            .trim_end_matches('\0')
            .to_owned();
        (!text.is_empty()).then_some(text)
    }
}
