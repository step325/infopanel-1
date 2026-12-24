//! The program a task starts, read from the definition that the scheduler gives back.

/// The only program the task of `xml` starts, as written. `None` for anything else: no
/// action, more than one, another kind of action, arguments or a working folder.
pub(super) fn command_of(xml: &str) -> Option<String> {
    let (_, actions) = xml.split_once("<Actions")?;
    let (actions, _) = actions.split_once("</Actions>")?;
    let (_, inside) = actions.split_once('>')?;
    let exec = between(inside, "<Exec>", "</Exec>")?;
    let command = between(exec, "<Command>", "</Command>")?;
    (!command.contains('<')).then(|| unescaped(command))
}

/// What `text` holds between `open` and `close`, when it is nothing but that.
fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str> {
    text.trim().strip_prefix(open)?.strip_suffix(close)
}

/// The text of an XML element. `&amp;` comes last, so that what it gives is not read again.
fn unescaped(text: &str) -> String {
    text.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::command_of;
    use crate::task_xml;

    #[test]
    fn the_program_of_our_definition_is_read_back() {
        for program in [
            r"C:\Program Files\infopanel-rs\infopanel-rs.exe",
            r"C:\Program Files\a & b <c> d's\x.exe",
            r"C:\Program Files\&lt;\x.exe",
        ] {
            let xml = task_xml(program, 5, r"PC\me");
            assert_eq!(command_of(&xml).as_deref(), Some(program), "{program}");
        }
    }

    /// The scheduler may lay the definition out anew, and escape what need not be.
    #[test]
    fn layout_and_needless_escapes_do_not_matter() {
        let xml = "<?xml version=\"1.0\"?>\r\n<Task>\r\n  <Actions Context=\"Author\">\r\n    \
            <Exec>\r\n      <Command>C:\\a&apos;s &quot;x&quot;.exe</Command>\r\n    \
            </Exec>\r\n  </Actions>\r\n</Task>";
        assert_eq!(command_of(xml).as_deref(), Some("C:\\a's \"x\".exe"));
    }

    /// Anything besides one program is not told as that program.
    #[test]
    fn anything_but_one_program_is_not_told() {
        let exec = "<Exec><Command>a.exe</Command></Exec>";
        for actions in [
            "",
            "<Exec></Exec>",
            "<Exec><Command>a.exe</Command><Arguments>-x</Arguments></Exec>",
            "<Exec><Command>a.exe</Command><WorkingDirectory>d</WorkingDirectory></Exec>",
            "<Exec><Command>a.exe</Command></Exec><Exec><Command>a.exe</Command></Exec>",
            "<ComHandler><ClassId>x</ClassId></ComHandler>",
            "<Exec><Command>a.exe</Command></Exec><ComHandler></ComHandler>",
        ] {
            let xml = format!("<Task><Actions Context=\"Author\">{actions}</Actions></Task>");
            assert_eq!(command_of(&xml), None, "{actions}");
        }
        for xml in ["", "<Task></Task>", exec, "<Task><Actions>"] {
            assert_eq!(command_of(xml), None, "{xml}");
        }
    }
}
