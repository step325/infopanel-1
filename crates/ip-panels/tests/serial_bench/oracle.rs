//! Reading of `data/turing_serial/sessions.txt`.

use std::sync::Arc;

use ip_frame::{AlphaType, Frame, PixelFormat};
use ip_panels::turing_serial::TuringSerialModel;
use ip_transport::FakeDevice;

use super::TIMED_OUT;

/// What the script did in one turn of the loop.
pub enum Turn {
    Show(String),
    Light(u8),
    Idle,
}

/// One scenario of the oracle.
pub struct Scenario {
    pub model: TuringSerialModel,
    pub light: u8,
    /// The settings the port was opened with.
    pub opening: String,
    /// The turns of the loop, with the text of their line.
    pub turns: Vec<(Turn, String)>,
    /// The journal expected from the port.
    pub expected: Vec<String>,
    /// Whether the C# logged an error.
    pub failed: bool,
    /// Length and hex of each thing the panel says, in order.
    replies: Vec<(usize, String)>,
}

fn unhex(field: &str) -> Vec<u8> {
    let pairs = (0..field.len() / 2).map(|at| &field[at * 2..at * 2 + 2]);
    pairs
        .map(|pair| u8::from_str_radix(pair, 16).unwrap())
        .collect()
}

fn turn(text: &str) -> Turn {
    let words: Vec<&str> = text.splitn(3, ' ').collect();
    match words[1] {
        "show" => Turn::Show(words[2].to_owned()),
        "light" => Turn::Light(words[2].parse().unwrap()),
        _ => Turn::Idle,
    }
}

impl Scenario {
    pub fn load(name: &str) -> Self {
        let text = include_str!("../data/turing_serial/sessions.txt");
        let lines: Vec<&str> = text
            .lines()
            .filter_map(|line| line.strip_prefix(name)?.strip_prefix(' '))
            .collect();
        let head: Vec<&str> = lines[0].split(' ').collect();
        let mut scenario = Self {
            model: TuringSerialModel::from_enum_name(head[1]).unwrap(),
            light: head[2].parse().unwrap(),
            opening: String::new(),
            turns: Vec::new(),
            expected: Vec::new(),
            failed: false,
            replies: Vec::new(),
        };
        lines[1..].iter().for_each(|line| scenario.take(line));
        scenario
    }

    fn take(&mut self, line: &str) {
        let (kind, rest) = line.split_once(' ').unwrap();
        match kind {
            "A" => {
                let (length, hex) = rest.split_once(' ').unwrap();
                let hex = if hex == "-" { "" } else { hex };
                self.replies.push((length.parse().unwrap(), hex.to_owned()));
            }
            "E" => self.failed = true,
            "C" if rest.starts_with("open ") => self.opening = rest.to_owned(),
            "T" => {
                self.turns.push((turn(rest), rest.to_owned()));
                self.expected.push(line.to_owned());
            }
            // The C# leaves the write deadline of revision A unset.
            "W" => self.expected.push(line.replacen("W -1 ", "W 1000 ", 1)),
            _ => self.expected.push(line.to_owned()),
        }
    }

    /// Queues what the panel says. A greeting without its closing NUL, or an
    /// answer that never comes, ends in a timeout.
    pub fn queue(&self, port: &FakeDevice) {
        for (at, (length, hex)) in self.replies.iter().enumerate() {
            let mut data = unhex(hex);
            if *length > 0 {
                data.resize(*length, 0);
                port.push_read(&data);
            }
            let greeting = at == 0 && self.model != TuringSerialModel::Turing35;
            if *length == 0 || (greeting && data.last() != Some(&0)) {
                port.push_read_error(TIMED_OUT);
            }
        }
    }
}

/// The picture of a `show` line: the gradient of the oracle, then rectangles of
/// premultiplied BGRA.
pub fn picture(spec: &str) -> Arc<Frame> {
    let mut words = spec.split(' ');
    let width: usize = words.next().unwrap().parse().unwrap();
    let height: usize = words.next().unwrap().parse().unwrap();
    let mut data = Vec::with_capacity(width * height * 4);
    for y in 0..height {
        for x in 0..width {
            let third = (x >> 8) | ((y >> 8) << 4);
            data.extend_from_slice(&[x as u8, y as u8, third as u8, 255]);
        }
    }
    for area in words {
        let fields: Vec<&str> = area.split(',').collect();
        let [x, y, w, h] = [0, 1, 2, 3].map(|at| fields[at].parse::<usize>().unwrap());
        let color = unhex(fields[4]);
        for row in y..y + h {
            let from = (row * width + x) * 4;
            data[from..from + w * 4].copy_from_slice(&color.repeat(w));
        }
    }
    let (format, alpha) = (PixelFormat::Bgra8888, AlphaType::Premultiplied);
    Arc::new(Frame::new(width as u32, height as u32, format, alpha, data).unwrap())
}
