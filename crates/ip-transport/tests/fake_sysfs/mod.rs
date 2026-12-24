//! A sysfs in a directory of its own, linked as the kernel links it.

#![allow(clippy::unwrap_used, reason = "helpers of the tests")]

use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

pub struct Root(PathBuf);

pub struct Usb {
    dir: PathBuf,
    name: String,
}

pub struct Node(PathBuf);

fn write(dir: &Path, file: &str, text: &str) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join(file), format!("{text}\n")).unwrap();
}

/// A class entry whose `device` link points at `target`.
fn class(root: &Path, class: &str, name: &str, target: &Path) -> PathBuf {
    let dir = root.join("class").join(class).join(name);
    fs::create_dir_all(&dir).unwrap();
    fs::create_dir_all(target).unwrap();
    symlink(target, dir.join("device")).unwrap();
    dir
}

impl Root {
    pub fn new(name: &str) -> Self {
        let base = Path::new(env!("CARGO_TARGET_TMPDIR"));
        let dir = base.join(format!("sysfs-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn usb(&self, name: &str, vendor: &str, product: &str, serial: Option<&str>) -> Usb {
        let dir = self.0.join("devices/pci0/usb1").join(name);
        write(&dir, "idVendor", vendor);
        write(&dir, "idProduct", product);
        if let Some(serial) = serial {
            write(&dir, "serial", serial);
        }
        let bus = self.0.join("bus/usb/devices");
        fs::create_dir_all(&bus).unwrap();
        symlink(&dir, bus.join(name)).unwrap();
        Usb {
            dir,
            name: name.to_owned(),
        }
    }

    pub fn hidraw(&self, name: &str, interface: &Node) -> Node {
        let hid = interface.0.join(format!("0003:{name}"));
        class(&self.0, "hidraw", name, &hid);
        Node(hid)
    }

    pub fn tty(&self, name: &str, interface: &Node) {
        class(&self.0, "tty", name, &interface.0);
    }

    pub fn tty_of_converter(&self, name: &str, interface: &Node) {
        class(&self.0, "tty", name, &interface.0.join(name));
    }

    pub fn tty_without_device(&self, name: &str) {
        fs::create_dir_all(self.0.join("class/tty").join(name)).unwrap();
    }

    pub fn scsi(&self, name: &str, interface: &Node, vendor: &str, model: &str) {
        let disk = interface.0.join("host0/target0:0:0/0:0:0:0");
        write(&disk, "vendor", vendor);
        write(&disk, "model", model);
        class(&self.0, "scsi_generic", name, &disk);
    }
}

impl Usb {
    pub fn interface(&self, number: u8, driver: Option<&str>) -> Node {
        let dir = self.dir.join(format!("{}:1.{number}", self.name));
        write(&dir, "bInterfaceNumber", &format!("{number:02x}"));
        if let Some(driver) = driver {
            let drivers = self.dir.join("../../drivers").join(driver);
            fs::create_dir_all(&drivers).unwrap();
            symlink(drivers, dir.join("driver")).unwrap();
        }
        Node(dir)
    }
}

impl Node {
    pub fn descriptor(&self, bytes: &[u8]) {
        fs::write(self.0.join("report_descriptor"), bytes).unwrap();
    }
}
