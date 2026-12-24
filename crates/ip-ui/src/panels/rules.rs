//! What a model of a family offers (`UsbPanelsPage.xaml`, `*PanelDevice.cs`).

use ip_model::{ThermalrightPanelModel, TuringPanelModel};

use crate::PanelFamily;

/// The USB Turing panels stream pictures; the serial ones have no rate or quality
/// (`IsUsbDevice` of `TuringPanelModelDatabase.cs:19-25`).
pub(crate) fn streams(family: PanelFamily, model: &str) -> bool {
    use TuringPanelModel as T;
    family != PanelFamily::Turing
        || matches!(
            T::from_xml(model),
            T::Usb88Inch
                | T::Usb8Inch
                | T::Usb92Inch
                | T::Usb46Inch
                | T::Usb5Inch
                | T::Usb16Inch
                | T::Usb21Inch
        )
}

/// The highest frame rate of the slider of a family.
pub(crate) fn max_frame_rate(family: PanelFamily) -> i32 {
    match family {
        PanelFamily::Thermalright | PanelFamily::Thermaltake | PanelFamily::Vmax => 30,
        _ => 60,
    }
}

/// The highest brightness a family keeps (`VmaxPanelDevice.cs:44`).
pub(crate) fn max_brightness(family: PanelFamily) -> i32 {
    if family == PanelFamily::Vmax { 99 } else { 100 }
}

/// The panels with a camera hole to hide (`ThermalrightPanelDevice.cs:85-94`).
pub(crate) fn has_display_mask(model: &str) -> bool {
    use ThermalrightPanelModel as T;
    matches!(
        T::from_xml(model),
        T::WonderVision360 | T::WonderVision360V2 | T::RainbowVision360 | T::LevitaVision360
    )
}

/// The panels some of which flicker (`ThermalrightPanelDevice.cs:114-115`).
pub(crate) fn has_flicker_fix(model: &str) -> bool {
    use ThermalrightPanelModel as T;
    matches!(
        T::from_xml(model),
        T::TrofeoVision916 | T::TrofeoVision916V2
    )
}

/// Whether the identifier is of a Lian Li panel, which old files list among the Turing
/// ones and the original hides there (`LianLiPanelModelDatabase.cs:74-81`).
pub(crate) fn is_lian_li(device_id: &str) -> bool {
    let hex = |text: &str, at: usize| {
        let digits = text.get(at..at + 4)?;
        u16::from_str_radix(digits, 16).ok()
    };
    device_id.match_indices("VID_").any(|(at, _)| {
        let rest = &device_id[at + 4..];
        let product = rest.get(4..9) == Some("&PID_");
        let products = [0xa088, 0xa092, 0xa068, 0xa034];
        product
            && hex(rest, 0) == Some(0x1cbe)
            && hex(rest, 9).is_some_and(|p| products.contains(&p))
    })
}
