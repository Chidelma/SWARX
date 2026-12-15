use mach2::kern_return::{KERN_SUCCESS, kern_return_t};
use mach2::mach_init::mach_host_self;
use mach2::mach_port::mach_port_deallocate;
use mach2::port::mach_port_t;
use mach2::traps::mach_task_self;

use crate::macos_host_reader::MacosHostReader;
use crate::macos_sysctl::MacosSysctl;
use crate::{MemoryInfo, ProbeError};

pub(crate) struct MacosMemoryReader;

impl MacosMemoryReader {
    const NAME: &'static str = "host_statistics64";
    const PAGE_SIZE_NAME: &'static str = "_SC_PAGESIZE";

    pub(crate) fn read() -> Result<MemoryInfo, ProbeError> {
        let total = MacosSysctl::read_u64(MacosHostReader::MEMORY_NAME)?;
        let page_size = Self::page_size()?;
        let host = unsafe { mach_host_self() };
        let statistics = Self::read_statistics(host);
        Self::release(host);
        let used = Self::used_pages(&statistics?).saturating_mul(page_size);
        Ok(MemoryInfo::new(total, total.saturating_sub(used)))
    }

    fn page_size() -> Result<u64, ProbeError> {
        let size = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        u64::try_from(size).map_err(|_| ProbeError::last_system_error(Self::PAGE_SIZE_NAME))
    }

    fn read_statistics(host: mach_port_t) -> Result<libc::vm_statistics64, ProbeError> {
        let mut statistics: libc::vm_statistics64 = unsafe { std::mem::zeroed() };
        let mut count = libc::HOST_VM_INFO64_COUNT;
        let status = unsafe {
            libc::host_statistics64(
                host,
                libc::HOST_VM_INFO64,
                (&raw mut statistics).cast(),
                &raw mut count,
            )
        };
        Self::check_status(status)?;
        Ok(statistics)
    }

    fn release(host: mach_port_t) {
        unsafe { mach_port_deallocate(mach_task_self(), host) };
    }

    fn check_status(status: kern_return_t) -> Result<(), ProbeError> {
        if status == KERN_SUCCESS {
            return Ok(());
        }
        Err(ProbeError::invalid_value(
            Self::NAME,
            &format!("the kernel returned {status}"),
        ))
    }

    fn used_pages(statistics: &libc::vm_statistics64) -> u64 {
        let app_pages = u64::from(statistics.internal_page_count)
            .saturating_sub(u64::from(statistics.purgeable_count));
        app_pages + u64::from(statistics.wire_count) + u64::from(statistics.compressor_page_count)
    }
}
