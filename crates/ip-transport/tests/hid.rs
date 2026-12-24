//! HID reports against the fake. The report number never travels inside `data`:
//! the C# buffers of HidSharp carry it at index 0, so C# `reply[n]` is `data[n - 1]`.

use std::num::NonZeroU8;

use ip_transport::{
    FakeDevice, HidTransport, InputReport, Operation, ReportId, ReportLengths, Timeout,
    TransportError,
};

const SHORT: Timeout = Timeout::from_millis(1000);
const PLAIN: ReportId = ReportId::Unnumbered;

#[test]
fn the_report_number_is_part_of_the_type() {
    assert_eq!(PLAIN.number_byte(), 0);
    assert_eq!(ReportId::from_number_byte(0), PLAIN);
    let seven = ReportId::Numbered(NonZeroU8::new(7).unwrap());
    assert_eq!(ReportId::from_number_byte(7), seven);
    assert_eq!(seven.number_byte(), 7);
}

#[test]
fn output_and_feature_reports_are_recorded_without_the_number_byte() {
    let mut device = FakeDevice::new();
    device.write_report(PLAIN, &[0xda, 0xdb], SHORT).unwrap();
    device.set_feature(PLAIN, &[0xa6, 0x07], SHORT).unwrap();
    device.push_read(&[1, 2, 3]);
    let mut buffer = [0; 8];
    assert_eq!(device.get_feature(PLAIN, &mut buffer, SHORT), Ok(3));
    assert_eq!(buffer[..3], [1, 2, 3]);
    assert_eq!(
        device.operations(),
        vec![
            Operation::HidWrite {
                id: PLAIN,
                data: vec![0xda, 0xdb]
            },
            Operation::SetFeature {
                id: PLAIN,
                data: vec![0xa6, 0x07]
            },
            Operation::GetFeature {
                id: PLAIN,
                capacity: 8
            },
        ]
    );
    assert_eq!(device.sent(), vec![vec![0xda, 0xdb], vec![0xa6, 0x07]]);
}

#[test]
fn an_input_report_comes_with_its_number_and_is_cut_to_the_buffer() {
    let mut device = FakeDevice::new();
    let two = ReportId::from_number_byte(2);
    device.push_report(two, &[5, 6, 7]);
    let mut buffer = [0; 2];
    assert_eq!(
        device.read_report(&mut buffer, SHORT),
        Ok(InputReport { id: two, len: 2 })
    );
    assert_eq!(buffer, [5, 6]);
    assert_eq!(device.remaining_replies(), 0);
    assert_eq!(
        device.read_report(&mut buffer, SHORT),
        Err(TransportError::Timeout { transferred: 0 })
    );
}

// HidSharp counts the number byte: the C# "output report >= 513" is 512 here.
#[test]
fn reports_longer_than_the_descriptor_are_refused() {
    let mut device = FakeDevice::new();
    let lengths = ReportLengths {
        input: 512,
        output: 512,
        feature: 8,
    };
    device.set_report_lengths(lengths);
    assert_eq!(device.report_lengths(), lengths);
    assert_eq!(device.write_report(PLAIN, &[0; 512], SHORT), Ok(()));
    assert_eq!(device.set_feature(PLAIN, &[0; 8], SHORT), Ok(()));
    let refused = |result| matches!(result, Err(TransportError::InvalidRequest(_)));
    assert!(refused(device.write_report(PLAIN, &[0; 513], SHORT)));
    assert!(refused(device.set_feature(PLAIN, &[0; 9], SHORT)));
}
