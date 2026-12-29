//! Random numbers to type.

use crate::core::domain::random_order_domain_service::RandomOrderDomainService;

/// How many digits a number can have.
const LENGTHS: [usize; 4] = [1, 2, 3, 4];

/// Makes numbers of the given digits.
#[derive(Debug)]
pub(crate) struct PracticeNumberDomainService;

impl PracticeNumberDomainService {
    pub(crate) fn number<S: AsRef<str>>(
        digits: &[S],
        order: &mut RandomOrderDomainService,
    ) -> String {
        let length = order.pick(&LENGTHS).copied().unwrap_or_default();
        (0..length)
            .filter_map(|_| order.pick(digits).map(S::as_ref))
            .collect()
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
