//! The sessions observed by `tools/oracle/thermalright`, and replies laid out
//! as in its `Cases.cs`.

pub const CHIZHU: &str = include_str!("../data/thermalright/chizhu_sessions.txt");
pub const TROFEO: &str = include_str!("../data/thermalright/trofeo_sessions.txt");

#[derive(Default)]
pub struct Case {
    pub name: String,
    /// Model of the settings before the session.
    pub saved: String,
    /// Length of the picture given to the original; none if it drew one.
    pub data: Option<usize>,
    pub brightness: u8,
    /// Endpoints of each interface of the bulk device, if there is one.
    pub bulk: Vec<Vec<u8>>,
    pub replies: Vec<Vec<u8>>,
    pub journal: Vec<String>,
    /// Model, name, serial number, device information and error at the end.
    pub result: Vec<String>,
}

fn bytes(hex: &str) -> Vec<u8> {
    if hex == "-" {
        return Vec::new();
    }
    let pairs = (0..hex.len()).step_by(2);
    pairs
        .map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap())
        .collect()
}

pub fn cases(file: &str) -> Vec<Case> {
    let mut cases: Vec<Case> = Vec::new();
    for text in file.lines() {
        let (word, rest) = text.split_once(' ').unwrap();
        if word == "case" {
            let name = rest.to_owned();
            cases.push(Case {
                name,
                ..Case::default()
            });
            continue;
        }
        let case = cases.last_mut().unwrap();
        match word {
            "saved" => case.saved = rest.to_owned(),
            "data" => case.data = rest.parse().ok(),
            "brightness" => case.brightness = rest.parse().unwrap(),
            "bulk" => case.bulk = rest.split('/').map(bytes).collect(),
            "reply" => case.replies.push(bytes(rest)),
            "result" => case.result = rest.split(';').map(str::to_owned).collect(),
            _ => case.journal.push(text.to_owned()),
        }
    }
    cases
}

pub fn chizhu_reply(identifier: &str, pm: u8, sub: u8) -> Vec<u8> {
    let mut reply = vec![0; 64];
    reply[4..4 + identifier.len()].copy_from_slice(identifier.as_bytes());
    (reply[24], reply[28]) = (pm, sub);
    reply
}

pub fn trofeo_reply(pm: u8) -> Vec<u8> {
    let mut reply = vec![0; 512];
    reply[..4].copy_from_slice(&[0xda, 0xdb, 0xdc, 0xdd]);
    (reply[5], reply[12]) = (pm, 1);
    reply
}
