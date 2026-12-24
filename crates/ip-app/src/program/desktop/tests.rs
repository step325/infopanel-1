use std::path::Path;

use super::local;

#[test]
fn what_is_on_a_server_or_a_device_is_not_taken() {
    assert!(local(Path::new("/home/someone/picture.png")));
    assert!(!local(Path::new(r"\\server\share\picture.png")));
    assert!(!local(Path::new("//server/share/picture.png")));
    assert!(!local(Path::new(r"\\.\PhysicalDrive0")));
}
