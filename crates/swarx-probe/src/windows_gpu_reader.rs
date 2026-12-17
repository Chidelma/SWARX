use crate::windows_gpu_query::WindowsGpuQuery;
use crate::{GpuUsage, ProbeError};

#[derive(Debug)]
pub(crate) struct WindowsGpuReader {
    query: Option<WindowsGpuQuery>,
}

impl WindowsGpuReader {
    pub(crate) fn start() -> Self {
        Self {
            query: WindowsGpuQuery::open(),
        }
    }

    pub(crate) fn read(&mut self) -> Result<Option<GpuUsage>, ProbeError> {
        Ok(self.query.as_ref().and_then(WindowsGpuQuery::read))
    }
}
