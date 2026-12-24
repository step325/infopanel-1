//! The eight families, with what their C# constructors start from.

use super::{
    BeadaPanelModel, DeviceBase, DisplayMask, Family, JlPanelModel, JonsboPanelModel, LcdRotation,
    LianLiPanelModel, PanelDevice, PanelModel, StreamSettings, ThermalrightOptions,
    ThermalrightPanelModel, ThermaltakePanelModel, TuringPanelModel, VmaxOptions, VmaxPanelModel,
};
use crate::item::properties::Layout;

/// `BeadaPanelDevice`.
pub type BeadaDevice = PanelDevice<BeadaPanelModel>;
/// `TuringPanelDevice`.
pub type TuringDevice = PanelDevice<TuringPanelModel>;
/// `LianLiPanelDevice`.
pub type LianLiDevice = PanelDevice<LianLiPanelModel>;
/// `ThermalrightPanelDevice`.
pub type ThermalrightDevice = PanelDevice<ThermalrightPanelModel>;
/// `ThermaltakePanelDevice`.
pub type ThermaltakeDevice = PanelDevice<ThermaltakePanelModel>;
/// `JlPanelDevice`.
pub type JlDevice = PanelDevice<JlPanelModel>;
/// `JonsboPanelDevice`.
pub type JonsboDevice = PanelDevice<JonsboPanelModel>;
/// `VmaxPanelDevice`.
pub type VmaxDevice = PanelDevice<VmaxPanelModel>;

/// A device with the common defaults.
fn device<M: PanelModel>(model: M, options: M::Options) -> PanelDevice<M> {
    PanelDevice {
        base: DeviceBase::default(),
        model,
        options,
        layout: Layout::default(),
    }
}

/// Declares the families, each with its element name and its new device.
macro_rules! families {
    ($($model:ident($options:ty) = $tag:literal $(, $range:expr)? => $new:expr;)+) => {
        $(
            impl PanelModel for $model {
                type Options = $options;

                fn new_device() -> PanelDevice<Self> {
                    $new
                }
            }

            impl Family for $model {
                const TAG: &'static str = $tag;
                $(const BRIGHTNESS: (i32, i32) = $range;)?
            }
        )+
    };
}

families! {
    BeadaPanelModel(()) = "BeadaPanelDevice" =>
        device(Self::Unknown(String::new()), ());
    TuringPanelModel(StreamSettings) = "TuringPanelDevice" =>
        device(Self::Unknown(String::new()), StreamSettings::new(30, 90));
    LianLiPanelModel(StreamSettings) = "LianLiPanelDevice" =>
        device(Self::UniversalScreen88Inch, StreamSettings::new(30, 90));
    ThermalrightPanelModel(ThermalrightOptions) = "ThermalrightPanelDevice" =>
        device(Self::WonderVision360, ThermalrightOptions {
            stream: StreamSettings::new(15, 95),
            display_mask: DisplayMask::None,
            flicker_fix: false,
        });
    ThermaltakePanelModel(StreamSettings) = "ThermaltakePanelDevice" =>
        device(Self::ToughLiquid6Inch, StreamSettings::new(15, 85));
    JlPanelModel(StreamSettings) = "JlPanelDevice" =>
        device(Self::ChillArc360, StreamSettings::new(15, 80));
    JonsboPanelModel(StreamSettings) = "JonsboPanelDevice" => jonsbo();
    VmaxPanelModel(VmaxOptions) = "VmaxPanelDevice", (0, 99) => vmax();
}

/// The DS916 is natively upright, so its picture starts turned.
fn jonsbo() -> JonsboDevice {
    let mut new = device(JonsboPanelModel::DS916, StreamSettings::new(15, 80));
    new.base.rotation = LcdRotation::Rotate90;
    new
}

fn vmax() -> VmaxDevice {
    let options = VmaxOptions {
        screen_switch: true,
        stream: StreamSettings::new(1, 85),
    };
    let mut new = device(VmaxPanelModel::Vmax46Inch, options);
    new.base.brightness = 99;
    new
}
