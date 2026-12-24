use ip_dotnet::XmlValueError;
use thiserror::Error;

/// Why a whole document cannot be read. The caller must then leave the file alone.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ModelError {
    /// The bytes are not UTF-8 text.
    #[error("the document is not UTF-8")]
    NotUtf8,
    /// The XML is not well formed.
    #[error("malformed XML: {0}")]
    Syntax(String),
    /// A document type declaration, which .NET refuses too.
    #[error("document type declarations are not allowed")]
    DocumentType,
    /// A reference to an entity XML does not define.
    #[error("unknown entity: {0:?}")]
    UnknownEntity(String),
    /// An element is left open, or there is not exactly one root element.
    #[error("the document does not hold exactly one complete element")]
    Unbalanced,
    /// Elements nested deeper than any file of the program.
    #[error("elements nested too deeply")]
    TooDeep,
    /// The root element is of another kind of document.
    #[error("unexpected root element: {0:?}")]
    WrongRoot(String),
    /// A value .NET refuses, in a document that cannot be kept in part.
    #[error("unreadable value: {0}")]
    Content(#[from] ItemError),
}

/// Why one element of a known type could not be understood. An element of a list (item,
/// profile, hotkey) is then kept as it is.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ItemError {
    /// A value .NET would refuse for the type of its element.
    #[error("element {element}: {source}")]
    Value {
        /// Name of the element.
        element: String,
        /// The refused value.
        source: XmlValueError,
    },
    /// A calendar format .NET refuses, which makes it refuse the whole file.
    #[error("invalid calendar format: {0:?}")]
    CalendarFormat(String),
    /// Child elements where a plain value is expected.
    #[error("element {0} holds elements instead of a value")]
    NotAValue(String),
}
