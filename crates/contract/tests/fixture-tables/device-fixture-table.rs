use markhor_contract::device::{
    DeviceList, NewPairingLink, PairingLink, RenameDevice, RevokeDevice, SetDeviceSwitch,
};

use super::{FixtureCheck, assert_round_trip};

pub const DEVICE_TYPED: &[FixtureCheck] = &[
    ("device-list", assert_round_trip::<DeviceList>),
    ("device-rename", assert_round_trip::<RenameDevice>),
    ("device-revoke", assert_round_trip::<RevokeDevice>),
    ("device-switch", assert_round_trip::<SetDeviceSwitch>),
    (
        "device-pairing-link-new",
        assert_round_trip::<NewPairingLink>,
    ),
    ("device-pairing-link", assert_round_trip::<PairingLink>),
];
