use crate::models::description;

/// Information to create a new entry within the log system
#[derive(Debug, Clone, Eq, PartialEq)]
pub struct NewEntry {
    description: description::Description,
}

impl NewEntry {
    /// Create a new Entry from an already-validated [`description::Description`]
    pub fn new(description: description::Description) -> Self {
        Self { description }
    }

    /// Current description value for the entry
    #[must_use]
    pub fn description(&self) -> &description::Description {
        &self.description
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exposes_provided_description() {
        let desc = description::Description::new("Test Description").unwrap();
        let entry = NewEntry::new(desc.clone());

        assert_eq!(entry.description(), &desc);
    }
}
