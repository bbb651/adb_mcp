use adb_client::DeviceState;

pub trait DeviceStateExt {
    fn as_str(&self) -> &'static str;
}

impl DeviceStateExt for DeviceState {
    fn as_str(&self) -> &'static str {
        match self {
            Self::Offline => "offline",
            Self::Device => "device",
            Self::NoDevice => "no_device",
            Self::Authorizing => "authorizing",
            Self::Unauthorized => "unauthorized",
            Self::Connecting => "connecting",
            Self::NoPerm => "no_perm",
            Self::Detached => "detached",
            Self::Bootloader => "bootloader",
            Self::Host => "host",
            Self::Recovery => "recovery",
            Self::Sideload => "sideload",
            Self::Rescue => "rescue",
        }
    }
}
