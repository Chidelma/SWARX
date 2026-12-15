use mach2::kern_return::{KERN_SUCCESS, kern_return_t};
use mach2::mach_init::mach_host_self;
use mach2::mach_port::mach_port_deallocate;
use mach2::port::mach_port_t;
use mach2::traps::mach_task_self;
use mach2::vm::mach_vm_deallocate;
use std::{ptr, slice};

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

    pub(crate) fn read_cores() -> Result<Vec<CpuTimes>, ProbeError> {
        let host = unsafe { mach_host_self() };
        let cores = Self::read_processor_info(host);
        Self::release(host);
        cores
    }

    fn read_processor_info(host: mach_port_t) -> Result<Vec<CpuTimes>, ProbeError> {
        let mut count: libc::natural_t = 0;
        let mut info: libc::processor_info_array_t = ptr::null_mut();
        let mut info_count: libc::mach_msg_type_number_t = 0;
        let status = unsafe {
            libc::host_processor_info(
                host,
                libc::PROCESSOR_CPU_LOAD_INFO,
                &raw mut count,
                &raw mut info,
                &raw mut info_count,
            )
        };
        Self::check_status(status)?;
        let cores = Self::core_times(info, count);
        Self::release_info(info, info_count);
        Ok(cores)
    }

    fn core_times(info: libc::processor_info_array_t, count: u32) -> Vec<CpuTimes> {
        let loads = unsafe {
            slice::from_raw_parts(info.cast::<libc::processor_cpu_load_info>(), count as usize)
        };
        loads
            .iter()
            .map(|load| Self::ticks_to_times(load.cpu_ticks))
            .collect()
    }

    fn release_info(info: libc::processor_info_array_t, info_count: u32) {
        let size = u64::from(info_count) * size_of::<libc::integer_t>() as u64;
        unsafe { mach_vm_deallocate(mach_task_self(), info as u64, size) };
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
        Self::ticks_to_times(load.cpu_ticks)
    }

    fn ticks_to_times(ticks: [u32; 4]) -> CpuTimes {
        let [user, system, idle, nice] = ticks;
        CpuTimes::new(
            u64::from(user) + u64::from(nice),
            u64::from(system),
            u64::from(idle),
        )
    }
}
