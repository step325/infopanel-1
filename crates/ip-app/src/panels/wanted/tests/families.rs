//! Each of the eight families: its own switch and its driver.

use ip_model::{
    BeadaDevice, JlDevice, JonsboDevice, JonsboPanelModel, LianLiDevice, Listed, Settings,
    ThermalrightDevice, ThermaltakeDevice, TuringDevice, TuringPanelModel, VmaxDevice,
};
use ip_panels::jpeg_serial::JpegSerialModel;
use ip_panels::lianli;
use ip_panels::ms9132::Ms9132Kind;
use ip_panels::thermalright::ThermalrightModel;
use ip_panels::thermaltake::ThermaltakeModel;
use ip_panels::turing_serial::TuringSerialModel;
use ip_ui::PanelFamily;

use super::super::{Entry, Spec, entries};
use super::known;

/// An enabled device named `id`, plugged in at `at-<id>`.
macro_rules! saved {
    ($device:ty, $id:literal) => {{
        let mut device = <$device>::default();
        device.base.device_id = $id.to_owned();
        device.base.device_location = concat!("at-", $id).to_owned();
        device.base.enabled = true;
        device
    }};
}

/// One panel of every family, two of Jonsbo, with the switches of all families off.
fn one_of_each() -> Settings {
    let mut settings = Settings::default();
    let mut turing = saved!(TuringDevice, "turing");
    turing.model = TuringPanelModel::Turing35;
    let mut ds916 = saved!(JonsboDevice, "ds916");
    ds916.model = JonsboPanelModel::DS916;
    let mut ds339 = saved!(JonsboDevice, "ds339");
    ds339.model = JonsboPanelModel::DS339;
    let devices = &mut settings.devices;
    devices
        .beada
        .push(Listed::Known(saved!(BeadaDevice, "beada")));
    devices.turing.push(Listed::Known(turing));
    devices
        .lian_li
        .push(Listed::Known(saved!(LianLiDevice, "lian")));
    devices
        .thermalright
        .push(Listed::Known(saved!(ThermalrightDevice, "right")));
    devices
        .thermaltake
        .push(Listed::Known(saved!(ThermaltakeDevice, "take")));
    devices.jl.push(Listed::Known(saved!(JlDevice, "jl")));
    devices
        .jonsbo
        .extend([Listed::Known(ds916), Listed::Known(ds339)]);
    devices.vmax.push(Listed::Known(saved!(VmaxDevice, "vmax")));
    settings
}

fn jpeg(model: JpegSerialModel, id: &str) -> Spec {
    Spec::Jpeg {
        model,
        id: id.to_owned(),
        port: format!("at-{id}"),
    }
}

fn bridge(kind: Ms9132Kind, id: &str) -> Spec {
    Spec::Bridge {
        kind,
        id: id.to_owned(),
    }
}

/// The switch of a family, and the drivers of its saved panels.
type Case = (PanelFamily, fn(&mut Settings), Vec<Spec>);

fn usb_cases() -> Vec<Case> {
    let beada = Spec::Beada {
        id: "beada".to_owned(),
    };
    let turing = Spec::TuringSerial {
        model: TuringSerialModel::Turing35,
        id: "turing".to_owned(),
        port: "at-turing".to_owned(),
    };
    let lian = Spec::LianLi {
        model: &lianli::MODELS[0],
        id: "lian".to_owned(),
    };
    let right = Spec::Thermalright {
        model: ThermalrightModel::from_enum_name("WonderVision360"),
        id: "right".to_owned(),
        location: "at-right".to_owned(),
    };
    let take = Spec::Thermaltake {
        model: ThermaltakeModel::from_enum_name("ToughLiquid6Inch").unwrap(),
        id: "take".to_owned(),
    };
    vec![
        (
            PanelFamily::Beada,
            |s| s.multi_device.beada = true,
            vec![beada],
        ),
        (
            PanelFamily::Turing,
            |s| s.multi_device.turing = true,
            vec![turing],
        ),
        (
            PanelFamily::LianLi,
            |s| s.multi_device.lian_li = true,
            vec![lian],
        ),
        (
            PanelFamily::Thermalright,
            |s| s.multi_device.thermalright = true,
            vec![right],
        ),
        (
            PanelFamily::Thermaltake,
            |s| s.multi_device.thermaltake = true,
            vec![take],
        ),
    ]
}

fn other_cases() -> Vec<Case> {
    let ds339 = bridge(Ms9132Kind::Ds339, "ds339");
    vec![
        (
            PanelFamily::Jl,
            |s| s.multi_device.jl = true,
            vec![jpeg(JpegSerialModel::ChillArc360, "jl")],
        ),
        (
            PanelFamily::Jonsbo,
            |s| s.multi_device.jonsbo = true,
            vec![jpeg(JpegSerialModel::Ds916, "ds916"), ds339],
        ),
        (
            PanelFamily::Vmax,
            |s| s.multi_device.vmax = true,
            vec![bridge(Ms9132Kind::Vmax46, "vmax")],
        ),
    ]
}

fn running(settings: &Settings) -> Vec<Entry> {
    let all = entries(settings, &known()).into_iter();
    all.filter(|entry| entry.enabled).collect()
}

/// 05-02, 05-21 and the like: the switch of a family starts its panels alone, each with
/// the driver of its model.
#[test]
fn each_family_starts_with_its_own_switch_and_its_driver() {
    assert!(running(&one_of_each()).is_empty(), "every family off");
    for (family, switch, specs) in usb_cases().into_iter().chain(other_cases()) {
        let mut settings = one_of_each();
        switch(&mut settings);
        let found = running(&settings);
        assert!(found.iter().all(|e| e.key.family == family), "{family:?}");
        let built: Vec<Spec> = found.into_iter().map(|entry| entry.spec).collect();
        assert_eq!(built, specs, "{family:?}");
    }
}

/// `VmaxPanelDevice.cs:44`: the brightness stops at 99; the screen switch is told to
/// the running panel.
#[test]
fn a_vmax_takes_its_screen_switch_and_no_more_than_99_of_brightness() {
    let mut settings = one_of_each();
    let live = |settings: &Settings| entries(settings, &known()).pop().unwrap().live;
    for (saved, taken, screen) in [(100, 99, false), (40, 40, true)] {
        if let Listed::Known(device) = &mut settings.devices.vmax[0] {
            device.base.brightness = saved;
            device.options.screen_switch = screen;
        }
        let live = live(&settings);
        assert_eq!((live.settings.brightness, live.screen_on), (taken, screen));
    }
}
