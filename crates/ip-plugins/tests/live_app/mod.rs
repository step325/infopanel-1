//! What the app does with the events of the real host: the sensor store and the images.
//! The named mappings of the oracle's host are files under `maps` in its working folder
//! (`tools/oracle/plugin-wire/graphics/MemoryMappedFileShim.cs`).

use std::fs::File;
use std::io;
use std::os::unix::fs::FileExt;
use std::path::PathBuf;
use std::sync::Arc;

use ip_plugins::{
    HostEvent, ImageMemory, ImageOpener, PluginImages, RgbaImage, SensorBridge, plugin_image_uri,
};
use ip_sensors::{SensorId, SensorStore, Value};

struct Mapped {
    file: File,
    size: usize,
}

impl ImageMemory for Mapped {
    fn size(&self) -> usize {
        self.size
    }

    fn active_index(&self) -> u32 {
        let mut word = [0; 4];
        assert!(self.read(0, &mut word));
        u32::from_le_bytes(word)
    }

    fn read(&self, offset: usize, into: &mut [u8]) -> bool {
        self.file.read_exact_at(into, offset as u64).is_ok()
    }
}

struct Maps(PathBuf);

impl ImageOpener for Maps {
    fn open(&self, name: &str, _size: usize) -> io::Result<Arc<dyn ImageMemory>> {
        let file = File::open(self.0.join(name))?;
        let size = usize::try_from(file.metadata()?.len()).map_err(io::Error::other)?;
        Ok(Arc::new(Mapped { file, size }))
    }
}

pub struct App {
    store: Arc<SensorStore>,
    bridge: SensorBridge,
    images: PluginImages,
}

impl App {
    pub fn new(home: PathBuf) -> Self {
        let store = Arc::new(SensorStore::new());
        Self {
            bridge: SensorBridge::new(store.clone()),
            images: PluginImages::new(Box::new(Maps(home.join("maps")))),
            store,
        }
    }

    pub fn apply(&mut self, event: &HostEvent) {
        self.bridge.apply(event);
        let failures = self.images.apply(event);
        assert!(failures.is_empty(), "{failures:?}");
    }

    pub fn value(&self, path: &str) -> Option<Value> {
        let id = SensorId::Plugin(path.into());
        let snapshot = self.store.snapshot();
        snapshot.get(&id).map(|reading| reading.value.clone())
    }

    /// Value and unit of a sensor.
    pub fn sensor(&self, path: &str) -> Option<(f64, String)> {
        let id = SensorId::Plugin(path.into());
        let snapshot = self.store.snapshot();
        let reading = snapshot.get(&id)?;
        Some((reading.now()?, reading.unit.to_string()))
    }

    /// The frame of the image that the entry at `path` names.
    pub fn frame(&self, path: &str) -> RgbaImage {
        let Some(Value::Text(uri)) = self.value(path) else {
            panic!("no image entry at {path}");
        };
        let (plugin, image) = plugin_image_uri(&uri).unwrap();
        let mut frame = RgbaImage::default();
        self.images.read(plugin, image, &mut frame).unwrap();
        frame
    }

    /// The ids the profiles save, long and short, with what the plugin holds at the start.
    pub fn holds_what_was_loaded(&self) {
        let load = self.sensor("/wire/values/load");
        assert_eq!(load, Some((12.5, "%".to_owned())));
        // The container of `bare` is ephemeral.
        assert_eq!(self.sensor("/bare/free"), Some((3.0, " GB".to_owned())));
        assert!(self.value("/bare/drive/free").is_none());
        let Some(Value::Table(table)) = self.value("/wire/values/table") else {
            panic!("no table");
        };
        assert_eq!((table.columns.len(), table.rows.len()), (3, 2));
        assert_eq!(&*table.default_format, "0:200|1:60");
        let canvas = self.frame("/wire/__images_wire/canvas");
        assert_eq!((canvas.width, canvas.pixels), (4, vec![0; 32]));
    }
}
