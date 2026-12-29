use std::sync::Arc;

use async_trait::async_trait;

use super::{TypingPorts, WordListRepository};
use crate::core::application::word_list_error::WordListError;
use crate::core::domain::word_list_value_object::WordListValueObject;
use crate::lib_test::Outside;

#[derive(Debug)]
struct NoWords;

#[async_trait]
impl WordListRepository for NoWords {
    async fn load(&self) -> Result<WordListValueObject, WordListError> {
        Err(WordListError::Empty {
            file: String::new(),
        })
    }
}

#[test]
fn a_copy_of_the_ports_reaches_the_same_things() {
    let outside = Arc::new(Outside::default());
    let ports = TypingPorts {
        words: Arc::new(NoWords),
        journal: outside.clone(),
        random: outside,
    };

    let copy = ports.clone();

    assert!(Arc::ptr_eq(&ports.words, &copy.words));
    assert!(Arc::ptr_eq(&ports.journal, &copy.journal));
    assert_eq!(copy.random.number(), Ok(1));
}
