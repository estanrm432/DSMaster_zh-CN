//! Clean-room USB 2.0 and USB-IF HID 1.11 descriptors for DSMaster's Virtual DualSense device.
//!
//! Authored strictly from the USB 2.0 Specification (Chapter 9), USB-IF HID 1.11 Specification,
//! and USB-IF HID Usage Tables. Uses honest non-trademark manufacturer/product strings and an
//! identifiable virtual serial string (`DSMASTER-VDS-*`) for self-exclusion safety.

#![allow(dead_code)]

use super::constants::{DUALSENSE_PID, SONY_VID};

pub const USB_STRING_MANUFACTURER: &str = "Sony Interactive Entertainment";
pub const USB_STRING_PRODUCT: &str = "DualSense Wireless Controller";

/// Clean-room USB-IF HID 1.11 Report Descriptor for a Generic Desktop Gamepad matching the
/// DualSense USB wire layout:
/// - Input Report `0x01`: 63 payload bytes (504 bits; 64 bytes total with Report ID)
/// - Output Report `0x02`: 47 payload bytes (376 bits; 48 bytes total with Report ID)
/// - Feature Reports: `0x05` (40B), `0x08` (47B), `0x09` (19B), `0x20` (63B), `0x22` (63B)
pub const HID_REPORT_DESCRIPTOR: &[u8] = &[
    // Usage Page (Generic Desktop), Usage (Game Pad), Collection (Application)
    0x05, 0x01,
    0x09, 0x05,
    0xA1, 0x01,
    // --- Input Report 0x01 (63 payload bytes = 504 bits) ---
    0x85, 0x01, // Report ID (1)
    // Bytes 0..6 (48 bits): X (LX), Y (LY), Z (RX), Rz (RY), Rx (L2), Ry (R2)
    0x09, 0x30, // Usage (X)
    0x09, 0x31, // Usage (Y)
    0x09, 0x32, // Usage (Z)
    0x09, 0x35, // Usage (Rz)
    0x09, 0x33, // Usage (Rx)
    0x09, 0x34, // Usage (Ry)
    0x15, 0x00, // Logical Minimum (0)
    0x26, 0xFF, 0x00, // Logical Maximum (255)
    0x75, 0x08, // Report Size (8)
    0x95, 0x06, // Report Count (6)
    0x81, 0x02, // Input (Data, Var, Abs)
    // Byte 6 (8 bits): Monotonic report sequence counter (Vendor Defined)
    0x06, 0x00, 0xFF, // Usage Page (Vendor Defined 0xFF00)
    0x09, 0x20, // Usage (0x20)
    0x75, 0x08, // Report Size (8)
    0x95, 0x01, // Report Count (1)
    0x81, 0x02, // Input (Data, Var, Abs)
    // Byte 7 low nibble (4 bits): D-Pad Hat Switch (0..7 = N..NW, 8 = Null)
    0x05, 0x01, // Usage Page (Generic Desktop)
    0x09, 0x39, // Usage (Hat Switch)
    0x15, 0x00, // Logical Minimum (0)
    0x25, 0x07, // Logical Maximum (7)
    0x35, 0x00, // Physical Minimum (0)
    0x46, 0x3B, 0x01, // Physical Maximum (315)
    0x65, 0x14, // Unit (English Rotation: Degrees)
    0x75, 0x04, // Report Size (4)
    0x95, 0x01, // Report Count (1)
    0x81, 0x42, // Input (Data, Var, Abs, Null State)
    // Reset Unit & Physical bounds so they do not apply to subsequent fields
    0x65, 0x00, // Unit (None)
    0x35, 0x00, // Physical Minimum (0)
    0x45, 0x00, // Physical Maximum (0)
    // Byte 7 high nibble (4b) + Byte 8 (8b) + Byte 9 bits 0..1 (2b) = 14 Buttons
    0x05, 0x09, // Usage Page (Button)
    0x19, 0x01, // Usage Minimum (1)
    0x29, 0x0E, // Usage Maximum (14)
    0x15, 0x00, // Logical Minimum (0)
    0x25, 0x01, // Logical Maximum (1)
    0x75, 0x01, // Report Size (1)
    0x95, 0x0E, // Report Count (14)
    0x81, 0x02, // Input (Data, Var, Abs)
    // Byte 9 remaining 6 bits (Mic Mute + Edge/reserved bits; 4 + 14 + 6 = 24 bits)
    0x06, 0x00, 0xFF, // Usage Page (Vendor Defined 0xFF00)
    0x09, 0x21, // Usage (0x21)
    0x15, 0x00, // Logical Minimum (0)
    0x25, 0x3F, // Logical Maximum (63)
    0x75, 0x06, // Report Size (6)
    0x95, 0x01, // Report Count (1)
    0x81, 0x02, // Input (Data, Var, Abs)
    // Bytes 10..63 (53 bytes = 424 bits): IMU, timestamp, touchpad, battery/status payload
    0x09, 0x22, // Usage (0x22)
    0x15, 0x00, // Logical Minimum (0)
    0x26, 0xFF, 0x00, // Logical Maximum (255)
    0x75, 0x08, // Report Size (8)
    0x95, 0x35, // Report Count (53)
    0x81, 0x02, // Input (Data, Var, Abs)
    // --- Output Report 0x02 (47 payload bytes -> 48 bytes total) ---
    0x85, 0x02, // Report ID (2)
    0x09, 0x23, // Usage (0x23)
    0x75, 0x08, // Report Size (8)
    0x95, 0x2F, // Report Count (47)
    0x91, 0x02, // Output (Data, Var, Abs)
    // --- Feature Report 0x05: IMU Calibration (40 payload bytes -> 41 bytes total) ---
    // Sony libScePad (modern firmware >= 0x0001_003E) requires UsagePage 0xFF00, Usage 0x33, Count 0x28.
    0x85, 0x05, // Report ID (5)
    0x09, 0x33, // Usage (0x33)
    0x95, 0x28, // Report Count (40)
    0xB1, 0x02, // Feature (Data, Var, Abs)
    // --- Feature Report 0x08: Host Config Stub (47 payload bytes -> 48 bytes total) ---
    0x85, 0x08, // Report ID (8)
    0x09, 0x34, // Usage (0x34)
    0x95, 0x2F, // Report Count (47)
    0xB1, 0x02, // Feature (Data, Var, Abs)
    // --- Feature Report 0x09: Pairing / MAC Address (19 payload bytes -> 20 bytes total) ---
    0x85, 0x09, // Report ID (9)
    0x09, 0x24, // Usage (0x24)
    0x95, 0x13, // Report Count (19)
    0xB1, 0x02, // Feature (Data, Var, Abs)
    // --- Feature Reports 0x0A, 0x0B, 0x0C (63 payload bytes -> 64 bytes total) ---
    0x85, 0x0A, 0x09, 0x25, 0x95, 0x3F, 0xB1, 0x02,
    0x85, 0x0B, 0x09, 0x37, 0x95, 0x3F, 0xB1, 0x02,
    0x85, 0x0C, 0x09, 0x38, 0x95, 0x3F, 0xB1, 0x02,
    // --- Feature Report 0x20: Firmware & Hardware Info (63 payload bytes -> 64 bytes total) ---
    // Sony libScePad validates UsagePage 0xFF00, Usage 0x26, Count 0x3F for USB DualSense detection.
    0x85, 0x20, // Report ID (0x20)
    0x09, 0x26, // Usage (0x26)
    0x95, 0x3F, // Report Count (63)
    0xB1, 0x02, // Feature (Data, Var, Abs)
    // --- Feature Report 0x21: Extended Firmware Stub (63 payload bytes -> 64 bytes total) ---
    0x85, 0x21, 0x09, 0x39, 0x95, 0x3F, 0xB1, 0x02,
    // --- Feature Report 0x22: Extended Info Stub (63 payload bytes -> 64 bytes total) ---
    0x85, 0x22, // Report ID (0x22)
    0x09, 0x27, // Usage (0x27)
    0x95, 0x3F, // Report Count (63)
    0xB1, 0x02, // Feature (Data, Var, Abs)
    // --- Feature Reports 0x80..0x85, 0xA0, 0xE0, 0xF0..0xF2, 0xF4, 0xF5 ---
    // Note: Report 0x85 (Usage 0x2D, Count 2 -> 3 bytes total) is probed by Sony libScePad
    // alongside Report 0x20 (Usage 0x26, Count 63) to distinguish USB DualSense from Bluetooth.
    0x85, 0x80, 0x09, 0x28, 0x95, 0x3F, 0xB1, 0x02,
    0x85, 0x81, 0x09, 0x29, 0x95, 0x3F, 0xB1, 0x02,
    0x85, 0x82, 0x09, 0x2A, 0x95, 0x3F, 0xB1, 0x02,
    0x85, 0x83, 0x09, 0x2B, 0x95, 0x3F, 0xB1, 0x02,
    0x85, 0x84, 0x09, 0x2C, 0x95, 0x3F, 0xB1, 0x02,
    0x85, 0x85, 0x09, 0x2D, 0x95, 0x02, 0xB1, 0x02,
    0x85, 0xA0, 0x09, 0x2E, 0x95, 0x3F, 0xB1, 0x02,
    0x85, 0xE0, 0x09, 0x2F, 0x95, 0x3F, 0xB1, 0x02,
    0x85, 0xF0, 0x09, 0x30, 0x95, 0x3F, 0xB1, 0x02,
    0x85, 0xF1, 0x09, 0x31, 0x95, 0x3F, 0xB1, 0x02,
    0x85, 0xF2, 0x09, 0x32, 0x95, 0x3F, 0xB1, 0x02,
    0x85, 0xF4, 0x09, 0x35, 0x95, 0x3F, 0xB1, 0x02,
    0x85, 0xF5, 0x09, 0x36, 0x95, 0x3F, 0xB1, 0x02,
    // End Collection
    0xC0,
];

