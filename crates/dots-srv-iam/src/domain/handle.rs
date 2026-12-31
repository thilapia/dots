use std::fmt::Display;

/// A handle is a container for either a user's name or namespace's name that was properly validated
/// and constructed by the crate-private [Handle::new] function.
///
/// By definition, a handle can't be empty, can't contain whitespaces, must be alphanumeric ascii,
/// and must be between 5 and 18 (inclusive) characters in length.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Handle(String);

impl Handle {
    /// Constructs a new [Handle].
    ///
    /// Do rule validations required to build a proper handle.
    ///
    /// Returns `Ok` if the handle is actually valid, else returns `Err` with the cause.
    pub(crate) fn new(handle: impl Into<String>) -> Result<Self, HandleError> {
        let handle = handle.into();

        if handle.is_empty() {
            return Err(HandleError::Empty);
        }

        if !handle.is_ascii() {
            return Err(HandleError::NotValidAscii);
        }

        if handle.contains(' ') {
            return Err(HandleError::InvalidWhitespace);
        }

        if handle.len() < 5 || handle.len() > 18 {
            return Err(HandleError::InvalidLength);
        }

        if !handle.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
            return Err(HandleError::InvalidFormat);
        }

        let handle = handle.to_ascii_lowercase();

        Ok(Self(handle))
    }
}

impl Display for Handle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl AsRef<str> for Handle {
    fn as_ref(&self) -> &str {
        self.0.as_ref()
    }
}

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
pub enum HandleError {
    #[error("the provided handle is not a valid ascii string")]
    NotValidAscii,

    #[error("handles are not allowed to have whitespaces")]
    InvalidWhitespace,

    #[error("handles cannot be empty")]
    Empty,

    #[error("the handle must be between 5 and 18 characters")]
    InvalidLength,

    #[error("the provided handle contains invalid characters")]
    InvalidFormat,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_are_normalized_to_lowercase() {
        let handle = Handle::new("ThiLapiA").unwrap();

        assert_eq!(
            "thilapia",
            handle.as_ref(),
            "the handle must be normalized to lowercase"
        );
    }

    #[test]
    fn handles_are_case_insensitive() {
        let first = Handle::new("ThiLapiA").unwrap();
        let second = Handle::new("THILAPIA").unwrap();

        assert_eq!(first, second);
    }

    #[test]
    fn handles_are_ascii_strings() {
        let ascii_handle = Handle::new("thilapia");
        let unicode_handle = Handle::new("漢");

        assert!(
            ascii_handle.is_ok(),
            "nominal ascii strings should build a handle"
        );
        assert!(
            unicode_handle.is_err(),
            "a non-ascii string should not build a handle"
        );
        assert_eq!(
            unicode_handle.err(),
            Some(HandleError::NotValidAscii),
            "non-ascii strings should fail with NotValidAscii"
        );
    }

    #[test]
    fn handles_do_not_have_whitespaces() {
        let start_whitespace = Handle::new(" thilapia");
        assert!(
            start_whitespace.is_err(),
            "a string with a whitespace should not build a handle"
        );
        assert_eq!(
            start_whitespace.err(),
            Some(HandleError::InvalidWhitespace),
            "a string with a whitespace should fail with InvalidWhitespace"
        );

        let end_whitespace = Handle::new("thilapia ");
        assert!(
            end_whitespace.is_err(),
            "a string with a whitespace should not build a handle"
        );
        assert_eq!(
            end_whitespace.err(),
            Some(HandleError::InvalidWhitespace),
            "a string with a whitespace should fail with InvalidWhitespace"
        );

        let middle_whitespace = Handle::new("thil apia");
        assert!(
            middle_whitespace.is_err(),
            "a string with a whitespace should not build a handle"
        );
        assert_eq!(
            middle_whitespace.err(),
            Some(HandleError::InvalidWhitespace),
            "a string with a whitespace should fail with InvalidWhitespace"
        );

        let only_whitespace = Handle::new(" ");
        assert!(
            only_whitespace.is_err(),
            "a string with a whitespace should not build a handle"
        );
        assert_eq!(
            only_whitespace.err(),
            Some(HandleError::InvalidWhitespace),
            "a string with a whitespace should fail with InvalidWhitespace"
        );
    }

    #[test]
    fn handles_cant_be_empty() {
        let empty_handle = Handle::new("");
        assert!(
            empty_handle.is_err(),
            "an empty string should not build a handle"
        );
        assert_eq!(
            empty_handle.err(),
            Some(HandleError::Empty),
            "an empty string should fail with Empty"
        );
    }

    #[test]
    fn handles_have_between_5_to_18_chars() {
        let lesser_handle = Handle::new("less");
        assert!(
            lesser_handle.is_err(),
            "handles with less than 5 chars should not build a handle"
        );
        assert_eq!(
            lesser_handle.err(),
            Some(HandleError::InvalidLength),
            "a handle less than 5 chars should fail with InvalidLength"
        );

        let greater_handle = Handle::new("greaterabcdefghi01234567890");
        assert!(
            greater_handle.is_err(),
            "handles with more than 18 chars should not build a handle"
        );
        assert_eq!(
            greater_handle.err(),
            Some(HandleError::InvalidLength),
            "a handle greater than 18 chars should fail with InvalidLength"
        );
    }

    #[test]
    fn handles_must_be_alphanumeric() {
        let alphanum_handle = Handle::new("12alphanum");
        assert!(alphanum_handle.is_ok(), "alphanumeric handles should build");

        let non_alphanum_handle = Handle::new("non_alphanum");
        assert!(
            non_alphanum_handle.is_err(),
            "non-alphanum handles should fail"
        );
        assert_eq!(
            non_alphanum_handle.err(),
            Some(HandleError::InvalidFormat),
            "non-alphanum handles should fail with InvalidFormat"
        );
    }
}
