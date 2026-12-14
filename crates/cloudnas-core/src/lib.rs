//! Pure foundation logic. No block-device or privileged operations.

use cloudnas_protocol::{DeviceRole, ErrorCode};

pub const PRODUCT_NAME: &str = "CloudNAS";
pub const PRODUCT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const BRAND_DARK: u32 = 0x003B7E;
pub const BRAND_LIGHT: u32 = 0x0093D1;

/// A preliminary role check only; not a substitute for the future disk guard.
/// Even an Available device must be revalidated by the privileged agent.
pub fn check_pool_candidate_role(role: DeviceRole) -> Result<(), ErrorCode> {
    match role {
        DeviceRole::Available => Ok(()),
        DeviceRole::System => Err(ErrorCode::DeviceProtected),
        DeviceRole::Foreign | DeviceRole::Unknown => Err(ErrorCode::StateChanged),
        DeviceRole::InUse | DeviceRole::Spare => Err(ErrorCode::ResourceBusy),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_device_is_never_eligible() {
        assert_eq!(
            check_pool_candidate_role(DeviceRole::System),
            Err(ErrorCode::DeviceProtected)
        );
    }

    #[test]
    fn uncertain_or_busy_devices_are_denied() {
        for role in [
            DeviceRole::Foreign,
            DeviceRole::Unknown,
            DeviceRole::InUse,
            DeviceRole::Spare,
        ] {
            assert!(check_pool_candidate_role(role).is_err());
        }
        assert_eq!(check_pool_candidate_role(DeviceRole::Available), Ok(()));
    }

    #[test]
    fn brand_palette_is_fixed() {
        assert_eq!(BRAND_DARK, 0x003B7E);
        assert_eq!(BRAND_LIGHT, 0x0093D1);
    }
}
