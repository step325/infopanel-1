//! Elements, profiles and settings of InfoPanel, with XML reading and writing that the
//! C# program accepts: the display items of a profile, with every type of the Windows
//! program, the list of profiles and the settings, with the configured USB panels. What
//! is not known is kept as it is.
//!
//! Reading is tolerant, writing is faithful: a file written by .NET, read and written
//! back untouched, comes out byte for byte the same. What the C# program changes while
//! reading is applied only on request, by the `normalize` methods.
//!
//! One limit, for documents made by hand or by other programs, since `XmlSerializer`
//! writes neither: comments are dropped, and so is the text of an element that also has
//! child elements.

mod document;
mod error;
mod field;
mod input;
mod item;
mod listed;
mod panel;
mod profile;
mod settings;
mod xml;

pub use document::{DisplayItems, FileFormat, Newline, read_display_items, write_display_items};
pub use error::{ItemError, ModelError};
pub use input::{Key, Modifiers};
/// The identifier of a profile, as .NET reads and writes it.
pub use ip_dotnet::xml::Guid;
pub use item::{
    BarItem, CalendarItem, ChartProperties, ClockItem, DisplayItem, DonutItem, GaugeImage,
    GaugeItem, GradientType, GraphItem, GraphType, GroupItem, GuideItem, HttpImageItem, ImageItem,
    ImageProperties, ImageType, ItemBase, ItemId, Layout, OpaqueItem, ReadCount, ReadRadius,
    SensorBinding, SensorImageItem, SensorItem, SensorType, SensorValueType, ShapeItem, ShapeType,
    TableSensorItem, TextItem, TextStyle,
};
pub use listed::Listed;
pub use panel::{
    BeadaDevice, BeadaPanelModel, DeviceBase, DisplayMask, JlDevice, JlPanelModel, JonsboDevice,
    JonsboPanelModel, LcdRotation, LianLiDevice, LianLiPanelModel, PanelDevice, PanelModel,
    StreamSettings, ThermalrightDevice, ThermalrightOptions, ThermalrightPanelModel,
    ThermaltakeDevice, ThermaltakePanelModel, TuringDevice, TuringPanelModel, VmaxDevice,
    VmaxOptions, VmaxPanelModel,
};
pub use profile::{
    Profile, Profiles, TargetWindow, read_profile, read_profiles, write_profile, write_profiles,
};
pub use settings::{
    EditorSettings, HotkeyBinding, InterfaceSettings, MultiDeviceModes, PanelDevices,
    SensorSettings, Settings, Shortcut, StopwatchHotkeys, WebServerSettings, read_settings,
    write_settings,
};
pub use xml::{XmlContent, XmlElement};
