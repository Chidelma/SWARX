use std::ffi::{CStr, c_char};

use core_foundation_sys::base::{
    CFAllocatorRef, CFGetTypeID, CFRelease, CFTypeRef, kCFAllocatorDefault,
};
use core_foundation_sys::dictionary::{
    CFDictionaryGetValue, CFDictionaryRef, CFMutableDictionaryRef,
};
use core_foundation_sys::number::{
    CFBooleanGetTypeID, CFBooleanGetValue, CFNumberGetTypeID, CFNumberGetValue, kCFNumberSInt64Type,
};
use core_foundation_sys::string::{
    CFStringCreateWithCString, CFStringGetCString, CFStringGetTypeID, CFStringRef,
    kCFStringEncodingUTF8,
};

use crate::ProbeError;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOServiceMatching(name: *const c_char) -> CFMutableDictionaryRef;
    fn IOServiceGetMatchingServices(
        main_port: u32,
        matching: CFDictionaryRef,
        iterator: *mut u32,
    ) -> i32;
    fn IOIteratorNext(iterator: u32) -> u32;
    fn IOObjectRelease(object: u32) -> i32;
    fn IORegistryEntryCreateCFProperty(
        entry: u32,
        key: CFStringRef,
        allocator: CFAllocatorRef,
        options: u32,
    ) -> CFTypeRef;
}

pub(crate) struct MacosIoRegistry;

impl MacosIoRegistry {
    const DEFAULT_MAIN_PORT: u32 = 0;
    const NO_OBJECT: u32 = 0;
    const NO_OPTIONS: u32 = 0;
    const SUCCESS: i32 = 0;
    const TEXT_CAPACITY: usize = 256;

    pub(crate) fn matching_services(class: &CStr) -> Result<u32, ProbeError> {
        let mut iterator = Self::NO_OBJECT;
        let status = unsafe {
            let matching = IOServiceMatching(class.as_ptr());
            IOServiceGetMatchingServices(Self::DEFAULT_MAIN_PORT, matching, &raw mut iterator)
        };
        Self::check_status(status, class)?;
        Ok(iterator)
    }

    pub(crate) fn next_service(iterator: u32) -> Option<u32> {
        let service = unsafe { IOIteratorNext(iterator) };
        (service != Self::NO_OBJECT).then_some(service)
    }

    pub(crate) fn release(object: u32) {
        unsafe { IOObjectRelease(object) };
    }

    pub(crate) fn copy_property(entry: u32, key: &CStr) -> CFTypeRef {
        let name = Self::create_string(key);
        let value = unsafe {
            IORegistryEntryCreateCFProperty(entry, name, kCFAllocatorDefault, Self::NO_OPTIONS)
        };
        unsafe { CFRelease(name.cast()) };
        value
    }

    pub(crate) fn release_value(value: CFTypeRef) {
        if !value.is_null() {
            unsafe { CFRelease(value) };
        }
    }

    pub(crate) fn property_number(entry: u32, key: &CStr) -> i64 {
        let value = Self::copy_property(entry, key);
        let number = Self::number_value(value);
        Self::release_value(value);
        number
    }

    pub(crate) fn property_number_if_present(entry: u32, key: &CStr) -> Option<i64> {
        let value = Self::copy_property(entry, key);
        let number = Self::has_type(value, unsafe { CFNumberGetTypeID() })
            .then(|| Self::number_value(value));
        Self::release_value(value);
        number
    }

    pub(crate) fn property_text(entry: u32, key: &CStr) -> Option<String> {
        let value = Self::copy_property(entry, key);
        let text = Self::text_value(value);
        Self::release_value(value);
        text
    }

    pub(crate) fn property_flag(entry: u32, key: &CStr) -> bool {
        let value = Self::copy_property(entry, key);
        let flag = Self::flag_value(value);
        Self::release_value(value);
        flag
    }

    pub(crate) fn dictionary_number(dictionary: CFDictionaryRef, key: &CStr) -> i64 {
        let name = Self::create_string(key);
        let value = unsafe { CFDictionaryGetValue(dictionary, name.cast()) };
        unsafe { CFRelease(name.cast()) };
        Self::number_value(value)
    }

    fn check_status(status: i32, class: &CStr) -> Result<(), ProbeError> {
        if status == Self::SUCCESS {
            return Ok(());
        }
        Err(ProbeError::invalid_value(
            &class.to_string_lossy(),
            &format!("IOKit returned error {status}"),
        ))
    }

    fn number_value(value: CFTypeRef) -> i64 {
        if !Self::has_type(value, unsafe { CFNumberGetTypeID() }) {
            return 0;
        }
        let mut number = 0_i64;
        unsafe { CFNumberGetValue(value.cast(), kCFNumberSInt64Type, (&raw mut number).cast()) };
        number
    }

    fn text_value(value: CFTypeRef) -> Option<String> {
        if !Self::has_type(value, unsafe { CFStringGetTypeID() }) {
            return None;
        }
        let mut buffer = [0 as c_char; Self::TEXT_CAPACITY];
        let copied = unsafe {
            CFStringGetCString(
                value.cast(),
                buffer.as_mut_ptr(),
                buffer.len() as isize,
                kCFStringEncodingUTF8,
            )
        };
        (copied != 0).then(|| {
            unsafe { CStr::from_ptr(buffer.as_ptr()) }
                .to_string_lossy()
                .into_owned()
        })
    }

    fn flag_value(value: CFTypeRef) -> bool {
        if !Self::has_type(value, unsafe { CFBooleanGetTypeID() }) {
            return false;
        }
        unsafe { CFBooleanGetValue(value.cast()) }
    }

    fn has_type(value: CFTypeRef, type_id: usize) -> bool {
        !value.is_null() && unsafe { CFGetTypeID(value) } == type_id
    }

    fn create_string(text: &CStr) -> CFStringRef {
        unsafe {
            CFStringCreateWithCString(kCFAllocatorDefault, text.as_ptr(), kCFStringEncodingUTF8)
        }
    }
}
