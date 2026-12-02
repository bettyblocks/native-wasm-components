use crate::exports::betty_blocks::raise_error::raise_error::Guest;

wit_bindgen::generate!({ generate_all });

struct RaiseError;

impl Guest for RaiseError {
    /// Port of the v1 native `raiseError`: `throw new Error(errorMessage)`.
    fn raise_error(error_message: String) -> Result<(), String> {
        Err(error_message)
    }
}

export! {RaiseError}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_the_error_message_as_the_error() {
        let result = RaiseError::raise_error("Something went wrong".to_string());

        assert_eq!(result, Err("Something went wrong".to_string()));
    }

    #[test]
    fn returns_an_empty_error_message_unchanged() {
        assert_eq!(RaiseError::raise_error(String::new()), Err(String::new()));
    }
}
