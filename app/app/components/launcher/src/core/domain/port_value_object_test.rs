use super::PortValueObject;

#[test]
fn keeps_a_port_from_1024_to_65535() {
    for number in [1024_u16, 4747, 65535] {
        let port = PortValueObject::from_number(u64::from(number));
        assert_eq!(port.map(PortValueObject::number), Some(number));
    }
}

#[test]
fn refuses_a_reserved_or_too_high_port() {
    for number in [0, 80, 1023, 65536, u64::MAX] {
        assert_eq!(PortValueObject::from_number(number), None, "{number}");
    }
}

#[test]
fn is_4747_by_default() {
    assert_eq!(PortValueObject::DEFAULT.number(), 4747);
}
