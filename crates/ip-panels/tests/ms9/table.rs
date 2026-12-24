//! One row of the decision table of which bridge a driver opens.

use ip_panels::ms9132::{Ms9132Config, Ms9132Driver, Ms9132Kind};
use ip_panels::{PanelError, PanelSession};
use ip_transport::{DeviceInfo, TransportError, TransportKind};

use super::{Bench, at, case, edid, queue, queue_startup, second_fake};

/// The name the C# saves for a bridge without serial number.
pub const BARE: &str = r"USB\VID_345F&PID_9132\";

pub fn hid(n: u8, serial: &str, place: &str) -> DeviceInfo {
    let place = Some(place).filter(|place| *place != "-");
    at(TransportKind::Hid, serial, &format!("hid-{n}"), place)
}

pub fn video(n: u8, serial: &str, place: &str) -> DeviceInfo {
    let place = Some(place).filter(|place| *place != "-");
    at(TransportKind::Bulk, serial, &format!("usb-{n}"), place)
}

/// The name of the serial number, or of a bridge without one.
pub fn name(serial: &str) -> String {
    format!("{BARE}{serial}")
}

pub struct Row {
    what: &'static str,
    listed: Vec<DeviceInfo>,
    saved: String,
    /// The fake taken, 1 or 2, or why none is.
    pub expected: Result<usize, PanelError>,
    pub kind: Ms9132Kind,
    pub edids: [&'static str; 2],
    /// Names other drivers are saved with.
    pub reserved: Vec<String>,
    /// Name of a driver whose session is open before.
    pub held: Option<String>,
    /// The first opening of an interface fails.
    pub broken: bool,
    /// The fake that must get nothing at all, 1 or 2.
    pub untouched: Option<usize>,
}

pub fn row(
    what: &'static str,
    listed: Vec<DeviceInfo>,
    saved: String,
    expected: Result<usize, PanelError>,
) -> Row {
    Row {
        what,
        listed,
        saved,
        expected,
        kind: Ms9132Kind::Ds339,
        edids: ["ds339", "ds339"],
        reserved: Vec::new(),
        held: None,
        broken: false,
        untouched: None,
    }
}

/// The block of the oracle, or for `WxH` that of the DS339 with that size.
pub fn block_of(name: &str) -> Vec<u8> {
    let sized = name
        .split_once('x')
        .filter(|_| name.starts_with(char::is_numeric));
    let Some((width, height)) = sized else {
        return edid(name);
    };
    let mut block = edid("ds339");
    for (at, side) in [(0x38, width), (0x3b, height)] {
        let side: u32 = side.parse().unwrap();
        block[at] = side as u8;
        block[at + 2] = block[at + 2] & 0x0f | (side >> 4) as u8 & 0xf0;
    }
    block
}

fn driver(bench: &Bench, kind: Ms9132Kind, saved: &str) -> Ms9132Driver {
    let device_id = saved.to_owned();
    Ms9132Driver::new(Ms9132Config { kind, device_id }, bench.links())
}

impl Row {
    /// What happens: the fake that got more than the probe, or the error.
    fn run(&self) -> Result<usize, PanelError> {
        let bench = Bench::new(self.kind);
        let fakes = [bench.panel.clone(), second_fake(&bench)];
        bench.enumerator.set_devices(self.listed.clone());
        let startup = match self.kind {
            Ms9132Kind::Ds339 => case("ds339.txt", "native"),
            Ms9132Kind::Vmax46 => case("vmax.txt", "default"),
        };
        for (fake, block) in fakes.iter().zip(self.edids) {
            // A probe that gets no reply, the startup then reading a DS339.
            if block == "silent" {
                fake.push_read_error(TransportError::Timeout { transferred: 0 });
                queue_startup(fake, &edid("ds339"), &startup);
            } else {
                queue(fake, &block_of(block), &startup);
            }
        }
        let saved = self.reserved.iter();
        let _reserved: Vec<_> = saved.map(|id| driver(&bench, self.kind, id)).collect();
        let _held: Option<Box<dyn PanelSession>> = self.held.as_ref().map(|id| {
            let opened = bench.open_with(driver(&bench, self.kind, id), 100);
            opened.ok().unwrap()
        });
        if self.broken {
            bench.opener.fail_next(TransportError::AccessDenied);
        }
        let before = fakes.each_ref().map(|fake| fake.sent().len());
        let opened = bench.open_with(driver(&bench, self.kind, &self.saved), 100);
        if let Some(n) = self.untouched {
            assert_eq!(fakes[n - 1].sent().len(), before[n - 1], "{}", self.what);
        }
        let started: Vec<usize> = (0..2)
            .filter(|&at| fakes[at].sent().len() - before[at] > 5)
            .map(|at| at + 1)
            .collect();
        match opened {
            Ok(_) => {
                assert_eq!(started.len(), 1, "{}", self.what);
                Ok(started[0])
            }
            Err(error) => {
                assert!(started.is_empty(), "{}: {started:?}", self.what);
                Err(error)
            }
        }
    }
}

/// Runs every row and tells all those that do not hold.
pub fn check(rows: Vec<Row>) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|row| {
            let got = row.run();
            let told = || format!("{}: {got:?}, wanted {:?}", row.what, row.expected);
            (got != row.expected).then(told)
        })
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
