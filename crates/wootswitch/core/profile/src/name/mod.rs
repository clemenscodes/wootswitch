use domain_driven_design_core::layer::{DomainLayer, Layer};
use domain_driven_design_core::value_object::ValueObject;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct ProfileName {
    text: String,
}

impl Layer for ProfileName {
    type Layer = DomainLayer;
}

impl ValueObject for ProfileName {}

impl ProfileName {
    pub fn text(&self) -> &str {
        &self.text
    }
}

impl From<String> for ProfileName {
    fn from(text: String) -> Self {
        Self { text }
    }
}

impl fmt::Display for ProfileName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_name_contains_and_reads_as_its_text() {
        let text = String::from("Coding");

        let profile_name = ProfileName::from(text);

        assert_eq!(profile_name.text(), "Coding");
        assert_eq!(profile_name.to_string(), "Coding");
    }
}
