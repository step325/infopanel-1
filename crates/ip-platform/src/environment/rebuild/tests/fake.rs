//! A made up system and block of variables, which note what is done in which order.

use super::*;

pub type Vars = Vec<(OsString, OsString)>;

pub const ALL: [Folder; 11] = [
    Folder::Windows,
    Folder::System,
    Folder::ProgramData,
    Folder::Public,
    Folder::ProgramFiles,
    Folder::ProgramFilesX86,
    Folder::ProgramFilesX64,
    Folder::CommonProgramFiles,
    Folder::Profile,
    Folder::RoamingAppData,
    Folder::LocalAppData,
];

#[derive(Default)]
pub struct Fake {
    pub log: Rc<RefCell<Vec<String>>>,
    vars: Rc<RefCell<Vars>>,
    pub windows: &'static str,
    pub untold: Option<Folder>,
    /// A folder told as something else than usual.
    pub odd: Option<(Folder, &'static str)>,
    pub nameless: bool,
    pub wine: bool,
    /// The variable that removing leaves where it is.
    pub stuck: Option<&'static str>,
    /// The variable that setting refuses, or `silently` drops.
    pub refused: Option<&'static str>,
    pub silently: bool,
    pub unreadable: bool,
}

impl Fake {
    pub fn new(inherited: &[(&str, &str)]) -> Self {
        let vars = inherited
            .iter()
            .map(|(n, v)| (n.into(), v.into()))
            .collect();
        Self {
            vars: Rc::new(RefCell::new(vars)),
            windows: r"C:\Windows",
            ..Self::default()
        }
    }

    pub fn variables(&self) -> Vars {
        self.vars.borrow().clone()
    }

    pub fn block(&self) -> FakeBlock {
        FakeBlock {
            log: self.log.clone(),
            vars: self.vars.clone(),
            stuck: self.stuck,
            refused: self.refused,
            silently: self.silently,
            unreadable: self.unreadable,
        }
    }
}

pub struct FakeBlock {
    log: Rc<RefCell<Vec<String>>>,
    vars: Rc<RefCell<Vars>>,
    stuck: Option<&'static str>,
    refused: Option<&'static str>,
    silently: bool,
    unreadable: bool,
}

impl Block for FakeBlock {
    fn entries(&self) -> io::Result<Vars> {
        if self.unreadable {
            return Err(io::Error::other("no"));
        }
        Ok(self.vars.borrow().clone())
    }

    /// As Windows, the first entry of that name, whatever the case.
    fn remove(&mut self, name: &OsStr) {
        let shown = name.to_string_lossy();
        self.log.borrow_mut().push(format!("remove {shown}"));
        if self
            .stuck
            .is_some_and(|stuck| name.eq_ignore_ascii_case(stuck))
        {
            return;
        }
        let mut vars = self.vars.borrow_mut();
        let found = vars.iter().position(|(n, _)| n.eq_ignore_ascii_case(name));
        if let Some(at) = found {
            vars.remove(at);
        }
    }

    fn set(&mut self, name: &str, value: &OsStr) -> io::Result<()> {
        self.log.borrow_mut().push(format!("set {name}"));
        if self.refused == Some(name) {
            let refused = Err(io::Error::other("refused"));
            return if self.silently { Ok(()) } else { refused };
        }
        let mut vars = self.vars.borrow_mut();
        match vars.iter_mut().find(|(n, _)| n.eq_ignore_ascii_case(name)) {
            Some(entry) => entry.1 = value.to_owned(),
            None => vars.push((name.into(), value.to_owned())),
        }
        Ok(())
    }
}

impl Machine for Fake {
    fn under_wine(&self) -> bool {
        self.wine
    }

    fn folder(&self, folder: Folder) -> Option<PathBuf> {
        self.log.borrow_mut().push(format!("ask {folder:?}"));
        if let Some((_, path)) = self.odd.filter(|(odd, _)| *odd == folder) {
            return Some(PathBuf::from(path));
        }
        let path = match folder {
            _ if self.untold == Some(folder) => return None,
            Folder::Windows => self.windows,
            Folder::System => r"C:\Windows\System32",
            Folder::ProgramData => r"C:\ProgramData",
            Folder::Public => r"C:\Users\Public",
            Folder::ProgramFiles | Folder::ProgramFilesX64 => r"C:\Program Files",
            Folder::ProgramFilesX86 => r"C:\Program Files (x86)",
            Folder::CommonProgramFiles => r"C:\Program Files\Common Files",
            Folder::Profile => r"C:\Users\u",
            Folder::RoamingAppData => r"C:\Users\u\AppData\Roaming",
            Folder::LocalAppData => r"C:\Users\u\AppData\Local",
        };
        Some(PathBuf::from(path))
    }

    fn user_name(&self) -> Option<OsString> {
        (!self.nameless).then(|| "u".into())
    }

    fn computer_name(&self) -> Option<OsString> {
        (!self.nameless).then(|| "PC".into())
    }

    fn processors(&self) -> u32 {
        12
    }

    fn architecture(&self) -> Option<&'static str> {
        (!self.nameless).then_some("AMD64")
    }
}
