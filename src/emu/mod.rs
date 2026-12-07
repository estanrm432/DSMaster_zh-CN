pub mod audio_device;
pub mod dualsense;
pub mod mapping;
pub mod vigem;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use self::dualsense::{UsbipDualSenseTarget, VirtualDualSenseConfig};
use self::vigem::VigemClient;
use crate::engine::processing::ProcessedInput;
use crate::protocol::constants::DS_INPUT_REPORT_USB_SIZE;
use crate::protocol::{ParsedOutputReport, encode_usb_input_report};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum EmulationMode {
    None,
    #[default]
    Xbox360,
    DualShock4,
    DualSense,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FeedbackState {
    /// Rumble motor intensities as `(large_motor, small_motor)`.
    pub rumble: Option<(u8, u8)>,
    pub lightbar_rgb: Option<[u8; 3]>,
    pub player_leds: Option<u8>,
    pub left_trigger_raw: Option<[u8; 11]>,
    pub right_trigger_raw: Option<[u8; 11]>,
}

impl From<ParsedOutputReport> for FeedbackState {
    #[inline]
    fn from(r: ParsedOutputReport) -> Self {
        Self {
            rumble: r.rumble,
            lightbar_rgb: r.lightbar_rgb,
            player_leds: r.player_leds,
            left_trigger_raw: r.left_trigger_raw,
            right_trigger_raw: r.right_trigger_raw,
        }
    }
}

#[derive(Debug, Error)]
pub enum EmuError {
    #[error("未找到 ViGEmBus 驱动，请先安装 Nefarius ViGEmBus")]
    DriverNotFound,
    #[error("ViGEmBus 版本不匹配或被拒绝")]
    IncompatibleVersion,
    #[error("没有可用的 ViGEmBus 目标序列号槽位")]
    NoFreeSlot,
    #[error("虚拟 DualSense 后端错误：{0}")]
    VirtualDualSense(String),
    #[error("Win32 API {0} 调用失败，错误码 0x{1:08X}")]
    Win32(&'static str, u32),
    #[error("{0} 中的系统错误：代码 {1}")]
    Os(&'static str, u32),
}

pub trait VirtualController: Send {
    fn submit(&mut self, input: &ProcessedInput) -> Result<(), EmuError>;
    fn poll_feedback(&mut self) -> Option<FeedbackState>;
}

/// Transport-agnostic container of available virtual controller backends shared across sessions.
#[derive(Clone, Default)]
pub struct EmuBackends {
    pub vigem: Option<VigemClient>,
}

impl EmuBackends {
    /// Spawns a Virtual DualSense target via the configured USB/IP (`usbip-win2`) backend.
    pub fn spawn_dualsense(
        &self,
        config: VirtualDualSenseConfig,
    ) -> Result<Box<dyn VirtualController>, EmuError> {
        let target = UsbipDualSenseTarget::spawn(config).map_err(EmuError::VirtualDualSense)?;
        Ok(Box::new(target))
    }
}

impl VirtualController for UsbipDualSenseTarget {
    #[inline]
    fn submit(&mut self, input: &ProcessedInput) -> Result<(), EmuError> {
        let mut report = [0u8; DS_INPUT_REPORT_USB_SIZE];
        let raw = input.to_raw_input_state();
        encode_usb_input_report(&raw, &mut report);
        self.submit_report(&report);
        Ok(())
    }

    #[inline]
    fn poll_feedback(&mut self) -> Option<FeedbackState> {
        UsbipDualSenseTarget::poll_feedback(self).map(FeedbackState::from)
    }
}
