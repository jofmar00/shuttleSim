use std::{sync::{Arc, Mutex}};
use serde::Serialize;

use crate::modules::domain::{shuttle::shuttle::Shuttle, warehouse::warehouse::Warehouse};

pub type SharedShuttle = Arc<Mutex<Shuttle>>;
pub type SharedWarehouse = Arc<Mutex<Warehouse>>;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum ShuttleRegisterType {
    HoldingRegister,
    InputRegister
}

#[derive(Debug, Clone, Serialize)]
pub struct ShuttleRegister {
    pub name: &'static str,
    pub register_type: ShuttleRegisterType,
    pub value: u16,
}