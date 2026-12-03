use std::ffi::c_void;

use tracing::{debug, info, warn};
use windows::Win32::Devices::Bluetooth::{
    BLUETOOTH_FIND_RADIO_PARAMS, BluetoothFindFirstRadio, BluetoothFindNextRadio,
    BluetoothFindRadioClose,
};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::IO::DeviceIoControl;

/// `CTL_CODE(FILE_DEVICE_BLUETOOTH, 0x003, METHOD_BUFFERED, FILE_ANY_ACCESS)`
const IOCTL_BTH_DISCONNECT_DEVICE: u32 = 0x0041_000C;

/// Converts a standard MSB-first 6-byte MAC address (`[b0, b1, b2, b3, b4, b5]`)
/// into Windows' `BTH_ADDR` (`u64`) representation.
#[inline]
pub fn mac_to_bth_addr(mac: [u8; 6]) -> u64 {
    ((mac[0] as u64) << 40)
        | ((mac[1] as u64) << 32)
        | ((mac[2] as u64) << 24)
        | ((mac[3] as u64) << 16)
        | ((mac[4] as u64) << 8)
        | (mac[5] as u64)
}

/// Converts Windows' `BTH_ADDR` (`u64`) representation back into a standard MSB-first
/// 6-byte MAC address (`[b0, b1, b2, b3, b4, b5]`).
#[inline]
pub fn bth_addr_to_mac(addr: u64) -> [u8; 6] {
    [
        ((addr >> 40) & 0xFF) as u8,
        ((addr >> 32) & 0xFF) as u8,
        ((addr >> 24) & 0xFF) as u8,
        ((addr >> 16) & 0xFF) as u8,
        ((addr >> 8) & 0xFF) as u8,
        (addr & 0xFF) as u8,
    ]
}

/// Disconnects a Bluetooth device by its 6-byte MAC address via `IOCTL_BTH_DISCONNECT_DEVICE`
/// on every local Windows Bluetooth radio.
///
/// Dropping the ACL link causes a DualSense / DualSense Edge controller to power itself off
/// immediately to conserve battery (or switch cleanly to wired mode when plugged into USB).
pub fn disconnect_bluetooth_device(mac: [u8; 6]) -> Result<(), String> {
    disconnect_bluetooth_device_inner(mac, true)
}

/// Best-effort Bluetooth disconnect that logs at `debug` level instead of `warn` when the
/// device is already disconnected or no local Bluetooth radio accepts the disconnect.
pub fn disconnect_bluetooth_device_quiet(mac: [u8; 6]) -> Result<(), String> {
    disconnect_bluetooth_device_inner(mac, false)
}

fn disconnect_bluetooth_device_inner(mac: [u8; 6], warn_on_failure: bool) -> Result<(), String> {
    if mac == [0; 6] {
        return Err("Bluetooth MAC address unavailable".to_owned());
    }
    let mut bth_addr = mac_to_bth_addr(mac);
    let params = BLUETOOTH_FIND_RADIO_PARAMS {
        dwSize: std::mem::size_of::<BLUETOOTH_FIND_RADIO_PARAMS>() as u32,
    };

    let mut radio = HANDLE::default();
    let find_handle = unsafe { BluetoothFindFirstRadio(&params, &mut radio) }
        .map_err(|e| format!("No Bluetooth radio found: {e}"))?;

    let mut disconnected = false;
    loop {
        if !radio.is_invalid() {
            let mut bytes_returned: u32 = 0;
            let ok = unsafe {
                DeviceIoControl(
                    radio,
                    IOCTL_BTH_DISCONNECT_DEVICE,
                    Some((&mut bth_addr as *mut u64).cast::<c_void>()),
                    std::mem::size_of::<u64>() as u32,
                    None,
                    0,
                    Some(&mut bytes_returned),
                    None,
                )
            };
            unsafe {
                let _ = CloseHandle(radio);
            }
            if ok.is_ok() {
                disconnected = true;
                info!(
                    mac = format!(
                        "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
                        mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]
                    ),
                    "Disconnected Bluetooth controller via IOCTL_BTH_DISCONNECT_DEVICE"
                );
                break;
            }
        }

        radio = HANDLE::default();
        if unsafe { BluetoothFindNextRadio(find_handle, &mut radio) }.is_err() {
            break;
        }
    }

    unsafe {
        let _ = BluetoothFindRadioClose(find_handle);
    }

    if disconnected {
        Ok(())
    } else {
        let mac_str = format!(
            "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
            mac[0], mac[1], mac[2], mac[3], mac[4], mac[5]
        );
        if warn_on_failure {
            warn!(
                mac = %mac_str,
                "IOCTL_BTH_DISCONNECT_DEVICE did not succeed on any local Bluetooth radio"
            );
        } else {
            debug!(
                mac = %mac_str,
                "IOCTL_BTH_DISCONNECT_DEVICE did not succeed on any local Bluetooth radio"
            );
        }
        Err("Failed to disconnect Bluetooth device".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mac_to_bth_addr_packs_msb_first() {
        let mac = [0xAA, 0xBB, 0xCC, 0xDD, 0xEE, 0xFF];
        let packed = mac_to_bth_addr(mac);
        assert_eq!(packed, 0x0000_AABB_CCDD_EEFF);
        assert_eq!(bth_addr_to_mac(packed), mac);
        assert_eq!(bth_addr_to_mac(mac_to_bth_addr([0; 6])), [0; 6]);
    }

    #[test]
    fn zero_mac_is_rejected() {
        assert!(disconnect_bluetooth_device([0; 6]).is_err());
        assert!(disconnect_bluetooth_device_quiet([0; 6]).is_err());
    }
}
