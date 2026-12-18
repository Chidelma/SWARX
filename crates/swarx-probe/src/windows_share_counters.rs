use std::ptr;

use windows_sys::Win32::System::Performance::{
    PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_RAW_COUNTER_ITEM_W, PdhAddEnglishCounterW,
    PdhCloseQuery, PdhCollectQueryData, PdhGetRawCounterArrayW, PdhOpenQueryW,
};

use crate::DiskCounters;

#[derive(Debug)]
pub(crate) struct WindowsShareCounters {
    query: usize,
    read_counter: usize,
    write_counter: usize,
}

impl WindowsShareCounters {
    const READ_PATH: &'static str = "\\SMB Client Shares(*)\\Read Bytes/sec";
    const WRITE_PATH: &'static str = "\\SMB Client Shares(*)\\Write Bytes/sec";
    const SUCCESS: u32 = 0;
    const SHARE_SEPARATOR: char = '\\';

    pub(crate) fn read(share: &str) -> Option<DiskCounters> {
        let counters = Self::open()?;
        counters.collect()?;
        Some(DiskCounters::new(
            counters.bytes(counters.read_counter, share)?,
            counters.bytes(counters.write_counter, share)?,
        ))
    }

    fn open() -> Option<Self> {
        let mut query = ptr::null_mut();
        Self::succeeded(unsafe { PdhOpenQueryW(ptr::null(), 0, &raw mut query) })?;
        let mut opened = Self {
            query: query as usize,
            read_counter: 0,
            write_counter: 0,
        };
        opened.read_counter = opened.add_counter(Self::READ_PATH)?;
        opened.write_counter = opened.add_counter(Self::WRITE_PATH)?;
        Some(opened)
    }

    fn succeeded(status: u32) -> Option<()> {
        (status == Self::SUCCESS).then_some(())
    }

    fn add_counter(&self, path: &str) -> Option<usize> {
        let wide: Vec<u16> = path.encode_utf16().chain([0]).collect();
        let mut counter = ptr::null_mut();
        let status =
            unsafe { PdhAddEnglishCounterW(self.query as _, wide.as_ptr(), 0, &raw mut counter) };
        Self::succeeded(status).map(|()| counter as usize)
    }

    fn collect(&self) -> Option<()> {
        Self::succeeded(unsafe { PdhCollectQueryData(self.query as _) })
    }

    fn bytes(&self, counter: usize, share: &str) -> Option<u64> {
        let wanted = Self::share_key(share);
        Self::read_items(counter)?
            .iter()
            .filter(|item| Self::is_valid(item))
            .find(|item| Self::share_key(&Self::name_of(item)) == wanted)
            .and_then(|item| u64::try_from(item.RawValue.FirstValue).ok())
    }

    fn read_items(counter: usize) -> Option<Vec<PDH_RAW_COUNTER_ITEM_W>> {
        let mut size = 0_u32;
        let mut count = 0_u32;
        unsafe {
            PdhGetRawCounterArrayW(counter as _, &raw mut size, &raw mut count, ptr::null_mut())
        };
        let item_size = size_of::<PDH_RAW_COUNTER_ITEM_W>();
        let mut items =
            vec![PDH_RAW_COUNTER_ITEM_W::default(); (size as usize).div_ceil(item_size)];
        let status = unsafe {
            PdhGetRawCounterArrayW(
                counter as _,
                &raw mut size,
                &raw mut count,
                items.as_mut_ptr(),
            )
        };
        Self::succeeded(status)?;
        items.truncate(count as usize);
        Some(items)
    }

    fn is_valid(item: &PDH_RAW_COUNTER_ITEM_W) -> bool {
        matches!(
            item.RawValue.CStatus,
            PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA
        )
    }

    fn name_of(item: &PDH_RAW_COUNTER_ITEM_W) -> String {
        if item.szName.is_null() {
            return String::new();
        }
        let length = (0..)
            .take_while(|offset| unsafe { *item.szName.add(*offset) } != 0)
            .count();
        String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(item.szName, length) })
    }

    fn share_key(name: &str) -> String {
        name.trim_start_matches(Self::SHARE_SEPARATOR)
            .to_lowercase()
    }
}

impl Drop for WindowsShareCounters {
    fn drop(&mut self) {
        unsafe { PdhCloseQuery(self.query as _) };
    }
}
