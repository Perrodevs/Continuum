use crate::db::Result;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Pressure {
    Normal,
    Warning,
    Critical,
    Unknown,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Sample {
    pub physical_bytes: Option<u64>,
    pub swap_used_bytes: Option<u64>,
    pub pressure: Pressure,
    pub inference_limit: u8,
}

#[cfg(target_os = "macos")]
fn sysctl<T: Default>(name: &std::ffi::CStr) -> Option<T> {
    let mut value = T::default();
    let mut len = std::mem::size_of::<T>();
    // The caller supplies the sysctl's C layout and receives a value only on an exact-size write.
    let status = unsafe {
        libc::sysctlbyname(
            name.as_ptr(),
            (&mut value as *mut T).cast(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    (status == 0 && len == std::mem::size_of::<T>()).then_some(value)
}

pub fn sample() -> Sample {
    #[cfg(target_os = "macos")]
    {
        #[repr(C)]
        #[derive(Default)]
        struct Swap {
            total: u64,
            available: u64,
            used: u64,
            page_size: u32,
            encrypted: u32,
        }
        let pressure = match sysctl::<libc::c_int>(c"kern.memorystatus_vm_pressure_level") {
            Some(1) => Pressure::Normal,
            Some(2) => Pressure::Warning,
            Some(4) => Pressure::Critical,
            _ => Pressure::Unknown,
        };
        Sample {
            physical_bytes: sysctl(c"hw.memsize"),
            swap_used_bytes: sysctl::<Swap>(c"vm.swapusage").map(|s| s.used),
            pressure,
            inference_limit: 1,
        }
    }
    #[cfg(not(target_os = "macos"))]
    Sample {
        physical_bytes: None,
        swap_used_bytes: None,
        pressure: Pressure::Unknown,
        inference_limit: 1,
    }
}

pub fn admit(sample: &Sample, guest_running: bool) -> Result<()> {
    if guest_running {
        return Err("Wait for the offline guest execution to settle before running a role.".into());
    }
    match sample.pressure {
        Pressure::Warning | Pressure::Critical => {
            Err("macOS reports elevated memory pressure. Goal paused before inference.".into())
        }
        Pressure::Normal | Pressure::Unknown => Ok(()),
    }
}

#[cfg(test)]
#[test]
fn admission_rejects_overlap_and_elevated_pressure() {
    let mut sample = Sample {
        physical_bytes: None,
        swap_used_bytes: None,
        pressure: Pressure::Normal,
        inference_limit: 1,
    };
    assert!(admit(&sample, false).is_ok());
    assert!(admit(&sample, true).is_err());
    sample.pressure = Pressure::Critical;
    assert!(admit(&sample, false).is_err());
}
