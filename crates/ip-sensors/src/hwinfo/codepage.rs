//! Strings are in the ANSI code page of the Windows that runs HWiNFO.

use std::sync::Arc;

use encoding_rs as rs;

/// A Windows ANSI code page. The default is 1252.
#[derive(Debug, Clone, Copy)]
pub struct CodePage(&'static rs::Encoding);

impl CodePage {
    /// The code page with this Windows number (what `GetACP` returns), if supported.
    pub fn from_number(number: u32) -> Option<Self> {
        let encoding = match number {
            874 => rs::WINDOWS_874,
            932 => rs::SHIFT_JIS,
            936 => rs::GBK,
            949 => rs::EUC_KR,
            950 => rs::BIG5,
            1250 => rs::WINDOWS_1250,
            1251 => rs::WINDOWS_1251,
            1252 => rs::WINDOWS_1252,
            1253 => rs::WINDOWS_1253,
            1254 => rs::WINDOWS_1254,
            1255 => rs::WINDOWS_1255,
            1256 => rs::WINDOWS_1256,
            1257 => rs::WINDOWS_1257,
            1258 => rs::WINDOWS_1258,
            65001 => rs::UTF_8,
            _ => return None,
        };
        Some(Self(encoding))
    }

    /// Decodes a fixed size field: up to the first NUL, or all of it if there is none.
    pub fn decode(&self, field: &[u8]) -> Arc<str> {
        let end = field.iter().position(|&b| b == 0).unwrap_or(field.len());
        let (text, _had_errors) = self.0.decode_without_bom_handling(&field[..end]);
        Arc::from(&*text)
    }

    /// `text` in this code page; `None` if one of its characters is not in it.
    pub(crate) fn encode(&self, text: &str) -> Option<Vec<u8>> {
        let (bytes, _, unmappable) = self.0.encode(text);
        (!unmappable).then(|| bytes.into_owned())
    }
}

impl Default for CodePage {
    fn default() -> Self {
        Self(rs::WINDOWS_1252)
    }
}
