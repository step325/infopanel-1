//! What every image item has.

use super::ImageType;
use super::slot::Slot;

/// The properties of `ImageDisplayItem`, shared by the items derived from it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageProperties {
    /// Which of the sources is shown (`Type`).
    pub image_type: ImageType,
    /// Path of the file; absent from the XML when `None`.
    pub file_path: Option<String>,
    /// The path is a file name in the assets of the profile.
    pub relative_path: bool,
    /// Address of a stream, `rtsp://` or `rtsps://`.
    pub rtsp_url: Option<String>,
    /// Address of a web image, `http://` or `https://`. In an [`super::HttpImageItem`]
    /// it is whatever the sensor said when the file was saved.
    pub http_url: Option<String>,
    /// Keeps the loaded image.
    pub cache: bool,
    /// Seconds between downloads of a web image, 0 for never. The Linux port calls it
    /// `RefreshIntervalSeconds`.
    pub refresh_interval: i32,
    /// Percent. In the images of a gauge the program overwrites it with the gauge's.
    pub scale: i32,
    /// Draws a color over the image.
    pub layer: bool,
    /// That color.
    pub layer_color: String,
    /// Sends the sound of a video to the panels.
    pub show_panel: bool,
    /// Volume of a video.
    pub volume: i32,
    /// Width, 0 for that of the image.
    pub width: i32,
    /// Height, 0 for that of the image.
    pub height: i32,
}

impl Default for ImageProperties {
    fn default() -> Self {
        Self {
            image_type: ImageType::File,
            file_path: None,
            relative_path: false,
            rtsp_url: None,
            http_url: None,
            cache: true,
            refresh_interval: 0,
            scale: 100,
            layer: false,
            layer_color: "#77FFFFFF".to_owned(),
            show_panel: false,
            volume: 0,
            width: 0,
            height: 0,
        }
    }
}

impl ImageProperties {
    /// `ReadOnly` is a property of the C# class that is always `false`.
    pub(crate) const NAMES: &'static [&'static str] = &[
        "Type",
        "ReadOnly",
        "FilePath",
        "RelativePath",
        "RtspUrl",
        "HttpUrl",
        "Cache",
        "RefreshInterval",
        "Scale",
        "Layer",
        "LayerColor",
        "ShowPanel",
        "Volume",
        "Width",
        "Height",
    ];

    pub(crate) fn slot(&mut self, name: &str) -> Option<Slot<'_>> {
        Some(match name {
            "Type" => Slot::ImageType(&mut self.image_type),
            "ReadOnly" => Slot::Fixed("false"),
            "FilePath" => Slot::OptionalText(&mut self.file_path),
            "RelativePath" => Slot::Bool(&mut self.relative_path),
            "RtspUrl" => Slot::Address(&mut self.rtsp_url, ["rtsp://", "rtsps://"]),
            "HttpUrl" => Slot::Address(&mut self.http_url, ["http://", "https://"]),
            "Cache" => Slot::Bool(&mut self.cache),
            "RefreshInterval" => Slot::Seconds(&mut self.refresh_interval),
            "Scale" => Slot::Int(&mut self.scale),
            "Layer" => Slot::Bool(&mut self.layer),
            "LayerColor" => Slot::LayerColor(&mut self.layer_color),
            "ShowPanel" => Slot::Bool(&mut self.show_panel),
            "Volume" => Slot::Int(&mut self.volume),
            "Width" => Slot::Int(&mut self.width),
            "Height" => Slot::Int(&mut self.height),
            _ => return None,
        })
    }
}
