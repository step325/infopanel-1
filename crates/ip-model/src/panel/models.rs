//! The enums of the panel devices, apart from the two long lists of models.

use crate::item::enums::xml_enum;

xml_enum! {
    /// How the picture is turned before it is sent (`LCD_ROTATION`).
    LcdRotation {
        /// As drawn.
        RotateNone = "RotateNone",
        /// A quarter turn clockwise.
        Rotate90 = "Rotate90FlipNone",
        /// Upside down.
        Rotate180 = "Rotate180FlipNone",
        /// Three quarter turns clockwise.
        Rotate270 = "Rotate270FlipNone",
    }
}

xml_enum! {
    /// What hides the camera hole of some Thermalright panels
    /// (`ThermalrightDisplayMask`).
    DisplayMask {
        /// Nothing.
        None = "None",
        /// A rounded left side.
        RoundedLeft = "RoundedLeft",
        /// Every side rounded.
        RoundedAll = "RoundedAll",
    }
}

xml_enum! {
    /// `TuringPanelModel`, which the file holds as a string: empty until known.
    TuringPanelModel {
        /// Turing 3.5".
        Turing35 = "TURING_3_5",
        /// Turing 3.5" with the Xuanfang firmware.
        Xuanfang35 = "XUANFANG_3_5",
        /// Rev C, 2".
        Rev2Inch = "REV_2INCH",
        /// Rev C, 5".
        Rev5Inch = "REV_5INCH",
        /// Rev C, 8".
        Rev8Inch = "REV_8INCH",
        /// USB, 8.8".
        Usb88Inch = "REV_88INCH_USB",
        /// USB, 8".
        Usb8Inch = "REV_8INCH_USB",
        /// USB, 9.2".
        Usb92Inch = "REV_92INCH_USB",
        /// USB, 4.6".
        Usb46Inch = "REV_46INCH_USB",
        /// USB, 5".
        Usb5Inch = "REV_5INCH_USB",
        /// USB, 1.6".
        Usb16Inch = "REV_16INCH_USB",
        /// USB, 2.1".
        Usb21Inch = "REV_21INCH_USB",
    }
}

xml_enum! {
    /// `LianLiPanelModel`.
    LianLiPanelModel {
        /// Universal Screen 8.8".
        UniversalScreen88Inch = "UniversalScreen88Inch",
        /// Universal Screen 9.2".
        UniversalScreen92Inch = "UniversalScreen92Inch",
        /// `HydroShift` II with a curved OLED.
        HydroShiftIIOledCurve = "HydroShiftIIOledCurve",
        /// `HydroShift` II with an LCD.
        HydroShiftIILcd = "HydroShiftIILcd",
    }
}

xml_enum! {
    /// `ThermaltakePanelModel`.
    ThermaltakePanelModel {
        /// `Unknown`: not told apart.
        Unidentified = "Unknown",
        /// `ToughLiquid` 6".
        ToughLiquid6Inch = "ToughLiquid6Inch",
        /// `ASRock` Phantom Gaming 360 LCD.
        AsrockPhantomGaming360Lcd = "AsrockPhantomGaming360LCD",
    }
}

xml_enum! {
    /// `JlPanelModel`.
    JlPanelModel {
        /// `Unknown`: not told apart.
        Unidentified = "Unknown",
        /// Chill Arc 360.
        ChillArc360 = "ChillArc360",
        /// The long strip.
        StripDisplay = "StripDisplay",
    }
}

xml_enum! {
    /// `JonsboPanelModel`.
    JonsboPanelModel {
        /// `Unknown`: not told apart.
        Unidentified = "Unknown",
        /// DS916.
        DS916 = "DS916",
        /// DS339.
        DS339 = "DS339",
    }
}

xml_enum! {
    /// `VmaxPanelModel`.
    VmaxPanelModel {
        /// `Unknown`: not told apart.
        Unidentified = "Unknown",
        /// The 4.6" panel.
        Vmax46Inch = "Vmax46Inch",
    }
}
