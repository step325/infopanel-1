//! One row of the decision table of which bridge a driver opens.

use ip_panels::ms9132::{Ms9132Config, Ms9132Driver, Ms9132Kind};
use ip_panels::{PanelError, PanelSession};
use ip_transport::{DeviceInfo, FakeDevice, TransportError, TransportKind};

use super::replies::{drain, only_probed, replies};
use super::{Bench, at, second_fake};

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
    /// The panel of those drivers, if not that of the row.
    pub reserved_as: Option<Ms9132Kind>,
    /// Name of a driver whose session is open before.
    pub held: Option<String>,
    /// The panel of that driver, if not that of the row.
    pub held_as: Option<Ms9132Kind>,
    /// The first opening of an interface fails.
    pub broken: bool,
    /// What is listed when that session is opened, if not all of it.
    pub held_sees: Option<Vec<DeviceInfo>>,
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
        reserved_as: None,
        held: None,
        held_as: None,
        held_sees: None,
        broken: false,
        untouched: None,
    }
}

fn driver(bench: &Bench, kind: Ms9132Kind, saved: &str) -> Ms9132Driver {
    let device_id = saved.to_owned();
    Ms9132Driver::new(Ms9132Config { kind, device_id }, bench.links())
}

impl Row {
    /// The holder has probed the bridges it did not take: their replies are
    /// queued anew for the driver of the row.
    fn queue_again(&self, bench: &Bench, fakes: &[FakeDevice; 2]) {
        for (n, (fake, block)) in fakes.iter().zip(self.edids).enumerate() {
            if only_probed(fake, 0) {
                drain(bench, n + 1, fake);
                replies(fake, block, self.kind);
            }
        }
    }

    /// What happens: the fake that got more than the probe, or the error.
    fn run(&self) -> Result<usize, PanelError> {
        let bench = Bench::new(self.kind);
        let fakes = [bench.panel.clone(), second_fake(&bench)];
        let first = self.held_sees.as_ref().unwrap_or(&self.listed);
        bench.enumerator.set_devices(first.clone());
        let holder = self.held_as.unwrap_or(self.kind);
        for (fake, block) in fakes.iter().zip(self.edids) {
            replies(fake, block, holder);
        }
        let saved = self.reserved.iter();
        let other = self.reserved_as.unwrap_or(self.kind);
        let _reserved: Vec<_> = saved.map(|id| driver(&bench, other, id)).collect();
        let _held: Option<Box<dyn PanelSession>> = self.held.as_ref().map(|id| {
            let opened = bench.open_with(driver(&bench, holder, id), 100);
            let session = opened.ok().unwrap();
            self.queue_again(&bench, &fakes);
            bench.enumerator.set_devices(self.listed.clone());
            session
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
            .filter(|&at| !only_probed(&fakes[at], before[at]))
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
