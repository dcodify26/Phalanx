//! Methodology registry: YAML loader + JSON Schema validator.
//! Plan 03 freezes the JSON Schema and implements the validator;
//! Plan 00-01 only ships the crate skeleton so the workspace compiles.

#![forbid(unsafe_code)]

pub fn placeholder() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placeholder_runs() {
        placeholder();
    }
}
