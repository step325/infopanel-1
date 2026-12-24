//! SCSI pass-through against the fake. CDB layout as in `ScsiPanelDevice.cs:248-259`.

use ip_transport::{
    FakeDevice, Operation, ScsiData, ScsiDescriptor, ScsiTransport, Timeout, TransportError,
};

const TEN_SECONDS: Timeout = Timeout::from_millis(10_000);
const CDB: [u8; 20] = [0xf5; 20];

#[test]
fn the_descriptor_is_read_before_any_command() {
    let mut disk = FakeDevice::new();
    disk.set_scsi_descriptor("USBLCD", "Panel");
    let descriptor = ScsiDescriptor {
        vendor: "USBLCD".into(),
        product: "Panel".into(),
    };
    assert_eq!(disk.describe(TEN_SECONDS), Ok(descriptor));
    assert_eq!(disk.operations(), vec![Operation::ScsiDescribe]);
}

#[test]
fn commands_record_the_block_and_the_direction() {
    let mut disk = FakeDevice::new();
    disk.push_read(&[1, 2]);
    let mut answer = [0; 4];
    assert_eq!(
        disk.execute(&CDB, ScsiData::In(&mut answer), TEN_SECONDS),
        Ok(2)
    );
    assert_eq!(answer, [1, 2, 0, 0]);
    assert_eq!(
        disk.execute(&CDB, ScsiData::Out(&[9, 9, 9]), TEN_SECONDS),
        Ok(3)
    );
    assert_eq!(disk.execute(&CDB[..6], ScsiData::None, TEN_SECONDS), Ok(0));
    assert_eq!(
        disk.operations(),
        vec![
            Operation::ScsiIn {
                cdb: CDB.to_vec(),
                capacity: 4
            },
            Operation::ScsiOut {
                cdb: CDB.to_vec(),
                data: vec![9, 9, 9]
            },
            Operation::ScsiOut {
                cdb: CDB[..6].to_vec(),
                data: vec![]
            },
        ]
    );
}

#[test]
fn a_check_condition_reaches_the_caller_with_its_sense_data() {
    let mut disk = FakeDevice::new();
    let sense = TransportError::ScsiStatus {
        status: 2,
        sense_key: 5,
        asc: 0x24,
        ascq: 0,
    };
    disk.fail_write(0, sense.clone());
    disk.push_read_error(sense.clone());
    assert_eq!(
        disk.execute(&CDB, ScsiData::None, TEN_SECONDS),
        Err(sense.clone())
    );
    let read = disk.execute(&CDB, ScsiData::In(&mut [0; 8]), TEN_SECONDS);
    assert_eq!(read, Err(sense));
}

#[test]
fn an_empty_or_oversized_command_block_is_refused() {
    let mut disk = FakeDevice::new();
    for cdb in [&[][..], &[0; 33][..]] {
        let result = disk.execute(cdb, ScsiData::None, TEN_SECONDS);
        assert!(matches!(result, Err(TransportError::InvalidRequest(_))));
    }
}
