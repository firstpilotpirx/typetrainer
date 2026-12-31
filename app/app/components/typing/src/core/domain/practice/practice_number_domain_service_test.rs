use super::{PracticeNumberDomainService, RandomOrderDomainService};

const COUNT: usize = 300;

fn numbers(digits: &str) -> Vec<String> {
    let digits: Vec<String> = digits.chars().map(String::from).collect();
    PracticeNumberDomainService::numbers(&digits, COUNT, &mut RandomOrderDomainService::new(1))
}

#[test]
fn numbers_of_the_left_hand_have_one_to_four_of_its_digits() {
    let numbers = numbers("12345");

    assert_eq!(numbers.len(), COUNT);
    assert!(
        numbers
            .iter()
            .all(|number| number.chars().all(|digit| ('1'..='5').contains(&digit)))
    );
    for length in 1..=4 {
        assert!(numbers.iter().any(|number| number.len() == length));
    }
}

#[test]
fn even_with_one_digit_a_number_is_not_followed_by_itself() {
    let numbers = numbers("7");

    assert!(numbers.windows(2).all(|pair| pair[0] != pair[1]));
    assert!(numbers.iter().all(|number| (1..=4).contains(&number.len())));
}

#[test]
fn a_number_with_a_digit_has_one_of_the_lengths() {
    let order = &mut RandomOrderDomainService::new(1);

    let numbers: Vec<String> = (0..COUNT)
        .map(|_| PracticeNumberDomainService::number_of("7", &[3, 4], order))
        .collect();

    assert!(
        numbers
            .iter()
            .all(|number| number.matches('7').count() == 1)
    );
    assert!(
        [3, 4]
            .iter()
            .all(|&length| numbers.iter().any(|number| number.len() == length))
    );
    assert!(numbers.iter().all(|number| (3..=4).contains(&number.len())));
}