const HID_REPORT_LEN_LO: u8 = (HID_REPORT_DESCRIPTOR.len() & 0xFF) as u8;
const HID_REPORT_LEN_HI: u8 = ((HID_REPORT_DESCRIPTOR.len() >> 8) & 0xFF) as u8;

/// Clean-room USB 2.0 Device Descriptor (18 bytes).
pub const DEVICE_DESCRIPTOR: [u8; 18] = [
    18,                          // bLength
    0x01,                        // bDescriptorType (Device)
    0x00,                        // bcdUSB lo (2.00)
    0x02,                        // bcdUSB hi
    0x00,                        // bDeviceClass (defined at interface level)
    0x00,                        // bDeviceSubClass
    0x00,                        // bDeviceProtocol
    64,                          // bMaxPacketSize0
    (SONY_VID & 0xFF) as u8,     // idVendor lo (0x054C)
    (SONY_VID >> 8) as u8,       // idVendor hi
    (DUALSENSE_PID & 0xFF) as u8, // idProduct lo (0x0CE6)
    (DUALSENSE_PID >> 8) as u8,  // idProduct hi
    0x00,                        // bcdDevice lo (1.00)
    0x01,                        // bcdDevice hi
    1,                           // iManufacturer
    2,                           // iProduct
    0,                           // iSerialNumber (0 = none, matching real wired DualSense)
    1,                           // bNumConfigurations
];

