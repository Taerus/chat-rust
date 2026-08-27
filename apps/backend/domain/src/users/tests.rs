use super::*;

#[test]
fn empty_login_should_return_an_error() {
    assert_eq!(Login::parse("").unwrap_err(), UserDomainError::EmptyLogin);
}

#[test]
fn login_should_contains_only_lowercase_alphanumeric_characters_and_begin_with_a_letter() {
    assert!(Login::parse("jdoe42").is_ok());

    assert!(Login::parse("Jdoe").is_err());
    assert!(Login::parse("4lice").is_err());
    assert!(Login::parse("john-doe").is_err());
    assert!(Login::parse("john@doe").is_err());
}

#[test]
fn login_is_trimmed() {
    assert_eq!(Login::parse("  john ").unwrap().as_str(), "john")
}