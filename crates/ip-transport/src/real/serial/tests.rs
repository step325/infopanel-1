//! The real serial transport on a pseudo terminal whose other end has gone,
//! which is the nearest thing to an unplugged adapter without hardware.

use serialport::TTYPort;

use super::{Port, Serial};
use crate::deadline::Guarded;
use crate::{SerialSettings, SerialTransport, Timeout, TransportError};

const WAIT: Timeout = Timeout::from_millis(500);

fn hung_up() -> Serial {
    let (master, slave) = TTYPort::pair().unwrap();
    drop(master);
    Serial {
        port: Guarded::new(Box::new(slave) as Port),
    }
}

fn gone<T>() -> Result<T, TransportError> {
    Err(TransportError::Disconnected)
}

#[test]
fn every_call_on_a_port_that_has_gone_says_disconnected() {
    let settings = SerialSettings::new(115_200);
    assert_eq!(hung_up().bytes_available(WAIT), gone());
    assert_eq!(hung_up().discard_input(WAIT), gone());
    assert_eq!(hung_up().discard_output(WAIT), gone());
    assert_eq!(hung_up().configure(&settings, WAIT), gone());
    assert_eq!(hung_up().send(&[1], WAIT), gone());
    assert_eq!(hung_up().receive(&mut [0; 4], WAIT), gone());
}

// A live port keeps the error of the call: nothing turns into an unplugging.
#[test]
fn a_silent_port_that_is_still_there_times_out() {
    let (_master, slave) = TTYPort::pair().unwrap();
    let mut port = Serial {
        port: Guarded::new(Box::new(slave) as Port),
    };
    let silent = port.receive(&mut [0; 4], Timeout::from_millis(20));
    assert_eq!(silent, Err(TransportError::Timeout { transferred: 0 }));
    assert_eq!(port.bytes_available(WAIT), Ok(0));
}