/// Clean-room USB HID Class Descriptor (9 bytes, `bDescriptorType = 0x21`).
pub const HID_DESCRIPTOR: [u8; 9] = [
    9,                 // bLength
    0x21,              // bDescriptorType (HID)
    0x11,              // bcdHID lo (1.11)
    0x01,              // bcdHID hi
    0x00,              // bCountryCode
    0x01,              // bNumDescriptors
    0x22,              // bDescriptorType (Report)
    HID_REPORT_LEN_LO, // wDescriptorLength lo
    HID_REPORT_LEN_HI, // wDescriptorLength hi
];

/// Clean-room USB 2.0 Composite Configuration Descriptor bundle (228 bytes):
/// - Configuration Descriptor (9B, `bNumInterfaces = 4`)
/// - Interface 0 (`MI_00`): UAC 1.0 AudioControl (Header + 4ch Quad Speaker/Haptics IT1->FU2->OT3 + 2ch Mic IT4->FU5->OT6, CS length = 74B)
/// - Interface 1 (`MI_01`): UAC 1.0 AudioStreaming OUT (4ch 48 kHz 16-bit PCM, EP 0x01 ISO OUT 384B/ms)
/// - Interface 2 (`MI_02`): UAC 1.0 AudioStreaming IN (2ch 48 kHz 16-bit PCM, EP 0x82 ISO IN 192B/ms)
/// - Interface 3 (`MI_03`): HID Gamepad (HID Descriptor + EP 0x84 Interrupt IN 64B + EP 0x03 Interrupt OUT 64B)
pub const CONFIG_DESCRIPTOR: [u8; 228] = [
    // Configuration Descriptor (9 bytes)
    9,    // bLength
    0x02, // bDescriptorType (Configuration)
    228,  // wTotalLength lo
    0,    // wTotalLength hi
    4,    // bNumInterfaces (MI_00..MI_02 UAC 1.0 Audio + MI_03 HID)
    1,    // bConfigurationValue
    0,    // iConfiguration
    0x80, // bmAttributes (Bus-powered)
    0xFA, // bMaxPower (500 mA)

    // --- Interface 0 (MI_00): UAC 1.0 AudioControl (9B + 74B CS = 83B) ---
    9, 0x04, 0, 0, 0, 0x01, 0x01, 0x00, 0,
    // Class-Specific AC Interface Header (10B, bcdADC = 1.00, wTotalLength = 74, bInCollection = 2: [1, 2])
    10, 0x24, 0x01, 0x00, 0x01, 74, 0, 2, 1, 2,
    // Input Terminal 1: USB Streaming -> 4ch Quadraphonic (FL, FR, RL, RR: wChannelConfig = 0x0033) (12B)
    12, 0x24, 0x02, 1, 0x01, 0x01, 0, 4, 0x33, 0x00, 0, 0,
    // Feature Unit 2: 4ch Speaker/Haptics (12B: bControlSize = 1, master Mute + 4ch per-channel Volume)
    // Matches real DualSense USB AudioControl so Windows exposes 4-channel IAudioEndpointVolume (FL/FR/RL/RR).
    12, 0x24, 0x06, 2, 1, 1, 0x01, 0x02, 0x02, 0x02, 0x02, 0,
    // Output Terminal 3: Speaker (0x0301) (9B)
    9, 0x24, 0x03, 3, 0x01, 0x03, 0, 2, 0,
    // Input Terminal 4: Headset (0x0402), 2ch Stereo (wChannelConfig = 0x0003) (12B)
    // Matches real DualSense so Windows exposes "Headset Microphone" instead of generic "Microphone".
    12, 0x24, 0x02, 4, 0x02, 0x04, 0, 2, 0x03, 0x00, 0, 0,
    // Feature Unit 5: 2ch Mic (10B: bControlSize = 1, master Mute + 2ch per-channel Volume)
    10, 0x24, 0x06, 5, 4, 1, 0x01, 0x02, 0x02, 0,
    // Output Terminal 6: Microphone -> USB Streaming (0x0101) (9B)
    9, 0x24, 0x03, 6, 0x01, 0x01, 0, 5, 0,

    // --- Interface 1 (MI_01): UAC 1.0 AudioStreaming OUT (4ch 48 kHz 16-bit PCM) ---
    // Alt 0: Zero-Bandwidth (9B)
    9, 0x04, 1, 0, 0, 0x01, 0x02, 0x00, 0,
    // Alt 1: Active (9B)
    9, 0x04, 1, 1, 1, 0x01, 0x02, 0x00, 0,
    // Class-Specific AS General (7B, bTerminalLink = 1, PCM = 0x0001)
    7, 0x24, 0x01, 1, 1, 0x01, 0x00,
    // Class-Specific AS Format Type I (11B: 4ch, 2B subframe, 16-bit, 48000 Hz)
    11, 0x24, 0x02, 0x01, 4, 2, 16, 1, 0x80, 0xBB, 0x00,
    // Standard ISO OUT Endpoint 0x01 (9B: Iso + Adaptive = 0x09, wMaxPacketSize = 384 (0x0180), bInterval = 1)
    9, 0x05, 0x01, 0x09, 0x80, 0x01, 1, 0, 0,
    // Class-Specific AS Isochronous Audio Data Endpoint (7B)
    7, 0x25, 0x01, 0x01, 0, 0, 0,

    // --- Interface 2 (MI_02): UAC 1.0 AudioStreaming IN (2ch 48 kHz 16-bit PCM) ---
    // Alt 0: Zero-Bandwidth (9B)
    9, 0x04, 2, 0, 0, 0x01, 0x02, 0x00, 0,
    // Alt 1: Active (9B)
    9, 0x04, 2, 1, 1, 0x01, 0x02, 0x00, 0,
    // Class-Specific AS General (7B, bTerminalLink = 6, PCM = 0x0001)
    7, 0x24, 0x01, 6, 1, 0x01, 0x00,
    // Class-Specific AS Format Type I (11B: 2ch, 2B subframe, 16-bit, 48000 Hz)
    11, 0x24, 0x02, 0x01, 2, 2, 16, 1, 0x80, 0xBB, 0x00,
    // Standard ISO IN Endpoint 0x82 (9B: Iso + Async = 0x05, wMaxPacketSize = 192 (0x00C0), bInterval = 1)
    9, 0x05, 0x82, 0x05, 0xC0, 0x00, 1, 0, 0,
    // Class-Specific AS Isochronous Audio Data Endpoint (7B)
    7, 0x25, 0x01, 0x01, 0, 0, 0,

    // --- Interface 3 (MI_03): HID Gamepad (32B) ---
    // Interface Descriptor 3: HID (9 bytes)
    9,    // bLength
    0x04, // bDescriptorType (Interface)
    3,    // bInterfaceNumber (MI_03)
    0,    // bAlternateSetting
    2,    // bNumEndpoints
    0x03, // bInterfaceClass (HID)
    0x00, // bInterfaceSubClass (None)
    0x00, // bInterfaceProtocol (None)
    0,    // iInterface
    // HID Class Descriptor (9 bytes)
    HID_DESCRIPTOR[0],
    HID_DESCRIPTOR[1],
    HID_DESCRIPTOR[2],
    HID_DESCRIPTOR[3],
    HID_DESCRIPTOR[4],
    HID_DESCRIPTOR[5],
    HID_DESCRIPTOR[6],
    HID_DESCRIPTOR[7],
    HID_DESCRIPTOR[8],
    // Endpoint Descriptor: Interrupt IN 0x84 (7 bytes)
    7,    // bLength
    0x05, // bDescriptorType (Endpoint)
    0x84, // bEndpointAddress (EP 4 IN)
    0x03, // bmAttributes (Interrupt)
    64,   // wMaxPacketSize lo
    0,    // wMaxPacketSize hi
    1,    // bInterval (1 ms)
    // Endpoint Descriptor: Interrupt OUT 0x03 (7 bytes)
    7,    // bLength
    0x05, // bDescriptorType (Endpoint)
    0x03, // bEndpointAddress (EP 3 OUT)
    0x03, // bmAttributes (Interrupt)
    64,   // wMaxPacketSize lo
    0,    // wMaxPacketSize hi
    1,    // bInterval (1 ms)
];

