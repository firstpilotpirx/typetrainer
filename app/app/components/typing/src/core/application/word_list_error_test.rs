use super::WordListError;

#[test]
fn each_error_names_the_file_and_the_setting() {
    let file = "words.txt".to_owned();
    let unreadable = WordListError::Unreadable {
        file: file.clone(),
        reason: "no such file".to_owned(),
    };

    for text in [
        unreadable.to_string(),
        WordListError::Empty { file }.to_string(),
    ] {
        assert!(
            text.contains("words.txt") && text.contains("words_file"),
            "{text}"
        );
    }
    assert!(unreadable.to_string().contains("no such file"));
}
