use std::ptr;

use windows_sys::Win32::System::Performance::{
    PDH_CSTATUS_NEW_DATA, PDH_CSTATUS_VALID_DATA, PDH_FMT_COUNTERVALUE_ITEM_W, PDH_FMT_DOUBLE,
    PdhAddEnglishCounterW, PdhCloseQuery, PdhCollectQueryData, PdhGetFormattedCounterArrayW,
    PdhOpenQueryW,
};

use crate::GpuUsage;

#[derive(Debug)]
pub(crate) struct WindowsGpuQuery {
    query: usize,
    engine_counter: usize,
    memory_counter: usize,
}

impl WindowsGpuQuery {
    const ENGINE_PATH: &'static str = "\\GPU Engine(*engtype_3D)\\Utilization Percentage";
    const MEMORY_PATH: &'static str = "\\GPU Adapter Memory(*)\\Dedicated Usage";
    const SUCCESS: u32 = 0;
    const PERCENT: f64 = 100.0;

    pub(crate) fn open() -> Option<Self> {
        let mut query = ptr::null_mut();
        let status = unsafe { PdhOpenQueryW(ptr::null(), 0, &raw mut query) };
        Self::succeeded(status)?;
        let mut opened = Self {
            query: query as usize,
            engine_counter: 0,
            memory_counter: 0,
        };
        opened.engine_counter = opened.add_counter(Self::ENGINE_PATH)?;
        opened.memory_counter = opened.add_counter(Self::MEMORY_PATH)?;
        opened.collect()?;
        Some(opened)
    }

    pub(crate) fn read(&self) -> Option<GpuUsage> {
        self.collect()?;
        let percent = self.sum(self.engine_counter)?;
        let memory = self.sum(self.memory_counter).map(|bytes| bytes as u64);
        Some(GpuUsage::new(
            (percent / Self::PERCENT).clamp(0.0, 1.0),
            memory,
        ))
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

    fn sum(&self, counter: usize) -> Option<f64> {
        let items = Self::read_items(counter)?;
        let values: Vec<f64> = items.iter().filter_map(Self::value_of).collect();
        Self::total(&values)
    }

    fn read_items(counter: usize) -> Option<Vec<PDH_FMT_COUNTERVALUE_ITEM_W>> {
        let mut size = 0_u32;
        let mut count = 0_u32;
        unsafe {
            PdhGetFormattedCounterArrayW(
                counter as _,
                PDH_FMT_DOUBLE,
                &raw mut size,
                &raw mut count,
                ptr::null_mut(),
            )
        };
        let item_size = size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>();
        let mut items =
            vec![PDH_FMT_COUNTERVALUE_ITEM_W::default(); (size as usize).div_ceil(item_size)];
        let status = unsafe {
            PdhGetFormattedCounterArrayW(
                counter as _,
                PDH_FMT_DOUBLE,
                &raw mut size,
                &raw mut count,
                items.as_mut_ptr(),
            )
        };
        Self::succeeded(status)?;
        items.truncate(count as usize);
        Some(items)
    }

    fn value_of(item: &PDH_FMT_COUNTERVALUE_ITEM_W) -> Option<f64> {
        let status = item.FmtValue.CStatus;
        matches!(status, PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA)
            .then(|| unsafe { item.FmtValue.Anonymous.doubleValue })
    }

    fn total(values: &[f64]) -> Option<f64> {
        if values.is_empty() {
            return None;
        }
        Some(values.iter().sum())
    }
}

impl Drop for WindowsGpuQuery {
    fn drop(&mut self) {
        unsafe { PdhCloseQuery(self.query as _) };
    }
}