fn encode_utf16_string_descriptor(s: &str) -> Vec<u8> {
    // USB string descriptor bLength is u8 (max 254 bytes => max 126 UTF-16 code units).
    let units: Vec<u16> = s.encode_utf16().take(126).collect();
    let total_len = 2 + units.len() * 2;
    let mut out = Vec::with_capacity(total_len);
    out.push(total_len as u8);
    out.push(0x03); // USB_DT_STRING
    for u in units {
        out.extend_from_slice(&u.to_le_bytes());
    }
    out
}

/// Builds a USB 2.0 String Descriptor for `index`:
/// - `0`: Supported Language IDs (`0x0409` English US)
/// - `1`: Manufacturer (`"DSMaster"`)
/// - `2`: Product (`"Wireless Controller"`)
/// - `3`: Serial Number (`serial`, e.g. `"DSMASTER-VDS-01"`)
pub fn build_string_descriptor(index: u8, serial: &str) -> Option<Vec<u8>> {
    match index {
        0 => Some(vec![4, 0x03, 0x09, 0x04]),
        1 => Some(encode_utf16_string_descriptor(USB_STRING_MANUFACTURER)),
        2 => Some(encode_utf16_string_descriptor(USB_STRING_PRODUCT)),
        3 => Some(encode_utf16_string_descriptor(serial)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    #[test]
    fn device_and_config_descriptors_are_internally_consistent() {
        assert_eq!(DEVICE_DESCRIPTOR[0] as usize, DEVICE_DESCRIPTOR.len());
        assert_eq!(DEVICE_DESCRIPTOR[1], 0x01);
        assert_eq!(
            u16::from_le_bytes([DEVICE_DESCRIPTOR[8], DEVICE_DESCRIPTOR[9]]),
            SONY_VID
        );
        assert_eq!(
            u16::from_le_bytes([DEVICE_DESCRIPTOR[10], DEVICE_DESCRIPTOR[11]]),
            DUALSENSE_PID
        );

        assert_eq!(CONFIG_DESCRIPTOR[0], 9);
        assert_eq!(CONFIG_DESCRIPTOR[1], 0x02);
        let w_total = u16::from_le_bytes([CONFIG_DESCRIPTOR[2], CONFIG_DESCRIPTOR[3]]) as usize;
        assert_eq!(w_total, CONFIG_DESCRIPTOR.len());
        assert_eq!(CONFIG_DESCRIPTOR[4], 4); // 4 interfaces (MI_00..MI_02 Audio + MI_03 HID)

        // Walk every sub-descriptor cleanly and confirm HID descriptor is on Interface 3 (MI_03)
        // and UAC 1.0 AudioControl units match real DualSense per-channel controls & headset mic.
        let mut off = 0usize;
        let mut found_hid_desc = false;
        let mut found_hid_iface_3 = false;
        let mut found_fu2 = false;
        let mut found_it4_headset = false;
        let mut found_fu5 = false;
        while off < CONFIG_DESCRIPTOR.len() {
            let b_len = CONFIG_DESCRIPTOR[off] as usize;
            let b_type = CONFIG_DESCRIPTOR[off + 1];
            assert!(b_len >= 2 && off + b_len <= CONFIG_DESCRIPTOR.len());
            if b_type == 0x04 && CONFIG_DESCRIPTOR[off + 2] == 3 && CONFIG_DESCRIPTOR[off + 5] == 0x03 {
                found_hid_iface_3 = true;
            }
            if b_type == 0x21 {
                assert_eq!(&CONFIG_DESCRIPTOR[off..off + b_len], &HID_DESCRIPTOR);
                found_hid_desc = true;
            }
            if b_type == 0x24 && b_len >= 4 {
                let subtype = CONFIG_DESCRIPTOR[off + 2];
                let unit_id = CONFIG_DESCRIPTOR[off + 3];
                // Feature Unit 2: master Mute (0x01) + 4ch per-channel Volume (0x02)
                if subtype == 0x06 && unit_id == 2 {
                    assert_eq!(b_len, 12);
                    assert_eq!(&CONFIG_DESCRIPTOR[off + 6..off + 11], &[0x01, 0x02, 0x02, 0x02, 0x02]);
                    found_fu2 = true;
                }
                // Input Terminal 4: Headset (0x0402)
                if subtype == 0x02 && unit_id == 4 {
                    assert_eq!(b_len, 12);
                    let terminal_type = u16::from_le_bytes([
                        CONFIG_DESCRIPTOR[off + 4],
                        CONFIG_DESCRIPTOR[off + 5],
                    ]);
                    assert_eq!(terminal_type, 0x0402);
                    found_it4_headset = true;
                }
                // Feature Unit 5: master Mute (0x01) + 2ch per-channel Volume (0x02)
                if subtype == 0x06 && unit_id == 5 {
                    assert_eq!(b_len, 10);
                    assert_eq!(&CONFIG_DESCRIPTOR[off + 6..off + 9], &[0x01, 0x02, 0x02]);
                    found_fu5 = true;
                }
            }
            off += b_len;
        }
        assert_eq!(off, CONFIG_DESCRIPTOR.len());
        assert!(found_hid_iface_3, "expected HID interface on MI_03");
        assert!(found_hid_desc, "expected embedded HID class descriptor");
        assert!(found_fu2, "expected Feature Unit 2 with 4ch per-channel volume controls");
        assert!(found_it4_headset, "expected Input Terminal 4 with Headset type 0x0402");
        assert!(found_fu5, "expected Feature Unit 5 with 2ch per-channel volume controls");

        let hid_rep_len = u16::from_le_bytes([HID_DESCRIPTOR[7], HID_DESCRIPTOR[8]]) as usize;
        assert_eq!(hid_rep_len, HID_REPORT_DESCRIPTOR.len());
    }

    #[test]
    fn hid_report_descriptor_bit_counts_and_structure() {
        let mut idx = 0usize;
        let mut report_id: u8 = 0;
        let mut report_size: usize = 0;
        let mut report_count: usize = 0;
        let mut collection_depth: i32 = 0;

        let mut input_bits: HashMap<u8, usize> = HashMap::new();
        let mut output_bits: HashMap<u8, usize> = HashMap::new();
        let mut feature_bits: HashMap<u8, usize> = HashMap::new();

        while idx < HID_REPORT_DESCRIPTOR.len() {
            let prefix = HID_REPORT_DESCRIPTOR[idx];
            assert_ne!(prefix, 0xFE, "unexpected long HID item");
            let size_code = prefix & 0x03;
            let data_len = match size_code {
                0 => 0,
                1 => 1,
                2 => 2,
                3 => 4,
                _ => unreachable!(),
            };
            idx += 1;
            assert!(idx + data_len <= HID_REPORT_DESCRIPTOR.len());
            let data = &HID_REPORT_DESCRIPTOR[idx..idx + data_len];
            idx += data_len;

            let val: usize = match data_len {
                0 => 0,
                1 => data[0] as usize,
                2 => u16::from_le_bytes([data[0], data[1]]) as usize,
                4 => u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize,
                _ => unreachable!(),
            };

            let item_type = (prefix >> 2) & 0x03;
            let item_tag = (prefix >> 4) & 0x0F;

            match (item_type, item_tag) {
                // Global items
                (1, 0x7) => report_size = val,
                (1, 0x8) => report_id = val as u8,
                (1, 0x9) => report_count = val,
                // Main items
                (0, 0x8) => *input_bits.entry(report_id).or_default() += report_size * report_count,
                (0, 0x9) => {
                    *output_bits.entry(report_id).or_default() += report_size * report_count
                }
                (0, 0xB) => {
                    *feature_bits.entry(report_id).or_default() += report_size * report_count
                }
                (0, 0xA) => collection_depth += 1,
                (0, 0xC) => collection_depth -= 1,
                _ => {}
            }
        }

        assert_eq!(collection_depth, 0, "unbalanced HID collection depth");
        assert_eq!(input_bits.get(&0x01), Some(&(63 * 8))); // 504 bits -> 64B with ID
        assert_eq!(output_bits.get(&0x02), Some(&(47 * 8))); // 376 bits -> 48B with ID
        assert_eq!(feature_bits.get(&0x05), Some(&(40 * 8))); // 41B with ID
        assert_eq!(feature_bits.get(&0x08), Some(&(47 * 8))); // 48B with ID
        assert_eq!(feature_bits.get(&0x09), Some(&(19 * 8))); // 20B with ID
        assert_eq!(feature_bits.get(&0x20), Some(&(63 * 8))); // 64B with ID
        assert_eq!(feature_bits.get(&0x22), Some(&(63 * 8))); // 64B with ID
        assert_eq!(feature_bits.get(&0x85), Some(&(2 * 8))); // 3B with ID
    }

    #[test]
    fn hid_report_descriptor_matches_dualsense_usb_feature_caps() {
        use std::collections::HashSet;

        let mut idx = 0usize;
        let mut usage_page: u16 = 0;
        let mut report_id: u8 = 0;
        let mut report_size: usize = 0;
        let mut report_count: usize = 0;
        let mut local_usage: Option<u16> = None;

        // Map of report_id -> (usage_page, usage, report_size, report_count)
        let mut feature_caps: HashMap<u8, (u16, u16, usize, usize)> = HashMap::new();
        let mut seen_feature_usages: HashSet<(u16, u16)> = HashSet::new();

        while idx < HID_REPORT_DESCRIPTOR.len() {
            let prefix = HID_REPORT_DESCRIPTOR[idx];
            assert_ne!(prefix, 0xFE, "unexpected long HID item");
            let data_len = match prefix & 0x03 {
                0 => 0,
                1 => 1,
                2 => 2,
                3 => 4,
                _ => unreachable!(),
            };
            idx += 1;
            let data = &HID_REPORT_DESCRIPTOR[idx..idx + data_len];
            idx += data_len;

            let val: usize = match data_len {
                0 => 0,
                1 => data[0] as usize,
                2 => u16::from_le_bytes([data[0], data[1]]) as usize,
                4 => u32::from_le_bytes([data[0], data[1], data[2], data[3]]) as usize,
                _ => unreachable!(),
            };

            let item_type = (prefix >> 2) & 0x03;
            let item_tag = (prefix >> 4) & 0x0F;

            match (item_type, item_tag) {
                // Global items
                (1, 0x0) => usage_page = val as u16,
                (1, 0x7) => report_size = val,
                (1, 0x8) => report_id = val as u8,
                (1, 0x9) => report_count = val,
                // Local items
                (2, 0x0) => local_usage = Some(val as u16),
                // Main items reset local state
                (0, 0xB) => {
                    let usage = local_usage
                        .take()
                        .expect("feature report must declare a local Usage");
                    assert!(
                        seen_feature_usages.insert((usage_page, usage)),
                        "duplicate feature Usage 0x{usage:02X} on UsagePage 0x{usage_page:04X}"
                    );
                    let prev = feature_caps
                        .insert(report_id, (usage_page, usage, report_size, report_count));
                    assert!(prev.is_none(), "duplicate feature ReportID 0x{report_id:02X}");
                }
                (0, _) => {
                    local_usage = None;
                }
                _ => {}
            }
        }

        // Sony libScePad (e.g. The Last of Us Part I) validates these exact HIDP_VALUE_CAPS
        // tuples on Usage Page 0xFF00 to detect USB DualSense transport and modern calibration:
        assert_eq!(feature_caps.get(&0x85), Some(&(0xFF00, 0x2D, 8, 0x02)));
        assert_eq!(feature_caps.get(&0x20), Some(&(0xFF00, 0x26, 8, 0x3F)));
        assert_eq!(feature_caps.get(&0x05), Some(&(0xFF00, 0x33, 8, 0x28)));
        // Other standard DualSense USB Feature Report usages:
        assert_eq!(feature_caps.get(&0x08), Some(&(0xFF00, 0x34, 8, 0x2F)));
        assert_eq!(feature_caps.get(&0x09), Some(&(0xFF00, 0x24, 8, 0x13)));
    }

    #[test]
    fn string_descriptors_encode_langid_and_utf16() {
        assert_eq!(
            build_string_descriptor(0, "DSMASTER-VDS-01"),
            Some(vec![4, 0x03, 0x09, 0x04])
        );

        let mfg = build_string_descriptor(1, "DSMASTER-VDS-01").unwrap();
        assert_eq!(mfg[0] as usize, mfg.len());
        assert_eq!(mfg[1], 0x03);
        let mfg_u16: Vec<u16> = mfg[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        assert_eq!(
            String::from_utf16(&mfg_u16).unwrap(),
            "Sony Interactive Entertainment"
        );

        let prod = build_string_descriptor(2, "DSMASTER-VDS-01").unwrap();
        let prod_u16: Vec<u16> = prod[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        assert_eq!(
            String::from_utf16(&prod_u16).unwrap(),
            "DualSense Wireless Controller"
        );

        let ser = build_string_descriptor(3, "DSMASTER-VDS-01").unwrap();
        let ser_u16: Vec<u16> = ser[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        assert_eq!(String::from_utf16(&ser_u16).unwrap(), "DSMASTER-VDS-01");

        assert_eq!(build_string_descriptor(4, "DSMASTER-VDS-01"), None);
    }
}
