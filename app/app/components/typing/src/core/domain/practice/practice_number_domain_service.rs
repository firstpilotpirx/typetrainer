//! Random numbers to type.

use crate::core::domain::random_order_domain_service::RandomOrderDomainService;

/// How many digits a number can have.
const LENGTHS: [usize; 4] = [1, 2, 3, 4];
/// How many digits a number that holds a certain one beside others can have.
const MIXED_LENGTHS: [usize; 3] = [2, 3, 4];
const DIGITS: &str = "1234567890";

/// Makes numbers of the given digits.
#[derive(Debug)]
pub(crate) struct PracticeNumberDomainService;

impl PracticeNumberDomainService {
    /// Every digit of the keyboard.
    pub(crate) fn digits() -> Vec<String> {
        DIGITS.chars().map(String::from).collect()
    }

    pub(crate) fn number<S: AsRef<str>>(
        digits: &[S],
        order: &mut RandomOrderDomainService,
    ) -> String {
        let length = order.pick(&LENGTHS).copied().unwrap_or_default();
        (0..length)
            .filter_map(|_| order.pick(digits).map(S::as_ref))
            .collect()
    }

    /// A number that holds the digit once, at a random place beside other digits.
    pub(crate) fn number_with(digit: &str, order: &mut RandomOrderDomainService) -> String {
        Self::number_of(digit, &MIXED_LENGTHS, order)
    }

    /// The same with one of these lengths.
    pub(crate) fn number_of(
        digit: &str,
        lengths: &[usize],
        order: &mut RandomOrderDomainService,
    ) -> String {
        let mut others = Self::digits();
        others.retain(|other| other != digit);
        let length = order.pick(lengths).copied().unwrap_or_default();
        let mut number: Vec<&str> = (1..length)
            .filter_map(|_| order.pick(&others).map(String::as_str))
            .collect();
        let places: Vec<usize> = (0..length).collect();
        number.insert(order.pick(&places).copied().unwrap_or_default(), digit);
        number.concat()
    }

    /// So many numbers; none stands beside its own copy.
    pub(crate) fn numbers(
        digits: &[String],
        count: usize,
        order: &mut RandomOrderDomainService,
    ) -> Vec<String> {
        let mut numbers: Vec<String> = Vec::with_capacity(count);
        for _ in 0..count {
            let mut number = Self::number(digits, order);
            if numbers.last() == Some(&number) {
                number = other_length(number, digits);
            }
            numbers.push(number);
        }
        numbers
    }
}

fn other_length(mut number: String, digits: &[String]) -> String {
    if number.len() == 1 {
        number.extend(digits.first().cloned());
    } else {
        number.pop();
    }
    number
}

#[cfg(test)]
#[path = "practice_number_domain_service_test.rs"]
mod practice_number_domain_service_test;
