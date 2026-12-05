//! The library's behaviour, through its public API.

// Integration tests are always built with `cfg(test)`. Saying so keeps `clippy::tests_outside_test_module` satisfied.
#[cfg(test)]
mod behaviour {
    use rust_template::{GreetError, greet};

    #[test]
    fn greets_by_name() {
        assert_eq!(greet("Ada"), Ok("Hello, Ada.".to_owned()), "a plain name is greeted");
    }

    #[test]
    fn ignores_surrounding_whitespace() {
        assert_eq!(
            greet("  Ada \n"),
            Ok("Hello, Ada.".to_owned()),
            "whitespace around the name is dropped"
        );
    }

    #[test]
    fn refuses_an_empty_name() {
        for name in ["", "   "] {
            assert_eq!(greet(name), Err(GreetError::EmptyName), "{name:?} is refused");
        }
    }
}
