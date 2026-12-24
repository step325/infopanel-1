/// An enum held as its member name, whatever the enum.
pub(crate) trait XmlName {
    /// Takes the member with this name.
    fn read(&mut self, text: &str);
    /// The name to write.
    fn written(&self) -> &str;
}

/// Declares an enum written by member name, which also holds the names it does not know.
macro_rules! xml_enum {
    ($(#[$doc:meta])* $name:ident { $($(#[$member:meta])* $variant:ident = $text:literal,)+ }) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq)]
        pub enum $name {
            $($(#[$member])* $variant,)+
            /// A name this version does not know, written back as it is.
            Unknown(String),
        }

        impl $name {
            /// Reads the member name, with its exact case.
            pub fn from_xml(text: &str) -> Self {
                match text {
                    $($text => Self::$variant,)+
                    other => Self::Unknown(other.to_owned()),
                }
            }

            /// The member name as the file holds it.
            pub fn as_xml(&self) -> &str {
                match self {
                    $(Self::$variant => $text,)+
                    Self::Unknown(text) => text,
                }
            }
        }

        impl $crate::item::enums::XmlName for $name {
            fn read(&mut self, text: &str) {
                *self = Self::from_xml(text);
            }

            fn written(&self) -> &str {
                self.as_xml()
            }
        }
    };
}

pub(crate) use xml_enum;

xml_enum! {
    /// Where a sensor value comes from.
    SensorType {
        /// HWiNFO shared memory.
        HwInfo = "HwInfo",
        /// LibreHardwareMonitor.
        Libre = "Libre",
        /// A plugin.
        Plugin = "Plugin",
        /// A kernel sensor of the Linux port; the Windows program cannot read it.
        Hwmon = "Hwmon",
    }
}

xml_enum! {
    /// Which of the values of a sensor is shown.
    SensorValueType {
        /// The current value.
        Now = "NOW",
        /// The minimum.
        Min = "MIN",
        /// The maximum.
        Max = "MAX",
        /// The average.
        Average = "AVERAGE",
    }
}

xml_enum! {
    /// Which source an image shows (`ImageDisplayItem.ImageType`).
    ImageType {
        /// A file.
        File = "FILE",
        /// A web address.
        Url = "URL",
        /// A video stream.
        Rtsp = "RTSP",
    }
}

xml_enum! {
    /// How a graph is drawn (`GraphDisplayItem.GraphType`).
    GraphType {
        /// A line through the values.
        Line = "LINE",
        /// One column per value.
        Histogram = "HISTOGRAM",
    }
}

xml_enum! {
    /// The outline of a shape (`ShapeDisplayItem.ShapeType`).
    ShapeType {
        /// Rectangle.
        Rectangle = "Rectangle",
        /// Capsule.
        Capsule = "Capsule",
        /// Trapezoid.
        Trapezoid = "Trapezoid",
        /// Parallelogram.
        Parallelogram = "Parallelogram",
        /// Ellipse.
        Ellipse = "Ellipse",
        /// Triangle.
        Triangle = "Triangle",
        /// Pentagon.
        Pentagon = "Pentagon",
        /// Hexagon.
        Hexagon = "Hexagon",
        /// Octagon.
        Octagon = "Octagon",
        /// Star.
        Star = "Star",
        /// Plus sign.
        Plus = "Plus",
        /// Arrow.
        Arrow = "Arrow",
    }
}

xml_enum! {
    /// How the gradient of a shape runs (`Drawing.GradientType`).
    GradientType {
        /// Along a line.
        Linear = "Linear",
        /// Around the center.
        Sweep = "Sweep",
        /// From the center outwards.
        Radial = "Radial",
        /// In diamonds.
        Diamond = "Diamond",
        /// Mirrored.
        Reflected = "Reflected",
        /// In a spiral.
        Spiral = "Spiral",
    }
}
