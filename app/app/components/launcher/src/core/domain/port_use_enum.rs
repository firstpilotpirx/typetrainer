//! Who uses a port.

/// What answers at a port of this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortUseEnum {
    Free,
    Trainer,
    OtherProgram,
}

#[cfg(test)]
#[path = "port_use_enum_test.rs"]
mod port_use_enum_test;
