use super::PortUseEnum;

#[test]
fn tells_the_trainer_from_another_program() {
    assert_ne!(PortUseEnum::Trainer, PortUseEnum::OtherProgram);
}
