//! The models (`BeadaPanelModelDatabase.cs`, `BeadaPanelModelType.cs`).

/// One row of the model database.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BeadaModel {
    /// Byte 25 of the reply to `GetPanelInfo`.
    pub code: u8,
    /// Name of the C# enum value, which is what the settings file holds.
    pub enum_name: &'static str,
    /// Name shown to the user.
    pub name: &'static str,
    /// Native width in pixels.
    pub width: u32,
    /// Native height in pixels.
    pub height: u32,
    /// Physical width.
    pub width_mm: u32,
    /// Physical height.
    pub height_mm: u32,
}

const fn row(
    code: u8,
    enum_name: &'static str,
    name: &'static str,
    (width, height): (u32, u32),
    (width_mm, height_mm): (u32, u32),
) -> BeadaModel {
    BeadaModel {
        code,
        enum_name,
        name,
        width,
        height,
        width_mm,
        height_mm,
    }
}

/// Every known model, by code. `Model7` (code 1) has no row in the C# database.
pub const MODELS: [BeadaModel; 21] = [
    row(0, "Model5", "5", (800, 480), (108, 65)),
    row(2, "Model6", "6", (480, 1280), (60, 161)),
    row(3, "Model3", "3", (320, 480), (40, 62)),
    row(4, "Model4", "4", (480, 800), (56, 94)),
    row(10, "Model5C", "5C", (800, 480), (108, 65)),
    row(11, "Model5T", "5T", (800, 480), (108, 65)),
    row(12, "Model7C", "7C", (800, 480), (62, 110)),
    row(13, "Model3C", "3C", (480, 320), (62, 40)),
    row(14, "Model4C", "4C", (800, 480), (94, 56)),
    row(15, "Model6C", "6C", (1280, 480), (161, 60)),
    row(16, "Model6S", "6S", (1280, 480), (161, 60)),
    row(17, "Model2", "2", (480, 480), (53, 53)),
    row(18, "Model2W", "2W", (480, 480), (70, 70)),
    row(19, "Model7S", "7S", (1280, 400), (190, 59)),
    row(20, "Model5S", "5S", (480, 854), (62, 110)),
    row(21, "Model8", "8", (480, 1920), (54, 219)),
    row(22, "Model11", "11", (440, 1920), (58, 253)),
    row(23, "Model9", "9", (462, 1920), (55, 226)),
    row(24, "ModelY", "Y", (480, 1920), (54, 219)),
    row(25, "ModelX", "X", (440, 1920), (58, 253)),
    row(26, "ModelZ", "Z", (462, 1920), (55, 226)),
];

impl BeadaModel {
    /// The model of a code; none for a code outside the database.
    #[must_use]
    pub fn by_code(code: u8) -> Option<&'static Self> {
        MODELS.iter().find(|model| model.code == code)
    }
}
