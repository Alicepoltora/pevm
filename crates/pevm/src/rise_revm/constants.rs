use revm::primitives::{Address, address};

/// The address of the L1 fee recipient.
pub(crate) const L1_FEE_RECIPIENT: Address = address!("0x420000000000000000000000000000000000001A");

/// The address of the operator fee recipient.
pub(crate) const OPERATOR_FEE_RECIPIENT: Address =
    address!("0x420000000000000000000000000000000000001B");

/// The address of the base fee recipient.
pub(crate) const BASE_FEE_RECIPIENT: Address =
    address!("0x4200000000000000000000000000000000000019");
