//! Subject classification used to group simulations in the main menu.

/// Broad subject area of a simulation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Subject {
    /// Mathematics.
    Math,
    /// Physics.
    Physics,
    /// Chemistry.
    Chemistry,
    /// Biology.
    Biology,
    /// Geography / Earth science.
    Earth,
    /// Economics.
    Economics,
    /// Space / astronomy.
    Space,
}

impl Subject {
    /// All subjects in main-menu display order.
    pub const ALL: [Self; 7] = [
        Self::Math,
        Self::Physics,
        Self::Chemistry,
        Self::Biology,
        Self::Earth,
        Self::Economics,
        Self::Space,
    ];

    /// Stable lowercase identifier.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Math => "math",
            Self::Physics => "physics",
            Self::Chemistry => "chemistry",
            Self::Biology => "biology",
            Self::Earth => "earth",
            Self::Economics => "economics",
            Self::Space => "space",
        }
    }

    /// Chinese label shown to learners.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Math => "数学",
            Self::Physics => "物理",
            Self::Chemistry => "化学",
            Self::Biology => "生物",
            Self::Earth => "地理",
            Self::Economics => "经济",
            Self::Space => "太空",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subjects_have_unique_labels_and_keys() {
        assert_eq!(Subject::ALL.len(), 7);
        let mut labels = std::collections::HashSet::new();
        let mut keys = std::collections::HashSet::new();
        for subject in Subject::ALL {
            assert!(!subject.label().is_empty());
            assert!(!subject.key().is_empty());
            assert!(labels.insert(subject.label()));
            assert!(keys.insert(subject.key()));
        }
        assert_eq!(Subject::ALL[0], Subject::Math);
        assert_eq!(Subject::Physics.label(), "物理");
    }
}
