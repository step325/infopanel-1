//! What the drivers know of a saved model, as the page shows it (the model
//! databases of the C#).

#[cfg(test)]
mod tests;

use ip_panels::jpeg_serial::JpegSerialModel;
use ip_panels::ms9132::Ms9132Kind;
use ip_panels::thermalright::{Pixels, ThermalrightModel};
use ip_panels::thermaltake::ThermaltakeModel;
use ip_panels::turing_serial::TuringSerialModel;
use ip_panels::{DesUsbModel, beada, lianli, turing_usb};
use ip_ui::{PanelFamily, PanelModelInfo};

fn info(name: &str, width: u32, height: u32, jpeg_quality: bool) -> PanelModelInfo {
    PanelModelInfo {
        name: name.to_owned(),
        width,
        height,
        jpeg_quality,
    }
}

fn des(models: &[DesUsbModel], name: &str) -> Option<PanelModelInfo> {
    let model = models.iter().find(|model| model.enum_name == name)?;
    Some(info(model.name, model.width, model.height, true))
}

fn turing(name: &str) -> Option<PanelModelInfo> {
    des(&turing_usb::MODELS, name).or_else(|| {
        let model = TuringSerialModel::from_enum_name(name)?;
        let (width, height) = model.size();
        Some(info(model.name(), width, height, false))
    })
}

fn thermalright(name: &str, flicker_fix: bool) -> Option<PanelModelInfo> {
    let model = ThermalrightModel::from_enum_name(name)?;
    let cut = matches!(name, "TrofeoVision916" | "TrofeoVision916V2");
    // The rows left by the Flicker Fix (`DisplayHeight`).
    let height = if flicker_fix && cut {
        462
    } else {
        model.height
    };
    let shown = format!("Thermalright {}", model.name);
    let jpeg = model.pixels == Pixels::Jpeg;
    Some(info(&shown, model.width, height, jpeg))
}

fn jpeg_serial(name: &str) -> Option<PanelModelInfo> {
    let model = JpegSerialModel::from_enum_name(name)?;
    let (width, height) = model.size();
    Some(info(model.name(), width, height, true))
}

/// The panel of `family` saved with the model `name`.
pub(crate) fn model_info(
    family: PanelFamily,
    name: &str,
    flicker_fix: bool,
) -> Option<PanelModelInfo> {
    match family {
        PanelFamily::Beada => {
            let model = beada::MODELS.iter().find(|model| model.enum_name == name)?;
            Some(info(model.name, model.width, model.height, false))
        }
        PanelFamily::Turing => turing(name),
        PanelFamily::LianLi => des(&lianli::MODELS, name),
        PanelFamily::Thermalright => thermalright(name, flicker_fix),
        PanelFamily::Thermaltake => {
            let model = ThermaltakeModel::from_enum_name(name)?;
            Some(info(model.name, model.width, model.height, true))
        }
        PanelFamily::Jl => jpeg_serial(name),
        // Its pictures go raw through the bridge.
        PanelFamily::Jonsbo if name == "DS339" => {
            Some(info(Ms9132Kind::Ds339.name(), 376, 960, false))
        }
        PanelFamily::Jonsbo => jpeg_serial(name),
        PanelFamily::Vmax => Some(info(Ms9132Kind::Vmax46.name(), 320, 960, false)),
    }
}
