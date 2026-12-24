//! The driver of a saved panel (`CreateDevice` of the C# tasks).

use ip_panels::beada::BeadaDriver;
use ip_panels::jpeg_serial::{JpegSerialConfig, JpegSerialDriver};
use ip_panels::ms9132::{Ms9132Config, Ms9132Driver, ScreenSwitch};
use ip_panels::thermalright::{PictureOptions, ThermalrightConfig, ThermalrightDriver};
use ip_panels::thermaltake::{ThermaltakeConfig, ThermaltakeDriver};
use ip_panels::turing_serial::TuringSerialDriver;
use ip_panels::{PanelDriver, lianli, turing_usb};

use super::links::Links;
use super::masks::Masks;
use super::spec::Spec;
use super::told::Told;
use super::wanted::Live;

/// A driver not running yet, with what is changed while it runs.
pub(super) struct Built {
    pub(super) spec: Spec,
    pub(super) driver: Box<dyn PanelDriver>,
    pub(super) told: Told,
    pub(super) handles: Handles,
}

/// The choices a driver takes apart from its settings.
#[derive(Default)]
pub(super) struct Handles {
    /// Mask and Flicker Fix of a Thermalright.
    pictures: Option<PictureOptions>,
    /// `ScreenSwitch` of a VMAX.
    screen: Option<ScreenSwitch>,
}

impl Handles {
    pub(super) fn apply(&self, live: &Live, masks: &Masks) {
        if let Some(pictures) = &self.pictures {
            pictures.set_mask(masks.of(&live.mask));
            pictures.set_flicker_fix(live.flicker_fix);
        }
        if let Some(screen) = &self.screen {
            screen.set(live.screen_on);
        }
    }
}

/// A driver with nothing changed while it runs.
fn plain(driver: impl PanelDriver + 'static, told: Told) -> (Box<dyn PanelDriver>, Told, Handles) {
    (Box::new(driver), told, Handles::default())
}

/// The families that keep a saved panel from others from the moment their driver
/// is made, running or not.
pub(super) fn claims(spec: &Spec) -> bool {
    matches!(
        spec,
        Spec::Thermalright { .. } | Spec::Thermaltake { .. } | Spec::Bridge { .. }
    )
}

fn simple(spec: &Spec, links: &Links) -> Option<(Box<dyn PanelDriver>, Told, Handles)> {
    let encoder = Links::encoder;
    Some(match spec {
        Spec::Beada { id } => {
            let driver = BeadaDriver::new(id, links.beada());
            let told = Told::Beada(driver.identity());
            plain(driver, told)
        }
        Spec::TuringUsb { model, id } => {
            let driver = turing_usb::driver(model, id, links.usb(), encoder());
            plain(driver, Told::Nothing)
        }
        Spec::LianLi { model, id } => {
            let driver = lianli::driver(model, id, links.usb(), encoder());
            plain(driver, Told::Nothing)
        }
        Spec::TuringSerial { model, id, port } => {
            let driver = TuringSerialDriver::new(*model, id, port, links.serial());
            plain(driver, Told::Nothing)
        }
        Spec::Jpeg { model, id, port } => {
            let config = JpegSerialConfig {
                model: *model,
                device_id: id.clone(),
                port: port.clone(),
                // `JPDT:52`: the products of other brands are only searched.
                oem_pids: false,
            };
            let driver = JpegSerialDriver::new(config, links.jpeg(), encoder());
            let told = Told::Jpeg(driver.identity());
            plain(driver, told)
        }
        _ => return None,
    })
}

type Made = (Box<dyn PanelDriver>, Told, Handles);

fn thermalright(config: ThermalrightConfig, links: &Links) -> Made {
    let driver = ThermalrightDriver::new(config, links.thermalright(), Links::encoder());
    let told = Told::Thermalright(driver.identity());
    let handles = Handles {
        pictures: Some(driver.picture_options()),
        screen: None,
    };
    (Box::new(driver), told, handles)
}

fn bridge(config: Ms9132Config, screen_on: bool, links: &Links) -> Made {
    let driver = Ms9132Driver::new(config, links.ms9132());
    let told = Told::Bridge(driver.identity());
    let screen = driver.screen_switch();
    screen.set(screen_on);
    let handles = Handles {
        pictures: None,
        screen: Some(screen),
    };
    (Box::new(driver), told, handles)
}

/// The drivers with choices changed while they run, and the Thermaltake.
fn chosen(spec: &Spec, live: &Live, links: &Links, masks: &Masks) -> Option<Made> {
    Some(match spec {
        Spec::Thermalright {
            model,
            id,
            location,
        } => {
            let config = ThermalrightConfig {
                device_id: id.clone(),
                location: location.clone(),
                model: *model,
                mask: masks.of(&live.mask),
                flicker_fix: live.flicker_fix,
            };
            thermalright(config, links)
        }
        Spec::Thermaltake { model, id } => {
            let config = ThermaltakeConfig {
                device_id: id.clone(),
                model,
            };
            let driver = ThermaltakeDriver::new(config, links.thermaltake(), Links::encoder());
            plain(driver, Told::Nothing)
        }
        Spec::Bridge { kind, id } => {
            let config = Ms9132Config {
                kind: *kind,
                device_id: id.clone(),
            };
            bridge(config, live.screen_on, links)
        }
        _ => return None,
    })
}

/// The driver of `spec`; none for a model not supported.
pub(super) fn build(spec: &Spec, live: &Live, links: &Links, masks: &Masks) -> Option<Built> {
    let made = simple(spec, links).or_else(|| chosen(spec, live, links, masks));
    made.map(|(driver, told, handles)| Built {
        spec: spec.clone(),
        driver,
        told,
        handles,
    })
}
