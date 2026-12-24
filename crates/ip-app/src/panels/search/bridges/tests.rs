//! The place a bridge is saved by.

use super::serial_of;

#[test]
fn a_bridge_is_placed_by_its_serial_number() {
    assert_eq!(serial_of(r"USB\VID_345F&PID_9132\AB12"), "AB12");
    assert_eq!(serial_of(r"usb\vid_345f&pid_9132\7"), "7");
    assert_eq!(serial_of(r"USB\VID_345F&PID_9132\"), "MS9132");
    assert_eq!(serial_of(r"USB\VID_345F&PID_9132&MI_00\6&1"), "MS9132");
    assert_eq!(serial_of("x"), "MS9132");
}
