//! Opening through Explorer, which runs with the rights of the user, so that the browser
//! or the editor does not get those of this program, and the association of a type of
//! file, which the user can change without them, runs nothing elevated. The object of
//! the desktop is asked for its `Shell.Application`, whose `ShellExecute` runs in the
//! process of Explorer. With no Explorer nothing is opened.

use std::ffi::OsStr;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::thread;

use windows::Win32::System::Com::{
    CLSCTX_LOCAL_SERVER, COINIT_APARTMENTTHREADED, CoAllowSetForegroundWindow, CoCreateInstance,
    CoInitializeEx, CoUninitialize, IDispatch, IServiceProvider,
};
use windows::Win32::System::Variant::VARIANT;
use windows::Win32::UI::Shell::{
    IShellBrowser, IShellDispatch2, IShellFolderViewDual, IShellWindows, SID_STopLevelBrowser,
    SVGIO_BACKGROUND, SWC_DESKTOP, SWFO_NEEDDISPATCH, ShellWindows,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{BSTR, Interface, Result};

use super::OpenTarget;
use crate::PlatformError;
use crate::error::system;

/// Why nothing was opened.
enum Failure {
    /// Explorer cannot be reached.
    NoShell,
    /// Explorer was asked and said no.
    Refused(windows::core::Error),
}

/// The `Shell.Application` of the Explorer that shows the desktop.
fn shell_of_the_desktop() -> Result<IShellDispatch2> {
    // SAFETY: COM is initialized on this thread; every argument outlives its call.
    unsafe {
        let shells: IShellWindows = CoCreateInstance(&ShellWindows, None, CLSCTX_LOCAL_SERVER)?;
        // `CSIDL_DESKTOP`.
        let desktop = VARIANT::from(0_i32);
        let mut window = 0;
        let found = shells.FindWindowSW(
            &desktop,
            &VARIANT::default(),
            SWC_DESKTOP,
            &mut window,
            SWFO_NEEDDISPATCH,
        )?;
        let provider: IServiceProvider = found.cast()?;
        let browser: IShellBrowser = provider.QueryService(&SID_STopLevelBrowser)?;
        let view = browser.QueryActiveShellView()?;
        let background: IDispatch = view.GetItemObject(SVGIO_BACKGROUND)?;
        let folder: IShellFolderViewDual = background.cast()?;
        folder.Application()?.cast()
    }
}

fn ask(file: &[u16]) -> std::result::Result<(), Failure> {
    let shell = shell_of_the_desktop().map_err(|_| Failure::NoShell)?;
    let empty = VARIANT::default();
    let show = VARIANT::from(SW_SHOWNORMAL.0);
    // SAFETY: an object of COM on the thread that made it; the arguments outlive the
    // calls.
    unsafe {
        // Without it what is opened may stay behind; nothing else depends on it.
        drop(CoAllowSetForegroundWindow(&shell, None));
        shell
            .ShellExecute(&BSTR::from_wide(file), &empty, &empty, &empty, &show)
            .map_err(Failure::Refused)
    }
}

/// [`ask`] with COM of its own, so that the way the thread of the caller uses it does
/// not matter.
fn with_com(file: &[u16]) -> std::result::Result<(), Failure> {
    // SAFETY: initializes COM for this new thread.
    let com = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    com.ok().map_err(|_| Failure::NoShell)?;
    // The objects are released before COM is closed.
    let done = ask(file);
    // SAFETY: matches the initialization above.
    unsafe { CoUninitialize() };
    done
}

pub(super) fn open(target: &OpenTarget) -> std::result::Result<(), PlatformError> {
    let text: &OsStr = match target {
        OpenTarget::Address(address) => OsStr::new(address),
        OpenTarget::Folder(path) | OpenTarget::File(path) => path.as_os_str(),
    };
    let file: Vec<u16> = text.encode_wide().collect();
    let done = thread::scope(|scope| scope.spawn(|| with_com(&file)).join());
    match done {
        Ok(Ok(())) => Ok(()),
        Ok(Err(Failure::NoShell)) => Err(PlatformError::NotOpened(
            text.to_string_lossy().into_owned(),
        )),
        Ok(Err(Failure::Refused(error))) => Err(system("open with the associated program")(
            io::Error::other(error),
        )),
        Err(_) => Err(PlatformError::Thread("of the shell crashed")),
    }
}
