//! sqlx-backed repository: queries, migration runner, soft-delete helpers.
//! Plan 02 wires up the sqlx pool + migration 0001 (FOUND-03).
//! Plan 00-01 only ships the crate skeleton.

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
