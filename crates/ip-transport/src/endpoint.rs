//! Bulk endpoints and control requests, typed by direction.

/// Direction bit of an endpoint address.
const DIRECTION_IN: u8 = 0x80;

/// An endpoint that carries data to the device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OutEndpoint(u8);

impl OutEndpoint {
    /// The OUT endpoint of this address; the direction bit is cleared.
    #[must_use]
    pub const fn new(address: u8) -> Self {
        Self(address & !DIRECTION_IN)
    }

    /// The endpoint address.
    #[must_use]
    pub const fn address(self) -> u8 {
        self.0
    }
}

/// An endpoint that carries data from the device.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InEndpoint(u8);

impl InEndpoint {
    /// The IN endpoint of this address; the direction bit is set.
    #[must_use]
    pub const fn new(address: u8) -> Self {
        Self(address | DIRECTION_IN)
    }

    /// The endpoint address.
    #[must_use]
    pub const fn address(self) -> u8 {
        self.0
    }
}

/// An endpoint of either direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Endpoint {
    /// Towards the device.
    Out(OutEndpoint),
    /// From the device.
    In(InEndpoint),
}

impl From<OutEndpoint> for Endpoint {
    fn from(endpoint: OutEndpoint) -> Self {
        Self::Out(endpoint)
    }
}

impl From<InEndpoint> for Endpoint {
    fn from(endpoint: InEndpoint) -> Self {
        Self::In(endpoint)
    }
}

/// How an endpoint moves its data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferType {
    /// Control.
    Control,
    /// Isochronous.
    Isochronous,
    /// Bulk.
    Bulk,
    /// Interrupt.
    Interrupt,
}

/// One endpoint as its descriptor declares it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EndpointInfo {
    /// Address and direction.
    pub endpoint: Endpoint,
    /// Number of the interface that holds it.
    pub interface: u8,
    /// Transfer type.
    pub transfer: TransferType,
    /// Largest packet, in bytes.
    pub max_packet_size: u16,
}

/// Who defines a control request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlKind {
    /// The USB specification.
    Standard,
    /// A device class.
    Class,
    /// The manufacturer.
    Vendor,
}

/// What a control request is addressed to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Recipient {
    /// The device.
    Device,
    /// One interface.
    Interface,
    /// One endpoint.
    Endpoint,
    /// Something else.
    Other,
}

/// Setup packet of a control transfer, without direction and length: they come
/// from the method and from the buffer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlRequest {
    /// Who defines the request.
    pub kind: ControlKind,
    /// What it is addressed to.
    pub recipient: Recipient,
    /// `bRequest`.
    pub request: u8,
    /// `wValue`.
    pub value: u16,
    /// `wIndex`.
    pub index: u16,
}
