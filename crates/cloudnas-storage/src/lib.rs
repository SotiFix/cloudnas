//! SAFE-01: pure device graph, system-device guard and layout planning.
//!
//! This crate makes no operating-system calls and never writes to a device.
//! Inputs are probe snapshots; the tests use virtual fixtures only.

mod graph;
mod guard;
mod plan;

pub use graph::{Device, DeviceKind, Inventory, InventoryError, StableId};
pub use guard::{
    authorize_destructive, check_eligible, Denied, GuardError, GuardReport, Ineligible, Protection,
};
pub use plan::{plan_layout, Layout, LayoutPlan, Member, PlanError};
