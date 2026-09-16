pub(crate) mod serde;
pub(crate) mod unit_false;
pub(crate) mod unit_number;
pub(crate) mod unit_true;

pub(crate) trait OptionStr {
    fn is_empty(&self) -> bool;
}

impl<T> OptionStr for Option<T>
where
    T: AsRef<str>,
{
    fn is_empty(&self) -> bool {
        self.as_ref().is_none_or(|s| s.as_ref().is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::OptionStr;

    #[test]
    fn empty_string() {
        assert!(Some("").is_empty());
        assert!(!Some("non-empty").is_empty());

        assert!(Some(&String::new()).is_empty());
        assert!(!Some(&"non-empty".to_string()).is_empty());
    }
}
