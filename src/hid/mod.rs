pub mod bt_power;
pub mod device;
pub mod enumerate;
pub mod hotplug;

use thiserror::Error;

pub use bt_power::{
    bth_addr_to_mac, disconnect_bluetooth_device, disconnect_bluetooth_device_quiet,
    mac_to_bth_addr,
};
pub use device::{CancelHandle, DualSenseDevice, DualSenseWriteHandle, ReadOutcome};
pub use enumerate::{DeviceInfo, enumerate_dualsense_devices, inspect_hid_path};
pub use hotplug::{HotPlugEvent, HotPlugMonitor};

#[derive(Debug, Error)]
pub enum HidError {
    #[error("Win32 API {0} 调用失败，HRESULT/错误码 0x{1:08X}")]
    Win32(&'static str, u32),
    #[error("{0} 中的系统错误：代码 {1}")]
    Os(&'static str, u32),
    #[error("CfgMgr32 {0} 调用失败，CONFIGRET 0x{1:08X}")]
    ConfigManager(&'static str, u32),
    #[error("HID 报告长度越界（input={input}，output={output}）")]
    ReportSizeOutOfBounds { input: usize, output: usize },
}
