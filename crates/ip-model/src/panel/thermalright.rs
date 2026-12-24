//! The models of the Thermalright panels.

use crate::item::enums::xml_enum;

xml_enum! {
    /// `ThermalrightPanelModel`. The PM and sub bytes are those the panel answers with.
    ThermalrightPanelModel {
        /// `Unknown`: a panel the program could not tell apart.
        Unidentified = "Unknown",
        /// Grand, Hydro, Hyper and Peerless Vision 240/360, 480x480.
        PeerlessVision360 = "PeerlessVision360",
        /// Wonder Vision 360, 2400x1080.
        WonderVision360 = "WonderVision360",
        /// Wonder Vision 360 of a newer batch, 2400x1080.
        WonderVision360V2 = "WonderVision360V2",
        /// Rainbow Vision 360, 2400x1080.
        RainbowVision360 = "RainbowVision360",
        /// Levita Vision 360, 2400x1080.
        LevitaVision360 = "LevitaVision360",
        /// TL-M10 Vision, 1920x462.
        TLM10Vision = "TLM10Vision",
        /// Trofeo Vision 6.86" (HID); the resolution comes from the device.
        TrofeoVision = "TrofeoVision",
        /// The old name of `TrofeoVision`, which old files hold.
        TrofeoVision686 = "TrofeoVision686",
        /// Trofeo Vision 9.16" (bulk, LY chipset).
        TrofeoVision916 = "TrofeoVision916",
        /// Trofeo Vision 9.16" v2: reports 1920x599, draws 1920x480.
        TrofeoVision916V2 = "TrofeoVision916V2",
        /// Trofeo Vision 11.3": reports 1920x480, draws 1920x400.
        TrofeoVision113 = "TrofeoVision113",
        /// Trofeo Vision 9.16" (bulk, LY1 chipset).
        TrofeoVision916LY1 = "TrofeoVision916LY1",
        /// Frozen Warframe SE, 240x320.
        FrozenWarframe = "FrozenWarframe",
        /// LM26.
        FrozenWarframeLM26 = "FrozenWarframeLM26",
        /// Unnamed HID Trofeo, PM 0x20, 320x320.
        TrofeoVision320 = "TrofeoVision320",
        /// Unnamed HID Trofeo, PM 0x40, 1600x720.
        TrofeoVision1600x720 = "TrofeoVision1600x720",
        /// Unnamed HID Trofeo, PM 0x0A, 960x540.
        TrofeoVision960x540 = "TrofeoVision960x540",
        /// Unnamed HID Trofeo, PM 0x0C, 800x480.
        TrofeoVision800x480 = "TrofeoVision800x480",
        /// PM 0x24 (36) -> 240x240, RGB565 (SPI).
        AssassinSpirit120Vision = "AssassinSpirit120Vision",
        /// PM 0x31 (49) -> 240x320, RGB565 (SPI, TRCC: "Frozen Warframe").
        FrozenWarframe49 = "FrozenWarframe49",
        /// PM 0x32 (50) -> 320x320, Jpeg (TRCC: "Frozen Warframe").
        AS120Vision = "AS120Vision",
        /// PM 0x33 (51) -> 320x320, Jpeg (TRCC: "Frozen Warframe").
        AS120VisionB = "AS120VisionB",
        /// PM 0x34 (52) -> 320x240, RGB565 (SPI, TRCC: "BA120 Vision").
        BA120Vision = "BA120Vision",
        /// PM 0x35 (53) -> 320x320, Jpeg (TRCC: "LF20/LF21/LF22").
        BA120VisionB = "BA120VisionB",
        /// PM 0x36 (54) -> 360x360, Jpeg (TRCC: "LC5" fan LCD).
        LC5 = "LC5",
        /// PM 0x41 (65) -> 1920x462, Jpeg (TRCC: "Elite Vision 9.16"").
        EliteVision1920 = "EliteVision1920",
        /// PM 0x64 (100) -> 320x320, Jpeg (TRCC: "Frozen Warframe Pro/LM22").
        FrozenWarframePro = "FrozenWarframePro",
        /// PM 0x65 (101) -> 320x320, Jpeg (TRCC: "Elite Vision/LF14").
        EliteVisionHid = "EliteVisionHid",
        /// `ChiZhu` bulk, PM 0x20, 320x320.
        ChiZhuVision320x320 = "ChiZhuVision320x320",
        /// Elite Vision 360 ARGB Black, 320x320.
        EliteVision360 = "EliteVision360",
        /// SCSI 0402:3922: Frozen Warframe, Elite Vision 360.
        EliteVisionScsi = "EliteVisionScsi",
        /// SCSI 87CD:70DB: Frozen Horizon Pro, Core, Elite and Wonder Vision.
        ThermalrightScsi = "ThermalrightScsi",
        /// SCSI 0416:5406: LC1, LC2, LC3 and LC5 pump heads.
        WinbondScsi = "WinbondScsi",
        /// ALi chipset, device type 54 -> 320x240.
        AliVision320x240 = "AliVision320x240",
        /// ALi chipset, device type 101/102 -> 320x320.
        AliVision320x320 = "AliVision320x320",
        /// PM 3 -> 480x480.
        CoreVision = "CoreVision",
        /// PM 4, sub 1 -> 480x480.
        HyperVision = "HyperVision",
        /// PM 4, sub 2 -> 480x480.
        RP130Vision = "RP130Vision",
        /// PM 4, sub 3 -> 480x480.
        LM16SE = "LM16SE",
        /// PM 4, sub 4 -> 480x480.
        LF10V = "LF10V",
        /// PM 4, sub 5 -> 480x480.
        LM19SE = "LM19SE",
        /// PM 4, sub 0x2E (46) -> 480x480.
        PhantomSpirit120Vision = "PhantomSpirit120Vision",
        /// PM 129 -> 480x480.
        GrandVisionBulk = "GrandVisionBulk",
        /// PM 5 -> 320x240.
        MjolnirVision = "MjolnirVision",
        /// PM 6, sub 1 -> 480x480.
        FrozenWarframeUltra = "FrozenWarframeUltra",
        /// PM 6, sub 2 -> 480x480.
        FrozenVisionV2 = "FrozenVisionV2",
        /// PM 7/14, sub 1 or other -> 640x480.
        StreamVision = "StreamVision",
        /// PM 7/14, sub 2 -> 640x480.
        MjolnirVisionPro = "MjolnirVisionPro",
        /// PM 9, sub below 5 -> 854x480.
        LC2JD = "LC2JD",
        /// PM 9, sub >=5 -> 854x480.
        LF19 = "LF19",
        /// PM 11, sub 6 -> 854x480.
        LD8 = "LD8",
        /// PM 10, sub below 5 -> 960x540.
        LC3 = "LC3",
        /// PM 10, sub 5 -> 960x540.
        LF16 = "LF16",
        /// PM 10, sub 6 -> 960x540.
        LF18 = "LF18",
        /// PM 10, sub 7 -> 960x540.
        LD6 = "LD6",
        /// PM 16 -> 960x540.
        CZ2 = "CZ2",
        /// PM 12 -> 800x480.
        LF17 = "LF17",
        /// PM 13 -> 960x320.
        PC1 = "PC1",
        /// PM 17, sub 2 -> 960x320.
        LC9 = "LC9",
        /// PM 15, sub 1 -> 640x172.
        LC7 = "LC7",
        /// PM 15, sub 2 -> 640x172.
        LC8 = "LC8",
        /// PM 68 -> 1280x480.
        LM24 = "LM24",
        /// PM 128 -> 1280x480.
        LM24B = "LM24B",
        /// PM 1, sub 48 or PM 63/64, sub 1 -> 1600x720.
        LM22 = "LM22",
        /// PM 63/64, sub 2 -> 1600x720.
        LM27 = "LM27",
        /// PM 63/64, sub 3 -> 1600x720.
        LM30 = "LM30",
        /// PM 1, sub 49 or PM 65/66, sub 1-2 -> 1920x462.
        LF14 = "LF14",
        /// PM 65, sub 3/5 or PM 66, sub 3+ -> 1920x462.
        LD7 = "LD7",
        /// PM 65, sub 4 -> 1920x462.
        LD10 = "LD10",
        /// PM 69, sub 2 -> 1920x440.
        LD9 = "LD9",
    }
}
