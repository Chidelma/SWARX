use mach2::kern_return::{KERN_SUCCESS, kern_return_t};
use mach2::mach_init::mach_host_self;
use mach2::mach_port::mach_port_deallocate;
use mach2::port::mach_port_t;
use mach2::traps::mach_task_self;

use crate::{CpuTimes, ProbeError};

pub(crate) struct MacosCpuReader;

impl MacosCpuReader {
    const NAME: &'static str = "host_statistics";

    pub(crate) fn read() -> Result<CpuTimes, ProbeError> {
        let host = unsafe { mach_host_self() };
        let load = Self::read_load(host);
        Self::release(host);
        Ok(Self::to_times(load?))
    }

    fn read_load(host: mach_port_t) -> Result<libc::host_cpu_load_info, ProbeError> {
        let mut load: libc::host_cpu_load_info = unsafe { std::mem::zeroed() };
        let mut count = libc::HOST_CPU_LOAD_INFO_COUNT;
        let status = unsafe {
            libc::host_statistics(
                host,
                libc::HOST_CPU_LOAD_INFO,
                (&raw mut load).cast(),
                &raw mut count,
            )
        };
        Self::check_status(status)?;
        Ok(load)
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

    fn to_times(load: libc::host_cpu_load_info) -> CpuTimes {
        let [user, system, idle, nice] = load.cpu_ticks;
        CpuTimes::new(
            u64::from(user) + u64::from(nice),
            u64::from(system),
            u64::from(idle),
        )
    }
}
