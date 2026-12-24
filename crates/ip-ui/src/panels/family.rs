//! What differs between the eight families, so that one component serves them all.

use ip_model::{
    BeadaPanelModel, DisplayMask, JlPanelModel, JonsboPanelModel, LianLiPanelModel, Listed,
    MultiDeviceModes, PanelDevice, PanelDevices, PanelModel, StreamSettings, ThermalrightOptions,
    ThermalrightPanelModel, ThermaltakePanelModel, TuringPanelModel, VmaxOptions, VmaxPanelModel,
};

use crate::PanelFamily;

/// The settings only some families save.
#[derive(Default)]
pub(crate) struct Extras<'a> {
    pub stream: Option<&'a mut StreamSettings>,
    pub mask: Option<&'a mut DisplayMask>,
    pub flicker_fix: Option<&'a mut bool>,
    pub screen_switch: Option<&'a mut bool>,
}

/// The model of a family, as the component needs it.
pub(crate) trait Family: PanelModel {
    const FAMILY: PanelFamily;
    fn devices(devices: &mut PanelDevices) -> &mut Vec<Listed<PanelDevice<Self>>>;
    fn switch(modes: &mut MultiDeviceModes) -> &mut bool;
    fn extras(options: &mut Self::Options) -> Extras<'_>;
    fn parse(name: &str) -> Self;
    fn name(&self) -> &str;
}

macro_rules! families {
    ($($model:ident = $family:ident, $field:ident, $extras:expr;)+) => {
        $(
            impl Family for $model {
                const FAMILY: PanelFamily = PanelFamily::$family;

                fn devices(devices: &mut PanelDevices) -> &mut Vec<Listed<PanelDevice<Self>>> {
                    &mut devices.$field
                }

                fn switch(modes: &mut MultiDeviceModes) -> &mut bool {
                    &mut modes.$field
                }

                fn extras(options: &mut Self::Options) -> Extras<'_> {
                    $extras(options)
                }

                fn parse(name: &str) -> Self {
                    Self::from_xml(name)
                }

                fn name(&self) -> &str {
                    self.as_xml()
                }
            }
        )+
    };
}

fn streamed(stream: &mut StreamSettings) -> Extras<'_> {
    Extras {
        stream: Some(stream),
        ..Extras::default()
    }
}

fn none(_: &mut ()) -> Extras<'_> {
    Extras::default()
}

fn thermalright(options: &mut ThermalrightOptions) -> Extras<'_> {
    Extras {
        stream: Some(&mut options.stream),
        mask: Some(&mut options.display_mask),
        flicker_fix: Some(&mut options.flicker_fix),
        screen_switch: None,
    }
}

fn vmax(options: &mut VmaxOptions) -> Extras<'_> {
    Extras {
        stream: Some(&mut options.stream),
        screen_switch: Some(&mut options.screen_switch),
        ..Extras::default()
    }
}

families! {
    BeadaPanelModel = Beada, beada, none;
    TuringPanelModel = Turing, turing, streamed;
    LianLiPanelModel = LianLi, lian_li, streamed;
    ThermalrightPanelModel = Thermalright, thermalright, thermalright;
    ThermaltakePanelModel = Thermaltake, thermaltake, streamed;
    JlPanelModel = Jl, jl, streamed;
    JonsboPanelModel = Jonsbo, jonsbo, streamed;
    VmaxPanelModel = Vmax, vmax, vmax;
}

/// Runs `$body` with `$model` naming the model type of `$family`.
macro_rules! with_family {
    ($family:expr, $model:ident => $body:expr) => {{
        use $crate::PanelFamily as F;
        match $family {
            F::Beada => {
                type $model = ip_model::BeadaPanelModel;
                $body
            }
            F::Turing => {
                type $model = ip_model::TuringPanelModel;
                $body
            }
            F::LianLi => {
                type $model = ip_model::LianLiPanelModel;
                $body
            }
            F::Thermalright => {
                type $model = ip_model::ThermalrightPanelModel;
                $body
            }
            F::Thermaltake => {
                type $model = ip_model::ThermaltakePanelModel;
                $body
            }
            F::Jl => {
                type $model = ip_model::JlPanelModel;
                $body
            }
            F::Jonsbo => {
                type $model = ip_model::JonsboPanelModel;
                $body
            }
            F::Vmax => {
                type $model = ip_model::VmaxPanelModel;
                $body
            }
        }
    }};
}

pub(crate) use with_family;
