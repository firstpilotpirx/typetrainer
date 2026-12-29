//! Shows what can be trained.

use std::sync::Arc;

use crate::core::domain::practice::practice_catalogue_value_object::PracticeCatalogueValueObject;
use crate::core::domain::practice::practice_group_value_object::PracticeGroupValueObject;

/// Knows the groups for the word list in use.
#[derive(Debug)]
pub(crate) struct ShowPracticeUseCase {
    catalogue: Arc<PracticeCatalogueValueObject>,
}

impl ShowPracticeUseCase {
    pub(crate) fn new(catalogue: Arc<PracticeCatalogueValueObject>) -> Self {
        Self { catalogue }
    }

    /// The groups of every kind, in the order to show.
    pub(crate) fn execute(&self) -> &[PracticeGroupValueObject] {
        self.catalogue.groups()
    }
}

#[cfg(test)]
#[path = "show_practice_use_case_test.rs"]
mod show_practice_use_case_test;
